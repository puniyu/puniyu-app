#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use super::process::Process;
use super::{InstanceId, InstanceState};
use nsh_core::prelude::*;
use std::collections::{HashMap, VecDeque};
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::{
    path::Path,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) struct Supervisor {
    states: Signal<HashMap<InstanceId, InstanceState>>,
    output: Signal<HashMap<InstanceId, VecDeque<String>>>,
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    quitting: Signal<bool>,
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    sessions: Stored<HashMap<InstanceId, Session>>,
}

impl Supervisor {
    pub(super) fn new() -> Self {
        Self {
            states: signal(HashMap::new()),
            output: signal(HashMap::new()),
            #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
            quitting: signal(false),
            #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
            sessions: stored(HashMap::new()),
        }
    }

    pub(super) fn reset(self, id: InstanceId) {
        self.states.update(|states| {
            states.remove(&id);
        });
    }

    pub(super) fn running_count(self) -> usize {
        self.states.with(|states| {
            states
                .values()
                .filter(|s| matches!(s, InstanceState::Running(_)))
                .count()
        })
    }

    pub(super) fn state(self, id: InstanceId) -> InstanceState {
        self.states
            .with(|s| s.get(&id).cloned().unwrap_or(InstanceState::Stopped))
    }

    pub(super) fn has_active(self) -> bool {
        self.states.with(|s| s.values().any(InstanceState::active))
    }

    pub(super) fn logs(self, id: InstanceId) -> Vec<String> {
        self.output
            .with(|o| o.get(&id).into_iter().flatten().cloned().collect())
    }

    pub(super) fn clear_logs(self, id: InstanceId) {
        self.output.update(|o| {
            o.remove(&id);
        });
    }

    pub(super) fn active(self, id: InstanceId) -> bool {
        self.states
            .with_untracked(|s| s.get(&id).is_some_and(InstanceState::active))
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
struct Session {
    process: Process,
    restart: bool,
}

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
impl Supervisor {
    pub(super) fn monitor(self, tick: impl Fn() + Copy + 'static) {
        let active = computed(move || self.has_active());
        effect(move || {
            if active.get() {
                let task = set_interval(Duration::from_millis(150), move || batch(tick));
                cleanup(move || task.cancel());
            }
        });
        nsh_core::element::desktop::on_app_quit(move || {
            let deadline = Instant::now() + nsh_core::element::desktop::QUIT_TIMEOUT
                - Duration::from_millis(20);
            let mut sessions = self.sessions.try_with(std::mem::take).unwrap_or_default();
            for session in sessions.values_mut() {
                let _ = session.process.request_stop();
            }
            async move {
                while !sessions.is_empty() && Instant::now() < deadline {
                    sessions.retain(|_, session| matches!(session.process.try_wait(), Ok(None)));
                    if !sessions.is_empty() {
                        timer(Duration::from_millis(10)).await;
                    }
                }
            }
        });
    }

    fn append(self, id: InstanceId, lines: Vec<String>) {
        if lines.is_empty() {
            return;
        }
        self.output.update(|o| {
            let log = o.entry(id).or_default();
            log.extend(lines);
            log.drain(..log.len().saturating_sub(500));
        });
    }

    fn status(self, id: InstanceId, state: InstanceState) {
        self.states.update(|s| {
            s.insert(id, state);
        });
    }

    pub(super) fn quitting(self) -> bool {
        self.quitting.get_untracked()
    }

    pub(super) async fn shutdown(self, tick: impl Fn()) {
        let deadline = Instant::now() + Duration::from_secs(4);
        self.quitting.set(true);
        self.sessions.with(|sessions| {
            for session in sessions.values_mut() {
                session.restart = false;
                let _ = session.process.request_stop();
            }
        });
        self.states.update(|states| {
            for state in states.values_mut().filter(|state| state.active()) {
                *state = InstanceState::Stopping;
            }
        });
        while Instant::now() < deadline {
            batch(&tick);
            if self.sessions.with(|sessions| sessions.is_empty()) {
                return;
            }
            timer(Duration::from_millis(50)).await;
        }
        self.sessions.with(HashMap::clear);
        self.states
            .update(|states| states.retain(|_, state| !state.active()));
    }

    pub(super) fn failed(self, id: InstanceId, message: &str) {
        self.status(id, InstanceState::Failed(message.to_owned()));
        self.append(id, vec![message.to_owned()]);
    }

    pub(super) fn start(self, id: InstanceId, dir: &Path, exe: &Path) -> Result<(), String> {
        let process =
            Process::launch(exe, dir).map_err(|e| format!("{}: {e}", t!("startFailed")))?;
        let pid = process.pid();
        self.sessions.with(|s| {
            s.insert(
                id,
                Session {
                    process,
                    restart: false,
                },
            );
        });
        self.status(id, InstanceState::Running(pid));
        Ok(())
    }

    pub(super) fn request_stop(self, id: InstanceId, restart: bool) -> Result<(), String> {
        if self
            .states
            .with_untracked(|s| s.get(&id) == Some(&InstanceState::Stopping))
        {
            return Err(t!("instanceBusy"));
        }
        self.sessions.with(|s| {
            let session = s.get_mut(&id).ok_or_else(|| t!("notRunning"))?;
            session
                .process
                .request_stop()
                .map_err(|e| format!("{}: {e}", t!("stopFailed")))?;
            session.restart = restart;
            Ok::<(), String>(())
        })?;
        self.status(id, InstanceState::Stopping);
        Ok(())
    }

    pub(super) fn send(self, id: InstanceId, text: &str) -> Result<(), String> {
        self.sessions.with(|s| {
            s.get_mut(&id)
                .ok_or_else(|| t!("notRunning"))?
                .process
                .send(text)
                .map_err(|e| format!("{}: {e}", t!("sendFailed")))
        })
    }

    fn record_exit(self, id: InstanceId, status: std::process::ExitStatus, mut lines: Vec<String>) {
        let detail = format!("{}: {status}", t!("processExited"));
        lines.push(detail.clone());
        self.append(id, lines);
        let stopping = self
            .states
            .with_untracked(|s| s.get(&id) == Some(&InstanceState::Stopping));
        self.status(
            id,
            if stopping || status.success() {
                InstanceState::Stopped
            } else {
                InstanceState::Failed(detail)
            },
        );
    }

    pub(super) fn poll(self) -> (Vec<InstanceId>, Option<String>) {
        let mut error = None;
        let mut restarts = Vec::new();
        self.sessions.with(|sessions| {
            sessions.retain(|&id, session| {
                let result = session.process.try_wait();
                let mut lines = session.process.drain();
                match result {
                    Ok(Some(status)) => {
                        self.record_exit(id, status, lines);
                        if session.restart {
                            restarts.push(id);
                        }
                        false
                    }
                    Ok(None) => {
                        self.append(id, lines);
                        true
                    }
                    Err(e) => {
                        let detail = format!("{}: {e}", t!("stopFailed"));
                        lines.push(detail.clone());
                        self.append(id, lines);
                        self.status(id, InstanceState::Failed(detail.clone()));
                        error = Some(detail);
                        false
                    }
                }
            })
        });
        (restarts, error)
    }
}
