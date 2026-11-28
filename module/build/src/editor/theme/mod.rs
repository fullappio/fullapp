use crate::studio::*;
use crate::core::model::*;
use crate::core::project_setting as setting;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::editor::tone::ff;
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

fn lucide(size: f32) -> egui::FontId { egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into())) }
fn bold(size: f32) -> egui::FontId { fullapp_ui::control::bold(size) }

pub const DEFAULT_SPACING: [(&str, &str); 5] = [("xs", "4.0"), ("sm", "8.0"), ("md", "16.0"), ("lg", "24.0"), ("xl", "32.0")];
pub const DEFAULT_RADII: [(&str, &str); 4] = [("sm", "8.0"), ("md", "16.0"), ("lg", "24.0"), ("full", "9999.0")];
pub const DEFAULT_SHADOWS: [(&str, &str, &str); 4] = [("sm", "1", "3"), ("md", "3", "6"), ("lg", "8", "15"), ("xl", "16", "25")];

pub fn token_rows(p: &Project, key: &setting::Rows) -> Vec<Vec<String>> {
    let rows = key.rows(p);
    if !rows.is_empty() { return rows; }
    if key.name() == setting::theme::SPACING.name() {
        DEFAULT_SPACING.iter().map(|(n, v)| vec![n.to_string(), v.to_string()]).collect()
    } else if key.name() == setting::theme::RADII.name() {
        DEFAULT_RADII.iter().map(|(n, v)| vec![n.to_string(), v.to_string()]).collect()
    } else if key.name() == setting::theme::SHADOWS.name() {
        DEFAULT_SHADOWS.iter().map(|(n, y, b)| vec![n.to_string(), y.to_string(), b.to_string()]).collect()
    } else {
        vec![]
    }
}

fn edit_table(p: &mut Project, ui: &mut Ui, key: &setting::Rows, columns: &[&str]) {
    let mut entries = key.rows(p);
    let before = entries.clone();
    let mut remove = None;
    let width = ((ui.available_width() - 28.0 - 8.0 * columns.len() as f32) / columns.len() as f32).max(28.0);
    ui.push_id(key.name(), |ui| {
        ui.horizontal(|ui| {
            for name in columns { ui.add_sized([width, 24.0], egui::Label::new(RichText::new(*name).size(11.0).color(color(ui, Role::TextMuted))).truncate()); }
        });
        for (i, row) in entries.iter_mut().enumerate() {
            row.resize(columns.len(), String::new());
            ui.push_id(i, |ui| ui.horizontal(|ui| {
                for cell in row { ui.add_sized([width, 26.0], egui::TextEdit::singleline(cell)); }
                if ui.small_button("×").clicked() { remove = Some(i); }
            }));
        }
    });
    if let Some(i) = remove { entries.remove(i); }
    if ui.small_button(t!("build-data-add")).clicked() { entries.push(vec![String::new(); columns.len()]); }
    if entries != before { key.set_rows(p, &entries); }
}

fn fold_section(ui: &mut Ui, id: &str, title: &str, count: Option<usize>, icons: &[(char, &str, bool)], default_open: bool, rule: bool) -> (bool, Option<usize>) {
    let key = ui.make_persistent_id(("theme-section", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(default_open));
    let mut clicked = None;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), egui::Sense::click());
    if rule { ui.painter().line_segment([rect.left_top() + vec2(-12.0, 0.5), rect.right_top() + vec2(12.0, 0.5)], Stroke::new(1.0, color(ui, Role::FormRule))); }
    let galley = ui.painter().layout_no_wrap(title.to_string(), fullapp_ui::control::semibold(13.0), color(ui, Role::Text));
    let width = galley.size().x;
    ui.painter().galley(egui::pos2(rect.left() + 4.0, rect.center().y + 0.5 - galley.size().y / 2.0), galley, color(ui, Role::Text));
    if let Some(count) = count {
        ui.painter().text(egui::pos2(rect.left() + 12.0 + width, rect.center().y + 0.5), egui::Align2::LEFT_CENTER, count.to_string(), egui::FontId::proportional(13.0), color(ui, Role::TextMuted));
    }
    let chevron = egui::pos2(rect.right() - 11.0, rect.center().y);
    let open_chevron = if icons.is_empty() && count.is_some() && !open { LUCIDE_CHEVRON_RIGHT } else if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT };
    ui.painter().text(chevron, egui::Align2::CENTER_CENTER, open_chevron.to_string(), lucide(15.0), color(ui, Role::TextMuted));
    let now = ui.input(|i| i.time);
    let mut x = rect.right() - 41.5;
    for (i, (glyph, tip, accent)) in icons.iter().enumerate().rev() {
        let r = egui::Rect::from_center_size(egui::pos2(x, rect.center().y), vec2(32.0, 30.0));
        let hit = ui.interact(r, key.with(i), egui::Sense::click());
        let hover_key = key.with(("hover-at", i));
        let active_key = key.with(("active", i));
        let hover_start = if hit.hovered() {
            let t = ui.data(|d| d.get_temp::<f64>(hover_key)).unwrap_or(now);
            ui.data_mut(|d| d.insert_temp(hover_key, t));
            Some(t)
        } else {
            ui.data_mut(|d| d.remove::<f64>(hover_key));
            None
        };
        if hit.clicked() { ui.data_mut(|d| d.insert_temp(active_key, true)); clicked = Some(i); }
        if !hit.hovered() { ui.data_mut(|d| d.remove::<bool>(active_key)); }
        let active = ui.data(|d| d.get_temp::<bool>(active_key).unwrap_or(false));
        let long = hover_start.is_some_and(|t| now - t > 0.45);
        let well = active || long;
        if well { ui.painter().rect_filled(r, 8, color(ui, Role::FormHover)); }
        let ink = if *accent { color(ui, Role::AccentHover) } else if well { color(ui, Role::Text) } else { color(ui, Role::TextMuted) };
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), ink);
        if long { tooltip(ui, r.center(), tip); }
        x -= 32.0;
    }
    if response.clicked() && clicked.is_none() { open = !open; ui.data_mut(|d| d.insert_temp(key, open)); }
    (open, clicked)
}

