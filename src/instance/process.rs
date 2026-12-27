use command_group::{CommandGroup, GroupChild};
#[cfg(unix)]
use command_group::{Signal, UnixChildExt};
use std::{
    io::{self, Read, Write},
    path::Path,
    process::{Command, ExitStatus, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender, TrySendError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const LINE_LIMIT: usize = 8192;
const OUTPUT_LIMIT: usize = 256;

pub(super) struct Process {
    child: Option<GroupChild>,
    pid: u32,
    truncated: Arc<AtomicBool>,
    input: Option<SyncSender<String>>,
    output: Receiver<String>,
    readers: Vec<JoinHandle<()>>,
    stopping: Option<Instant>,
    exited: Option<(ExitStatus, Instant)>,
}

impl Process {
    pub(super) fn launch(executable: &Path, directory: &Path) -> io::Result<Self> {
        if !executable.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected an absolute executable path",
            ));
        }
        #[cfg(windows)]
        if !executable
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(std::ffi::OsStr::new("exe")))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected an .exe file",
            ));
        }
        let mut command = Command::new(executable);
        command
            .current_dir(directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut group = command.group();
        #[cfg(windows)]
        group.creation_flags(0x08000000).kill_on_drop(true);
        let child = group.spawn()?;
        let (input, lines) = mpsc::sync_channel::<String>(32);
        let (sender, output) = mpsc::sync_channel(OUTPUT_LIMIT);
        let mut process = Self {
            pid: child.id(),
            child: Some(child),
            truncated: Arc::default(),
            input: Some(input),
            output,
            readers: Vec::new(),
            stopping: None,
            exited: None,
        };
        let pipes = process.child.as_mut().unwrap().inner();
        let mut stdin = pipes.stdin.take().unwrap();
        let stdout = pipes.stdout.take().unwrap();
        let stderr = pipes.stderr.take().unwrap();
        process.readers.push(read_stream(
            stdout,
            sender.clone(),
            process.truncated.clone(),
            "",
        )?);
        process.readers.push(read_stream(
            stderr,
            sender,
            process.truncated.clone(),
            "[stderr] ",
        )?);
        thread::Builder::new().spawn(move || {
            for line in lines {
                if stdin.write_all(line.as_bytes()).is_err() {
                    break;
                }
            }
        })?;
        Ok(process)
    }

    pub(super) fn pid(&self) -> u32 {
        self.pid
    }

    pub(super) fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        if let Some(child) = self.child.as_mut() {
            if let Some(status) = child.inner().try_wait()? {
                self.input.take();
                self.exited = Some((status, Instant::now()));
                self.child.take();
            } else if self
                .stopping
                .is_some_and(|start| start.elapsed() >= Duration::from_secs(3))
            {
                self.stopping = None;
                child.kill()?;
            }
        }
        Ok(self.exited.and_then(|(status, time)| {
            (self.readers.iter().all(JoinHandle::is_finished)
                || time.elapsed() >= Duration::from_millis(500))
            .then_some(status)
        }))
    }

    pub(super) fn request_stop(&mut self) -> io::Result<()> {
        let child = self.child.as_mut().ok_or(io::ErrorKind::NotConnected)?;
        if self.stopping.is_some() {
            return Ok(());
        }
        #[cfg(unix)]
        child.signal(Signal::SIGINT)?;
        #[cfg(windows)]
        child.kill()?;
        self.stopping = Some(Instant::now());
        self.input.take();
        Ok(())
    }

    pub(super) fn send(&mut self, text: &str) -> io::Result<()> {
        let text = text.trim_end_matches(['\r', '\n']);
        if text.len() > LINE_LIMIT || text.contains(['\r', '\n']) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected one line of up to 8192 bytes",
            ));
        }
        let input = self.input.as_ref().ok_or(io::ErrorKind::BrokenPipe)?;
        input
            .try_send(format!("{text}\n"))
            .map_err(|err| match err {
                TrySendError::Full(_) => io::ErrorKind::WouldBlock.into(),
                TrySendError::Disconnected(_) => io::ErrorKind::BrokenPipe.into(),
            })
    }

    pub(super) fn drain(&mut self) -> Vec<String> {
        let mut lines: Vec<_> = self.output.try_iter().take(OUTPUT_LIMIT).collect();
        if self.truncated.swap(false, Ordering::Relaxed) {
            lines.push("…".into());
        }
        lines
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.input.take();
        if let Some(mut child) = self.child.take() {
            if child.kill().is_err() {
                let _ = child.inner().kill();
            }
            if !matches!(child.inner().try_wait(), Ok(Some(_))) {
                let _ = thread::Builder::new().spawn(move || {
                    let _ = child.inner().wait();
                });
            }
        }
    }
}

fn read_stream(
    mut stream: impl Read + Send + 'static,
    sender: SyncSender<String>,
    truncated: Arc<AtomicBool>,
    prefix: &'static str,
) -> io::Result<JoinHandle<()>> {
    thread::Builder::new().spawn(move || {
        let mut buf = [0; 4096];
        let mut line = Vec::new();
        let mut escape = false;
        let mut csi = false;
        loop {
            let count = match stream.read(&mut buf) {
                Ok(count) => count,
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => 0,
            };
            for byte in buf[..count]
                .iter()
                .copied()
                .chain((count == 0).then_some(b'\n'))
            {
                if matches!(byte, b'\n' | b'\r') {
                    escape = false;
                    csi = false;
                } else if escape {
                    escape = false;
                    csi = byte == b'[';
                    continue;
                } else if csi {
                    csi = !(0x40..=0x7e).contains(&byte);
                    continue;
                } else if byte == 0x1b {
                    escape = true;
                    continue;
                } else {
                    if !byte.is_ascii_control() || byte == b'\t' {
                        line.push(byte);
                    }
                    if line.len() < LINE_LIMIT {
                        continue;
                    }
                }
                if !line.is_empty() {
                    let message = format!("{prefix}{}", String::from_utf8_lossy(&line));
                    match sender.try_send(message) {
                        Ok(()) => (),
                        Err(TrySendError::Full(_)) => truncated.store(true, Ordering::Relaxed),
                        Err(TrySendError::Disconnected(_)) => return,
                    }
                    line.clear();
                }
            }
            if count == 0 {
                return;
            }
        }
    })
}
