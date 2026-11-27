mod cli;
mod mcp;
mod preference;
mod shell;

static LOCALE: fullapp_i18n::Catalog = fullapp_i18n::catalog!("fullapp");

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

#[cfg(test)]
mod tests {
    use std::path::Path;

    fn src() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
    }

    #[test]
    fn every_key_exists_in_every_language_and_every_used_key_exists() {
        assert_eq!(fullapp_i18n::check::problems(&super::LOCALE), Vec::<String>::new());
        assert_eq!(fullapp_i18n::check::unknown_keys(&super::LOCALE, &src()), Vec::<String>::new());
    }

    #[test]
    fn no_hardcoded_label_and_no_colour_literal_in_the_shell() {
        assert_eq!(fullapp_i18n::check::hardcoded_labels(&src()), Vec::<String>::new());
        assert_eq!(fullapp_theme::guard::literal_colours(&src()), Vec::<String>::new());
    }

    #[test]
    fn the_shell_reads_french() {
        let french = |key: &str| fullapp_i18n::tr_in(&super::LOCALE, fullapp_i18n::Language::French, key, Vec::new());
        assert_eq!(french("preferences-title"), "Préférences");
        assert_eq!(french("done"), "Terminé");
        let shown = fullapp_i18n::tr_in(&super::LOCALE, fullapp_i18n::Language::French, "shell-show-in-title-bar", vec![("studio", fullapp_i18n::Value::from("Design"))]);
        assert_eq!(shown, "Afficher Design dans la barre de titre");
    }
}
