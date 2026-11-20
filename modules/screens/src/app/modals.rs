//! Dialogs transcribed from upstream index.html and styles.css.
use super::{
    Command, Event, FontTarget, ProjectDialog, Studio, image_data,
    theme::{self, Palette},
};
use crate::{model::*, services};
use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use eframe::egui::{TextureHandle, TextureOptions};
use std::{collections::BTreeMap, sync::OnceLock, time::Duration};

pub(super) struct TranslationDraft {
    screen_id: String,
    target: FontTarget,
    source: String,
    texts: BTreeMap<String, String>,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Provider {
    name: String,
    default_model: String,
    models: Vec<Model>,
}
#[derive(serde::Deserialize)]
struct Model {
    id: String,
    name: String,
}
fn providers() -> &'static BTreeMap<String, Provider> {
    static PROVIDERS: OnceLock<BTreeMap<String, Provider>> = OnceLock::new();
    PROVIDERS.get_or_init(|| {
        serde_json::from_str(include_str!("../../assets/ai-providers.json"))
            .expect("bundled providers")
    })
}
fn modal<T>(
    ctx: &egui::Context,
    id: &str,
    width: f32,
    f: impl FnOnce(&mut Ui) -> T,
) -> egui::ModalResponse<T> {
    let p = Palette::for_dark(ctx.theme() == egui::Theme::Dark);
    let response = egui::Modal::new(egui::Id::unique(id))
        .backdrop_color(Color32::from_black_alpha(
            if ctx.theme() == egui::Theme::Dark {
                179
            } else {
                102
            },
        ))
        .frame(
            egui::Frame::NONE
                .fill(p.panel)
                .stroke(Stroke::new(1., p.border))
                .corner_radius(16)
                .inner_margin(32),
        )
        .show(ctx, |ui| {
            ui.set_width(width - 66.);
            f(ui)
        });
    ctx.move_to_top(response.response.layer_id);
    response
}
fn paragraph(ui: &mut Ui, value: &str, size: f32, color: Color32, centered: bool) {
    let mut job = egui::text::LayoutJob::simple(
        value.into(),
        FontId::proportional(size),
        color,
        ui.available_width(),
    );
    job.halign = if centered {
        egui::Align::Center
    } else {
        egui::Align::LEFT
    };
    for section in &mut job.sections {
        section.format.line_height = Some(size * 1.5);
    }
    ui.add(egui::Label::new(job).wrap());
}
fn header(ui: &mut Ui, title: &str) -> bool {
    let p = Palette::get(ui);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.), Sense::hover());
    theme::bold(ui, r.left_center(), Align2::LEFT_CENTER, title, 20., p.text);
    let close = Rect::from_min_size(r.right_top() - Vec2::new(32., 0.), Vec2::splat(32.));
    let response = ui.interact(close, ui.auto_id_with("close"), Sense::click());
    ui.painter().rect_filled(close, 8., p.field);
    theme::icon(ui, "settings-modal-close", close.shrink(6.), p.muted);
    ui.add_space(24.);
    response.clicked()
}
fn title(ui: &mut Ui, title: &str, icon: &str, color: Color32) {
    let p = Palette::get(ui);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.), Sense::hover());
    ui.painter().circle_filled(
        r.center(),
        28.,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 40),
    );
    theme::icon(
        ui,
        icon,
        Rect::from_center_size(r.center(), Vec2::splat(28.)),
        color,
    );
    ui.add_space(20.);
    paragraph(ui, title, 20., p.text, true);
    ui.add_space(8.);
}
fn action(ui: &mut Ui, label: &str, width: f32, fill: Color32) -> bool {
    let (r, response) = ui.allocate_exact_size(Vec2::new(width, 41.), Sense::click());
    ui.painter().rect_filled(
        r,
        10.,
        if response.hovered() {
            fill.gamma_multiply(1.1)
        } else {
            fill
        },
    );
    theme::bold(
        ui,
        r.center(),
        Align2::CENTER_CENTER,
        label,
        15.,
        if fill == Palette::get(ui).field {
            Palette::get(ui).text
        } else {
            Color32::WHITE
        },
    );
    response.clicked()
}
fn buttons(ui: &mut Ui, confirm: &str, color: Color32) -> (bool, bool) {
    let mut result = (false, false);
    let p = Palette::get(ui);
    let w = (ui.available_width() - 12.) / 2.;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.;
        result.0 = action(ui, "Cancel", w, p.field);
        result.1 = action(ui, confirm, w, color);
    });
    result
}
fn section(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    let p = Palette::get(ui);
    egui::Frame::NONE
        .fill(p.field)
        .corner_radius(12)
        .inner_margin(20)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            f(ui);
        });
    ui.add_space(20.);
}
fn section_title(ui: &mut Ui, label: &str, icon: &str) {
    let p = Palette::get(ui);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.), Sense::hover());
    theme::icon(
        ui,
        icon,
        Rect::from_center_size(r.left_center() + Vec2::new(8., 0.), Vec2::splat(16.)),
        p.text,
    );
    theme::bold(
        ui,
        r.left_center() + Vec2::new(24., 0.),
        Align2::LEFT_CENTER,
        label,
        15.,
        p.text,
    );
    ui.add_space(8.);
}
fn language_name(code: &str) -> &str {
    LANGUAGES.iter().find(|v| v.0 == code).map_or(code, |v| v.1)
}
fn select_menu(ui: &mut Ui, id: &str, label: &str, height: f32, f: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    let p = Palette::get(ui);
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = height;
        ui.visuals_mut().widgets.inactive.bg_fill = p.canvas;
        ui.visuals_mut().widgets.inactive.weak_bg_fill = p.canvas;
        egui::ComboBox::from_id_salt(id)
            .width(width)
            .selected_text(egui::RichText::new(label).size(14.))
            .icon(|ui, rect, visuals, _| {
                theme::chevron(ui, rect.center(), true, visuals.fg_stroke.color);
            })
            .show_ui(ui, f);
    });
}
fn language_select(ui: &mut Ui, id: &str, value: &mut String, languages: &[String]) {
    let label = language_name(value).to_owned();
    select_menu(ui, id, &label, 38., |ui| {
        for lang in languages {
            if ui
                .selectable_value(value, lang.clone(), language_name(lang))
                .clicked()
            {
                ui.close();
            }
        }
    });
}
impl Studio {
    pub(super) fn open_translation(&mut self, target: FontTarget) {
        if let Some(s) = self.workspace.project().current() {
            let texts = match &target {
                FontTarget::Headline => s.text.headlines.clone(),
                FontTarget::Subheadline => s.text.subheadlines.clone(),
                FontTarget::Element(id) => s
                    .elements
                    .iter()
                    .find(|e| &e.id == id)
                    .map(|e| e.texts.clone())
                    .unwrap_or_default(),
            };
            self.translation_draft = Some(TranslationDraft {
                screen_id: s.id.clone(),
                target,
                source: self
                    .workspace
                    .project()
                    .project_languages
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "en".into()),
                texts,
            });
        }
    }
    pub(super) fn show_dialogs(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        if self.settings_open {
            self.settings_modal(ctx);
        } else {
            self.settings_draft = None;
        }
        if self.project_dialog.is_some() {
            self.project_modal(ctx);
        }
        if self.about_open {
            let response = modal(ctx, "about-modal", 400., |ui| {
                let p = Palette::get(ui);
                title(
                    ui,
                    "App Store Screenshot Generator",
                    "info",
                    Color32::from_rgb(102, 126, 234),
                );
                paragraph(
                    ui,
                    "A free vibe coded tool for creating beautiful App Store screenshots with customizable backgrounds, text overlays, and device frames.",
                    14.,
                    p.muted,
                    true,
                );
                ui.add_space(16.);
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Created by");
                        ui.hyperlink_to("Stefan from yuzuhub.com", "https://yuzuhub.com/en");
                    });
                });
                ui.add_space(16.);
                paragraph(
                    ui,
                    "This project is free and open source under the MIT License.",
                    14.,
                    p.muted,
                    true,
                );
                ui.add_space(16.);
                ui.horizontal(|ui| {
                    ui.hyperlink_to("Live Version", "https://yuzu-hub.github.io/appscreen/");
                    ui.label("·");
                    ui.hyperlink_to("GitHub Repo", "https://github.com/YUZU-Hub/appscreen");
                });
                ui.add_space(24.);
                action(ui, "Close", ui.available_width(), p.accent)
            });
            if response.inner || response.should_close() {
                self.about_open = false;
            }
        }
        if self.delete_project {
            let response = modal(ctx, "delete-project-modal", 400., |ui| {
                let p = Palette::get(ui);
                title(
                    ui,
                    "Delete Project?",
                    "delete-project-modal-icon",
                    Color32::from_rgb(255, 69, 58),
                );
                paragraph(
                    ui,
                    &format!(
                        "Are you sure you want to delete “{}”? This cannot be undone.",
                        self.workspace.project().name
                    ),
                    14.,
                    p.muted,
                    true,
                );
                ui.add_space(24.);
                buttons(ui, "Delete", Color32::from_rgb(255, 69, 58))
            });
            if response.inner.1 {
                self.workspace.projects.remove(self.workspace.selected);
                self.workspace.normalize();
                self.reset_history();
                self.changed(false);
            }
            if response.inner.0 || response.inner.1 || response.should_close() {
                self.delete_project = false;
            }
        }
        if self.apply_style_open {
            let response = modal(ctx, "apply-style-modal", 400., |ui| {
                let p = Palette::get(ui);
                title(
                    ui,
                    "Apply Style to All?",
                    "apply-style-modal-icon",
                    p.accent,
                );
                paragraph(
                    ui,
                    "This will copy the background, device, and text settings from this screenshot to all other screenshots. This cannot be undone.",
                    14.,
                    p.muted,
                    true,
                );
                ui.add_space(24.);
                buttons(ui, "Apply to All", p.accent)
            });
            if response.inner.1 {
                commands.push(Command::ApplyStyleAll);
            }
            if response.inner.0 || response.inner.1 || response.should_close() {
                self.apply_style_open = false;
            }
        }
        if self.languages_open {
            self.languages_modal(ctx);
        }
        if self.translations_open {
            self.screenshot_translations_modal(ctx, commands);
        }
        if self.export_choice_open {
            let response = modal(ctx, "export-language-modal", 400., |ui| {
                let p = Palette::get(ui);
                title(ui, "Export Screenshots", "export-project-btn", p.accent);
                paragraph(
                    ui,
                    "Choose which language versions to export.",
                    14.,
                    p.muted,
                    true,
                );
                ui.add_space(24.);
                let mut choice = None;
                for (all, title, subtitle) in [
                    (
                        false,
                        "Current Language Only",
                        language_name(&self.workspace.project().current_language),
                    ),
                    (true, "All Languages", "Separate folder per language"),
                ] {
                    let (r, res) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 64.), Sense::click());
                    ui.painter().rect(
                        r,
                        8.,
                        p.field,
                        Stroke::new(1., p.border),
                        StrokeKind::Inside,
                    );
                    theme::bold(
                        ui,
                        r.center_top() + Vec2::new(0., 20.),
                        Align2::CENTER_CENTER,
                        title,
                        14.,
                        p.text,
                    );
                    theme::text(
                        ui,
                        r.center_bottom() - Vec2::new(0., 18.),
                        Align2::CENTER_CENTER,
                        subtitle,
                        12.,
                        p.muted,
                    );
                    if res.clicked() {
                        choice = Some(all);
                    }
                    ui.add_space(12.);
                }
                (action(ui, "Cancel", ui.available_width(), p.field), choice)
            });
            if let Some(all) = response.inner.1 {
                commands.push(Command::ExportZip(all));
            }
            if response.inner.0 || response.inner.1.is_some() || response.should_close() {
                self.export_choice_open = false;
            }
        }
        if self.translation_draft.is_some() {
            self.translation_modal(ctx);
        }
        if let Some(titles) = self.ai_confirm {
            self.ai_modal(ctx, titles);
        }
        if let Some(pending) = self.pending_import.clone() {
            let response = modal(ctx, "duplicate-screenshot-modal", 500., |ui| {
                let p = Palette::get(ui);
                title(
                    ui,
                    "Screenshot Already Exists",
                    "delete-project-modal-icon",
                    Color32::from_rgb(255, 159, 10),
                );
                paragraph(
                    ui,
                    "A screenshot with this filename already exists. What would you like to do?",
                    14.,
                    p.muted,
                    true,
                );
                ui.add_space(24.);
                let mut result = None;
                for (index, label) in [(0, "Replace Existing"), (1, "Keep Both"), (2, "Skip")] {
                    if action(
                        ui,
                        label,
                        ui.available_width(),
                        if index == 0 { p.accent } else { p.field },
                    ) {
                        result = Some(index);
                    }
                    ui.add_space(8.);
                }
                result
            });
            if let Some(choice) = response.inner {
                self.pending_import = None;
                match choice {
                    0 => {
                        if let Some(s) = self
                            .workspace
                            .projects
                            .iter_mut()
                            .find(|p| p.id == pending.project_id)
                            .and_then(|p| p.screenshots.iter_mut().find(|s| s.id == pending.target))
                        {
                            s.localized_images.insert(pending.lang, pending.asset);
                            self.changed(true);
                        }
                    }
                    1 => self.add_asset(&pending.project_id, pending.asset, pending.lang),
                    _ => {}
                }
                self.process_imports();
            }
        }
        if self.fonts_open {
            self.font_dialog(ctx);
        }
        if self.error {
            let message = self.status.clone();
            let response = modal(ctx, "message-modal", 400., |ui| {
                let p = Palette::get(ui);
                paragraph(ui, &message, 14., p.text, true);
                ui.add_space(24.);
                action(ui, "OK", ui.available_width(), p.accent)
            });
            if response.inner || response.should_close() {
                self.error = false;
            }
        }
        if self.jobs > 0 && (self.status.starts_with("Exporting") || self.ai_running) {
            modal(ctx, "progress-modal", 400., |ui| {
                let p = Palette::get(ui);
                paragraph(ui, &self.status, 16., p.text, true);
                ui.add_space(20.);
                ui.add(
                    egui::ProgressBar::new(
                        self.export_progress
                            .load(std::sync::atomic::Ordering::Relaxed)
                            as f32
                            / 100.,
                    )
                    .animate(true),
                );
            });
        }
    }
    fn settings_modal(&mut self, ctx: &egui::Context) {
        let providers = providers();
        let s = self
            .settings_draft
            .get_or_insert_with(|| self.workspace.settings.clone());
        let response = modal(ctx, "settings-modal", 480., |ui| {
            let p = Palette::get(ui);
            let mut close = header(ui, "Settings");
            section(ui, |ui| {
                section_title(ui, "AI Translation Provider", "provider-icon");
                paragraph(
                    ui,
                    "Choose which AI provider to use for translations. API keys are stored locally on your device.",
                    13.,
                    p.muted,
                    false,
                );
                ui.add_space(16.);
                let width = (ui.available_width() - 8.) / 2.;
                let mut selected = None;
                for (index, row) in [vec!["anthropic", "openai"], vec!["google"]]
                    .into_iter()
                    .enumerate()
                {
                    ui.horizontal(|ui| {
                        for key in row {
                            let (r, res) = ui.allocate_exact_size(
                                Vec2::new(
                                    if key == "google" {
                                        width * 2. + 8.
                                    } else {
                                        width
                                    },
                                    38.,
                                ),
                                Sense::click(),
                            );
                            ui.painter().rect(
                                r,
                                8.,
                                p.canvas,
                                Stroke::new(1., if res.hovered() { p.accent } else { p.border }),
                                StrokeKind::Inside,
                            );
                            let center = r.left_center() + Vec2::new(22., 0.);
                            let active = s.provider == key;
                            ui.painter().circle_filled(
                                center,
                                8.,
                                if active { p.accent } else { p.text },
                            );
                            if active {
                                ui.painter().circle_filled(center, 5., Color32::WHITE);
                                ui.painter().circle_filled(center, 3., p.accent);
                            }
                            theme::text(
                                ui,
                                center + Vec2::new(16., 0.),
                                Align2::LEFT_CENTER,
                                &providers[key].name,
                                13.,
                                if active { p.accent } else { p.text },
                            );
                            if res.clicked() {
                                selected = Some(key);
                            }
                        }
                    });
                    if index == 0 {
                        ui.add_space(8.);
                    }
                }
                if let Some(key) = selected {
                    s.select_provider(key, &providers[key].default_model);
                }
            });
            let (label, placeholder, site, url) = match s.provider.as_str() {
                "openai" => (
                    "OpenAI API Key",
                    "sk-...",
                    "OpenAI Platform",
                    "https://platform.openai.com/api-keys",
                ),
                "google" => (
                    "Google AI API Key",
                    "AIza...",
                    "Google AI Studio",
                    "https://aistudio.google.com/app/apikey",
                ),
                _ => (
                    "Claude API Key",
                    "sk-ant-api03-...",
                    "Anthropic Console",
                    "https://console.anthropic.com/settings/keys",
                ),
            };
            section(ui, |ui| {
                section_title(ui, label, "api-key-icon");
                ui.horizontal(|ui| {
                    let width = ui.available_width() - 52.;
                    ui.add_sized(
                        Vec2::new(width, 44.),
                        egui::TextEdit::singleline(&mut s.api_key)
                            .password(!self.show_api_key)
                            .hint_text(placeholder)
                            .font(FontId::monospace(14.))
                            .margin(Vec2::new(14., 12.))
                            .background_color(p.canvas),
                    );
                    if theme::icon_button(
                        ui,
                        "class:settings-show-key",
                        "Show/hide key",
                        Vec2::splat(44.),
                        true,
                    )
                    .clicked()
                    {
                        self.show_api_key = !self.show_api_key;
                    }
                });
                ui.add_space(38.);
                let (label, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.), Sense::hover());
                theme::text(
                    ui,
                    label.left_top(),
                    Align2::LEFT_TOP,
                    "Model",
                    12.,
                    p.muted,
                );
                ui.add_space(6.);
                let provider = &providers[&s.provider];
                let selected = provider
                    .models
                    .iter()
                    .find(|m| m.id == s.model)
                    .map_or(s.model.as_str(), |m| m.name.as_str())
                    .to_owned();
                select_menu(ui, "settings-model", &selected, 38., |ui| {
                    for model in &provider.models {
                        if ui
                            .selectable_value(&mut s.model, model.id.clone(), &model.name)
                            .clicked()
                        {
                            ui.close();
                        }
                    }
                });
                ui.add_space(12.);
                ui.add(
                    egui::Hyperlink::from_label_and_url(
                        egui::RichText::new(format!("↗  Get your API key from {site}"))
                            .size(13.)
                            .color(p.accent),
                        url,
                    )
                    .open_in_new_tab(true),
                );
            });
            let width = ui.available_width();
            ui.horizontal(|ui| {
                let (r, _) =
                    ui.allocate_exact_size(Vec2::new(width - 200. - 12., 38.), Sense::hover());
                theme::text(
                    ui,
                    r.left_center(),
                    Align2::LEFT_CENTER,
                    "Appearance",
                    13.,
                    p.muted,
                );
                ui.scope(|ui| {
                    ui.set_width(200.);
                    theme::segmented(
                        ui,
                        &mut s.theme,
                        &[("system", "Auto"), ("light", "Light"), ("dark", "Dark")],
                    );
                });
            });
            ui.add_space(20.);
            let (cancel, save) = buttons(ui, "Save Settings", Color32::from_rgb(255, 69, 58));
            close |= cancel;
            (close, save)
        });
        if response.inner.1 {
            self.workspace.settings = self.settings_draft.take().unwrap();
            self.apply_theme(ctx);
            self.changed(false);
        }
        if response.inner.0 || response.inner.1 || response.should_close() {
            self.settings_open = false;
            self.settings_draft = None;
            self.show_api_key = false;
        }
    }
    fn project_modal(&mut self, ctx: &egui::Context) {
        let Some(mode) = self.project_dialog else {
            return;
        };
        let new = mode == ProjectDialog::New;
        let projects: Vec<_> = self
            .workspace
            .projects
            .iter()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        let response = modal(ctx, "project-modal", 400., |ui| {
            let p = Palette::get(ui);
            title(
                ui,
                if new { "New Project" } else { "Rename Project" },
                "project-modal-icon",
                p.accent,
            );
            ui.add_space(12.);
            theme::label(ui, "Project Name");
            ui.add_sized(
                Vec2::new(ui.available_width(), 40.),
                egui::TextEdit::singleline(&mut self.project_name)
                    .hint_text("My App Screenshots")
                    .margin(Vec2::new(12., 10.)),
            );
            ui.add_space(20.);
            if new {
                theme::label(ui, "Duplicate from");
                let label = self
                    .project_duplicate_from
                    .as_ref()
                    .and_then(|id| projects.iter().find(|p| &p.0 == id))
                    .map_or("None (empty project)", |p| p.1.as_str());
                select_menu(ui, "duplicate-from", label, 38., |ui| {
                    ui.selectable_value(
                        &mut self.project_duplicate_from,
                        None,
                        "None (empty project)",
                    );
                    for (id, name) in &projects {
                        ui.selectable_value(
                            &mut self.project_duplicate_from,
                            Some(id.clone()),
                            name,
                        );
                    }
                });
                ui.add_space(20.);
            }
            buttons(ui, if new { "Create" } else { "Save" }, p.accent)
        });
        if response.inner.1 && !self.project_name.trim().is_empty() {
            if new {
                self.create_project();
            } else {
                self.workspace.project_mut().name = self.project_name.trim().into();
                self.reset_history();
                self.changed(false);
            }
            self.project_dialog = None;
        }
        if response.inner.0 || response.should_close() {
            self.project_dialog = None;
        }
    }
    fn languages_modal(&mut self, ctx: &egui::Context) {
        let mut changed = false;
        let mut remove = None;
        let response = modal(ctx, "languages-modal", 400., |ui| {
            let p = Palette::get(ui);
            let close = header(ui, "Project Languages");
            paragraph(
                ui,
                "Manage the languages available for text in this project.",
                14.,
                p.muted,
                false,
            );
            ui.add_space(16.);
            egui::ScrollArea::vertical()
                .max_height(300.)
                .show(ui, |ui| {
                    let project = self.workspace.project();
                    for lang in &project.project_languages {
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 54.),
                            Sense::hover(),
                        );
                        ui.painter().rect(
                            r,
                            8.,
                            p.field,
                            Stroke::new(1., p.border),
                            StrokeKind::Inside,
                        );
                        super::chrome::draw_flag(
                            ui,
                            Rect::from_center_size(
                                r.left_center() + Vec2::new(22., 0.),
                                Vec2::splat(20.),
                            ),
                            lang,
                        );
                        theme::text(
                            ui,
                            r.left_center() + Vec2::new(44., 0.),
                            Align2::LEFT_CENTER,
                            language_name(lang),
                            14.,
                            p.text,
                        );
                        if *lang == project.current_language {
                            let badge = Rect::from_center_size(
                                r.right_center() - Vec2::new(70., 0.),
                                Vec2::new(55., 18.),
                            );
                            ui.painter()
                                .rect_filled(badge, 4., p.accent.gamma_multiply(0.2));
                            theme::text(
                                ui,
                                badge.center(),
                                Align2::CENTER_CENTER,
                                "Current",
                                11.,
                                p.accent,
                            );
                        }
                        let delete = Rect::from_center_size(
                            r.right_center() - Vec2::new(26., 0.),
                            Vec2::splat(28.),
                        );
                        let res = ui.interact(delete, ui.auto_id_with(lang), Sense::click());
                        theme::icon(
                            ui,
                            "languages-modal-close",
                            delete.shrink(6.),
                            p.muted
                                .gamma_multiply(if project.project_languages.len() > 1 {
                                    1.
                                } else {
                                    0.3
                                }),
                        );
                        if res.clicked() && project.project_languages.len() > 1 {
                            remove = Some(lang.clone());
                        }
                        ui.add_space(8.);
                    }
                });
            ui.add_space(8.);
            select_menu(ui, "add-language", "Add a language...", 38., |ui| {
                for (code, name) in LANGUAGES {
                    if !self
                        .workspace
                        .project()
                        .project_languages
                        .iter()
                        .any(|l| l == code)
                        && ui.button(*name).clicked()
                    {
                        self.workspace
                            .project_mut()
                            .project_languages
                            .push((*code).into());
                        changed = true;
                        ui.close();
                    }
                }
            });
            ui.add_space(16.);
            close || action(ui, "Done", ui.available_width(), p.accent)
        });
        if let Some(lang) = remove {
            let project = self.workspace.project_mut();
            project.project_languages.retain(|l| *l != lang);
            project.normalize();
            changed = true;
        }
        if changed {
            self.changed(true);
        }
        if response.inner || response.should_close() {
            self.languages_open = false;
        }
    }
    fn screenshot_translations_modal(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        let response = modal(ctx, "screenshot-translations-modal", 500., |ui| {
            let p = Palette::get(ui);
            let close = header(ui, "Screenshot Translations");
            paragraph(
                ui,
                "Upload localized versions of this screenshot for each language.",
                14.,
                p.muted,
                false,
            );
            ui.add_space(16.);
            egui::ScrollArea::vertical()
                .max_height(400.)
                .show(ui, |ui| {
                    let project = self.workspace.project();
                    if let Some(s) = project.current() {
                        for lang in &project.project_languages {
                            egui::Frame::NONE
                                .fill(p.field)
                                .stroke(Stroke::new(1., p.border))
                                .corner_radius(8)
                                .inner_margin(12)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let (flag, _) = ui
                                            .allocate_exact_size(Vec2::splat(24.), Sense::hover());
                                        super::chrome::draw_flag(ui, flag, lang);
                                        ui.label(language_name(lang));
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .button(
                                                        if s.localized_images.contains_key(lang) {
                                                            "Replace"
                                                        } else {
                                                            "Upload"
                                                        },
                                                    )
                                                    .clicked()
                                                {
                                                    commands.push(Command::Replace(lang.clone()));
                                                }
                                                if s.localized_images.contains_key(lang)
                                                    && ui.button("Remove").clicked()
                                                {
                                                    commands.push(Command::RemoveLocalized(
                                                        lang.clone(),
                                                    ));
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(8.);
                        }
                    }
                });
            ui.add_space(16.);
            close || action(ui, "Done", ui.available_width(), p.accent)
        });
        if response.inner || response.should_close() {
            self.translations_open = false;
        }
    }
    fn translation_modal(&mut self, ctx: &egui::Context) {
        let languages = self.workspace.project().project_languages.clone();
        let draft = self.translation_draft.as_mut().unwrap();
        let mut ai = false;
        let response = modal(ctx, "translate-modal", 500., |ui| {
            let p = Palette::get(ui);
            let name = match &draft.target {
                FontTarget::Headline => "Headline",
                FontTarget::Subheadline => "Subheadline",
                FontTarget::Element(_) => "Element Text",
            };
            title(
                ui,
                &format!("Translate {name}"),
                "translate-headline-btn",
                Color32::from_rgb(118, 75, 162),
            );
            paragraph(
                ui,
                "Select a source language and enter translations for each active language.",
                14.,
                p.muted,
                true,
            );
            ui.add_space(24.);
            section(ui, |ui| {
                theme::label(ui, "Source Language");
                language_select(ui, "translation-source", &mut draft.source, &languages);
                ui.add_space(12.);
                egui::Frame::NONE
                    .fill(p.canvas)
                    .corner_radius(8)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        paragraph(
                            ui,
                            draft
                                .texts
                                .get(&draft.source)
                                .filter(|t| !t.is_empty())
                                .map_or("No text entered", String::as_str),
                            14.,
                            p.muted,
                            false,
                        );
                    });
                ui.add_space(12.);
                ai = action(
                    ui,
                    "Auto-translate with AI",
                    ui.available_width(),
                    Color32::from_rgb(118, 75, 162),
                );
            });
            egui::ScrollArea::vertical()
                .max_height(240.)
                .show(ui, |ui| {
                    for lang in &languages {
                        theme::label(ui, language_name(lang));
                        ui.add_sized(
                            Vec2::new(ui.available_width(), 64.),
                            egui::TextEdit::multiline(draft.texts.entry(lang.clone()).or_default())
                                .desired_rows(2)
                                .margin(Vec2::new(12., 10.)),
                        );
                        ui.add_space(12.);
                    }
                });
            ui.add_space(24.);
            buttons(ui, "Apply Translations", Color32::from_rgb(118, 75, 162))
        });
        if ai {
            let draft = self.translation_draft.as_ref().unwrap();
            let mut project = self.workspace.project().clone();
            project.screenshots.retain(|s| s.id == draft.screen_id);
            let mut settings = self.workspace.settings.clone();
            settings.source_language = draft.source.clone();
            let target = draft.target.clone();
            let source_text = draft.texts.get(&draft.source).cloned().unwrap_or_default();
            if let Some(s) = project.current_mut() {
                match &target {
                    FontTarget::Headline => {
                        s.text.headlines.insert(draft.source.clone(), source_text);
                    }
                    FontTarget::Subheadline => {
                        s.text
                            .subheadlines
                            .insert(draft.source.clone(), source_text);
                    }
                    FontTarget::Element(id) => {
                        if let Some(e) = s.elements.iter_mut().find(|e| &e.id == id) {
                            e.texts.insert(draft.source.clone(), source_text);
                        }
                    }
                }
            }
            self.job(ctx, "Translating text…", move || {
                Ok(Event::Translation(services::translate(&project, &settings)))
            });
        }
        if response.inner.1 {
            let draft = self.translation_draft.take().unwrap();
            if let Some(s) = self
                .workspace
                .project_mut()
                .screenshots
                .iter_mut()
                .find(|s| s.id == draft.screen_id)
            {
                match draft.target {
                    FontTarget::Headline => s.text.headlines = draft.texts,
                    FontTarget::Subheadline => s.text.subheadlines = draft.texts,
                    FontTarget::Element(id) => {
                        if let Some(e) = s.elements.iter_mut().find(|e| e.id == id) {
                            e.texts = draft.texts;
                        }
                    }
                }
                self.changed(true);
            }
        }
        if response.inner.0 || response.inner.1 || response.should_close() {
            self.translation_draft = None;
        }
    }
    pub(super) fn receive_translations(&mut self, patches: Vec<services::TextPatch>) {
        if let Some(draft) = self.translation_draft.as_mut() {
            for patch in patches {
                if patch.screenshot_id != draft.screen_id {
                    continue;
                }
                let value = match &draft.target {
                    FontTarget::Headline => patch.headline,
                    FontTarget::Subheadline => patch.subheadline,
                    FontTarget::Element(id) => {
                        patch.elements.into_iter().find(|e| &e.0 == id).map(|e| e.1)
                    }
                };
                if let Some(value) = value {
                    draft.texts.insert(patch.language, value);
                }
            }
        }
    }
    fn ai_modal(&mut self, ctx: &egui::Context, titles: bool) {
        let response = modal(
            ctx,
            "ai-confirm-modal",
            if titles { 400. } else { 380. },
            |ui| {
                let p = Palette::get(ui);
                let color = if titles {
                    Color32::from_rgb(255, 165, 0)
                } else {
                    Color32::from_rgb(118, 75, 162)
                };
                title(
                    ui,
                    if titles {
                        "Generate Magical Titles"
                    } else {
                        "Translate All Text"
                    },
                    if titles {
                        "magical-titles-btn"
                    } else {
                        "translate-headline-btn"
                    },
                    color,
                );
                paragraph(
                    ui,
                    if titles {
                        "This will use AI to analyze your screenshots and generate marketing headlines and subheadlines for each screen."
                    } else {
                        "Translate headlines and subheadlines from one language to all other project languages."
                    },
                    14.,
                    p.muted,
                    true,
                );
                ui.add_space(16.);
                theme::label(
                    ui,
                    if titles {
                        "Generate titles in"
                    } else {
                        "Source Language"
                    },
                );
                let languages = self.workspace.project().project_languages.clone();
                language_select(
                    ui,
                    "ai-source-language",
                    &mut self.workspace.settings.source_language,
                    &languages,
                );
                ui.add_space(16.);
                let count = self
                    .workspace
                    .project()
                    .screenshots
                    .iter()
                    .map(|s| {
                        let lang = &self.workspace.settings.source_language;
                        usize::from(!localized(&s.text.headlines, lang).trim().is_empty())
                            + usize::from(!localized(&s.text.subheadlines, lang).trim().is_empty())
                    })
                    .sum::<usize>();
                section(ui, |ui| {
                    paragraph(
                        ui,
                        &if titles {
                            format!(
                                "Screenshots: {} · Provider: {}",
                                self.workspace.project().screenshots.len(),
                                providers()[&self.workspace.settings.provider].name
                            )
                        } else {
                            format!(
                                "Texts to translate: {count}\nTarget languages: {}\nProvider: {}",
                                self.workspace
                                    .project()
                                    .project_languages
                                    .len()
                                    .saturating_sub(1),
                                providers()[&self.workspace.settings.provider].name
                            )
                        },
                        13.,
                        p.muted,
                        false,
                    );
                });
                buttons(
                    ui,
                    if titles {
                        "Generate Titles"
                    } else {
                        "Translate"
                    },
                    color,
                )
            },
        );
        if response.inner.1 {
            let project = self.workspace.project().clone();
            let settings = self.workspace.settings.clone();
            let rev = self.revision;
            self.ai_running = true;
            self.job(
                ctx,
                if titles {
                    "Generating titles…"
                } else {
                    "Translating text…"
                },
                move || {
                    let patches = if titles {
                        services::generate_titles(&project, &settings)
                    } else {
                        services::translate(&project, &settings)
                    };
                    Ok(Event::Ai(project.id, rev, patches))
                },
            );
        }
        if response.inner.0 || response.inner.1 || response.should_close() {
            self.ai_confirm = None;
        }
    }
}

