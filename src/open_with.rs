//! Opening a folder or the exported project in an IDE, on each system: « Open in VS Code », « Access Exported
//! Project » / « Finder », « Open in <IDE> » and the custom IDE of Local Run.
//!
//! They called macOS's `open -a` everywhere: under Linux (where the editor is built and run too) nothing opened, and
//! « Open in VS Code » said VS Code wasn't installed even when it was. The command is now chosen per system by
//! [`folder`] and [`ide`] (pure, tested for each system), then started by [`open_folder`] and [`open_in_ide`]:
//! - macOS: `open <folder>`, `open -a <IDE or .app> <folder>`;
//! - Linux: `xdg-open <folder>`, the IDE's command found in the PATH (`code`, `cursor`, `idea`…);
//! - Windows: `explorer <folder>`, the IDE's command found in the PATH (`code.cmd`…).
//!
//! An IDE that isn't installed gets a message naming the commands looked for.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    MacOs,
    Linux,
    Windows,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(target_os = "macos") { Os::MacOs } else if cfg!(windows) { Os::Windows } else { Os::Linux }
    }
}

/// A command to start: the program and its arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    pub program: String,
    pub args: Vec<String>,
}

/// The IDEs the editor knows: the name shown, the macOS application, the commands that start it elsewhere (in the
/// order they are looked for).
pub const IDES: &[(&str, &str, &[&str])] = &[
    ("VS Code", "Visual Studio Code.app", &["code", "code-insiders", "codium"]),
    ("Cursor", "Cursor.app", &["cursor"]),
    ("Android Studio", "Android Studio.app", &["studio", "android-studio", "studio.sh"]),
    ("Xcode", "Xcode.app", &[]),
    ("IntelliJ IDEA", "IntelliJ IDEA.app", &["idea", "intellij-idea-ultimate", "idea.sh"]),
    ("IntelliJ IDEA CE", "IntelliJ IDEA CE.app", &["idea", "intellij-idea-community", "idea.sh"]),
    ("Windsurf", "Windsurf.app", &["windsurf"]),
    ("Zed", "Zed.app", &["zed", "zeditor"]),
    ("Sublime Text", "Sublime Text.app", &["subl", "sublime_text"]),
];

/// The command that shows `folder` in the system's file manager.
pub fn folder(os: Os, folder: &Path) -> Launch {
    let program = match os { Os::MacOs => "open", Os::Linux => "xdg-open", Os::Windows => "explorer" };
    Launch { program: program.into(), args: vec![folder.display().to_string()] }
}

/// The commands that start `ide` outside macOS: a known IDE's (by its name or its macOS application, « Visual Studio
/// Code » too), else the name typed, as is and in lower case without spaces (« Nova » → `nova`).
pub fn commands(ide: &str) -> Vec<String> {
    let name = ide.trim().trim_end_matches(".app");
    let known = IDES.iter().find(|(label, app, _)| label.eq_ignore_ascii_case(name) || app.trim_end_matches(".app").eq_ignore_ascii_case(name));
    match known {
        Some((_, _, commands)) => commands.iter().map(|c| c.to_string()).collect(),
        None => {
            let mut v = vec![name.to_string()];
            let squashed: String = name.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
            if !v.contains(&squashed) { v.push(squashed); }
            v.retain(|c| !c.is_empty());
            v
        }
    }
}

/// The command that opens `folder` in `ide` (a name shown in the editor, a name typed, or a path found by
/// [`installed`]), `find` looking a command up in the PATH.
pub fn ide(os: Os, ide: &str, folder: &Path, find: &dyn Fn(&str) -> Option<PathBuf>) -> Result<Launch, String> {
    let ide = ide.trim();
    if ide.is_empty() {
        return Err("Choose an IDE first.".into());
    }
    let target = folder.display().to_string();
    if os == Os::MacOs {
        return Ok(Launch { program: "open".into(), args: vec!["-a".into(), ide.into(), target] });
    }
    // A path [`installed`] found: started as it is.
    if Path::new(ide).is_absolute() {
        return Ok(Launch { program: ide.into(), args: vec![target] });
    }
    let commands = commands(ide);
    if commands.is_empty() {
        return Err(format!("{ide} is only available on macOS."));
    }
    match commands.iter().find_map(|c| find(c)) {
        Some(program) => Ok(Launch { program: program.display().to_string(), args: vec![target] }),
        None => Err(format!("{ide} isn't installed on this computer: no {} command in the PATH.",
            commands.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(", "))),
    }
}

/// The known IDEs installed: on macOS their application in /Applications or ~/Applications, elsewhere their
/// command in the PATH.
pub fn installed(os: Os, home: &Path, find: &dyn Fn(&str) -> Option<PathBuf>) -> Vec<(String, PathBuf)> {
    IDES.iter().filter_map(|(label, app, commands)| {
        let found = if os == Os::MacOs {
            [PathBuf::from("/Applications"), home.join("Applications")].into_iter().map(|base| base.join(app)).find(|p| p.exists())
        } else {
            commands.iter().find_map(|c| find(c))
        };
        found.map(|path| (label.to_string(), path))
    }).collect()
}

