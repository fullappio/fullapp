//! The Theme panel as the original's captures (evidence/original-screens20261113/theme): "Theme",
//! "Search theme", "Start from...", Fonts, Colors (Dark mode, Brand, Text & surfaces, Accents,
//! Status, Custom), Typography, Custom fonts, Custom icons, Spacing, Corner radius, Shadows, Theme
//! widgets and "Design system & app theme" with its flyouts (Design library, Connect Figma,
//! Breakpoints, Loading indicator, Scrollbar, Pull to refresh, Date & time picker, Material
//! theme). Strings: "Custom fonts" 0x3de5ba0, "Custom icons" 0x3f820e0, "Theme widgets" 0x3f8f270,
//! "Design system & app theme" 0x40dd010, "Responsive typography." 0x417feb0, "Start from"
//! 0x4296da0, "Explore theme presets" 0x3e81b10, "Import from Coolors" 0x41b95a0.
use crate::studio::*;
use crate::core::model::*;
use crate::core::project_setting as setting;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

fn lucide(size: f32) -> egui::FontId { egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into())) }
fn bold(size: f32) -> egui::FontId { fullapp_ui::control::bold(size) }

/// Defaults the original shows for a new project (Spacing xs–xl, Corner radius sm–full,
/// Shadows sm–xl as y offset and blur).
pub const DEFAULT_SPACING: [(&str, &str); 5] = [("xs", "4.0"), ("sm", "8.0"), ("md", "16.0"), ("lg", "24.0"), ("xl", "32.0")];
pub const DEFAULT_RADII: [(&str, &str); 4] = [("sm", "8.0"), ("md", "16.0"), ("lg", "24.0"), ("full", "9999.0")];
pub const DEFAULT_SHADOWS: [(&str, &str, &str); 4] = [("sm", "1", "3"), ("md", "3", "6"), ("lg", "8", "15"), ("xl", "16", "25")];

/// Saved token rows, or the original's defaults when the project has none yet.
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
            for name in columns { ui.add_sized([width, 24.0], egui::Label::new(RichText::new(*name).size(11.0).color(MUTED)).truncate()); }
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
    if ui.small_button("+ Add").clicked() { entries.push(vec![String::new(); columns.len()]); }
    if entries != before { key.set_rows(p, &entries); }
}

/// A section head: bold title, an optional muted count, glyph buttons and a chevron, all in a
/// 40-high row with a rule above (Fonts, Colors, Typography, Spacing…).
fn section(ui: &mut Ui, id: &str, title: &str, count: Option<usize>, icons: &[(char, &str, bool)], default_open: bool, rule: bool) -> (bool, Option<usize>) {
    let key = ui.make_persistent_id(("theme-section", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(default_open));
    let mut clicked = None;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), egui::Sense::click());
    if rule { ui.painter().line_segment([rect.left_top() + vec2(-12.0, 0.5), rect.right_top() + vec2(12.0, 0.5)], Stroke::new(1.0, fullapp_ui::control::RULE)); }
    let galley = ui.painter().layout_no_wrap(title.to_string(), fullapp_ui::control::semibold(13.0), TEXT);
    let width = galley.size().x;
    ui.painter().galley(egui::pos2(rect.left() + 4.0, rect.center().y + 0.5 - galley.size().y / 2.0), galley, TEXT);
    if let Some(count) = count {
        ui.painter().text(egui::pos2(rect.left() + 12.0 + width, rect.center().y + 0.5), egui::Align2::LEFT_CENTER, count.to_string(), egui::FontId::proportional(13.0), MUTED);
    }
    let chevron = egui::pos2(rect.right() - 11.0, rect.center().y);
    let open_chevron = if icons.is_empty() && count.is_some() && !open { LUCIDE_CHEVRON_RIGHT } else if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT };
    ui.painter().text(chevron, egui::Align2::CENTER_CENTER, open_chevron.to_string(), lucide(15.0), MUTED);
    let now = ui.input(|i| i.time);
    let mut x = rect.right() - 41.5;
    for (i, (glyph, tip, accent)) in icons.iter().enumerate().rev() {
        let r = egui::Rect::from_center_size(egui::pos2(x, rect.center().y), vec2(32.0, 30.0));
        let hit = ui.interact(r, key.with(i), egui::Sense::click());
        // The original's well: the dark-mode icon once its tooltip is up (hover-darkmode2; hover-darkmode has none),
        // and an icon just clicked while the pointer stays on it (+ in 02-colors-plus-b-after).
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
        if well { ui.painter().rect_filled(r, 8, fullapp_ui::control::MENU_HIGHLIGHT); }
        let color = if *accent { ACCENT_HI } else if well { TEXT } else { MUTED };
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), color);
        if long { tooltip(ui, r.center(), tip); }
        x -= 32.0;
    }
    if response.clicked() && clicked.is_none() { open = !open; ui.data_mut(|d| d.insert_temp(key, open)); }
    (open, clicked)
}

