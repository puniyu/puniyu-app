use super::{Instance, InstanceDraft, InstanceId, model::InstanceTarget};
use nsh_core::prelude::*;
use std::path::{Path, PathBuf};
use url::Url;

pub(super) fn valid_console(address: &str, optional: bool) -> bool {
    (optional && address.is_empty())
        || Url::parse(address).is_ok_and(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.has_host()
                && u.username().is_empty()
                && u.password().is_none()
                && !u.query_pairs().any(|(key, _)| {
                    matches!(
                        key.to_ascii_lowercase().as_str(),
                        "password"
                            | "token"
                            | "access_token"
                            | "refresh_token"
                            | "api_key"
                            | "apikey"
                            | "secret"
                    )
                })
        })
}

fn directory_path(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute()
        && path.is_dir()
        && let Ok(path) = path.canonicalize()
    {
        return Ok(path);
    }
    Err(t!("invalidDirectory"))
}

fn unique_directory(
    list: &[Instance],
    editing: Option<InstanceId>,
    directory: &Path,
) -> Result<PathBuf, String> {
    let dir = directory_path(directory)?;
    if list.iter().any(|i| {
        Some(i.id) != editing
            && i.directory()
                .is_some_and(|path| path.canonicalize().is_ok_and(|p| p == dir))
    }) {
        return Err(t!("duplicateInstance"));
    }
    Ok(dir)
}

fn program(dir: &Path, value: &Path) -> Result<PathBuf, String> {
    let launcher = std::env::current_exe()
        .and_then(|p| p.canonicalize())
        .map_err(|_| t!("invalidExecutable"))?;
    let check = |p: PathBuf| {
        if !p.is_absolute() {
            return None;
        }
        let p = p.canonicalize().ok()?;
        let meta = p.metadata().ok()?;
        if !meta.is_file() || p == launcher {
            return None;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let own = launcher.metadata().ok()?;
            if meta.mode() & 0o111 == 0 || (own.dev() == meta.dev() && own.ino() == meta.ino()) {
                return None;
            }
        }
        #[cfg(windows)]
        if !p
            .extension()?
            .eq_ignore_ascii_case(std::ffi::OsStr::new("exe"))
        {
            return None;
        }
        Some(p)
    };
    if value.as_os_str().is_empty() {
        let name = if cfg!(windows) {
            "puniyu.exe"
        } else {
            "puniyu"
        };
        ["", "target/release", "target/debug"]
            .into_iter()
            .find_map(|d| check(dir.join(d).join(name)))
    } else {
        check(value.into())
    }
    .ok_or_else(|| t!("invalidExecutable"))
}

pub(super) fn resolve_launch(
    list: &[Instance],
    editing: Option<InstanceId>,
    directory: &Path,
    executable: &Path,
) -> Result<(PathBuf, PathBuf), String> {
    let dir = unique_directory(list, editing, directory)?;
    let exe = program(&dir, executable)?;
    Ok((dir, exe))
}

pub(super) fn target(
    list: &[Instance],
    editing: Option<InstanceId>,
    draft: &InstanceDraft,
) -> Result<InstanceTarget, String> {
    let console = draft.console.trim();
    let Some(local) = &draft.local else {
        if !valid_console(console, false) {
            return Err(t!("invalidConsole"));
        }
        return Ok(InstanceTarget::Web {
            console: console.to_owned(),
        });
    };
    if !super::local_runtime_supported() {
        return Err(t!("desktopOnly"));
    }
    let (directory, executable) = resolve_launch(
        list,
        editing,
        Path::new(local.directory.trim()),
        Path::new(local.executable.trim()),
    )?;
    if directory.to_str().is_none() {
        return Err(t!("invalidDirectory"));
    }
    if executable.to_str().is_none() {
        return Err(t!("invalidExecutable"));
    }
    if !valid_console(console, true) {
        return Err(t!("invalidConsole"));
    }
    Ok(InstanceTarget::Local {
        directory,
        executable,
        console: (!console.is_empty()).then(|| console.to_owned()),
    })
}