fn tooltip(ui: &Ui, center: egui::Pos2, text: &str) {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), egui::FontId::proportional(12.0), Color32::PLACEHOLDER);
    let size = galley.size() + vec2(20.0, 14.0);
    let pos = egui::pos2(center.x - size.x / 2.0, center.y + 24.0);
    egui::Area::new(egui::Id::new(("theme-tip", text))).order(egui::Order::Tooltip).fixed_pos(pos).interactable(false).show(ui.ctx(), |ui| {
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter().rect(rect, 8, color(ui, Role::SurfacePanel), Stroke::new(1.0, color(ui, Role::FormTipEdge)), egui::StrokeKind::Inside);
        ui.painter().galley(egui::pos2(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0), galley, color(ui, Role::Text));
    });
}

fn group(ui: &mut Ui, id: &str, title: &str, colors: &[[u8; 4]], default_open: bool) -> bool {
    let key = ui.make_persistent_id(("theme-group", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(default_open));
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::click());
    ui.painter().text(rect.left_center() - vec2(4.5, 0.0), egui::Align2::CENTER_CENTER, if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(), lucide(12.0), color(ui, Role::TextMuted));
    ui.painter().text(rect.left_center() + vec2(4.0, 0.5), egui::Align2::LEFT_CENTER, title, fullapp_ui::control::semibold(12.0), color(ui, Role::Text));
    ui.painter().text(rect.right_center() - vec2(4.0, 0.0), egui::Align2::RIGHT_CENTER, colors.len().to_string(), egui::FontId::proportional(12.5), color(ui, Role::TextMuted));
    if !open {
        for (i, c) in colors.iter().rev().enumerate() {
            let center = rect.right_center() - vec2(24.0 + i as f32 * 9.0, 0.0);
            ui.painter().circle(center, 4.5, crate::render::c32(*c), Stroke::new(1.0, color(ui, Role::PanelCardFill)));
        }
    }
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(key, open)); }
    open
}

fn ellipsized(ui: &Ui, text: &str, font: &egui::FontId, width: f32) -> String {
    if ui.painter().layout_no_wrap(text.to_owned(), font.clone(), color(ui, Role::TextMuted)).size().x <= width { return text.to_owned(); }
    let mut cut = text.to_owned();
    while !cut.is_empty() {
        cut.pop();
        let shown = format!("{}...", cut.trim_end());
        if ui.painter().layout_no_wrap(shown.clone(), font.clone(), color(ui, Role::TextMuted)).size().x <= width { return shown; }
    }
    "...".into()
}

fn color_row(ui: &mut Ui, name: &mut String, editable: bool, rgba: &mut [u8; 4], removable: bool, sample: (u64, usize, bool)) -> bool {
    let mut remove = false;
    let full = ui.available_width();
    let field_w = 158.0_f32.min(full * 0.55);
    fullapp_ui::control::horizontal(ui, 36.0, |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let label_w = full - field_w - 7.0;
        if editable {
            ui.add_sized([label_w, 26.0], egui::TextEdit::singleline(name).frame(false).text_color(color(ui, Role::TextMuted)));
        } else {
            let (r, resp) = ui.allocate_exact_size(vec2(label_w, 28.0), egui::Sense::hover());
            let clip = ui.painter().with_clip_rect(r);
            let font = egui::FontId::proportional(13.0);
            let shown = ellipsized(ui, &ff(name), &font, label_w - 4.0);
            clip.text(r.left_center() + vec2(4.0, 0.0), egui::Align2::LEFT_CENTER, &shown, font, color(ui, Role::TextMuted));
            resp.on_hover_text(name.as_str());
        }
        let (rect, response) = ui.allocate_exact_size(vec2(field_w, 29.0), egui::Sense::click());
        ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), egui::StrokeKind::Inside);
        let swatch = egui::Rect::from_center_size(rect.left_center() + vec2(15.0, 0.0), vec2(16.0, 16.0));
        ui.painter().rect(swatch, 3, crate::render::c32(*rgba), Stroke::new(1.0, color(ui, Role::FormFieldEdge)), egui::StrokeKind::Inside);
        ui.painter().text(rect.left_center() + vec2(31.0, 0.0), egui::Align2::LEFT_CENTER, format!("#{:02X}{:02X}{:02X}", rgba[0], rgba[1], rgba[2]), egui::FontId::proportional(13.0), color(ui, Role::Text));
        ui.painter().text(rect.right_center() - vec2(9.0, 0.0), egui::Align2::RIGHT_CENTER, format!("{}%", (rgba[3] as f32 / 255.0 * 100.0).round()), egui::FontId::proportional(12.0), color(ui, Role::TextMuted));
        egui::Popup::menu(&response).show(|ui| {
            let mut c = crate::render::c32(*rgba);
            if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::OnlyBlend) { *rgba = c.to_srgba_unmultiplied(); }
            if let Some(value) = fullapp_platform::color_sampler::button(ui, sample, *rgba) { *rgba = value; }
        });
        if removable {
            let (r, x) = ui.allocate_exact_size(vec2(16.0, 28.0), egui::Sense::click());
            if x.hovered() || ui.rect_contains_pointer(ui.max_rect()) {
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide(11.0), color(ui, Role::TextMuted));
            }
            if x.on_hover_text(t!("build-theme-remove-colour")).clicked() { remove = true; }
        }
    });
    remove
}

