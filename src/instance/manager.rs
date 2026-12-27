use super::{
    Instance, InstanceDraft, InstanceId, InstanceState, storage, supervisor::Supervisor, validation,
};
use nsh_core::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct InstanceManager {
    notice: Signal<String>,
    catalog: Signal<Vec<Instance>>,
    corrupt: bool,
    supervisor: Supervisor,
}

fn next_id(list: &[Instance]) -> InstanceId {
    let mut id = list
        .iter()
        .map(|i| i.id.0)
        .max()
        .unwrap_or(0)
        .wrapping_add(1);
    while list.iter().any(|i| i.id.0 == id) {
        id = id.wrapping_add(1);
    }
    InstanceId(id)
}

fn launch_path_strings(entry: &Instance) -> Option<(&std::ffi::OsStr, &std::ffi::OsStr)> {
    entry
        .launch_paths()
        .map(|(dir, exe)| (dir.as_os_str(), exe.as_os_str()))
}

impl InstanceManager {
    pub(crate) fn load() -> Self {
        let (catalog, corrupt) = storage::load();
        let manager = Self {
            notice: signal(if corrupt {
                t!("instanceStoreError")
            } else {
                String::new()
            }),
            catalog: signal(catalog),
            corrupt,
            supervisor: Supervisor::new(),
        };
        #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
        if super::local_runtime_supported() {
            manager.supervisor.monitor(move || manager.poll());
        }
        manager
    }

    pub(crate) fn notice(self) -> String {
        self.notice.get()
    }

    pub(crate) fn notify(self, message: String) {
        self.notice.set(message);
    }

    pub(crate) fn clear_notice(self) {
        self.notify(String::new());
    }

    pub(crate) fn list(self) -> Vec<Instance> {
        self.catalog.get()
    }

    pub(crate) fn local_instances(self) -> Vec<Instance> {
        self.catalog
            .with(|list| list.iter().filter(|i| i.is_local()).cloned().collect())
    }

    pub(crate) fn running_count(self) -> usize {
        self.supervisor.running_count()
    }

    pub(crate) fn has_active(self) -> bool {
        self.supervisor.has_active()
    }

    pub(crate) fn state(self, id: InstanceId) -> InstanceState {
        self.supervisor.state(id)
    }

    pub(crate) fn logs(self, id: InstanceId) -> Vec<String> {
        self.supervisor.logs(id)
    }

    pub(crate) fn clear_logs(self, id: InstanceId) {
        self.supervisor.clear_logs(id);
    }

    fn idle(self, id: InstanceId) -> Result<(), String> {
        if self.supervisor.active(id) {
            Err(t!("instanceBusy"))
        } else {
            Ok(())
        }
    }

    fn persist(self, list: Vec<Instance>) -> Result<(), String> {
        if self.corrupt {
            return Err(t!("instanceStoreError"));
        }
        storage::save(&list)?;
        self.catalog.set(list);
        Ok(())
    }

    pub(crate) fn save(
        self,
        editing: Option<InstanceId>,
        draft: InstanceDraft,
    ) -> Result<InstanceId, String> {
        let mut list = self.catalog.get_untracked();
        match &draft.local {
            Some(local) if local.directory.trim().is_empty() => return Err(t!("invalidDirectory")),
            None if draft.console.trim().is_empty() => return Err(t!("invalidConsole")),
            _ => {}
        }
        let name = draft.name.trim();
        if name.is_empty() {
            return Err(t!("invalidName"));
        }
        let index = if let Some(id) = editing {
            self.idle(id)?;
            Some(
                list.iter()
                    .position(|i| i.id == id)
                    .ok_or_else(|| t!("instanceMissing"))?,
            )
        } else {
            None
        };
        let target = validation::target(&list, editing, &draft)?;
        let id = editing.unwrap_or_else(|| next_id(&list));
        let entry = Instance {
            id,
            name: name.to_owned(),
            target,
        };
        let changed = index
            .is_some_and(|index| launch_path_strings(&list[index]) != launch_path_strings(&entry));
        if let Some(index) = index {
            list[index] = entry;
        } else {
            list.push(entry);
        }
        self.persist(list)?;
        if changed {
            self.clear_logs(id);
        }
        self.supervisor.reset(id);
        Ok(id)
    }

    pub(crate) fn remove(self, id: InstanceId) -> Result<(), String> {
        self.idle(id)?;
        let mut list = self.catalog.get_untracked();
        let index = list
            .iter()
            .position(|i| i.id == id)
            .ok_or_else(|| t!("instanceMissing"))?;
        list.remove(index);
        self.persist(list)?;
        self.supervisor.reset(id);
        self.clear_logs(id);
        Ok(())
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
impl InstanceManager {
    fn poll(self) {
        let (restarts, error) = self.supervisor.poll();
        if let Some(error) = error {
            self.notify(error);
        }
        for id in restarts {
            if let Err(error) = self.start(id) {
                self.notify(error);
            }
        }
    }

    pub(crate) async fn shutdown(self) {
        self.supervisor.shutdown(move || self.poll()).await;
    }

    pub(crate) fn start(self, id: InstanceId) -> Result<(), String> {
        if self.supervisor.quitting() {
            return Err(t!("instanceBusy"));
        }
        if !super::local_runtime_supported() {
            return Err(t!("desktopOnly"));
        }
        self.idle(id)?;
        self.catalog.with_untracked(|list| {
            let entry = list
                .iter()
                .find(|i| i.id == id)
                .ok_or_else(|| t!("instanceMissing"))?;
            let (dir, exe) = entry.launch_paths().ok_or_else(|| t!("invalidDirectory"))?;
            validation::resolve_launch(list, Some(id), dir, exe)
                .and_then(|(dir, exe)| self.supervisor.start(id, &dir, &exe))
                .inspect_err(|error| self.supervisor.failed(id, error))
        })
    }

    pub(crate) fn stop(self, id: InstanceId) -> Result<(), String> {
        if !super::local_runtime_supported() {
            return Err(t!("desktopOnly"));
        }
        self.supervisor.request_stop(id, false)
    }

    pub(crate) fn restart(self, id: InstanceId) -> Result<(), String> {
        if !super::local_runtime_supported() {
            return Err(t!("desktopOnly"));
        }
        if self.supervisor.active(id) {
            self.supervisor.request_stop(id, true)
        } else {
            self.start(id)
        }
    }

    pub(crate) fn send(self, id: InstanceId, text: &str) -> Result<(), String> {
        if !super::local_runtime_supported() {
            return Err(t!("desktopOnly"));
        }
        self.supervisor.send(id, text)
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
impl InstanceManager {
    pub(crate) async fn shutdown(self) {}

    pub(crate) fn start(self, _id: InstanceId) -> Result<(), String> {
        Err(t!("desktopOnly"))
    }

    pub(crate) fn stop(self, _id: InstanceId) -> Result<(), String> {
        Err(t!("desktopOnly"))
    }

    pub(crate) fn restart(self, _id: InstanceId) -> Result<(), String> {
        Err(t!("desktopOnly"))
    }

    pub(crate) fn send(self, _id: InstanceId, _text: &str) -> Result<(), String> {
        Err(t!("desktopOnly"))
    }
}
