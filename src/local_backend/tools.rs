//! What the local Firebase needs on this computer: Node.js (20 or later) for the Firebase CLI's emulators, Java (21 or
//! later) for the Firestore emulator, and the Firebase CLI itself (`firebase-tools`, installed by FullApp in its own
//! folder). Each is looked for where it is usually installed (an app opened from the Finder doesn't have the
//! terminal's PATH); what is missing is said with how to get it, and [`install`] gets everything into FullApp's
//! folder (`<data>/local-backend/tools`), without administrator rights.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Node.js and the JDK FullApp downloads when they are missing (versions published before this release).
pub const NODE_VERSION: &str = "24.22.3";
pub const JAVA_MAJOR: u32 = 21;
pub const NODE_MAJOR: u32 = 20;
/// The Firebase CLI's major version FullApp installs.
pub const FIREBASE_TOOLS: &str = "firebase-tools@15";

#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub path: PathBuf,
    pub version: String,
}

impl Tool {
    /// The folder of the program (added to the PATH of what FullApp starts).
    pub fn bin(&self) -> PathBuf {
        self.path.parent().map(Path::to_path_buf).unwrap_or_default()
    }
}

/// Where the local backend keeps its tools, its emulators' state and data.
pub fn root() -> PathBuf {
    std::env::var_os("FULLAPP_LOCAL_BACKEND").map(PathBuf::from).unwrap_or_else(|| crate::brand::data_dir().join("local-backend"))
}

pub fn tools_dir() -> PathBuf {
    root().join("tools")
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

/// The folders of the PATH, then the usual places of `name`.
fn candidates(name: &str, extra: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = extra;
    if let Some(path) = std::env::var_os("PATH") {
        v.extend(std::env::split_paths(&path).map(|d| d.join(name)));
    }
    let mut seen = std::collections::HashSet::new();
    v.retain(|p| p.is_file() && seen.insert(p.canonicalize().unwrap_or_else(|_| p.clone())));
    v
}

/// The sub-folders of `dir` (newest name first): ~/.nvm/versions/node/v24…, /Library/Java/JavaVirtualMachines/…
fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).map(|e| e.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default();
    v.sort();
    v.reverse();
    v
}

/// The major version in a version text: « v24.22.2 » → 24, « 21.0.5 » → 21, « 1.8.0_402 » → 8.
pub fn major(version: &str) -> Option<u32> {
    let v = version.trim().trim_start_matches('v');
    let mut parts = v.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty());
    let first: u32 = parts.next()?.parse().ok()?;
    if first == 1 { parts.next()?.parse().ok() } else { Some(first) }
}

fn run_version(program: &Path, arg: &str) -> Option<String> {
    let out = Command::new(program).arg(arg).stdin(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    // `java -version`: « openjdk version "21.0.5" 2024-10-15 »; `node --version`: « v24.22.2 ».
    let quoted = text.split('"').nth(1).map(str::to_string);
    Some(quoted.unwrap_or_else(|| text.lines().next().unwrap_or("").trim().to_string()))
}

/// Node.js 20 or later: FullApp's own, then the PATH's and the usual installs (Homebrew, nvm, Volta).
pub fn find_node() -> Option<Tool> {
    let h = home();
    let mut extra = vec![tools_dir().join("node/bin/node"), PathBuf::from("/opt/homebrew/bin/node"), PathBuf::from("/usr/local/bin/node"), h.join(".volta/bin/node")];
    for d in subdirs(&h.join(".nvm/versions/node")) {
        extra.push(d.join("bin/node"));
    }
    for d in subdirs(&h.join("tools")).into_iter().filter(|d| d.file_name().is_some_and(|n| n.to_string_lossy().starts_with("node-"))) {
        extra.push(d.join("bin/node"));
    }
    candidates("node", extra).into_iter().find_map(|path| {
        let version = run_version(&path, "--version")?;
        (major(&version)? >= NODE_MAJOR).then_some(Tool { path, version })
    })
}

/// Java 21 or later: FullApp's own, JAVA_HOME, the PATH's, Homebrew's, the installed JDKs, Android Studio's.
pub fn find_java() -> Option<Tool> {
    let h = home();
    let own = tools_dir().join("jdk");
    let mut extra = vec![own.join("Contents/Home/bin/java"), own.join("bin/java")];
    if let Some(java_home) = std::env::var_os("JAVA_HOME") {
        extra.push(PathBuf::from(java_home).join("bin/java"));
    }
    for d in ["/opt/homebrew/opt/openjdk@21", "/opt/homebrew/opt/openjdk", "/usr/local/opt/openjdk@21", "/usr/local/opt/openjdk"] {
        extra.push(PathBuf::from(d).join("bin/java"));
    }
    for d in subdirs(Path::new("/Library/Java/JavaVirtualMachines")) {
        extra.push(d.join("Contents/Home/bin/java"));
    }
    extra.push(PathBuf::from("/Applications/Android Studio.app/Contents/jbr/Contents/Home/bin/java"));
    extra.push(h.join("Applications/Android Studio.app/Contents/jbr/Contents/Home/bin/java"));
    extra.push(h.join("tools/jdk21/bin/java"));
    for d in subdirs(&h.join(".sdkman/candidates/java")).into_iter().chain(subdirs(Path::new("/usr/lib/jvm"))) {
        extra.push(d.join("bin/java"));
    }
    candidates("java", extra).into_iter().find_map(|path| {
        let version = run_version(&path, "-version")?;
        (major(&version)? >= JAVA_MAJOR).then_some(Tool { path, version })
    })
}

/// The Firebase CLI's program (its JavaScript, run with Node): FullApp's own install, else one installed with npm.
pub fn find_firebase_tools(node: Option<&Tool>) -> Option<PathBuf> {
    let own = tools_dir().join("firebase/node_modules/firebase-tools/lib/bin/firebase.js");
    if own.is_file() {
        return Some(own);
    }
    let mut dirs = vec![];
    if let Some(node) = node {
        // npm's global packages beside its node (nvm, Homebrew, the official installer).
        dirs.push(node.bin().join("../lib/node_modules/firebase-tools/lib/bin/firebase.js"));
    }
    dirs.push(PathBuf::from("/opt/homebrew/lib/node_modules/firebase-tools/lib/bin/firebase.js"));
    dirs.push(PathBuf::from("/usr/local/lib/node_modules/firebase-tools/lib/bin/firebase.js"));
    dirs.push(home().join("tools/firebase/node_modules/firebase-tools/lib/bin/firebase.js"));
    dirs.into_iter().find(|p| p.is_file()).map(|p| p.canonicalize().unwrap_or(p))
}

/// What the local Firebase found, and what it lacks.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub node: Option<Tool>,
    pub java: Option<Tool>,
    pub firebase_tools: Option<PathBuf>,
}