/// The original's tooltip under a section icon: panel fill, a thin border, 12-point text, centred. Its box is
/// 29 points high (348-376 under the Colors head).
fn tooltip(ui: &Ui, center: egui::Pos2, text: &str) {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), egui::FontId::proportional(12.0), TEXT);
    let size = galley.size() + vec2(20.0, 14.0);
    let pos = egui::pos2(center.x - size.x / 2.0, center.y + 24.0);
    egui::Area::new(egui::Id::new(("theme-tip", text))).order(egui::Order::Tooltip).fixed_pos(pos).interactable(false).show(ui.ctx(), |ui| {
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter().rect(rect, 8, PANEL, Stroke::new(1.0, fullapp_ui::control::TIP_BORDER), egui::StrokeKind::Inside);
        ui.painter().galley(egui::pos2(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    });
}

/// A group head inside Colors: chevron, bold name, then dots of its colours and the count.
fn group(ui: &mut Ui, id: &str, title: &str, colors: &[[u8; 4]], default_open: bool) -> bool {
    let key = ui.make_persistent_id(("theme-group", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(default_open));
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::click());
    ui.painter().text(rect.left_center() - vec2(4.5, 0.0), egui::Align2::CENTER_CENTER, if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(), lucide(12.0), MUTED);
    ui.painter().text(rect.left_center() + vec2(4.0, 0.5), egui::Align2::LEFT_CENTER, title, fullapp_ui::control::semibold(12.0), TEXT);
    ui.painter().text(rect.right_center() - vec2(4.0, 0.0), egui::Align2::RIGHT_CENTER, colors.len().to_string(), egui::FontId::proportional(12.5), MUTED);
    if !open {
        for (i, c) in colors.iter().rev().enumerate() {
            let center = rect.right_center() - vec2(24.0 + i as f32 * 9.0, 0.0);
            ui.painter().circle(center, 4.5, crate::render::c32(*c), Stroke::new(1.0, fullapp_ui::control::EDITOR_CARD_FILL));
        }
    }
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(key, open)); }
    open
}

/// The text cut to `width` with a trailing "...", as a Flutter row's ellipsis.
fn ellipsized(ui: &Ui, text: &str, font: &egui::FontId, width: f32) -> String {
    if ui.painter().layout_no_wrap(text.to_owned(), font.clone(), MUTED).size().x <= width { return text.to_owned(); }
    let mut cut = text.to_owned();
    while !cut.is_empty() {
        cut.pop();
        let shown = format!("{}...", cut.trim_end());
        if ui.painter().layout_no_wrap(shown.clone(), font.clone(), MUTED).size().x <= width { return shown; }
    }
    "...".into()
}

/// "Name ………… [■ #4B39EF  100%]": a colour row; the box opens a picker.
fn color_row(ui: &mut Ui, name: &mut String, editable: bool, rgba: &mut [u8; 4], removable: bool, sample: (u64, usize, bool)) -> bool {
    let mut remove = false;
    // The original's row: the field's edges at 199-356 in the 1500-wide capture (row 3 narrower than the scroll's).
    let full = ui.available_width();
    let field_w = 158.0_f32.min(full * 0.55);
    fullapp_ui::control::horizontal(ui, 36.0, |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let label_w = full - field_w - 7.0;
        if editable {
            ui.add_sized([label_w, 26.0], egui::TextEdit::singleline(name).frame(false).text_color(MUTED));
        } else {
            let (r, resp) = ui.allocate_exact_size(vec2(label_w, 28.0), egui::Sense::hover());
            let clip = ui.painter().with_clip_rect(r);
            // The original ends a long name with "..." ("Secondary Backgr...", 00-page).
            let font = egui::FontId::proportional(13.0);
            let shown = ellipsized(ui, name, &font, label_w - 4.0);
            clip.text(r.left_center() + vec2(4.0, 0.0), egui::Align2::LEFT_CENTER, &shown, font, MUTED);
            resp.on_hover_text(name.as_str());
        }
        let (rect, response) = ui.allocate_exact_size(vec2(field_w, 29.0), egui::Sense::click());
        ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_ui::control::FIELD_BORDER), egui::StrokeKind::Inside);
        let swatch = egui::Rect::from_center_size(rect.left_center() + vec2(15.0, 0.0), vec2(16.0, 16.0));
        ui.painter().rect(swatch, 3, crate::render::c32(*rgba), Stroke::new(1.0, fullapp_ui::control::FIELD_BORDER), egui::StrokeKind::Inside);
        ui.painter().text(rect.left_center() + vec2(31.0, 0.0), egui::Align2::LEFT_CENTER, format!("#{:02X}{:02X}{:02X}", rgba[0], rgba[1], rgba[2]), egui::FontId::proportional(13.0), TEXT);
        ui.painter().text(rect.right_center() - vec2(9.0, 0.0), egui::Align2::RIGHT_CENTER, format!("{}%", (rgba[3] as f32 / 255.0 * 100.0).round()), egui::FontId::proportional(12.0), MUTED);
        egui::Popup::menu(&response).show(|ui| {
            let mut c = crate::render::c32(*rgba);
            if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::OnlyBlend) { *rgba = c.to_srgba_unmultiplied(); }
            if let Some(value) = fullapp_platform::color_sampler::button(ui, sample, *rgba) { *rgba = value; }
        });
        if removable {
            // Hidden until the row is hovered, as the original's custom colours (02-colors-plus-b-after has none).
            let (r, x) = ui.allocate_exact_size(vec2(16.0, 28.0), egui::Sense::click());
            if x.hovered() || ui.rect_contains_pointer(ui.max_rect()) {
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide(11.0), MUTED);
            }
            if x.on_hover_text("Remove colour").clicked() { remove = true; }
        }
    });
    remove
}