impl Studio {
    pub(super) fn dialogs(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        let modal_open = self.settings_open
            || self.about_open
            || self.languages_open
            || self.translations_open
            || self.export_choice_open
            || self.apply_style_open
            || self.delete_project
            || self.project_dialog.is_some()
            || self.translation_draft.is_some()
            || self.ai_confirm.is_some()
            || self.pending_import.is_some()
            || self.error;
        let key = egui::Id::unique("modal-backdrop-image");
        if modal_open && self.capture_backdrop {
            let texture = ctx.data(|d| d.get_temp::<TextureHandle>(key));
            if let Some(texture) = texture {
                self.backdrop_ready = true;
                egui::Area::new(egui::Id::unique("modal-blurred-backdrop"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(ctx.content_rect().min)
                    .interactable(false)
                    .show(ctx, |ui| {
                        let rect = ctx.content_rect();
                        ui.painter().image(
                            texture.id(),
                            rect,
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1., 1.)),
                            egui::Color32::WHITE,
                        );
                    });
            } else {
                if !self.backdrop_pending && self.preview_is_ready() {
                    self.backdrop_pending = true;
                    let ctx = ctx.clone();
                    let ppp = ctx.pixels_per_point();
                    ctx.clone().request_screenshot(move |image| {
                        let bytes: Vec<_> =
                            image.pixels.iter().flat_map(|p| p.to_array()).collect();
                        if let Some(image) = image::RgbaImage::from_raw(
                            image.width() as u32,
                            image.height() as u32,
                            bytes,
                        ) {
                            let blurred = image::imageops::blur(&image, 4. * ppp);
                            let texture = ctx.load_texture(
                                "modal-backdrop",
                                image_data(&blurred),
                                TextureOptions::LINEAR,
                            );
                            ctx.data_mut(|d| d.insert_temp(key, texture));
                            ctx.request_repaint();
                        }
                    });
                }
                ctx.request_repaint_after(Duration::from_millis(16));
                return;
            }
        } else if !modal_open {
            self.backdrop_pending = false;
            self.backdrop_ready = false;
            ctx.data_mut(|d| d.remove::<TextureHandle>(key));
        }
        self.show_dialogs(ctx, commands);
    }
    pub(super) fn apply_theme(&self, ctx: &egui::Context) {
        match self.workspace.settings.theme.as_str() {
            "light" => ctx.set_theme(egui::Theme::Light),
            "system" => ctx.set_theme(egui::ThemePreference::System),
            _ => ctx.set_theme(egui::Theme::Dark),
        }
    }
}
