//! `flowcraft-studio`, the program's earlier name, kept until the next version (PLAN_CODE_PROPRE.md, phase 6): it
//! runs `fullapp`, next to it, with the same arguments and the same input and output, so that a configuration
//! written for the earlier name (an MCP server `flowcraft-studio --mcp-server <folder>`, a script) keeps working.

use std::process::Command;

fn main() {
    let target = std::env::current_exe()
        .map(|p| p.with_file_name(format!("fullapp{}", std::env::consts::EXE_SUFFIX)))
        .unwrap_or_else(|_| "fullapp".into());
    let mut command = Command::new(&target);
    command.args(std::env::args_os().skip(1));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let error = command.exec();
        eprintln!("flowcraft-studio is now fullapp, which couldn't be started ({}): {error}", target.display());
        std::process::exit(127);
    }
    #[cfg(not(unix))]
    match command.status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("flowcraft-studio is now fullapp, which couldn't be started ({}): {error}", target.display());
            std::process::exit(127);
        }
    }
}
