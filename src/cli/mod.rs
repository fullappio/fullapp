pub mod build;

pub use fullapp_kit::cli::Args;
use fullapp_kit::cli::Trigger;
use fullapp_kit::{ModuleId, ModuleInfo};

pub fn dispatch(args: &Args) -> Option<i32> {
    if matches!(args.get(1), Some("--help" | "-h")) {
        print!("{}", help());
        return Some(0);
    }
    let studios: Vec<&ModuleInfo> = crate::shell::registered().collect();
    let words = studios.iter().flat_map(|info| info.cli_commands.iter().filter(|c| c.trigger == Trigger::Word).map(move |c| (*info, c)));
    if let Some((info, command)) = words.into_iter().find(|(_, c)| c.matches(args)) {
        if info.id != ModuleId::Build {
            fullapp_kit::storage::configure_preferences(crate::brand::data_dir().join("studio-preferences.json"));
        }
        return Some((command.run)(args));
    }
    if let Err(code) = build::prepare(args) {
        return Some(code);
    }
    studios.iter().flat_map(|info| info.cli_commands.iter()).filter(|c| c.trigger != Trigger::Word).find(|c| c.matches(args)).map(|c| (c.run)(args))
}

pub fn help() -> String {
    let mut out = format!("FullApp {}: a visual builder for Flutter apps.\n\nUsage: fullapp [command] [options]\nWithout a command, FullApp opens its window.\n", env!("CARGO_PKG_VERSION"));
    for info in crate::shell::registered().filter(|info| !info.cli_commands.is_empty()) {
        out.push_str(&format!("\n{}\n", info.label));
        for command in info.cli_commands {
            out.push_str(&format!("  {}\n      {}\n", command.synopsis(), command.help));
        }
    }
    out.push_str("\nWindow\n");
    for (option, help) in build::WINDOW_OPTIONS {
        out.push_str(&format!("  {option}\n      {help}\n"));
    }
    out.push_str("\n  --help, -h\n      This list.\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_lists_every_studios_commands() {
        let text = help();
        for info in crate::shell::registered() {
            for command in info.cli_commands {
                assert!(text.contains(&command.synopsis()), "{}", command.name);
            }
        }
        for option in ["--export <folder>", "--mcp-server <folder>", "--marketplace-schema", "screens export", "--screenshot <file.png>"] {
            assert!(text.contains(option), "{option}");
        }
    }

    #[test]
    fn the_first_command_named_runs_in_the_studios_order() {
        let args = |words: &[&str]| Args::new(words.iter().map(|w| w.to_string()).collect());
        let named = |a: &Args| crate::shell::registered().flat_map(|info| info.cli_commands.iter()).find(|c| c.matches(a)).map(|c| c.name);
        assert_eq!(named(&args(&["fullapp", "--generate", "out", "--export", "dir"])), Some("--export"));
        assert_eq!(named(&args(&["fullapp", "--audit", "shots", "--mcp-server", "dir"])), Some("--audit"));
        assert_eq!(named(&args(&["fullapp", "--audit-browser"])), None);
        assert_eq!(named(&args(&["fullapp", "screens", "export", "a", "b"])), Some("screens"));
        assert_eq!(named(&args(&["fullapp", "--read-flutterflow", "--import-flutterflow"])), Some("--read-flutterflow"));
    }
}
