use super::{Instance, InstanceId, model::InstanceTarget, validation::valid_console};
use nsh_core::{prelude::*, storage::Storage};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::PathBuf};

const KEY: &str = "instances.v1";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    id: u64,
    name: String,
    directory: String,
    executable: String,
    console: String,
}

impl Record {
    fn into_instance(self) -> Option<Instance> {
        let local = !self.directory.is_empty();
        if self.name.trim().is_empty() || !valid_console(&self.console, local) {
            return None;
        }
        let target = if local {
            let directory = PathBuf::from(self.directory);
            let executable = PathBuf::from(self.executable);
            if !directory.is_absolute() || !executable.is_absolute() {
                return None;
            }
            InstanceTarget::Local {
                directory,
                executable,
                console: (!self.console.is_empty()).then_some(self.console),
            }
        } else if self.executable.is_empty() {
            InstanceTarget::Web {
                console: self.console,
            }
        } else {
            return None;
        };
        Some(Instance {
            id: InstanceId(self.id),
            name: self.name,
            target,
        })
    }
}

pub(super) fn load() -> (Vec<Instance>, bool) {
    let mut catalog = Vec::new();
    let mut corrupt = false;
    if let Some(raw) = Storage::get_item(KEY) {
        let mut ids = HashSet::new();
        match serde_json::from_str::<Vec<serde_json::Value>>(&raw) {
            Ok(values) => {
                for v in values {
                    match serde_json::from_value::<Record>(v)
                        .ok()
                        .and_then(Record::into_instance)
                    {
                        Some(i) if ids.insert(i.id) => catalog.push(i),
                        _ => corrupt = true,
                    }
                }
            }
            Err(_) => corrupt = true,
        }
    }
    (catalog, corrupt)
}

pub(super) fn save(list: &[Instance]) -> Result<(), String> {
    let records: Vec<_> = list
        .iter()
        .map(|entry| {
            let (directory, executable) = match entry.launch_paths() {
                Some((dir, exe)) => (dir.to_str()?, exe.to_str()?),
                None => ("", ""),
            };
            Some(Record {
                id: entry.id.0,
                name: entry.name.clone(),
                directory: directory.to_owned(),
                executable: executable.to_owned(),
                console: entry.console_url().unwrap_or_default().to_owned(),
            })
        })
        .collect::<Option<_>>()
        .ok_or_else(|| t!("saveFailed"))?;
    let raw = serde_json::to_string(&records).map_err(|_| t!("saveFailed"))?;
    Storage::set_item(KEY, raw).map_err(|_| t!("saveFailed"))
}