fn link_row(ui: &mut Ui, glyph: char, title: &str, right: &str, external: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 6, color(ui, Role::SurfaceRaised)); }
    ui.painter().text(rect.left_center() + vec2(12.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), color(ui, Role::TextMuted));
    ui.painter().text(rect.left_center() + vec2(26.0, 0.0), egui::Align2::LEFT_CENTER, title, egui::FontId::proportional(13.5), color(ui, Role::Text));
    let arrow = if external { LUCIDE_EXTERNAL_LINK } else { LUCIDE_CHEVRON_RIGHT };
    ui.painter().text(rect.right_center() - vec2(10.0, 0.0), egui::Align2::CENTER_CENTER, arrow.to_string(), lucide(12.0), color(ui, Role::TextMuted));
    if !right.is_empty() {
        ui.painter().text(rect.right_center() - vec2(24.0, 0.0), egui::Align2::RIGHT_CENTER, right, egui::FontId::proportional(12.5), color(ui, Role::TextMuted));
    }
    response
}

fn flyout(ctx: &egui::Context, id: &str, anchor: egui::Rect, title: &str, width: f32, content: impl FnOnce(&mut Ui)) -> bool {
    let mut keep = true;
    let screen = ctx.content_rect();
    let pos = egui::pos2(anchor.right() + 10.0, anchor.top().min(screen.bottom() - 330.0).max(screen.top() + 40.0));
    egui::Area::new(egui::Id::new(("theme-flyout", id))).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::new().fill(color(ui, Role::SurfacePanel)).stroke(Stroke::new(1.0, color(ui, Role::PanelCardEdge))).corner_radius(10)
            .inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).font(bold(13.5)).color(color(ui, Role::Text)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (r, x) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::click());
                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide(12.0), color(ui, Role::TextMuted));
                        if x.clicked() { keep = false; }
                    });
                });
                ui.add_space(4.0);
                let r = ui.available_rect_before_wrap();
                ui.painter().line_segment([r.left_top() - vec2(14.0, 0.0), r.right_top() + vec2(14.0, 0.0)], Stroke::new(1.0, color(ui, Role::PanelCardEdge)));
                ui.add_space(10.0);
                content(ui);
            });
    });
    keep
}

fn setting_field(p: &mut Project, ui: &mut Ui, key: &setting::Key, label: &str, default: &str, width: f32) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(RichText::new(label).size(12.5).color(color(ui, Role::TextMuted)));
        let mut value = key.or(p, default);
        if ui.add_sized([width, 28.0], egui::TextEdit::singleline(&mut value).vertical_align(egui::Align::Center)).changed() { key.set(p, value); }
    });
}

fn theme_color_choice(p: &mut Project, ui: &mut Ui, key: &setting::Key, label: &str, default: &str, width: f32) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(RichText::new(label).size(12.5).color(color(ui, Role::TextMuted)));
        let mut value = key.or(p, default);
        let names: Vec<String> = p.theme.colors.iter().map(|c| c.name.clone()).collect();
        let swatch = p.theme.colors.iter().find(|c| c.name == value).map(|c| crate::render::c32(c.light));
        let shown = if value.is_empty() { ff("Unset") } else { ff(&value) };
        let response = fullapp_ui::control::glyph_select_box(ui, width, None, &format!("     {shown}"), value.is_empty());
        let sw = egui::Rect::from_center_size(response.rect.left_center() + vec2(14.0, 0.0), vec2(13.0, 13.0));
        ui.painter().rect(sw, 3, swatch.unwrap_or(Color32::TRANSPARENT), Stroke::new(1.0, color(ui, Role::PanelFieldEdge)), egui::StrokeKind::Inside);
        egui::Popup::menu(&response).show(|ui| {
            let unset = ff("Unset");
            ui.selectable_value(&mut value, String::new(), unset);
            for n in &names { ui.selectable_value(&mut value, n.clone(), ff(n)); }
        });
        if value != key.or(p, default) { key.set(p, value); }
    });
}