/// A row with a glyph, a title, a count and "›" (Custom fonts, Custom icons, design-system rows).
fn link_row(ui: &mut Ui, glyph: char, title: &str, right: &str, external: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 6, PANEL2); }
    ui.painter().text(rect.left_center() + vec2(12.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), MUTED);
    ui.painter().text(rect.left_center() + vec2(26.0, 0.0), egui::Align2::LEFT_CENTER, title, egui::FontId::proportional(13.5), TEXT);
    let arrow = if external { LUCIDE_EXTERNAL_LINK } else { LUCIDE_CHEVRON_RIGHT };
    ui.painter().text(rect.right_center() - vec2(10.0, 0.0), egui::Align2::CENTER_CENTER, arrow.to_string(), lucide(12.0), MUTED);
    if !right.is_empty() {
        ui.painter().text(rect.right_center() - vec2(24.0, 0.0), egui::Align2::RIGHT_CENTER, right, egui::FontId::proportional(12.5), MUTED);
    }
    response
}

/// A flyout beside the panel (the original's design-system editors): title, "×", content.
fn flyout(ctx: &egui::Context, id: &str, anchor: egui::Rect, title: &str, width: f32, content: impl FnOnce(&mut Ui)) -> bool {
    let mut keep = true;
    let screen = ctx.content_rect();
    let pos = egui::pos2(anchor.right() + 10.0, anchor.top().min(screen.bottom() - 330.0).max(screen.top() + 40.0));
    egui::Area::new(egui::Id::new(("theme-flyout", id))).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, fullapp_ui::control::EDITOR_CARD_BORDER)).corner_radius(10)
            .inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).font(bold(13.5)).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (r, x) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::click());
                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide(12.0), MUTED);
                        if x.clicked() { keep = false; }
                    });
                });
                ui.add_space(4.0);
                let r = ui.available_rect_before_wrap();
                ui.painter().line_segment([r.left_top() - vec2(14.0, 0.0), r.right_top() + vec2(14.0, 0.0)], Stroke::new(1.0, fullapp_ui::control::EDITOR_CARD_BORDER));
                ui.add_space(10.0);
                content(ui);
            });
    });
    keep
}

fn setting_field(p: &mut Project, ui: &mut Ui, key: &setting::Key, label: &str, default: &str, width: f32) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(RichText::new(label).size(12.5).color(MUTED));
        let mut value = key.or(p, default);
        if ui.add_sized([width, 28.0], egui::TextEdit::singleline(&mut value).vertical_align(egui::Align::Center)).changed() { key.set(p, value); }
    });
}

fn theme_color_choice(p: &mut Project, ui: &mut Ui, key: &setting::Key, label: &str, default: &str, width: f32) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(RichText::new(label).size(12.5).color(MUTED));
        let mut value = key.or(p, default);
        let names: Vec<String> = p.theme.colors.iter().map(|c| c.name.clone()).collect();
        let swatch = p.theme.colors.iter().find(|c| c.name == value).map(|c| crate::render::c32(c.light));
        let shown = if value.is_empty() { "Unset".to_string() } else { value.clone() };
        let response = fullapp_ui::control::glyph_select_box(ui, width, None, &format!("     {shown}"), value.is_empty());
        let sw = egui::Rect::from_center_size(response.rect.left_center() + vec2(14.0, 0.0), vec2(13.0, 13.0));
        ui.painter().rect(sw, 3, swatch.unwrap_or(Color32::TRANSPARENT), Stroke::new(1.0, fullapp_ui::control::EDITOR_FIELD_BORDER), egui::StrokeKind::Inside);
        egui::Popup::menu(&response).show(|ui| {
            ui.selectable_value(&mut value, String::new(), "Unset");
            for n in &names { ui.selectable_value(&mut value, n.clone(), n); }
        });
        if value != key.or(p, default) { key.set(p, value); }
    });
}

