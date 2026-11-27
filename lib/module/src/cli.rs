use std::path::PathBuf;
use std::str::FromStr;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    words: Vec<String>,
}

impl Args {
    pub fn new(words: Vec<String>) -> Args {
        Args { words }
    }

    pub fn from_env() -> Args {
        Args::new(std::env::args().collect())
    }

    pub fn words(&self) -> &[String] {
        &self.words
    }

    pub fn get(&self, index: usize) -> Option<&str> {
        self.words.get(index).map(String::as_str)
    }

    pub fn first(&self) -> Option<&str> {
        self.get(0)
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub fn position(&self, flag: &str) -> Option<usize> {
        self.words.iter().position(|w| w == flag)
    }

    pub fn has(&self, flag: &str) -> bool {
        self.position(flag).is_some()
    }

    pub fn value(&self, flag: &str) -> Option<&str> {
        self.position(flag).and_then(|i| self.get(i + 1))
    }

    pub fn operand(&self, flag: &str) -> Option<&str> {
        self.value(flag).filter(|v| !v.starts_with("--"))
    }

    pub fn values(&self, flag: &str, n: usize) -> Option<&[String]> {
        let i = self.position(flag)?;
        self.words.get(i + 1..i + 1 + n)
    }

    pub fn path(&self, flag: &str) -> Option<PathBuf> {
        self.value(flag).map(PathBuf::from)
    }

    pub fn parsed<T: FromStr>(&self, flag: &str) -> Option<T> {
        self.value(flag).and_then(|v| v.parse().ok())
    }

    pub fn list(&self, flag: &str) -> Vec<String> {
        self.value(flag).map(|v| v.split(',').map(str::to_string).collect()).unwrap_or_default()
    }

    pub fn after(&self, flag: &str) -> Option<Args> {
        self.position(flag).map(|i| Args::new(self.words[i + 1..].to_vec()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    Flag,
    FlagWithValue,
    Word,
}

pub struct Command {
    pub name: &'static str,
    pub trigger: Trigger,
    pub usage: &'static str,
    pub help: &'static str,
    pub run: fn(&Args) -> i32,
}

impl Command {
    pub fn matches(&self, args: &Args) -> bool {
        match self.trigger {
            Trigger::Flag => args.has(self.name),
            Trigger::FlagWithValue => args.value(self.name).is_some(),
            Trigger::Word => args.get(1) == Some(self.name),
        }
    }

    pub fn synopsis(&self) -> String {
        if self.usage.is_empty() { self.name.to_string() } else { format!("{} {}", self.name, self.usage) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &str) -> Args {
        Args::new(words.split_whitespace().map(str::to_string).collect())
    }

    #[test]
    fn options_are_read_as_the_old_lookups_did() {
        let a = args("fullapp --export out --project p.json --only a,b --jobs 4 --flag");
        assert!(a.has("--flag") && !a.has("--other"));
        assert_eq!(a.value("--export"), Some("out"));
        assert_eq!(a.value("--flag"), None);
        assert_eq!(a.list("--only"), ["a", "b"]);
        assert_eq!(a.parsed::<usize>("--jobs"), Some(4));
        assert_eq!(a.parsed::<usize>("--project"), None);
        assert_eq!(a.after("--jobs").unwrap().words(), ["4", "--flag"]);
        assert_eq!(a.values("--export", 3).unwrap(), ["out", "--project", "p.json"]);
        assert_eq!(a.values("--flag", 1), None);
        let b = args("fullapp --test-live --marketplace-root x");
        assert_eq!(b.value("--test-live"), Some("--marketplace-root"));
        assert_eq!(b.operand("--test-live"), None);
    }

    #[test]
    fn a_command_is_recognised_by_its_trigger() {
        fn run(_: &Args) -> i32 {
            0
        }
        let flag = Command { name: "--audit", trigger: Trigger::FlagWithValue, usage: "<folder>", help: "", run };
        assert!(flag.matches(&args("fullapp --audit shots")));
        assert!(!flag.matches(&args("fullapp --audit")));
        let word = Command { name: "screens", trigger: Trigger::Word, usage: "export …", help: "", run };
        assert!(word.matches(&args("fullapp screens export")));
        assert!(!word.matches(&args("fullapp --x screens")));
        assert_eq!(word.synopsis(), "screens export …");
    }
}
