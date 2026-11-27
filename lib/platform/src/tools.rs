use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

pub fn path_dirs() -> Vec<PathBuf> {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).filter(|d| !d.as_os_str().is_empty()).collect()).unwrap_or_default()
}

pub fn usual_dirs() -> Vec<PathBuf> {
    let h = home();
    vec![
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/opt/homebrew/sbin"),
        PathBuf::from("/usr/local/bin"),
        h.join(".local/bin"),
        h.join(".npm-global/bin"),
        h.join(".bun/bin"),
        h.join(".volta/bin"),
        h.join("bin"),
        h.join(".claude/local"),
        h.join(".antigravity/bin"),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
        PathBuf::from("/usr/sbin"),
        PathBuf::from("/sbin"),
    ]
}

pub fn login_path() -> &'static [PathBuf] {
    static LOGIN: OnceLock<Vec<PathBuf>> = OnceLock::new();
    LOGIN.get_or_init(|| {
        let shells = [std::env::var("SHELL").unwrap_or_default(), "/bin/zsh".into(), "/bin/bash".into(), "/bin/sh".into()];
        for shell in shells.iter().filter(|s| !s.is_empty() && Path::new(s.as_str()).is_file()) {
            let Ok(mut child) = Command::new(shell).args(["-lc", "printf '%s' \"$PATH\""]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { continue };
            let started = std::time::Instant::now();
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if started.elapsed() < std::time::Duration::from_secs(5) => std::thread::sleep(std::time::Duration::from_millis(20)),
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                }
            }
            let mut text = String::new();
            if let Some(mut out) = child.stdout.take() {
                let _ = std::io::Read::read_to_string(&mut out, &mut text);
            }
            let dirs: Vec<PathBuf> = std::env::split_paths(text.trim()).filter(|d| !d.as_os_str().is_empty()).collect();
            if !dirs.is_empty() {
                return dirs;
            }
        }
        Vec::new()
    })
}

pub fn search_dirs() -> Vec<PathBuf> {
    unique(path_dirs().into_iter().chain(usual_dirs()))
}

fn unique(dirs: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    dirs.into_iter().filter(|d| seen.insert(d.clone())).collect()
}

pub fn join_unique(dirs: impl IntoIterator<Item = PathBuf>) -> OsString {
    std::env::join_paths(unique(dirs)).unwrap_or_default()
}

pub fn find_in(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter().map(|d| d.join(name)).find(|p| p.is_file())
}

pub fn find_tool(name: &str) -> Option<PathBuf> {
    find_in(name, &search_dirs()).or_else(|| find_in(name, login_path()))
}

pub fn path_with(first: &[PathBuf], last: &[PathBuf]) -> OsString {
    join_unique(first.iter().cloned().chain(search_dirs()).chain(last.iter().cloned()))
}

pub fn tool_path() -> String {
    path_with(&[], &[]).to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_is_found_in_the_first_folder_that_has_it() {
        let root = std::env::temp_dir().join(format!("fullapp-platform-find-{}", std::process::id()));
        let (a, b) = (root.join("a"), root.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(b.join("tool")).unwrap();
        std::fs::write(a.join("tool"), "#!/bin/sh\n").unwrap();
        assert_eq!(find_in("tool", &[b.clone(), a.clone()]), Some(a.join("tool")));
        assert_eq!(find_in("missing", &[a.clone(), b.clone()]), None);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_path_given_to_programs_has_each_folder_once_and_the_callers_first() {
        let sdk = PathBuf::from("/opt/sdk/bin");
        let path = path_with(&[sdk.clone()], &[PathBuf::from("/usr/bin")]);
        let dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
        assert_eq!(dirs[0], sdk);
        assert_eq!(dirs.iter().filter(|d| d.as_path() == Path::new("/usr/bin")).count(), 1);
        assert!(dirs.contains(&PathBuf::from("/opt/homebrew/bin")));
    }
}