impl Status {
    pub fn read() -> Self {
        let node = find_node();
        let firebase_tools = find_firebase_tools(node.as_ref());
        Status { node, java: find_java(), firebase_tools }
    }

    /// Whether the emulators can start (Firestore needs Java).
    pub fn ready(&self, firestore: bool) -> bool {
        self.node.is_some() && self.firebase_tools.is_some() && (!firestore || self.java.is_some())
    }

    /// What is missing, said for the person, with how to get it (`None`: nothing).
    pub fn missing(&self, firestore: bool) -> Option<String> {
        let mut lines = vec![];
        let mac = cfg!(target_os = "macos");
        if self.node.is_none() {
            lines.push(format!("• Node.js {NODE_MAJOR} or later (the Firebase emulators run on it){}", if mac { ": « brew install node », or nodejs.org" } else { ": nodejs.org, or your package manager" }));
        }
        if firestore && self.java.is_none() {
            lines.push(format!("• Java {JAVA_MAJOR} or later (the Firestore emulator runs on it){}", if mac { ": « brew install openjdk@21 », or adoptium.net" } else { ": « sudo apt install openjdk-21-jre-headless », or adoptium.net" }));
        }
        if self.firebase_tools.is_none() {
            lines.push("• the Firebase CLI (firebase-tools), which FullApp installs in its own folder".into());
        }
        if lines.is_empty() {
            return None;
        }
        Some(format!(
            "The local Firebase (emulators of Authentication, Firestore and Storage, no account needed) needs:\n{}\n\n« Install the local backend tools » (Settings › Firebase, or Test Live) downloads what is missing into FullApp's folder (about 800 MB, no administrator rights).",
            lines.join("\n")
        ))
    }
}

/// The platform's names in the Node.js and Adoptium downloads.
fn platform() -> Result<(&'static str, &'static str, &'static str), String> {
    let os = if cfg!(target_os = "macos") { ("darwin", "mac") } else if cfg!(target_os = "linux") { ("linux", "linux") } else { return Err("The local backend tools can be installed by FullApp on macOS and Linux only: install Node.js and Java 21 yourself.".into()) };
    let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
    Ok((os.0, os.1, arch))
}