fn design_flyout(editor: &mut Editor, ctx: &egui::Context, which: &str, anchor: egui::Rect) -> bool {
    let p = editor.project.scope();
    match which {
        "Design library" => flyout(ctx, which, anchor, &t!("build-theme-design-library"), 230.0, |ui| {
            fullapp_ui::control::note(ui, &t!("build-theme-design-library-note"));
            ui.add_space(8.0);
            egui::Frame::new().fill(color(ui, Role::SurfaceRaised)).corner_radius(8).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| { ui.label(RichText::new(t!("build-theme-no-design-library")).size(12.5).color(color(ui, Role::TextMuted))); });
            });
        }),
        "Breakpoints" => flyout(ctx, which, anchor, &t!("build-theme-breakpoints"), 310.0, |ui| {
            fullapp_ui::control::note(ui, &t!("build-theme-breakpoints-note"));
            ui.add_space(8.0);
            let b = &mut p.theme.breakpoints;
            let mut values = [b.small, b.medium, b.large];
            for (i, (glyph, label)) in [('\u{e163}', t!("build-theme-mobile")), ('\u{e17e}', t!("build-theme-tablet")), ('\u{e1cd}', t!("build-theme-tablet-landscape"))].iter().enumerate() {
                fullapp_ui::control::horizontal(ui, 32.0, |ui| {
                    ui.label(RichText::new(glyph.to_string()).font(lucide(13.0)).color(color(ui, Role::TextMuted)));
                    ui.label(RichText::new(label.as_str()).size(13.5).color(color(ui, Role::Text)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(egui::DragValue::new(&mut values[i]).range(1.0..=99999.0).max_decimals(1).min_decimals(1));
                        ui.label(RichText::new(t!("build-theme-up-to")).size(12.5).color(color(ui, Role::TextMuted)));
                    });
                });
            }
            fullapp_ui::control::horizontal(ui, 28.0, |ui| {
                ui.label(RichText::new('\u{e11d}'.to_string()).font(lucide(13.0)).color(color(ui, Role::TextMuted)));
                ui.label(RichText::new(t!("build-theme-desktop")).size(13.5).color(color(ui, Role::Text)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new(t!("build-theme-everything-wider")).size(12.5).color(color(ui, Role::TextMuted))); });
            });
            *b = crate::export::responsive::Breakpoints { small: values[0], medium: values[1], large: values[2] }.normalized();
        }),
        "Loading indicator" => flyout(ctx, which, anchor, &t!("build-theme-loading-indicator"), 230.0, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(107.0);
                    ui.label(RichText::new(t!("build-theme-indicator-type")).size(12.5).color(color(ui, Role::TextMuted)));
                    let mut kind = setting::assets::LOADING_INDICATOR.get(p);
                    egui::ComboBox::from_id_salt("loading-indicator-type").width(100.0).selected_text(ff(&kind)).show_ui(ui, |ui| {
                        for option in ["Circular", "Linear", "Three Bounce", "Fading Circle", "Pulse", "Wave"] { ui.selectable_value(&mut kind, option.to_string(), ff(option)); }
                    });
                    if kind != setting::assets::LOADING_INDICATOR.str(p) { setting::assets::LOADING_INDICATOR.set(p, kind); }
                });
                theme_color_choice(p, ui, &setting::assets::LOADING_THEME_COLOR, &t!("build-theme-color"), "Primary", 107.0);
            });
            ui.add_space(6.0);
            setting_field(p, ui, &setting::assets::LOADING_SIZE, &t!("build-theme-size-diameter"), "50.0", 107.0);
            ui.add_space(6.0);
            ui.label(RichText::new(t!("build-theme-preview")).size(12.5).color(color(ui, Role::TextMuted)));
            crate::setting::visual::loading_preview(p, ui);
        }),
        "Scrollbar" => flyout(ctx, which, anchor, &t!("build-theme-scrollbar"), 230.0, |ui| {
            for row in [[(setting::theme::SCROLLBAR_THUMB, t!("build-theme-thumb-color")), (setting::theme::SCROLLBAR_THICKNESS, t!("build-theme-thickness"))],
                        [(setting::theme::SCROLLBAR_RADIUS, t!("build-theme-border-radius")), (setting::theme::SCROLLBAR_MIN_THUMB, t!("build-theme-min-thumb-length"))],
                        [(setting::theme::SCROLLBAR_MAIN_MARGIN, t!("build-theme-main-axis-margin")), (setting::theme::SCROLLBAR_CROSS_MARGIN, t!("build-theme-cross-axis-margin"))]] {
                ui.horizontal_top(|ui| {
                    for (key, label) in row {
                        if key.name().ends_with("thumb") { theme_color_choice(p, ui, &key, &label, "", 107.0); } else { setting_field(p, ui, &key, &label, "", 107.0); }
                    }
                });
                ui.add_space(4.0);
            }
            for (key, label) in [(setting::theme::SCROLLBAR_ALWAYS, t!("build-theme-thumb-always-visible")), (setting::theme::SCROLLBAR_HORIZONTAL, t!("build-theme-horizontal-scrollbar")), (setting::theme::SCROLLBAR_INTERACTIVE, t!("build-theme-interactive"))] {
                fullapp_ui::control::horizontal(ui, 24.0, |ui| {
                    ui.label(RichText::new(label.as_str()).size(12.5).color(color(ui, Role::Text)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut on = key.on(p);
                        if fullapp_ui::control::toggle(ui, &mut on, &label).changed() { key.set(p, on); }
                    });
                });
            }
        }),
        "Pull to refresh" => flyout(ctx, which, anchor, &t!("build-theme-pull-to-refresh"), 230.0, |ui| {
            ui.horizontal_top(|ui| {
                theme_color_choice(p, ui, &setting::theme::REFRESH_COLOR, &t!("build-theme-color"), "", 107.0);
                theme_color_choice(p, ui, &setting::theme::REFRESH_BACKGROUND, &t!("build-theme-background-color"), "", 107.0);
            });
            ui.add_space(6.0);
            setting_field(p, ui, &setting::theme::REFRESH_STROKE, &t!("build-theme-stroke-width"), "", 107.0);
        }),
        "Date & time picker" => flyout(ctx, which, anchor, &t!("build-theme-date-time-picker"), 230.0, |ui| {
            fullapp_ui::control::horizontal(ui, 24.0, |ui| {
                ui.label(RichText::new(t!("build-theme-legacy-date-picker")).size(12.5).color(color(ui, Role::Text)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut on = setting::theme::LEGACY_DATE_PICKER.on(p);
                    if fullapp_ui::control::toggle(ui, &mut on, &t!("build-theme-legacy-date-picker")).changed() { setting::theme::LEGACY_DATE_PICKER.set(p, on); }
                });
            });
        }),
        _ => flyout(ctx, which, anchor, &t!("build-theme-material-theme"), 180.0, |ui| {
            fullapp_ui::control::horizontal(ui, 24.0, |ui| {
                ui.label(RichText::new(t!("build-theme-material3")).size(12.5).color(color(ui, Role::Text)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut on = setting::theme::MATERIAL3.on(p);
                    if fullapp_ui::control::toggle(ui, &mut on, &t!("build-theme-material3")).changed() { setting::theme::MATERIAL3.set(p, on); }
                });
            });
        }),
    }
}