/// `command` in the PATH (on Windows with the extensions of PATHEXT).
pub fn which(command: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let extensions: Vec<String> = if cfg!(windows) {
        let pathext = std::env::var("PATHEXT").unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".into());
        std::iter::once(String::new()).chain(pathext.split(';').map(|e| e.to_lowercase())).collect()
    } else {
        vec![String::new()]
    };
    std::env::split_paths(&path).find_map(|dir| {
        extensions.iter().map(|ext| dir.join(format!("{command}{ext}"))).find(|p| is_executable(p))
    })
}

fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

fn start(launch: &Launch) -> Result<(), String> {
    std::process::Command::new(&launch.program).args(&launch.args).spawn().map(|_| ())
        .map_err(|e| format!("Couldn't start {}: {e}", launch.program))
}

/// Show `folder` in the file manager.
pub fn open_folder(folder: &Path) -> Result<(), String> {
    start(&self::folder(Os::current(), folder))
}

/// Open `folder` in `ide`; the error says what is missing.
pub fn open_in_ide(ide: &str, folder: &Path) -> Result<(), String> {
    start(&self::ide(Os::current(), ide, folder, &which)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(commands: &'static [&'static str]) -> impl Fn(&str) -> Option<PathBuf> {
        move |c: &str| commands.contains(&c).then(|| PathBuf::from(format!("/usr/bin/{c}")))
    }

    fn launch(program: &str, args: &[&str]) -> Launch {
        Launch { program: program.into(), args: args.iter().map(|a| a.to_string()).collect() }
    }

    #[test]
    fn the_folder_opens_with_each_systems_file_manager() {
        let dir = Path::new("/p/app");
        assert_eq!(folder(Os::MacOs, dir), launch("open", &["/p/app"]));
        assert_eq!(folder(Os::Linux, dir), launch("xdg-open", &["/p/app"]));
        assert_eq!(folder(Os::Windows, dir), launch("explorer", &["/p/app"]));
    }

    #[test]
    fn an_ide_opens_with_each_systems_command() {
        let dir = Path::new("/p/app");
        let none = |_: &str| None;
        // macOS: open -a, whatever is installed (the system finds the application).
        assert_eq!(ide(Os::MacOs, "Visual Studio Code", dir, &none), Ok(launch("open", &["-a", "Visual Studio Code", "/p/app"])));
        assert_eq!(ide(Os::MacOs, "/Applications/Cursor.app", dir, &none), Ok(launch("open", &["-a", "/Applications/Cursor.app", "/p/app"])));
        // Linux and Windows: the IDE's command in the PATH.
        for os in [Os::Linux, Os::Windows] {
            assert_eq!(ide(os, "Visual Studio Code", dir, &found(&["code"])), Ok(launch("/usr/bin/code", &["/p/app"])));
            assert_eq!(ide(os, "VS Code", dir, &found(&["codium"])), Ok(launch("/usr/bin/codium", &["/p/app"])));
            assert_eq!(ide(os, "Cursor", dir, &found(&["cursor"])), Ok(launch("/usr/bin/cursor", &["/p/app"])));
            assert_eq!(ide(os, "IntelliJ IDEA", dir, &found(&["idea"])), Ok(launch("/usr/bin/idea", &["/p/app"])));
            assert_eq!(ide(os, "Android Studio", dir, &found(&["android-studio"])), Ok(launch("/usr/bin/android-studio", &["/p/app"])));
            // A custom IDE: the name typed, then in lower case without spaces.
            assert_eq!(ide(os, "Nova Editor", dir, &found(&["novaeditor"])), Ok(launch("/usr/bin/novaeditor", &["/p/app"])));
            // A path found by `installed`: started as it is.
            assert_eq!(ide(os, "/opt/zed/bin/zed", dir, &none), Ok(launch("/opt/zed/bin/zed", &["/p/app"])));
            // Not installed: what was looked for.
            assert_eq!(ide(os, "Visual Studio Code", dir, &none),
                Err("Visual Studio Code isn't installed on this computer: no `code`, `code-insiders`, `codium` command in the PATH.".into()));
            assert_eq!(ide(os, "Xcode", dir, &none), Err("Xcode is only available on macOS.".into()));
            assert_eq!(ide(os, "  ", dir, &none), Err("Choose an IDE first.".into()));
        }
    }

    #[test]
    fn installed_ides_are_found_in_the_path_outside_macos() {
        let v = installed(Os::Linux, Path::new("/home/x"), &found(&["code", "zeditor"]));
        assert_eq!(v, vec![("VS Code".to_string(), PathBuf::from("/usr/bin/code")), ("Zed".to_string(), PathBuf::from("/usr/bin/zeditor"))]);
        assert!(installed(Os::Linux, Path::new("/home/x"), &|_| None).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn which_finds_an_executable_in_the_path() {
        assert!(which("sh").is_some_and(|p| p.ends_with("sh")));
        assert_eq!(which("no-such-command-flowcraft"), None);
    }
}