fn design_flyout(editor: &mut Editor, ctx: &egui::Context, which: &str, anchor: egui::Rect) -> bool {
    let p = editor.project.scope();
    match which {
        "Design library" => flyout(ctx, which, anchor, "Design library", 230.0, |ui| {
            fullapp_ui::control::note(ui, "Use a design system library to share one theme across projects. While connected, the theme here is read-only.");
            ui.add_space(8.0);
            egui::Frame::new().fill(PANEL2).corner_radius(8).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| { ui.label(RichText::new("No design system libraries are available to this project yet.").size(12.5).color(MUTED)); });
            });
        }),
        "Breakpoints" => flyout(ctx, which, anchor, "Breakpoints", 310.0, |ui| {
            fullapp_ui::control::note(ui, "The widest screen, in pixels, each layout applies to. Used by responsive visibility and typography.");
            ui.add_space(8.0);
            let b = &mut p.theme.breakpoints;
            let mut values = [b.small, b.medium, b.large];
            for (i, (glyph, label)) in [('\u{e163}', "Mobile"), ('\u{e17e}', "Tablet"), ('\u{e1cd}', "Tablet (landscape)")].iter().enumerate() {
                fullapp_ui::control::horizontal(ui, 32.0, |ui| {
                    ui.label(RichText::new(glyph.to_string()).font(lucide(13.0)).color(MUTED));
                    ui.label(RichText::new(*label).size(13.5).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(egui::DragValue::new(&mut values[i]).range(1.0..=99999.0).max_decimals(1).min_decimals(1));
                        ui.label(RichText::new("up to").size(12.5).color(MUTED));
                    });
                });
            }
            fullapp_ui::control::horizontal(ui, 28.0, |ui| {
                ui.label(RichText::new('\u{e11d}'.to_string()).font(lucide(13.0)).color(MUTED));
                ui.label(RichText::new("Desktop").size(13.5).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new("everything wider").size(12.5).color(MUTED)); });
            });
            *b = crate::export::responsive::Breakpoints { small: values[0], medium: values[1], large: values[2] }.normalized();
        }),
        "Loading indicator" => flyout(ctx, which, anchor, "Loading indicator", 230.0, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(107.0);
                    ui.label(RichText::new("Indicator type").size(12.5).color(MUTED));
                    let mut kind = setting::assets::LOADING_INDICATOR.get(p);
                    egui::ComboBox::from_id_salt("loading-indicator-type").width(100.0).selected_text(&kind).show_ui(ui, |ui| {
                        for option in ["Circular", "Linear", "Three Bounce", "Fading Circle", "Pulse", "Wave"] { ui.selectable_value(&mut kind, option.to_string(), option); }
                    });
                    if kind != setting::assets::LOADING_INDICATOR.str(p) { setting::assets::LOADING_INDICATOR.set(p, kind); }
                });
                theme_color_choice(p, ui, &setting::assets::LOADING_THEME_COLOR, "Color", "Primary", 107.0);
            });
            ui.add_space(6.0);
            setting_field(p, ui, &setting::assets::LOADING_SIZE, "Size (diameter)", "50.0", 107.0);
            ui.add_space(6.0);
            ui.label(RichText::new("Preview").size(12.5).color(MUTED));
            crate::setting::visual::loading_preview(p, ui);
        }),
        "Scrollbar" => flyout(ctx, which, anchor, "Scrollbar", 230.0, |ui| {
            for row in [[(setting::theme::SCROLLBAR_THUMB, "Thumb color"), (setting::theme::SCROLLBAR_THICKNESS, "Thickness")],
                        [(setting::theme::SCROLLBAR_RADIUS, "Border radius"), (setting::theme::SCROLLBAR_MIN_THUMB, "Min thumb length")],
                        [(setting::theme::SCROLLBAR_MAIN_MARGIN, "Main axis margin"), (setting::theme::SCROLLBAR_CROSS_MARGIN, "Cross axis margin")]] {
                ui.horizontal_top(|ui| {
                    for (key, label) in row {
                        if key.name().ends_with("thumb") { theme_color_choice(p, ui, &key, label, "", 107.0); } else { setting_field(p, ui, &key, label, "", 107.0); }
                    }
                });
                ui.add_space(4.0);
            }
            for (key, label) in [(setting::theme::SCROLLBAR_ALWAYS, "Thumb always visible"), (setting::theme::SCROLLBAR_HORIZONTAL, "Horizontal scrollbar always visible"), (setting::theme::SCROLLBAR_INTERACTIVE, "Interactive")] {
                fullapp_ui::control::horizontal(ui, 24.0, |ui| {
                    ui.label(RichText::new(label).size(12.5).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut on = key.on(p);
                        if fullapp_ui::control::toggle(ui, &mut on, label).changed() { key.set(p, on); }
                    });
                });
            }
        }),
        "Pull to refresh" => flyout(ctx, which, anchor, "Pull to refresh", 230.0, |ui| {
            ui.horizontal_top(|ui| {
                theme_color_choice(p, ui, &setting::theme::REFRESH_COLOR, "Color", "", 107.0);
                theme_color_choice(p, ui, &setting::theme::REFRESH_BACKGROUND, "Background color", "", 107.0);
            });
            ui.add_space(6.0);
            setting_field(p, ui, &setting::theme::REFRESH_STROKE, "Stroke width", "", 107.0);
        }),
        "Date & time picker" => flyout(ctx, which, anchor, "Date & time picker", 230.0, |ui| {
            fullapp_ui::control::horizontal(ui, 24.0, |ui| {
                ui.label(RichText::new("Use legacy date/time picker").size(12.5).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut on = setting::theme::LEGACY_DATE_PICKER.on(p);
                    if fullapp_ui::control::toggle(ui, &mut on, "Use legacy date/time picker").changed() { setting::theme::LEGACY_DATE_PICKER.set(p, on); }
                });
            });
        }),
        _ => flyout(ctx, which, anchor, "Material theme", 180.0, |ui| {
            fullapp_ui::control::horizontal(ui, 24.0, |ui| {
                ui.label(RichText::new("Use Material 3 theme").size(12.5).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut on = setting::theme::MATERIAL3.on(p);
                    if fullapp_ui::control::toggle(ui, &mut on, "Use Material 3 theme").changed() { setting::theme::MATERIAL3.set(p, on); }
                });
            });
        }),
    }
}

