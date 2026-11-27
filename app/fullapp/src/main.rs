mod cli;
mod mcp;
mod shell;

fn main() -> eframe::Result<()> {
    shell::install();
    let args = cli::Args::from_env();
    if let Some(code) = cli::dispatch(&args) {
        if code != 0 {
            std::process::exit(code);
        }
        return Ok(());
    }
    let options = fullapp_build::native_options(&args);
    eframe::run_native(fullapp_build::brand::APP_ID, options, Box::new(move |cc| Ok(Box::new(shell::App::start(cc, &args)))))
}