pub fn panel(schema: &mut SchemaUi, canvas: &mut CanvasView, editor: &mut Editor, ui: &mut Ui) {
    let project_id = editor.project.initial_page;
    ui.label(RichText::new(t!("build-theme-theme")).font(fullapp_ui::control::semibold(14.0)).color(color(ui, Role::Text)));
    ui.add_space(13.0);
    let search = ui.add_sized([ui.available_width(), 33.0], egui::TextEdit::singleline(&mut schema.theme_search).hint_text(t!("build-theme-search-theme"))
        .background_color(Color32::TRANSPARENT).vertical_align(egui::Align::Center).margin(egui::Margin { left: 40, right: 8, top: 0, bottom: 0 }));
    ui.painter().text(search.rect.left_center() + vec2(22.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e151}'.to_string(), lucide(24.0), color(ui, Role::TextMuted));
    ui.painter().rect_stroke(search.rect, 8, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), egui::StrokeKind::Inside);
    ui.add_space(2.0);
    let (start_rect, start) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), egui::Sense::click());
    ui.painter().rect(start_rect, 6, if start.hovered() { color(ui, Role::FormHover) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), egui::StrokeKind::Inside);
    ui.painter().text(start_rect.left_center() + vec2(17.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e412}'.to_string(), lucide(15.0), color(ui, Role::AccentHover));
    ui.painter().text(start_rect.left_center() + vec2(33.0, 0.0), egui::Align2::LEFT_CENTER, t!("build-theme-start-from"), egui::FontId::proportional(13.2), color(ui, Role::Text));
    ui.painter().text(start_rect.right_center() - vec2(17.5, 0.0), egui::Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), lucide(14.0), color(ui, Role::TextMuted));
    let start_open_id = egui::Id::new("theme-start-open");
    let mut start_open = ui.data(|d| d.get_temp::<bool>(start_open_id).unwrap_or(false));
    if start.clicked() { start_open = !start_open; ui.data_mut(|d| d.insert_temp(start_open_id, start_open)); }
    let mut action: Option<&'static str> = None;
    let query = schema.theme_search.trim().to_lowercase();
    ui.add_space(2.0);
    let open_flyout_id = egui::Id::new("theme-design-flyout");
    let mut flyout_state: Option<(String, egui::Rect)> = ui.data(|d| d.get_temp(open_flyout_id));
    let rows_width = ui.available_width();
    egui::ScrollArea::vertical().id_salt("theme_panel").auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
        ui.set_width(rows_width);
        ui.spacing_mut().item_spacing.y = 0.0;
        let fonts_title = t!("build-theme-fonts");
        if matches(&query, &format!("Fonts Primary Secondary {fonts_title} {} {}", ff("Primary"), ff("Secondary"))) {
            let (open, _) = fold_section(ui, "fonts", &fonts_title, None, &[], true, true);
            if open {
                font(ui, &ff("Primary"), &mut *editor.project.part(|p| &mut p.theme.heading_font));
                font(ui, &ff("Secondary"), &mut *editor.project.part(|p| &mut p.theme.body_font));
                ui.add_space(9.0);
            }
        }
        let colors_title = t!("build-theme-colors");
        if matches(&query, &format!("Colors Brand Text surfaces Accents Status Custom Dark mode {}", colors_title.to_lowercase()))
            || editor.project.theme.colors.iter().any(|c| c.name.to_lowercase().contains(&query)) {
            let mode_tip = if schema.theme_dark { t!("build-theme-editing-dark") } else { t!("build-theme-editing-light") };
            let add_tip = t!("build-theme-add-color");
            let (open, icon) = fold_section(ui, "colors", &colors_title, None, &[('\u{e178}', mode_tip.as_str(), schema.theme_dark), ('\u{e13d}', add_tip.as_str(), false)], schema.theme_tab == 0, true);
            match icon {
                Some(0) => { schema.theme_dark = !schema.theme_dark; canvas.dark = schema.theme_dark; }
                Some(_) => {
                    let n = editor.project.theme.colors.len().saturating_sub(15);
                    editor.project.scope().theme.colors.push(ThemeColor { name: format!("Custom Color {n}"), light: [0x85, 0x2C, 0xB0, 255], dark: [0x85, 0x2C, 0xB0, 255] });
                }
                None => {}
            }
            if open {
                fullapp_ui::control::horizontal(ui, 32.0, |ui| {
                    ui.add_space(4.0);
                    ui.label(RichText::new(t!("build-theme-dark-mode")).size(13.0).color(color(ui, Role::TextMuted)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(4.0);
                        fullapp_ui::control::toggle(ui, &mut *editor.project.part(|p| &mut p.theme.dark_mode_supported), &t!("build-theme-dark-mode"));
                    });
                });
                let dark = schema.theme_dark;
                ui.add_space(1.0);
                let count = editor.project.theme.colors.len();
                for (name, title, start, end, default_open) in [("Brand", t!("build-theme-brand"), 0, 4, true), ("Text & surfaces", t!("build-theme-text-surfaces"), 4, 8, true), ("Accents", t!("build-theme-accents"), 8, 12, false), ("Status", t!("build-theme-status"), 12, 16, false), ("Custom", t!("build-theme-custom"), 16, count, true)] {
                    let end = end.min(count);
                    let start = start.min(end);
                    let colors: Vec<[u8; 4]> = editor.project.theme.colors[start..end].iter().map(|c| if dark { c.dark } else { c.light }).collect();
                    if !group(ui, name, &title, &colors, default_open || !query.is_empty()) { continue; }
                    let mut remove = None;
                    for i in start..end {
                        let c = &mut editor.project.scope().theme.colors[i];
                        if !query.is_empty() && !c.name.to_lowercase().contains(&query) && !name.to_lowercase().contains(&query) && !title.to_lowercase().contains(&query) { continue; }
                        let rgba = if dark { &mut c.dark } else { &mut c.light };
                        let removed = ui.push_id(i, |ui| color_row(ui, &mut c.name, i >= 16, rgba, i >= 16, (project_id, i, dark))).inner;
                        if removed { remove = Some(i); }
                    }
                    if let Some(i) = remove { editor.project.scope().theme.colors.remove(i); }
                }
                ui.add_space(9.0);
            }
        }
        let typography_title = t!("build-theme-typography");
        if matches(&query, &format!("Typography {}", typography_title.to_lowercase())) || editor.project.theme.styles.iter().any(|s| s.name.to_lowercase().contains(&query)) {
            let (device_tip, responsive_tip) = (t!("build-theme-device"), t!("build-theme-responsive-typography"));
            let (open, icon) = fold_section(ui, "typography", &typography_title, None, &[('\u{e163}', device_tip.as_str(), false), ('\u{e1d6}', responsive_tip.as_str(), true)], true, true);
            if icon.is_some() { editor.toast(t!("build-theme-responsive-typography-paid")); }
            if open {
                let heading = editor.project.theme.heading_font.clone();
                let body = editor.project.theme.body_font.clone();
                for (i, style) in editor.project.scope().theme.styles.iter_mut().enumerate() {
                    if !query.is_empty() && !matches(&query, &format!("Typography {}", typography_title.to_lowercase())) && !style.name.to_lowercase().contains(&query) { continue; }
                    let key = ui.make_persistent_id(("typography-style", i));
                    let mut style_open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(false));
                    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::click());
                    ui.painter().text(rect.left_center() - vec2(4.5, 0.0), egui::Align2::CENTER_CENTER, if style_open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(), lucide(12.0), color(ui, Role::TextMuted));
                    ui.painter().text(rect.left_center() + vec2(3.0, 0.0), egui::Align2::LEFT_CENTER, ff(&style.name),
                        if style.bold { fullapp_ui::control::semibold(12.0) } else { egui::FontId::proportional(13.0) }, color(ui, Role::Text));
                    let family = if style.heading_font { &heading } else { &body };
                    ui.painter().text(rect.right_center() - vec2(4.0, 0.0), egui::Align2::RIGHT_CENTER, format!("{family} · {}", style.size.round()), egui::FontId::proportional(12.0), color(ui, Role::TextMuted));
                    if response.clicked() { style_open = !style_open; ui.data_mut(|d| d.insert_temp(key, style_open)); }
                    if style_open {
                        ui.push_id(i, |ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                ui.add_space(14.0);
                                ui.label(RichText::new(t!("build-theme-size")).size(12.5).color(color(ui, Role::TextMuted)));
                                ui.add(egui::DragValue::new(&mut style.size).range(8.0..=96.0).suffix(" px"));
                                ui.checkbox(&mut style.bold, t!("build-theme-bold"));
                                ui.checkbox(&mut style.heading_font, t!("build-theme-primary-font"));
                            });
                            ui.add_space(4.0);
                        });
                    }
                }
                ui.add_space(4.0);
                let icons = setting::theme::ICONS.rows(&editor.project).len();
                let fonts = setting::theme::CUSTOM_FONTS.rows(&editor.project).len();
                let fonts_open = ui.make_persistent_id("theme-custom-fonts");
                if link_row(ui, '\u{e198}', &t!("build-theme-custom-fonts"), &fonts.to_string(), false).clicked() { ui.data_mut(|d| { let v = d.get_temp::<bool>(fonts_open).unwrap_or(false); d.insert_temp(fonts_open, !v); }); }
                if ui.data(|d| d.get_temp::<bool>(fonts_open).unwrap_or(false)) {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    edit_table(editor.project.scope(), ui, &setting::theme::CUSTOM_FONTS, &[t!("build-theme-family").as_str(), t!("build-theme-file").as_str()]);
                    ui.spacing_mut().item_spacing.y = 0.0;
                }
                let icons_open = ui.make_persistent_id("theme-custom-icons");
                if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new("theme-open-custom-icons"))).unwrap_or(false) { ui.data_mut(|d| d.insert_temp(icons_open, true)); }
                if link_row(ui, '\u{e2ad}', &t!("build-theme-custom-icons"), &icons.to_string(), false).clicked() { ui.data_mut(|d| { let v = d.get_temp::<bool>(icons_open).unwrap_or(false); d.insert_temp(icons_open, !v); }); }
                if ui.data(|d| d.get_temp::<bool>(icons_open).unwrap_or(false)) {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    edit_table(editor.project.scope(), ui, &setting::theme::ICONS, &[t!("build-theme-name").as_str(), t!("build-theme-font-family").as_str(), t!("build-theme-code-point").as_str()]);
                    ui.spacing_mut().item_spacing.y = 0.0;
                }
                ui.add_space(6.0);
            }
        }
        for (label, title, key) in [("Spacing", t!("build-theme-spacing"), setting::theme::SPACING), ("Corner radius", t!("build-theme-corner-radius"), setting::theme::RADII)] {
            if !matches(&query, &format!("{label} {}", title.to_lowercase())) { continue; }
            let rows = token_rows(&editor.project, &key);
            let (open, _) = fold_section(ui, key.name(), &title, Some(rows.len()), &[], false, true);
            if open {
                let mut next = rows.clone();
                for (i, row) in next.iter_mut().enumerate() {
                    row.resize(2, String::new());
                    fullapp_ui::control::horizontal(ui, 34.0, |ui| {
                        ui.add_space(4.0);
                        ui.add_sized([ui.available_width() - 132.0, 26.0], egui::TextEdit::singleline(&mut row[0]).frame(false).text_color(color(ui, Role::TextMuted)).id_salt((key.name(), i, 0)));
                        ui.add_sized([126.0, 28.0], egui::TextEdit::singleline(&mut row[1]).vertical_align(egui::Align::Center).id_salt((key.name(), i, 1)));
                    });
                }
                if next != rows { key.set_rows(editor.project.scope(), &next); }
                ui.add_space(8.0);
            }
        }
        let shadows_title = t!("build-theme-shadows");
        if matches(&query, &format!("Shadows {}", shadows_title.to_lowercase())) {
            let rows = token_rows(&editor.project, &setting::theme::SHADOWS);
            let (open, _) = fold_section(ui, setting::theme::SHADOWS.name(), &shadows_title, Some(rows.len()), &[], false, true);
            if open {
                for row in &rows {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::hover());
                    ui.painter().text(rect.left_center() + vec2(4.0, 0.0), egui::Align2::CENTER_CENTER, LUCIDE_CHEVRON_RIGHT.to_string(), lucide(11.0), color(ui, Role::TextMuted));
                    ui.painter().text(rect.left_center() + vec2(14.0, 0.0), egui::Align2::LEFT_CENTER, row.first().map(String::as_str).unwrap_or(""), egui::FontId::proportional(13.0), color(ui, Role::Text));
                    let y = row.get(1).cloned().unwrap_or_default();
                    let blur = row.get(2).cloned().unwrap_or_default();
                    let shadow = t!("build-theme-shadow-values", y = y, blur = blur);
                    ui.painter().text(rect.right_center() - vec2(4.0, 0.0), egui::Align2::RIGHT_CENTER, shadow, egui::FontId::proportional(12.0), color(ui, Role::TextMuted));
                }
                ui.spacing_mut().item_spacing.y = 4.0;
                egui::CollapsingHeader::new(RichText::new(t!("build-theme-edit-shadows")).size(12.0).color(color(ui, Role::TextMuted))).id_salt("edit-shadows").show(ui, |ui| {
                    if setting::theme::SHADOWS.rows(&editor.project).is_empty() { setting::theme::SHADOWS.set_rows(editor.project.scope(), &rows); }
                    edit_table(editor.project.scope(), ui, &setting::theme::SHADOWS, &[t!("build-theme-name").as_str(), "Y", t!("build-theme-blur").as_str()]);
                });
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(6.0);
            }
        }
        let widgets_title = t!("build-theme-theme-widgets");
        if matches(&query, &format!("Theme widgets Widget Themes Button Card Text Field {}", widgets_title.to_lowercase())) || editor.project.theme.widgets.iter().any(|s| s.name.to_lowercase().contains(&query)) {
            let add_tip = t!("build-theme-add-theme-widget");
            let (open, icon) = fold_section(ui, "theme-widgets", &widgets_title, Some(editor.project.theme.widgets.len()), &[('\u{e13d}', add_tip.as_str(), false)], false, true);
            if icon.is_some() || open {
                ui.spacing_mut().item_spacing.y = 4.0;
                crate::editor::theme::widgets::panel(schema, editor, ui);
                ui.spacing_mut().item_spacing.y = 0.0;
            }
        }
        if matches(&query, &format!("Design system & app theme Breakpoints responsive Loading indicator Scrollbar Pull to refresh Date time picker Material Design library Figma Design Tokens Dimensions {}", t!("build-theme-design-system").to_lowercase())) {
            let (open, _) = fold_section(ui, "design-system", &t!("build-theme-design-system"), None, &[], !query.is_empty(), true);
            if open {
                let b = editor.project.theme.breakpoints.normalized();
                let rows: [(char, &str, String, bool); 8] = [
                    ('\u{e100}', "Design library", t!("build-data-none"), false),
                    ('\u{e102}', "Connect Figma", String::new(), true),
                    ('\u{e11d}', "Breakpoints", format!("{} · {} · {}", b.small.round(), b.medium.round(), b.large.round()), false),
                    ('\u{e109}', "Loading indicator", String::new(), false),
                    ('\u{e0eb}', "Scrollbar", String::new(), false),
                    ('\u{e144}', "Pull to refresh", String::new(), false),
                    ('\u{e043}', "Date & time picker", String::new(), false),
                    ('\u{e1dd}', "Material theme", String::new(), false),
                ];
                for (glyph, title, right, external) in rows {
                    let response = link_row(ui, glyph, &row_title(title), &right, external);
                    if response.clicked() {
                        if external { ui.ctx().open_url(egui::OpenUrl::new_tab("https://docs.flutterflow.io/")); }
                        else if flyout_state.as_ref().is_some_and(|(n, _)| n == title) { flyout_state = None; }
                        else { flyout_state = Some((title.to_string(), response.rect)); }
                    }
                }
                ui.spacing_mut().item_spacing.y = 4.0;
                let tokens = ff("Design Tokens");
                egui::CollapsingHeader::new(RichText::new(tokens).size(12.5)).id_salt("design-tokens").show(ui, |ui| {
                    crate::editor::data::variable_sources::variables_editor(ui, &ff("Design Tokens"), &mut *editor.project.part(|p| &mut p.design_tokens), false);
                });
                egui::CollapsingHeader::new(RichText::new(t!("build-theme-dimensions")).size(12.5)).id_salt("theme-dimensions").show(ui, |ui| {
                    edit_table(editor.project.scope(), ui, &setting::theme::DIMENSIONS, &[t!("build-theme-name").as_str(), t!("build-data-value").as_str()]);
                });
                egui::CollapsingHeader::new(RichText::new(t!("build-theme-widget-defaults")).size(12.5)).id_salt("widget-defaults").show(ui, |ui| widget_defaults(editor, ui));
                ui.spacing_mut().item_spacing.y = 0.0;
            }
        }
    });
    let panel_right = ui.min_rect().right() + 12.0;
    if let Some((which, rect)) = flyout_state.clone() {
        let anchor = egui::Rect::from_min_max(egui::pos2(rect.left(), rect.top()), egui::pos2(panel_right, rect.bottom()));
        if !design_flyout(editor, &ui.ctx().clone(), &which, anchor) { flyout_state = None; }
    }
    ui.data_mut(|d| match flyout_state { Some(v) => d.insert_temp(open_flyout_id, v), None => d.remove::<(String, egui::Rect)>(open_flyout_id) });
    if start_open {
        let menu_rect = egui::Rect::from_min_size(egui::pos2(start_rect.left(), start_rect.bottom() + 4.0), egui::vec2(start_rect.width(), 107.0));
        egui::Area::new(egui::Id::new("theme-start-menu")).order(egui::Order::Foreground).fixed_pos(menu_rect.min).show(ui.ctx(), |ui| {
            egui::Frame::new().fill(color(ui, Role::SurfacePanel)).stroke(Stroke::new(1.0, color(ui, Role::PanelCardEdge))).corner_radius(8)
                .inner_margin(egui::Margin { left: 0, right: 0, top: 4, bottom: 2 }).show(ui, |ui| {
                    ui.set_width(menu_rect.width());
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (glyph, label, shown) in [('\u{e59f}', "Explore theme presets", t!("build-theme-explore-presets")), ('\u{e1dd}', "Import from Coolors", t!("build-theme-import-coolors")), ('\u{e0f6}', "Extract from image", t!("build-theme-extract-from-image"))] {
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 33.0), egui::Sense::click());
                        if response.hovered() { ui.painter().rect_filled(rect, 6, color(ui, Role::FormHover)); }
                        ui.painter().text(egui::pos2(rect.left() + 19.5, rect.center().y), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(16.0), color(ui, Role::TextMuted));
                        ui.painter().text(egui::pos2(rect.left() + 38.0, rect.center().y), egui::Align2::LEFT_CENTER, shown, egui::FontId::proportional(13.0), color(ui, Role::Text));
                        if response.clicked() { action = Some(label); }
                    }
                });
        });
        let pointer = ui.input(|i| i.pointer.interact_pos());
        if ui.input(|i| i.pointer.any_click()) && pointer.is_some_and(|p| !menu_rect.contains(p) && !start_rect.contains(p)) { start_open = false; }
        if action.is_some() { start_open = false; }
        ui.data_mut(|d| d.insert_temp(start_open_id, start_open));
    }
    match action {
        Some("Explore theme presets") => crate::editor::theme::presets::open_preview(ui.ctx(), &editor.project.theme, project_id, 1),
        Some("Import from Coolors") => crate::editor::theme::presets::open_coolors(ui.ctx()),
        Some(_) => crate::editor::theme::presets::extract_from_image(editor, ui.ctx()),
        None => {}
    }
    crate::editor::theme::presets::dialogs(editor, &ui.ctx().clone());
}

