use std::path::{Path, PathBuf};

/// Config root: `$CAT_CONFIG_DIR`, else `$XDG_CONFIG_HOME/cat`, else `~/.config/cat`.
pub fn config_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("CAT_CONFIG_DIR") {
        return PathBuf::from(v);
    }
    xdg("XDG_CONFIG_HOME", ".config").join("cat")
}

/// State root, same rules with `XDG_STATE_HOME` / `.local/state`.
pub fn state_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("CAT_STATE_DIR") {
        return PathBuf::from(v);
    }
    xdg("XDG_STATE_HOME", ".local/state").join("cat")
}

/// Data root, same rules with `XDG_DATA_HOME` / `.local/share`.
pub fn data_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("CAT_DATA_DIR") {
        return PathBuf::from(v);
    }
    xdg("XDG_DATA_HOME", ".local/share").join("cat")
}

pub fn stomach() -> PathBuf {
    config_dir().join("stomach")
}

pub fn fish_store() -> PathBuf {
    data_dir().join("fish")
}

pub fn tri_state_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("TRICOLON_STATE_DIR") {
        return PathBuf::from(v);
    }
    xdg("XDG_STATE_HOME", ".local/state").join("tricolon")
}

pub fn filter_state() -> PathBuf {
    tri_state_dir().join("pending-filter")
}

pub fn history_file() -> PathBuf {
    tri_state_dir().join("history.jsonl")
}

pub fn first_run_file() -> PathBuf {
    state_dir().join("setup.json")
}

pub fn hunger_file() -> PathBuf {
    state_dir().join("hunger.json")
}

pub fn lock_file() -> PathBuf {
    state_dir().join("state.lock")
}

pub fn shell_history() -> PathBuf {
    state_dir().join("history")
}

pub fn fish_config_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("CAT_FISH_CONFIG_DIR") {
        return PathBuf::from(v);
    }
    xdg("XDG_CONFIG_HOME", ".config").join("fish")
}

/// Where the system fish binary lives according to PATH.
pub fn system_fish() -> Option<PathBuf> {
    which("fish")
}

pub fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for candidate in [dir.join(name), dir.join(format!("{name}.exe"))] {
            if is_executable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

fn xdg(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home().join(fallback))
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// `~` shortening, used by prompts and reports.
pub fn shorten(path: &Path) -> String {
    let home = home();
    match path.strip_prefix(&home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

pub fn ensure_dir(p: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(p)?;
    use std::os::unix::fs::PermissionsExt;
    let mut perms = std::fs::metadata(p)?.permissions();
    perms.set_mode(0o700);
    std::fs::set_permissions(p, perms)
}

/// Atomic write: temp sibling, fsync, rename.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_home() {
        std::env::set_var("HOME", "/home/tester");
        assert_eq!(shorten(Path::new("/home/tester/a/b")), "~/a/b");
        assert_eq!(shorten(Path::new("/tmp/x")), "/tmp/x");
    }
}
