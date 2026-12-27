mod manager;
mod model;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
mod process;
mod storage;
mod supervisor;
mod validation;

pub(crate) use manager::InstanceManager;
pub(crate) use model::{Instance, InstanceDraft, InstanceId, InstanceState, LocalDraft};

fn local_runtime_supported() -> bool {
    cfg!(any(
        target_os = "macos",
        target_os = "linux",
        target_os = "windows"
    )) && nsh_core::prelude::os().is_desktop()
}
