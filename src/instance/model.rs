use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct InstanceId(pub(super) u64);

#[derive(Clone, PartialEq)]
pub(crate) struct Instance {
    pub(crate) id: InstanceId,
    pub(crate) name: String,
    pub(super) target: InstanceTarget,
}

#[derive(Clone, PartialEq)]
pub(super) enum InstanceTarget {
    Local {
        directory: PathBuf,
        executable: PathBuf,
        console: Option<String>,
    },
    Web {
        console: String,
    },
}

impl Instance {
    pub(crate) fn is_local(&self) -> bool {
        matches!(self.target, InstanceTarget::Local { .. })
    }

    pub(crate) fn directory(&self) -> Option<&Path> {
        self.launch_paths().map(|(directory, _)| directory)
    }

    pub(super) fn launch_paths(&self) -> Option<(&Path, &Path)> {
        match &self.target {
            InstanceTarget::Local {
                directory,
                executable,
                ..
            } => Some((directory, executable)),
            InstanceTarget::Web { .. } => None,
        }
    }

    pub(crate) fn console_url(&self) -> Option<&str> {
        match &self.target {
            InstanceTarget::Local { console, .. } => console.as_deref(),
            InstanceTarget::Web { console } => Some(console),
        }
    }

    pub(crate) fn draft(&self) -> InstanceDraft {
        InstanceDraft {
            name: self.name.clone(),
            local: self.launch_paths().map(|(dir, exe)| LocalDraft {
                directory: dir.to_string_lossy().into_owned(),
                executable: exe.to_string_lossy().into_owned(),
            }),
            console: self.console_url().unwrap_or_default().to_owned(),
        }
    }
}

#[derive(Default)]
pub(crate) struct InstanceDraft {
    pub(crate) name: String,
    pub(crate) local: Option<LocalDraft>,
    pub(crate) console: String,
}

#[derive(Default)]
pub(crate) struct LocalDraft {
    pub(crate) directory: String,
    pub(crate) executable: String,
}

#[cfg_attr(
    not(any(target_os = "macos", target_os = "linux", target_os = "windows")),
    expect(dead_code, reason = "Only desktop processes enter non-stopped states")
)]
#[derive(Clone, PartialEq)]
pub(crate) enum InstanceState {
    Stopped,
    Running(u32),
    Stopping,
    Failed(String),
}

impl InstanceState {
    pub(crate) fn active(&self) -> bool {
        matches!(self, Self::Running(_) | Self::Stopping)
    }
}
