use super::{LanguageChoice, Preferences};
use egui::{pos2, vec2, Align2, Context, FontId, Id, Margin, RichText, Sense, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_module::ModuleId;
use fullapp_theme::{color, Appearance, Role};
use fullapp_ui::control::icon;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Section {
    #[default]
    Appearance,
    Language,
    Agents,
    Studios,
    Account,
}

impl Section {
    pub(crate) const ALL: [Section; 5] = [Section::Appearance, Section::Language, Section::Agents, Section::Studios, Section::Account];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Section::Appearance => "appearance",
            Section::Language => "language",
            Section::Agents => "agents",
            Section::Studios => "studios",
            Section::Account => "account",
        }
    }

    pub(crate) fn from_key(key: &str) -> Option<Section> {
        Section::ALL.into_iter().find(|section| section.key() == key.trim().to_ascii_lowercase())
    }

    fn title(self) -> String {
        match self {
            Section::Appearance => t!("preferences-appearance"),
            Section::Language => t!("preferences-language"),
            Section::Agents => t!("preferences-agents"),
            Section::Studios => t!("preferences-studios"),
            Section::Account => t!("preferences-account"),
        }
    }

    fn glyph(self) -> char {
        match self {
            Section::Appearance => icon::SUN,
            Section::Language => icon::LANGUAGES,
            Section::Agents => icon::WAND_SPARKLES,
            Section::Studios => icon::SLIDERS,
            Section::Account => icon::LOCK,
        }
    }
}

pub(crate) struct Window {
    pub(crate) open: bool,
    pub(crate) section: Section,
    pub(crate) agents: ModuleId,
}

impl Default for Window {
    fn default() -> Self {
        Window { open: false, section: Section::default(), agents: ModuleId::Build }
    }
}

const WIDTH: f32 = 680.0;
const NAV: f32 = 168.0;
const HEIGHT: f32 = 400.0;

impl Window {
    pub(crate) fn open_at(&mut self, section: Section) {
        self.open = true;
        self.section = section;
    }

    pub(crate) fn show(&mut self, ctx: &Context, light: bool, content: impl FnOnce(&mut Ui, Section, &mut ModuleId)) {
        if !self.open {
            return;
        }
        let theme = fullapp_theme::of(!light);
        let frame = egui::Frame::new()
            .fill(theme.get(Role::SurfacePanel))
            .stroke(Stroke::new(1.0, theme.get(Role::Line)))
            .corner_radius(fullapp_ui::chrome::PANEL_RADIUS)
            .inner_margin(Margin::same(20));
        let response = egui::Modal::new(Id::new("fullapp-preferences")).frame(frame).backdrop_color(theme.get(Role::Backdrop)).show(ctx, |ui| {
            ui.style_mut().visuals = fullapp_ui::visuals(light);
            ui.set_width(WIDTH);
            let close = self.header(ui);
            ui.add_space(14.0);
            ui.horizontal_top(|ui| {
                self.nav(ui);
                ui.add_space(20.0);
                ui.vertical(|ui| {
                    ui.set_width(WIDTH - NAV - 20.0);
                    ui.set_min_height(HEIGHT);
                    content(ui, self.section, &mut self.agents);
                });
            });
            ui.add_space(12.0);
            let done = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| fullapp_ui::control::filled_button(ui, None, &t!("done")).clicked()).inner;
            close || done
        });
        if response.inner || response.should_close() {
            self.open = false;
        }
    }

    fn header(&self, ui: &mut Ui) -> bool {
        let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, 28.0), Sense::hover());
        ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, t!("preferences-title"), fullapp_ui::bold(18.0), color(ui, Role::Text));
        let close = egui::Rect::from_center_size(pos2(rect.right() - 12.0, rect.center().y), vec2(26.0, 26.0));
        let response = ui.interact(close, ui.id().with("preferences-close"), Sense::click());
        if response.hovered() {
            ui.painter().rect_filled(close, fullapp_ui::chrome::CONTROL_RADIUS, color(ui, Role::Hover));
        }
        ui.painter().text(close.center(), Align2::CENTER_CENTER, icon::X.to_string(), fullapp_ui::lucide(15.0), color(ui, Role::TextMuted));
        let label = t!("close");
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
        response.clicked()
    }

    fn nav(&mut self, ui: &mut Ui) {
        ui.vertical(|ui| {
            ui.set_width(NAV);
            ui.spacing_mut().item_spacing.y = 2.0;
            for section in Section::ALL {
                let (rect, response) = ui.allocate_exact_size(vec2(NAV, 34.0), Sense::click());
                let on = self.section == section;
                if on || response.hovered() {
                    ui.painter().rect_filled(rect, fullapp_ui::chrome::CONTROL_RADIUS, color(ui, if on { Role::Selection } else { Role::Hover }));
                }
                let ink = color(ui, if on { Role::Text } else { Role::TextMuted });
                ui.painter().text(pos2(rect.left() + 18.0, rect.center().y), Align2::CENTER_CENTER, section.glyph().to_string(), fullapp_ui::lucide(14.0), ink);
                let title = section.title();
                ui.painter().text(pos2(rect.left() + 36.0, rect.center().y), Align2::LEFT_CENTER, title.as_str(), FontId::proportional(13.0), ink);
                response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &title));
                if response.clicked() {
                    self.section = section;
                }
            }
        });
    }
}

pub(crate) fn section_head(ui: &mut Ui, title: &str, description: &str) {
    fullapp_ui::heading(ui, title);
    ui.add_space(2.0);
    let muted = color(ui, Role::TextMuted);
    ui.add(egui::Label::new(RichText::new(description).size(fullapp_ui::LABEL_SIZE).color(muted)).wrap());
    ui.add_space(12.0);
}

pub(crate) fn appearance(ui: &mut Ui, preferences: &mut Preferences) {
    section_head(ui, &t!("preferences-appearance"), &t!("preferences-appearance-help"));
    let names = [t!("preferences-appearance-dark"), t!("preferences-appearance-light"), t!("system")];
    let labels: Vec<(Option<(char, egui::FontFamily)>, &str)> = names.iter().map(|name| (None, name.as_str())).collect();
    let current = Appearance::ALL.iter().position(|appearance| *appearance == preferences.appearance()).unwrap_or(0);
    let picked = fullapp_ui::segmented(ui, "preferences-appearance", &labels, current);
    if picked != current {
        preferences.set_appearance(Appearance::ALL[picked]);
    }
    ui.add_space(8.0);
    fullapp_ui::control::note_size(ui, &t!("preferences-appearance-system"), fullapp_ui::SMALL_SIZE);
}

pub(crate) fn language(ui: &mut Ui, preferences: &mut Preferences) {
    section_head(ui, &t!("preferences-language"), &t!("preferences-language-help"));
    let system = t!("system");
    let labels: Vec<(Option<(char, egui::FontFamily)>, &str)> = LanguageChoice::ALL
        .iter()
        .map(|choice| match choice {
            LanguageChoice::English => (None, fullapp_i18n::Language::English.native_name()),
            LanguageChoice::French => (None, fullapp_i18n::Language::French.native_name()),
            LanguageChoice::System => (None, system.as_str()),
        })
        .collect();
    let current = LanguageChoice::ALL.iter().position(|choice| *choice == preferences.language_choice()).unwrap_or(0);
    let picked = fullapp_ui::segmented(ui, "preferences-language", &labels, current);
    if picked != current {
        preferences.set_language(LanguageChoice::ALL[picked]);
    }
    ui.add_space(8.0);
    fullapp_ui::control::note_size(ui, &t!("preferences-language-partial"), fullapp_ui::SMALL_SIZE);
}