fn run(command: &mut Command, what: &str, log: &mut dyn FnMut(String)) -> Result<(), String> {
    log(format!("Local backend: {what}…"));
    let out = command.stdin(Stdio::null()).output().map_err(|e| format!("{what}: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let tail: Vec<&str> = text.lines().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect();
    Err(format!("{what} failed:\n{}", tail.join("\n")))
}

/// Downloads an archive and unpacks it into `dest` (its top folder removed).
fn fetch(url: &str, dest: &Path, what: &str, log: &mut dyn FnMut(String)) -> Result<(), String> {
    let partial = dest.with_extension("partial");
    let _ = std::fs::remove_dir_all(&partial);
    std::fs::create_dir_all(&partial).map_err(|e| e.to_string())?;
    let archive = partial.join("download.tar.gz");
    run(Command::new("curl").args(["-fL", "--retry", "2", "--silent", "--show-error", "-o"]).arg(&archive).arg(url), &format!("downloading {what}"), log)?;
    let unpacked = partial.join("unpacked");
    std::fs::create_dir_all(&unpacked).map_err(|e| e.to_string())?;
    run(Command::new("tar").arg("-xzf").arg(&archive).arg("-C").arg(&unpacked).arg("--strip-components=1"), &format!("unpacking {what}"), log)?;
    let _ = std::fs::remove_dir_all(dest);
    std::fs::rename(&unpacked, dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let _ = std::fs::remove_dir_all(&partial);
    Ok(())
}

/// Installs what is missing into FullApp's folder: Node.js, a JDK (`firestore`), the Firebase CLI, and the Firestore
/// emulator's own download. Needs the network once.
pub fn install(firestore: bool, log: &mut dyn FnMut(String)) -> Result<Status, String> {
    let dir = tools_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (node_os, java_os, arch) = platform()?;
    if find_node().is_none() {
        fetch(&format!("https://nodejs.org/dist/v{NODE_VERSION}/node-v{NODE_VERSION}-{node_os}-{arch}.tar.gz"), &dir.join("node"), &format!("Node.js {NODE_VERSION}"), log)?;
    }
    let node = find_node().ok_or("Node.js was installed but doesn't start on this computer.")?;
    if firestore && find_java().is_none() {
        let java_arch = if arch == "arm64" { "aarch64" } else { "x64" };
        fetch(&format!("https://api.adoptium.net/v3/binary/latest/{JAVA_MAJOR}/ga/{java_os}/{java_arch}/jdk/hotspot/normal/eclipse"), &dir.join("jdk"), &format!("Java {JAVA_MAJOR} (Eclipse Temurin)"), log)?;
    }
    let path = path_with(&[Some(&node), find_java().as_ref()]);
    if find_firebase_tools(Some(&node)).is_none() {
        let prefix = dir.join("firebase");
        std::fs::create_dir_all(&prefix).map_err(|e| e.to_string())?;
        let npm = node.bin().join("npm");
        run(Command::new(&npm).args(["install", "--no-audit", "--no-fund", "--loglevel=error", "--prefix"]).arg(&prefix).arg(FIREBASE_TOOLS).env("PATH", &path), "installing the Firebase CLI (firebase-tools)", log)?;
    }
    let status = Status::read();
    // The Firestore emulator's JAR, downloaded by the CLI once.
    if let (true, Some(cli), Some(java)) = (firestore, status.firebase_tools.as_ref(), status.java.as_ref()) {
        let mut command = Command::new(&node.path);
        command.arg(cli).args(["setup:emulators:firestore"]).env("PATH", path_with(&[Some(&node), Some(java)])).env("JAVA_HOME", java_home(java));
        run(&mut command, "downloading the Firestore emulator", log)?;
    }
    log("Local backend: the tools are installed.".into());
    Ok(status)
}

/// The PATH for the emulators: the tools' folders first.
pub fn path_with(tools: &[Option<&Tool>]) -> std::ffi::OsString {
    let mut dirs: Vec<PathBuf> = tools.iter().flatten().map(|t| t.bin()).collect();
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    for d in ["/usr/bin", "/bin", "/usr/sbin", "/sbin"] {
        dirs.push(PathBuf::from(d));
    }
    std::env::join_paths(dirs).unwrap_or_default()
}

/// JAVA_HOME for a java program (…/bin/java → …).
pub fn java_home(java: &Tool) -> PathBuf {
    java.bin().parent().map(Path::to_path_buf).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_read_as_their_major() {
        assert_eq!(major("v24.22.2"), Some(24));
        assert_eq!(major("21.0.5"), Some(21));
        assert_eq!(major("1.8.0_402"), Some(8));
        assert_eq!(major("17"), Some(17));
        assert_eq!(major("nope"), None);
    }

    #[test]
    fn what_is_missing_is_said_with_how_to_get_it() {
        let none = Status::default();
        let text = none.missing(true).unwrap();
        assert!(text.contains("Node.js 20") && text.contains("Java 21") && text.contains("firebase-tools") && text.contains("Install the local backend tools"), "{text}");
        // Without Firestore, Java isn't needed.
        assert!(!none.missing(false).unwrap().contains("Java"));
        let all = Status { node: Some(Tool { path: "/n".into(), version: "v24".into() }), java: Some(Tool { path: "/j".into(), version: "21".into() }), firebase_tools: Some("/f".into()) };
        assert!(all.missing(true).is_none() && all.ready(true));
    }
}