pub fn panel(schema: &mut SchemaUi, canvas: &mut CanvasView, editor: &mut Editor, ui: &mut Ui) {
    let project_id = editor.project.initial_page;
    ui.label(RichText::new("Theme").font(fullapp_ui::control::semibold(14.0)).color(TEXT));
    ui.add_space(13.0);
    let search = ui.add_sized([ui.available_width(), 33.0], egui::TextEdit::singleline(&mut schema.theme_search).hint_text("Search theme")
        .background_color(Color32::TRANSPARENT).vertical_align(egui::Align::Center).margin(egui::Margin { left: 40, right: 8, top: 0, bottom: 0 }));
    ui.painter().text(search.rect.left_center() + vec2(22.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e151}'.to_string(), lucide(24.0), MUTED);
    ui.painter().rect_stroke(search.rect, 8, Stroke::new(1.0, fullapp_ui::control::FIELD_BORDER), egui::StrokeKind::Inside);
    ui.add_space(2.0);
    let (start_rect, start) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), egui::Sense::click());
    ui.painter().rect(start_rect, 6, if start.hovered() { fullapp_ui::control::MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, fullapp_ui::control::FIELD_BORDER), egui::StrokeKind::Inside);
    ui.painter().text(start_rect.left_center() + vec2(17.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e412}'.to_string(), lucide(15.0), ACCENT_HI);
    ui.painter().text(start_rect.left_center() + vec2(33.0, 0.0), egui::Align2::LEFT_CENTER, "Start from...", egui::FontId::proportional(13.2), TEXT);
    ui.painter().text(start_rect.right_center() - vec2(17.5, 0.0), egui::Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), lucide(14.0), MUTED);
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
        if matches(&query, "Fonts Primary Secondary") {
            let (open, _) = section(ui, "fonts", "Fonts", None, &[], true, true);
            if open {
                font(ui, "Primary", &mut *editor.project.part(|p| &mut p.theme.heading_font));
                font(ui, "Secondary", &mut *editor.project.part(|p| &mut p.theme.body_font));
                ui.add_space(9.0);
            }
        }
        if matches(&query, "Colors Brand Text surfaces Accents Status Custom Dark mode")
            || editor.project.theme.colors.iter().any(|c| c.name.to_lowercase().contains(&query)) {
            let (open, icon) = section(ui, "colors", "Colors", None, &[('\u{e178}', if schema.theme_dark { "Editing dark colors • switch to light" } else { "Editing light colors • switch to dark" }, schema.theme_dark), ('\u{e13d}', "Add color", false)], schema.theme_tab == 0, true);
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
                    ui.label(RichText::new("Dark mode").size(13.0).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(4.0);
                        fullapp_ui::control::toggle(ui, &mut *editor.project.part(|p| &mut p.theme.dark_mode_supported), "Dark mode");
                    });
                });
                let dark = schema.theme_dark;
                ui.add_space(1.0);
                let count = editor.project.theme.colors.len();
                for (name, start, end, default_open) in [("Brand", 0, 4, true), ("Text & surfaces", 4, 8, true), ("Accents", 8, 12, false), ("Status", 12, 16, false), ("Custom", 16, count, true)] {
                    let end = end.min(count);
                    let start = start.min(end);
                    let colors: Vec<[u8; 4]> = editor.project.theme.colors[start..end].iter().map(|c| if dark { c.dark } else { c.light }).collect();
                    if !group(ui, name, name, &colors, default_open || !query.is_empty()) { continue; }
                    let mut remove = None;
                    for i in start..end {
                        let c = &mut editor.project.scope().theme.colors[i];
                        if !query.is_empty() && !c.name.to_lowercase().contains(&query) && !name.to_lowercase().contains(&query) { continue; }
                        let rgba = if dark { &mut c.dark } else { &mut c.light };
                        let removed = ui.push_id(i, |ui| color_row(ui, &mut c.name, i >= 16, rgba, i >= 16, (project_id, i, dark))).inner;
                        if removed { remove = Some(i); }
                    }
                    if let Some(i) = remove { editor.project.scope().theme.colors.remove(i); }
                }
                ui.add_space(9.0);
            }
        }
        if matches(&query, "Typography") || editor.project.theme.styles.iter().any(|s| s.name.to_lowercase().contains(&query)) {
            let (open, icon) = section(ui, "typography", "Typography", None, &[('\u{e163}', "Device", false), ('\u{e1d6}', "Responsive typography.", true)], true, true);
            if icon.is_some() { editor.toast("Responsive typography is part of FlutterFlow's paid plans."); }
            if open {
                let heading = editor.project.theme.heading_font.clone();
                let body = editor.project.theme.body_font.clone();
                for (i, style) in editor.project.scope().theme.styles.iter_mut().enumerate() {
                    if !query.is_empty() && !matches(&query, "Typography") && !style.name.to_lowercase().contains(&query) { continue; }
                    let key = ui.make_persistent_id(("typography-style", i));
                    let mut style_open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(false));
                    // Typography rows are 32 apart on the capture.
                    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::click());
                    ui.painter().text(rect.left_center() - vec2(4.5, 0.0), egui::Align2::CENTER_CENTER, if style_open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(), lucide(12.0), MUTED);
                    ui.painter().text(rect.left_center() + vec2(3.0, 0.0), egui::Align2::LEFT_CENTER, &style.name,
                        if style.bold { fullapp_ui::control::semibold(12.0) } else { egui::FontId::proportional(13.0) }, TEXT);
                    let family = if style.heading_font { &heading } else { &body };
                    ui.painter().text(rect.right_center() - vec2(4.0, 0.0), egui::Align2::RIGHT_CENTER, format!("{family} · {}", style.size.round()), egui::FontId::proportional(12.0), MUTED);
                    if response.clicked() { style_open = !style_open; ui.data_mut(|d| d.insert_temp(key, style_open)); }
                    if style_open {
                        ui.push_id(i, |ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.horizontal(|ui| {
                                ui.add_space(14.0);
                                ui.label(RichText::new("Size").size(12.5).color(MUTED));
                                ui.add(egui::DragValue::new(&mut style.size).range(8.0..=96.0).suffix(" px"));
                                ui.checkbox(&mut style.bold, "Bold");
                                ui.checkbox(&mut style.heading_font, "Primary font");
                            });
                            ui.add_space(4.0);
                        });
                    }
                }
                ui.add_space(4.0);
                let icons = setting::theme::ICONS.rows(&editor.project).len();
                let fonts = setting::theme::CUSTOM_FONTS.rows(&editor.project).len();
                let fonts_open = ui.make_persistent_id("theme-custom-fonts");
                if link_row(ui, '\u{e198}', "Custom fonts", &fonts.to_string(), false).clicked() { ui.data_mut(|d| { let v = d.get_temp::<bool>(fonts_open).unwrap_or(false); d.insert_temp(fonts_open, !v); }); }
                if ui.data(|d| d.get_temp::<bool>(fonts_open).unwrap_or(false)) {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    edit_table(editor.project.scope(), ui, &setting::theme::CUSTOM_FONTS, &["Family", "File"]);
                    ui.spacing_mut().item_spacing.y = 0.0;
                }
                let icons_open = ui.make_persistent_id("theme-custom-icons");
                if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new("theme-open-custom-icons"))).unwrap_or(false) { ui.data_mut(|d| d.insert_temp(icons_open, true)); }
                if link_row(ui, '\u{e2ad}', "Custom icons", &icons.to_string(), false).clicked() { ui.data_mut(|d| { let v = d.get_temp::<bool>(icons_open).unwrap_or(false); d.insert_temp(icons_open, !v); }); }
                if ui.data(|d| d.get_temp::<bool>(icons_open).unwrap_or(false)) {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    edit_table(editor.project.scope(), ui, &setting::theme::ICONS, &["Name", "Font Family", "Code Point"]);
                    ui.spacing_mut().item_spacing.y = 0.0;
                }
                ui.add_space(6.0);
            }
        }
        for (label, key) in [("Spacing", setting::theme::SPACING), ("Corner radius", setting::theme::RADII)] {
            if !matches(&query, label) { continue; }
            let rows = token_rows(&editor.project, &key);
            let (open, _) = section(ui, key.name(), label, Some(rows.len()), &[], false, true);
            if open {
                let mut next = rows.clone();
                for (i, row) in next.iter_mut().enumerate() {
                    row.resize(2, String::new());
                    fullapp_ui::control::horizontal(ui, 34.0, |ui| {
                        ui.add_space(4.0);
                        ui.add_sized([ui.available_width() - 132.0, 26.0], egui::TextEdit::singleline(&mut row[0]).frame(false).text_color(MUTED).id_salt((key.name(), i, 0)));
                        ui.add_sized([126.0, 28.0], egui::TextEdit::singleline(&mut row[1]).vertical_align(egui::Align::Center).id_salt((key.name(), i, 1)));
                    });
                }
                if next != rows { key.set_rows(editor.project.scope(), &next); }
                ui.add_space(8.0);
            }
        }
        if matches(&query, "Shadows") {
            let rows = token_rows(&editor.project, &setting::theme::SHADOWS);
            let (open, _) = section(ui, setting::theme::SHADOWS.name(), "Shadows", Some(rows.len()), &[], false, true);
            if open {
                for row in &rows {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::hover());
                    ui.painter().text(rect.left_center() + vec2(4.0, 0.0), egui::Align2::CENTER_CENTER, LUCIDE_CHEVRON_RIGHT.to_string(), lucide(11.0), MUTED);
                    ui.painter().text(rect.left_center() + vec2(14.0, 0.0), egui::Align2::LEFT_CENTER, row.first().map(String::as_str).unwrap_or(""), egui::FontId::proportional(13.0), TEXT);
                    let y = row.get(1).cloned().unwrap_or_default();
                    let blur = row.get(2).cloned().unwrap_or_default();
                    ui.painter().text(rect.right_center() - vec2(4.0, 0.0), egui::Align2::RIGHT_CENTER, format!("y {y} · blur {blur}"), egui::FontId::proportional(12.0), MUTED);
                }
                ui.spacing_mut().item_spacing.y = 4.0;
                egui::CollapsingHeader::new(RichText::new("Edit shadows").size(12.0).color(MUTED)).id_salt("edit-shadows").show(ui, |ui| {
                    if setting::theme::SHADOWS.rows(&editor.project).is_empty() { setting::theme::SHADOWS.set_rows(editor.project.scope(), &rows); }
                    edit_table(editor.project.scope(), ui, &setting::theme::SHADOWS, &["Name", "Y", "Blur"]);
                });
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(6.0);
            }
        }
        if matches(&query, "Theme widgets Widget Themes Button Card Text Field") || editor.project.theme.widgets.iter().any(|s| s.name.to_lowercase().contains(&query)) {
            let (open, icon) = section(ui, "theme-widgets", "Theme widgets", Some(editor.project.theme.widgets.len()), &[('\u{e13d}', "Add a theme widget", false)], false, true);
            if icon.is_some() || open {
                ui.spacing_mut().item_spacing.y = 4.0;
                crate::editor::theme::widgets::panel(schema, editor, ui);
                ui.spacing_mut().item_spacing.y = 0.0;
            }
        }
        if matches(&query, "Design system & app theme Breakpoints responsive Loading indicator Scrollbar Pull to refresh Date time picker Material Design library Figma Design Tokens Dimensions") {
            let (open, _) = section(ui, "design-system", "Design system & app theme", None, &[], !query.is_empty(), true);
            if open {
                let b = editor.project.theme.breakpoints.normalized();
                let rows: [(char, &str, String, bool); 8] = [
                    ('\u{e100}', "Design library", "None".into(), false),
                    ('\u{e102}', "Connect Figma", String::new(), true),
                    ('\u{e11d}', "Breakpoints", format!("{} · {} · {}", b.small.round(), b.medium.round(), b.large.round()), false),
                    ('\u{e109}', "Loading indicator", String::new(), false),
                    ('\u{e0eb}', "Scrollbar", String::new(), false),
                    ('\u{e144}', "Pull to refresh", String::new(), false),
                    ('\u{e043}', "Date & time picker", String::new(), false),
                    ('\u{e1dd}', "Material theme", String::new(), false),
                ];
                for (glyph, title, right, external) in rows {
                    let response = link_row(ui, glyph, title, &right, external);
                    if response.clicked() {
                        if external { ui.ctx().open_url(egui::OpenUrl::new_tab("https://docs.flutterflow.io/")); }
                        else if flyout_state.as_ref().is_some_and(|(n, _)| n == title) { flyout_state = None; }
                        else { flyout_state = Some((title.to_string(), response.rect)); }
                    }
                }
                ui.spacing_mut().item_spacing.y = 4.0;
                egui::CollapsingHeader::new(RichText::new("Design Tokens").size(12.5)).id_salt("design-tokens").show(ui, |ui| {
                    crate::editor::data::variable_sources::variables_editor(ui, "Design Tokens", &mut *editor.project.part(|p| &mut p.design_tokens), false);
                });
                egui::CollapsingHeader::new(RichText::new("Dimensions").size(12.5)).id_salt("theme-dimensions").show(ui, |ui| {
                    edit_table(editor.project.scope(), ui, &setting::theme::DIMENSIONS, &["Name", "Value"]);
                });
                egui::CollapsingHeader::new(RichText::new("Widget defaults").size(12.5)).id_salt("widget-defaults").show(ui, |ui| widget_defaults(editor, ui));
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
            egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, fullapp_ui::control::EDITOR_CARD_BORDER)).corner_radius(8)
                .inner_margin(egui::Margin { left: 0, right: 0, top: 4, bottom: 2 }).show(ui, |ui| {
                    ui.set_width(menu_rect.width());
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (glyph, label) in [('\u{e59f}', "Explore theme presets"), ('\u{e1dd}', "Import from Coolors"), ('\u{e0f6}', "Extract from image")] {
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 33.0), egui::Sense::click());
                        if response.hovered() { ui.painter().rect_filled(rect, 6, fullapp_ui::control::MENU_HIGHLIGHT); }
                        ui.painter().text(egui::pos2(rect.left() + 19.5, rect.center().y), egui::Align2::CENTER_CENTER, glyph.to_string(), lucide(16.0), MUTED);
                        ui.painter().text(egui::pos2(rect.left() + 38.0, rect.center().y), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), TEXT);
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
    ui.label(RichText::new("Defaults applied when adding a widget.").size(11.0).color(MUTED));
    for kind in [Kind::Button, Kind::TextField, Kind::Card, Kind::Container] {
        egui::CollapsingHeader::new(kind.label()).show(ui, |ui| {
            let key = setting::theme::widget_radius(kind.label());
            let saved = key.or(&editor.project, "8");
            let mut radius = saved.parse::<f32>().unwrap_or(8.0);
            ui.horizontal(|ui| {
                ui.label("Border Radius");
                if ui.add(egui::DragValue::new(&mut radius).range(0.0..=100.0)).changed() { key.set(editor.project.scope(), radius.to_string()); }
            });
            let key = setting::theme::widget_background(kind.label());
            let mut color = key.or(&editor.project, "Primary");
            egui::ComboBox::from_id_salt(key.name()).selected_text(&color).width(160.0).show_ui(ui, |ui| {
                for c in &editor.project.theme.colors { ui.selectable_value(&mut color, c.name.clone(), &c.name); }
            });
            if color != key.or(&editor.project, "Primary") { key.set(editor.project.scope(), color); }
        });
    }
}

pub fn editor(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    crate::editor::theme::widgets::editor(schema, editor, ctx);
}

fn matches(query: &str, text: &str) -> bool {
    query.is_empty() || text.to_lowercase().contains(query)
}

/// "Primary ………… [Inter Tight ⌄]"
fn font(ui: &mut Ui, label: &str, value: &mut String) {
    let full = ui.available_width();
    fullapp_ui::control::horizontal(ui, 36.0, |ui| {
        ui.add_space(4.0);
        let (r, _) = ui.allocate_exact_size(vec2(full - 173.0, 28.0), egui::Sense::hover());
        ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), MUTED);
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
