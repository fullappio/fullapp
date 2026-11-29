pub(crate) mod account;
pub(crate) mod window;

pub(crate) use window::{Section, Window};

use fullapp_build::dashboard::{Appearance as DashboardAppearance, Dashboard};
use fullapp_i18n::Language;
use fullapp_theme::Appearance;
use serde::{Deserialize, Serialize};

const KEY: &str = "app";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum LanguageChoice {
    English,
    French,
    #[default]
    System,
}

impl LanguageChoice {
    pub(crate) const ALL: [LanguageChoice; 3] = [LanguageChoice::English, LanguageChoice::French, LanguageChoice::System];

    pub(crate) fn key(self) -> &'static str {
        match self {
            LanguageChoice::English => "en",
            LanguageChoice::French => "fr",
            LanguageChoice::System => "system",
        }
    }

    pub(crate) fn from_key(key: &str) -> Option<LanguageChoice> {
        if key.trim().eq_ignore_ascii_case("system") {
            return Some(LanguageChoice::System);
        }
        Language::from_code(key).map(|language| match language {
            Language::English => LanguageChoice::English,
            Language::French => LanguageChoice::French,
        })
    }

    pub(crate) fn language(self) -> Language {
        match self {
            LanguageChoice::English => Language::English,
            LanguageChoice::French => Language::French,
            LanguageChoice::System => Language::system(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    appearance: Option<String>,
    language: Option<String>,
}

pub(crate) struct Preferences {
    appearance: Option<Appearance>,
    language: LanguageChoice,
    forced_language: Option<Language>,
    persist: bool,
    seen: Option<(bool, DashboardAppearance)>,
}

fn from_dashboard(appearance: DashboardAppearance) -> Appearance {
    match appearance {
        DashboardAppearance::Dark => Appearance::Dark,
        DashboardAppearance::Light => Appearance::Light,
        DashboardAppearance::System => Appearance::System,
    }
}

fn to_dashboard(appearance: Appearance) -> DashboardAppearance {
    match appearance {
        Appearance::Dark => DashboardAppearance::Dark,
        Appearance::Light => DashboardAppearance::Light,
        Appearance::System => DashboardAppearance::System,
    }
}

impl Preferences {
    pub(crate) fn transient() -> Preferences {
        let language = if fullapp_i18n::language() == Language::French { LanguageChoice::French } else { LanguageChoice::English };
        Preferences { appearance: None, language, forced_language: None, persist: false, seen: None }
    }

    pub(crate) fn load() -> Preferences {
        let saved: Saved = fullapp_store::preference::read_preferences(KEY).ok().flatten().unwrap_or_default();
        Preferences {
            appearance: saved.appearance.as_deref().and_then(Appearance::from_key),
            language: saved.language.as_deref().and_then(LanguageChoice::from_key).unwrap_or_default(),
            forced_language: None,
            persist: true,
            seen: None,
        }
    }

    fn save(&self) {
        if !self.persist {
            return;
        }
        let saved = Saved { appearance: self.appearance.map(|appearance| appearance.key().to_string()), language: Some(self.language.key().to_string()) };
        let _ = fullapp_store::preference::write_preferences(KEY, &saved);
    }

    pub(crate) fn appearance(&self) -> Appearance {
        self.appearance.unwrap_or(Appearance::Dark)
    }

    pub(crate) fn language_choice(&self) -> LanguageChoice {
        self.language
    }

    pub(crate) fn set_appearance(&mut self, appearance: Appearance) {
        self.appearance = Some(appearance);
        self.save();
    }

    pub(crate) fn set_language(&mut self, language: LanguageChoice) {
        self.language = language;
        self.forced_language = None;
        self.save();
    }

    pub(crate) fn force_language(&mut self, language: Language) {
        self.forced_language = Some(language);
    }

    pub(crate) fn sync(&mut self, ctx: &egui::Context, dashboard: &mut Dashboard) {
        let mut changed = false;
        match self.seen {
            None if self.appearance.is_none() => {
                self.appearance = Some(if dashboard.light { Appearance::Light } else { Appearance::Dark });
            }
            Some((_, appearance)) if dashboard.appearance != appearance => {
                self.appearance = Some(from_dashboard(dashboard.appearance));
                changed = true;
            }
            Some((light, _)) if dashboard.light != light => {
                self.appearance = Some(if dashboard.light { Appearance::Light } else { Appearance::Dark });
                changed = true;
            }
            _ => {}
        }
        if changed {
            self.save();
        }
        let appearance = self.appearance();
        dashboard.light = appearance.light_in(ctx);
        dashboard.appearance = to_dashboard(appearance);
        self.seen = Some((dashboard.light, dashboard.appearance));
        fullapp_i18n::set_language(self.forced_language.unwrap_or_else(|| self.language.language()));
    }
}

#[cfg(test)]
mod tests;