fn widget_defaults(editor: &mut Editor, ui: &mut Ui) {
    ui.label(RichText::new(t!("build-theme-widget-defaults-help")).size(11.0).color(color(ui, Role::TextMuted)));
    for kind in [Kind::Button, Kind::TextField, Kind::Card, Kind::Container] {
        egui::CollapsingHeader::new(ff(kind.label())).id_salt(("widget-default", kind.label())).show(ui, |ui| {
            let key = setting::theme::widget_radius(kind.label());
            let saved = key.or(&editor.project, "8");
            let mut radius = saved.parse::<f32>().unwrap_or(8.0);
            ui.horizontal(|ui| {
                ui.label(t!("build-theme-border-radius-setting"));
                if ui.add(egui::DragValue::new(&mut radius).range(0.0..=100.0)).changed() { key.set(editor.project.scope(), radius.to_string()); }
            });
            let key = setting::theme::widget_background(kind.label());
            let mut color = key.or(&editor.project, "Primary");
            egui::ComboBox::from_id_salt(key.name()).selected_text(ff(&color)).width(160.0).show_ui(ui, |ui| {
                for c in &editor.project.theme.colors { ui.selectable_value(&mut color, c.name.clone(), ff(&c.name)); }
            });
            if color != key.or(&editor.project, "Primary") { key.set(editor.project.scope(), color); }
        });
    }
}

