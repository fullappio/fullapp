use std::fmt;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub type ChildSlot = Arc<Mutex<Option<Child>>>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }

    pub fn text(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RunError {
    Start(String),
    TimedOut(u64),
    Stopped,
    Wait(String),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::Start(e) => write!(f, "could not start: {e}"),
            RunError::TimedOut(s) => write!(f, "no answer after {s} s"),
            RunError::Stopped => write!(f, "stopped"),
            RunError::Wait(e) => write!(f, "{e}"),
        }
    }
}

impl From<RunError> for String {
    fn from(e: RunError) -> String {
        e.to_string()
    }
}

#[derive(Clone, Copy)]
pub struct Options<'a> {
    pub stdin: Option<&'a str>,
    pub timeout: Duration,
    pub slot: Option<&'a ChildSlot>,
}

impl Options<'static> {
    pub fn timeout(timeout: Duration) -> Self {
        Options { stdin: None, timeout, slot: None }
    }
}

pub fn own_group(cmd: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(not(unix))]
    let _ = cmd;
}

pub fn terminate(child: &mut Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("/bin/kill").args(["-KILL", "--", &format!("-{}", child.id())]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill").args(["/PID", &child.id().to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    let _ = child.kill();
}

pub fn stop(slot: &ChildSlot) {
    if let Some(mut child) = slot.lock().unwrap().take() {
        terminate(&mut child);
        let _ = child.wait();
    }
}

fn give_path(cmd: &mut Command) {
    if !cmd.get_envs().any(|(k, _)| k == "PATH") {
        cmd.env("PATH", fullapp_platform::tools::tool_path());
    }
}

fn read_all(pipe: Option<impl Read + Send + 'static>) -> JoinHandle<String> {
    std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut p) = pipe {
            let _ = p.read_to_string(&mut s);
        }
        s
    })
}

fn spawn(cmd: &mut Command) -> std::io::Result<std::process::Child> {
    const EXECUTABLE_BUSY: i32 = 26;
    let mut tries = 0;
    loop {
        match cmd.spawn() {
            Err(e) if e.raw_os_error() == Some(EXECUTABLE_BUSY) && tries < 20 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            other => return other,
        }
    }
}

pub fn run(mut cmd: Command, options: Options) -> Result<Output, RunError> {
    give_path(&mut cmd);
    own_group(&mut cmd);
    cmd.stdin(if options.stdin.is_some() { Stdio::piped() } else { Stdio::null() });
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = spawn(&mut cmd).map_err(|e| RunError::Start(e.to_string()))?;
    if let (Some(text), Some(mut input)) = (options.stdin, child.stdin.take()) {
        let text = text.to_string();
        std::thread::spawn(move || {
            let _ = input.write_all(text.as_bytes());
        });
    }
    let out = read_all(child.stdout.take());
    let err = read_all(child.stderr.take());
    let slot = options.slot.cloned().unwrap_or_default();
    *slot.lock().unwrap() = Some(child);
    let start = Instant::now();
    let status = loop {
        let mut guard = slot.lock().unwrap();
        let Some(child) = guard.as_mut() else { return Err(RunError::Stopped) };
        match child.try_wait() {
            Ok(Some(status)) => {
                *guard = None;
                break status;
            }
            Ok(None) => {}
            Err(e) => return Err(RunError::Wait(e.to_string())),
        }
        if start.elapsed() > options.timeout {
            terminate(child);
            let _ = child.wait();
            *guard = None;
            return Err(RunError::TimedOut(options.timeout.as_secs()));
        }
        drop(guard);
        std::thread::sleep(Duration::from_millis(50));
    };
    Ok(Output { code: status.code(), stdout: out.join().unwrap_or_default(), stderr: err.join().unwrap_or_default() })
}

pub struct Streaming {
    slot: ChildSlot,
    readers: Vec<JoinHandle<()>>,
}

pub fn stream(mut cmd: Command, slot: &ChildSlot, on_out: impl FnMut(String) + Send + 'static, on_err: impl FnMut(String) + Send + 'static) -> std::io::Result<Streaming> {
    give_path(&mut cmd);
    own_group(&mut cmd);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = spawn(&mut cmd)?;
    fn lines(pipe: Option<impl Read + Send + 'static>, mut each: impl FnMut(String) + Send + 'static) -> JoinHandle<()> {
        std::thread::spawn(move || {
            if let Some(p) = pipe {
                for l in BufReader::new(p).lines().map_while(Result::ok) {
                    each(l);
                }
            }
        })
    }
    let readers = vec![lines(child.stdout.take(), on_out), lines(child.stderr.take(), on_err)];
    *slot.lock().unwrap() = Some(child);
    Ok(Streaming { slot: slot.clone(), readers })
}

impl Streaming {
    pub fn wait(self, mut keep_going: impl FnMut() -> bool) -> Option<i32> {
        let code = loop {
            let go = keep_going();
            let mut slot = self.slot.lock().unwrap();
            let Some(child) = slot.as_mut() else { break None };
            if !go {
                terminate(child);
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    // Background commands of a finished agent still hold its output pipes.
                    terminate(child);
                    slot.take();
                    break status.code();
                }
                Err(_) => {
                    terminate(child);
                    let _ = child.wait();
                    slot.take();
                    break None;
                }
                Ok(None) => {}
            }
            drop(slot);
            std::thread::sleep(Duration::from_millis(50));
        };
        let drain = Instant::now();
        while self.readers.iter().any(|r| !r.is_finished()) && drain.elapsed() < Duration::from_millis(500) {
            std::thread::sleep(Duration::from_millis(10));
        }
        for r in self.readers {
            if r.is_finished() {
                let _ = r.join();
            }
        }
        code
    }
}
