pub mod check;

pub use fluent_bundle::FluentValue as Value;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Language {
    #[default]
    English,
    French,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::French];

    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::French => "fr",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::French => "Français",
        }
    }

    pub fn from_code(code: &str) -> Option<Language> {
        let lower = code.trim().to_ascii_lowercase();
        let primary = lower.split(['-', '_', '.', '@']).next().unwrap_or_default();
        Language::ALL.into_iter().find(|language| language.code() == primary)
    }

    pub fn system() -> Language {
        static SYSTEM: OnceLock<Language> = OnceLock::new();
        *SYSTEM.get_or_init(|| sys_locale::get_locale().as_deref().and_then(Language::from_code).unwrap_or_default())
    }

    fn index(self) -> usize {
        self as usize
    }
}

static LANGUAGE: AtomicU8 = AtomicU8::new(0);

pub fn set_language(language: Language) {
    LANGUAGE.store(language as u8, Ordering::Relaxed);
}

pub fn language() -> Language {
    Language::ALL.get(LANGUAGE.load(Ordering::Relaxed) as usize).copied().unwrap_or_default()
}

pub struct Catalog {
    pub name: &'static str,
    pub sources: [&'static str; 2],
    bundles: OnceLock<Vec<FluentBundle<FluentResource>>>,
}

impl Catalog {
    pub const fn new(name: &'static str, sources: [&'static str; 2]) -> Catalog {
        Catalog { name, sources, bundles: OnceLock::new() }
    }

    pub fn source(&self, language: Language) -> &'static str {
        self.sources[language.index()]
    }

    fn bundles(&self) -> &[FluentBundle<FluentResource>] {
        self.bundles.get_or_init(|| {
            Language::ALL
                .iter()
                .map(|language| {
                    let id = language.code().parse().expect("language identifier");
                    let mut bundle = FluentBundle::new_concurrent(vec![id]);
                    bundle.set_use_isolating(false);
                    let resource = FluentResource::try_new(self.source(*language).to_string()).unwrap_or_else(|(resource, _)| resource);
                    let _ = bundle.add_resource(resource);
                    bundle
                })
                .collect()
        })
    }

    pub fn has(&self, language: Language, key: &str) -> bool {
        self.bundles()[language.index()].get_message(key).is_some_and(|message| message.value().is_some())
    }

    fn format(&self, language: Language, key: &str, args: Option<&FluentArgs>) -> Option<String> {
        let bundle = &self.bundles()[language.index()];
        let pattern = bundle.get_message(key)?.value()?;
        let mut errors = Vec::new();
        Some(bundle.format_pattern(pattern, args, &mut errors).into_owned())
    }
}

#[macro_export]
macro_rules! catalog {
    ($name:literal, [$($file:literal),+ $(,)?]) => {
        $crate::Catalog::new(
            $name,
            [
                concat!($(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locale/en/", $file, ".ftl")), "\n"),+),
                concat!($(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locale/fr/", $file, ".ftl")), "\n"),+),
            ],
        )
    };
    ($name:literal) => {
        $crate::Catalog::new(
            $name,
            [
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locale/en/", $name, ".ftl")),
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locale/fr/", $name, ".ftl")),
            ],
        )
    };
}

pub static COMMON: Catalog = catalog!("common");

pub fn tr_in(catalog: &Catalog, language: Language, key: &str, args: Vec<(&str, Value)>) -> String {
    let args = (!args.is_empty()).then(|| {
        let mut fluent = FluentArgs::new();
        for (name, value) in args {
            fluent.set(name.to_string(), value);
        }
        fluent
    });
    let order: [(&Catalog, Language); 4] = [(catalog, language), (&COMMON, language), (catalog, Language::English), (&COMMON, Language::English)];
    order
        .into_iter()
        .find_map(|(catalog, language)| catalog.format(language, key, args.as_ref()))
        .unwrap_or_else(|| key.to_string())
}

pub fn tr(catalog: &Catalog, key: &str) -> String {
    tr_in(catalog, language(), key, Vec::new())
}

pub fn tr_args(catalog: &Catalog, key: &str, args: Vec<(&str, Value)>) -> String {
    tr_in(catalog, language(), key, args)
}

#[macro_export]
macro_rules! t {
    ($key:literal) => {
        $crate::tr(&crate::LOCALE, $key)
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::tr_args(&crate::LOCALE, $key, vec![$((stringify!($name), $crate::Value::from($value))),+])
    };
}

#[cfg(test)]
mod tests;