pub fn editor(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    crate::editor::theme::widgets::editor(schema, editor, ctx);
}

fn row_title(title: &str) -> String {
    match title {
        "Design library" => t!("build-theme-design-library"),
        "Connect Figma" => t!("build-theme-connect-figma"),
        "Breakpoints" => t!("build-theme-breakpoints"),
        "Loading indicator" => t!("build-theme-loading-indicator"),
        "Scrollbar" => t!("build-theme-scrollbar"),
        "Pull to refresh" => t!("build-theme-pull-to-refresh"),
        "Date & time picker" => t!("build-theme-date-time-picker"),
        "Material theme" => t!("build-theme-material-theme"),
        other => other.to_string(),
    }
}

fn matches(query: &str, text: &str) -> bool {
    query.is_empty() || text.to_lowercase().contains(query)
}

fn font(ui: &mut Ui, label: &str, value: &mut String) {
    let full = ui.available_width();
    fullapp_ui::control::horizontal(ui, 36.0, |ui| {
        ui.add_space(4.0);
        let (r, _) = ui.allocate_exact_size(vec2(full - 173.0, 28.0), egui::Sense::hover());
        ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), color(ui, Role::TextMuted));
        let response = fullapp_ui::control::font_box(ui, 158.0, value.as_str());
        egui::Popup::menu(&response).show(|ui| {
            for name in crate::editor::left::FONTS { ui.selectable_value(value, name.to_string(), *name); }
        });
    });
}

pub fn apply_widget_defaults(project: &Project, node: &mut Node) {
    if let Some(radius) = setting::theme::widget_radius(node.kind.label()).raw(project).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()) {
        *node.props.radius_mut() = radius.clamp(0.0, 100.0);
    }
    if let Some(color) = setting::theme::widget_background(node.kind.label()).raw(project) {
        *node.props.fill_mut() = ColorRef::theme(color);
    }
}

pub mod presets;
pub mod widgets;
