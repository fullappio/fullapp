//! "Start from..." in the Theme panel (string 0x4296da0): "Explore theme presets" (0x3e81b10)
//! opens "Preview Theme Colors" with Edit and Explore tabs, "Import from Coolors" (0x41b95a0)
//! and "Extract from image". The presets, their fonts and colours were read from captures of the
//! original's Explore list (evidence/original-screens20261113/theme, capture-tools/presets_vote.py,
//! converted to sRGB; within ±2 of the app's values); their dark colours from the same list in dark
//! mode (round14). Accents follow the brand colours, translucent as the default theme's.
use crate::studio::*;
use crate::core::model::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use crate::editor::Editor;

pub struct Preset {
    pub name: &'static str,
    pub heading: &'static str,
    pub body: &'static str,
    /// Primary, Secondary, Tertiary, Alternate, Primary Text, Primary Background, Secondary Text,
    /// Secondary Background (light mode).
    pub colors: [u32; 8],
    /// The same in dark mode (round14/preset_dark_colors.json: the Explore list in dark mode,
    /// sRGB from the capture's display profile, within ±2).
    pub dark: [u32; 8],
}

pub const PRESETS: &[Preset] = &[
    Preset { name: "Purple Tones", heading: "Outfit", body: "Plus Jakarta Sans", colors: [0x6F61EF, 0x39D2C0, 0xEE8B60, 0xE6E7EB, 0x15161E, 0xF2F3F8, 0x5F6985, 0xFFFFFF], dark: [0x6F61EF, 0x37D3C1, 0xED8B60, 0x323342, 0xFFFFFF, 0x15161D, 0xA9AEC6, 0x1B1D26] },
    Preset { name: "Modern Business", heading: "Readex Pro", body: "Inter", colors: [0x0E5DFB, 0x8BC7FF, 0xEE8B60, 0xE0E3E7, 0x13151C, 0xF7F5F5, 0x5A5B60, 0xFFFFFF], dark: [0x115DFB, 0x8BC7FE, 0xEE8B61, 0x212936, 0xFFFFFF, 0x12151C, 0xA1A0A2, 0x161620] },
    Preset { name: "Modern & Bold", heading: "Inter", body: "Readex Pro", colors: [0x1ADB8A, 0x36B5FF, 0xFFA130, 0xE0E3E7, 0x14181B, 0xF1F4F8, 0x57636C, 0xFFFFFF], dark: [0x15DB8A, 0x37B4FF, 0xFFA130, 0x2C323B, 0xFFFFFF, 0x14191A, 0x96A0AB, 0x1D2229] },
    Preset { name: "Sleek & Cool", heading: "Urbanist", body: "Manrope", colors: [0x9489F5, 0x39D2C0, 0x6D5FED, 0xE0E3E7, 0x111214, 0xF1F4F8, 0x57636C, 0xFFFFFF], dark: [0x938AF6, 0x3AD3C0, 0x6D5FED, 0x21292F, 0xFEFFFF, 0x1B1E24, 0x95A2AC, 0x0F1312] },
    Preset { name: "Techy Simple", heading: "Sora", body: "Inter", colors: [0xF83B46, 0xFF6B74, 0x0099FF, 0xE3E8ED, 0x14181B, 0xF1F4F8, 0x687681, 0xFFFFFF], dark: [0xF73B46, 0xFF6A74, 0x009AFF, 0x262E35, 0xFFFFFF, 0x191E24, 0xA4B0BE, 0x101416] },
    Preset { name: "Classic & Elegant", heading: "Urbanist", body: "Plus Jakarta Sans", colors: [0x4A986C, 0x928163, 0x6E604A, 0xC8D8E5, 0x0C181F, 0xF1F4F8, 0x374F58, 0xFFFFFF], dark: [0x4B986C, 0x918163, 0x6D6149, 0x19282E, 0xFEFFFF, 0x0B1A1F, 0x668593, 0x0C1E22] },
    Preset { name: "Professional & Refined", heading: "Readex Pro", body: "Inter", colors: [0x517583, 0x15AA99, 0x918163, 0xEEE8DF, 0x101518, 0xFBF9F5, 0x57636C, 0xFFFFFF], dark: [0x6998AB, 0x19AA99, 0x918163, 0x1B252E, 0xFFFFFF, 0x181F26, 0x95A2AB, 0x101518] },
    Preset { name: "Funky Futuristic", heading: "Plus Jakarta Sans", body: "Space Grotesk", colors: [0xCE045F, 0xD43EED, 0x07FFF4, 0xDBE3E7, 0x14181B, 0xF1F4F8, 0x57636C, 0xFFFFFF], dark: [0xCE045F, 0xD53DED, 0x06FFF5, 0x262C34, 0xFFFFFF, 0x15161A, 0x96A1AC, 0x192024] },
    Preset { name: "Tech Future", heading: "Outfit", body: "Manrope", colors: [0x2997FF, 0x0667BC, 0xACC51E, 0xDFE3E6, 0x151C24, 0xF0F5F9, 0x636E81, 0xFFFFFF], dark: [0x2797FF, 0x0C66BC, 0xACC41F, 0x2B3643, 0xFFFFFF, 0x151C24, 0x929AAB, 0x202B36] },
    Preset { name: "Tech AI", heading: "Readex Pro", body: "Inter", colors: [0x10D5CC, 0x19AA98, 0x984BB6, 0xDFEDEC, 0x101519, 0xF6FBFC, 0x57636C, 0xFFFFFF], dark: [0x07D5CD, 0x19AA99, 0x984BB7, 0x2A3E3E, 0xFFFFFE, 0x122021, 0x96A0AB, 0x0F1818] },
];

const BRAND: [&str; 8] = ["Primary", "Secondary", "Tertiary", "Alternate", "Primary Text", "Primary Background", "Secondary Text", "Secondary Background"];

fn rgba(v: u32) -> [u8; 4] { [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255] }
fn hex(c: [u8; 4]) -> String {
    if c[3] == 255 { format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]) } else { format!("#{:02x}{:02x}{:02x}{:02x}", c[3], c[0], c[1], c[2]) }
}

/// A theme with a preset's fonts and light colours; accents follow its brand colours.
pub fn apply_preset(theme: &Theme, preset: &Preset) -> Theme {
    let mut next = theme.clone();
    next.heading_font = preset.heading.into();
    next.body_font = preset.body.into();
    for ((name, value), dark) in BRAND.iter().zip(preset.colors).zip(preset.dark) {
        if let Some(c) = next.colors.iter_mut().find(|c| c.name == *name) { c.light = rgba(value); c.dark = rgba(dark); }
    }
    for (accent, source, alpha) in [("Accent 1", 0, 0x4C), ("Accent 2", 1, 0x4D), ("Accent 3", 2, 0x4D)] {
        if let Some(c) = next.colors.iter_mut().find(|c| c.name == accent) {
            let mut v = rgba(preset.colors[source]);
            v[3] = alpha;
            c.light = v;
            let mut d = rgba(preset.dark[source]);
            d[3] = alpha;
            c.dark = d;
        }
    }
    next
}

/// The brand colours a list of colours fills, in order (Coolors palettes, extracted colours).
pub fn apply_palette(theme: &Theme, palette: &[[u8; 4]]) -> Theme {
    let mut next = theme.clone();
    for (name, value) in ["Primary", "Secondary", "Tertiary", "Alternate"].iter().zip(palette) {
        if let Some(c) = next.colors.iter_mut().find(|c| c.name == *name) { c.light = *value; }
    }
    next
}

/// Hex colours in a Coolors URL ("https://coolors.co/264653-2a9d8f-…") or a copied list.
pub fn parse_coolors(text: &str) -> Vec<[u8; 4]> {
    let mut out = vec![];
    for word in text.split(|c: char| !c.is_ascii_hexdigit()) {
        if word.len() == 6 {
            if let Ok(v) = u32::from_str_radix(word, 16) { out.push(rgba(v)); }
        }
    }
    out
}

/// Main colours of an image: pixels quantised to 4 levels per channel, the most frequent
/// buckets kept when they're not near-white, near-black or too close to one already chosen.
pub fn extract_colors(image: &image::RgbaImage, count: usize) -> Vec<[u8; 4]> {
    let mut buckets: std::collections::HashMap<u32, (u64, [u64; 3])> = Default::default();
    let step = ((image.width() * image.height()) as usize / 40_000).max(1);
    for (i, p) in image.pixels().enumerate() {
        if i % step != 0 || p[3] < 128 { continue; }
        let key = ((p[0] as u32 >> 6) << 4) | ((p[1] as u32 >> 6) << 2) | (p[2] as u32 >> 6);
        let entry = buckets.entry(key).or_insert((0, [0; 3]));
        entry.0 += 1;
        for k in 0..3 { entry.1[k] += p[k] as u64; }
    }
    let mut ranked: Vec<[u8; 4]> = {
        let mut list: Vec<_> = buckets.into_values().collect();
        list.sort_by(|a, b| b.0.cmp(&a.0));
        list.into_iter().map(|(n, sum)| [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, 255]).collect()
    };
    let lum = |c: &[u8; 4]| (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10;
    ranked.retain(|c| (24..=236).contains(&lum(c)));
    let mut chosen: Vec<[u8; 4]> = vec![];
    for c in ranked {
        if chosen.iter().all(|o| (0..3).map(|k| (o[k] as i32 - c[k] as i32).abs()).sum::<i32>() > 60) { chosen.push(c); }
        if chosen.len() == count { break; }
    }
    chosen
}

#[derive(Clone)]
struct Draft {
    theme: Theme,
    tab: usize,
    page: u64,
    dark: bool,
    preset: Option<usize>,
}

const PREVIEW: &str = "theme-preview-dialog";
const COOLORS: &str = "theme-coolors-dialog";

pub fn open_preview(ctx: &egui::Context, theme: &Theme, page: u64, tab: usize) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(PREVIEW), Draft { theme: theme.clone(), tab, page, dark: false, preset: None }));
}

/// The example the original's dialog opens with (a Coolors "Object" export).
const COOLORS_EXAMPLE: &str = "{\"Rich Black FOGRA 39\":\"070707\",\n\"Blue\":\"3a28de\",\n\"Turquoise\":\"34d1bf\",\n\"Cultured\":\"efefef\",\n\"Cerise\":\"d1345b\"}";

pub fn open_coolors(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(COOLORS), COOLORS_EXAMPLE.to_string()));
}

/// A Coolors "Object" export (`{"Name":"rrggbb", ...}`): its entries in the object's order.
pub fn parse_coolors_object(text: &str) -> Vec<(String, [u8; 4])> {
    let mut strings = vec![];
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '"' { continue; }
        let mut s = String::new();
        while let Some(c) = chars.next() {
            match c { '"' => break, '\\' => { if let Some(n) = chars.next() { s.push(n); } } _ => s.push(c) }
        }
        strings.push(s);
    }
    strings.chunks(2).filter_map(|pair| {
        let [name, hex] = pair else { return None };
        let hex = hex.trim().trim_start_matches('#');
        (hex.len() == 6).then(|| u32::from_str_radix(hex, 16).ok()).flatten().map(|v| (name.trim().to_string(), rgba(v)))
    }).filter(|(name, _)| !name.is_empty()).collect()
}

/// Import adds each entry as a Custom colour (light and dark the same), replacing one of that name.
pub fn import_coolors(theme: &mut Theme, entries: &[(String, [u8; 4])]) {
    for (name, value) in entries {
        match theme.colors.iter_mut().skip(16).find(|c| c.name == *name) {
            Some(c) => { c.light = *value; c.dark = *value; }
            None => theme.colors.push(crate::core::model::ThemeColor { name: name.clone(), light: *value, dark: *value }),
        }
    }
}

/// "Extract from image": pick a picture and preview its main colours as the brand colours.
pub fn extract_from_image(editor: &mut Editor, ctx: &egui::Context) {
    let Some(path) = crate::studio::file_dialog::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]).pick_file() else { return };
    match image::open(&path) {
        Ok(img) => {
            let colors = extract_colors(&img.into_rgba8(), 4);
            if colors.is_empty() { editor.toast("No distinct colours found in this image."); return; }
            let theme = apply_palette(&editor.project.theme, &colors);
            open_preview(ctx, &theme, editor.project.initial_page, 0);
        }
        Err(error) => editor.toast(format!("Couldn't read the image: {error}")),
    }
}

/// The dialogs, drawn every frame from the Theme panel's owner.
pub fn dialogs(editor: &mut Editor, ctx: &egui::Context) {
    coolors_dialog(editor, ctx);
    preview_dialog(editor, ctx);
}

fn coolors_dialog(editor: &mut Editor, ctx: &egui::Context) {
    let id = egui::Id::new(COOLORS);
    let Some(mut text) = ctx.data_mut(|d| d.get_temp::<String>(id)) else { return };
    let mut close = false;
    egui::Modal::new(id.with("modal")).show(ctx, |ui| {
        ui.set_width(1000.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Import Palette from Coolors").font(fullapp_ui::control::bold(15.0)).color(TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("✕").color(TEXT)).frame(false)).clicked() { close = true; }
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(RichText::new("Import your color palette from").color(TEXT).size(13.5));
            if ui.add(egui::Label::new(RichText::new("Coolors").size(13.5).color(ACCENT_HI)).sense(egui::Sense::click())).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab("https://coolors.co"));
            }
            ui.label(RichText::new("using the Object code export format.").color(TEXT).size(13.5));
        });
        ui.add_space(16.0);
        let entries = parse_coolors_object(&text);
        ui.horizontal_top(|ui| {
            // Where the original shows a picture of Coolors' export, the colours read so far.
            ui.allocate_ui(vec2(600.0, 376.0), |ui| {
                ui.set_min_size(vec2(600.0, 376.0));
                let rect = ui.max_rect();
                let width = rect.width() / entries.len().max(1) as f32;
                for (i, (name, c)) in entries.iter().enumerate() {
                    let r = egui::Rect::from_min_size(rect.min + vec2(i as f32 * width, 0.0), vec2(width, rect.height()));
                    ui.painter().rect_filled(r, 0, crate::render::c32(*c));
                    let ink = if (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10 > 150 { Color32::BLACK } else { Color32::WHITE };
                    ui.painter().text(r.center_bottom() - vec2(0.0, 30.0), egui::Align2::CENTER_CENTER, format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2]), egui::FontId::new(13.0, crate::render::bold_family()), ink);
                    ui.painter().text(r.center_bottom() - vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(7.0), ink);
                }
            });
            ui.add_space(50.0);
            ui.add_sized([340.0, 400.0], egui::TextEdit::multiline(&mut text).desired_width(340.0));
        });
        ui.add_space(14.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_enabled(!entries.is_empty(), egui::Button::new(RichText::new("Import").color(Color32::WHITE)).fill(ACCENT).min_size(vec2(80.0, 34.0))).clicked() {
                import_coolors(&mut *editor.project.part(|p| &mut p.theme), &entries);
                close = true;
            }
        });
    });
    ctx.data_mut(|d| if close { d.remove::<String>(id); } else { d.insert_temp(id, text); });
}

fn color_card(ui: &mut Ui, width: f32, name: &str, color: &mut [u8; 4]) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 82.0), egui::Sense::click());
    let painter = ui.painter();
    painter.rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_ui::control::EDITOR_CARD_BORDER), egui::StrokeKind::Inside);
    let swatch = egui::Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(rect.width() - 12.0, 38.0));
    painter.rect(swatch, 6, crate::render::c32(*color), Stroke::new(1.0, fullapp_ui::control::EDITOR_FIELD_BORDER), egui::StrokeKind::Inside);
    painter.text(rect.left_top() + vec2(8.0, 56.0), egui::Align2::LEFT_CENTER, name, egui::FontId::proportional(13.0), TEXT);
    painter.text(rect.left_top() + vec2(8.0, 72.0), egui::Align2::LEFT_CENTER, hex(*color), egui::FontId::proportional(11.5), MUTED);
    egui::Popup::menu(&response).show(|ui| {
        let mut c = crate::render::c32(*color);
        if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::OnlyBlend) { *color = c.to_srgba_unmultiplied(); }
    });
}

fn preview_dialog(editor: &mut Editor, ctx: &egui::Context) {
    let id = egui::Id::new(PREVIEW);
    let Some(mut draft) = ctx.data_mut(|d| d.get_temp::<Draft>(id)) else { return };
    let mut close = false;
    let mut save = false;
    let screen = ctx.content_rect();
    egui::Modal::new(id.with("modal")).show(ctx, |ui| {
        let width = (screen.width() - 120.0).min(990.0);
        let height = (screen.height() - 100.0).min(1270.0);
        ui.set_width(width);
        ui.set_height(height);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Preview Theme Colors").font(fullapp_ui::control::bold(16.0)).color(TEXT));
                fullapp_ui::control::note(ui, "Preview your existing theme colors and add new ones.");
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                ui.allocate_ui(vec2(150.0, 34.0), |ui| crate::editor::canvas::workspace::segmented_full(ui, &mut draft.tab, &["Edit", "Explore"]));
            });
        });
        ui.add_space(12.0);
        let body_height = height - 120.0;
        ui.horizontal_top(|ui| {
            // Left: the page shown with the draft theme.
            ui.vertical(|ui| {
                ui.set_width(330.0);
                ui.label(RichText::new("Select page").size(12.0).color(MUTED));
                let name = editor.project.page(draft.page).map(|p| p.name.clone()).unwrap_or_default();
                egui::ComboBox::from_id_salt("theme-preview-page").width(150.0).selected_text(name).show_ui(ui, |ui| {
                    for page in &editor.project.pages { ui.selectable_value(&mut draft.page, page.id, &page.name); }
                });
                ui.add_space(8.0);
                let mut project = editor.project.clone();
                project.theme = draft.theme.clone();
                if let Some(page) = project.page(draft.page) {
                    let size = vec2(402.0, 874.0);
                    let scale = (330.0 / size.x).min((body_height - 60.0) / size.y);
                    let (rect, _) = ui.allocate_exact_size(size * scale, egui::Sense::hover());
                    crate::editor::canvas::screen::draw_screen(&ui.painter().with_clip_rect(rect), rect, &crate::editor::canvas::screen::ScreenArgs {
                        chrome: None, project: &project, root: &page.root, page: Some(page), rt: &crate::render::Runtime::default(),
                        dark: draft.dark, preview: false, time: 0.0, anim_t0: 0.0, s: scale, viewport: size, scroll: 0.0,
                        can_go_back: false, device: &crate::editor::canvas::screen::DEVICES[0],
                    });
                }
            });
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(if draft.dark { "Dark Mode Theme" } else { "Light Mode Theme" }).font(fullapp_ui::control::bold(14.0)).color(TEXT));
                        fullapp_ui::control::note(ui, if draft.dark { "App theme when the user has dark mode enabled." } else { "App theme when the user has light mode enabled." });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if fullapp_ui::control::square_icon_button(ui, LUCIDE_ROTATE_CW, "Reset").clicked() {
                            draft.theme = editor.project.theme.clone();
                            draft.preset = None;
                        }
                        for (glyph, dark) in [('\u{e11e}', true), ('\u{e178}', false)] {
                            let (rect, r) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::click());
                            if draft.dark == dark { ui.painter().rect_filled(rect, 6, PANEL2); }
                            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), TEXT);
                            if r.clicked() { draft.dark = dark; }
                        }
                    });
                });
                ui.add_space(8.0);
                egui::ScrollArea::vertical().id_salt("theme-preview-right").max_height(body_height - 40.0).show(ui, |ui| {
                    if draft.tab == 0 { edit_tab(ui, &mut draft, &editor.project); } else { explore_tab(ui, &mut draft, &editor.project.theme); }
                });
            });
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
            if fullapp_ui::control::filled_button(ui, None, "Save Changes").clicked() { save = true; close = true; }
            if fullapp_ui::control::outlined_button(ui, None, "Cancel", 30.0).clicked() { close = true; }
        });
    });
    if save { editor.project.scope().theme = draft.theme.clone(); }
    ctx.data_mut(|d| if close { d.remove::<Draft>(id); } else { d.insert_temp(id, draft); });
}

fn edit_tab(ui: &mut Ui, draft: &mut Draft, project: &Project) {
    let dark = draft.dark;
    for (title, names) in [
        ("Brand Colors", ["Primary", "Secondary", "Tertiary", "Alternate"]),
        ("Utility Colors", ["Primary Text", "Secondary Text", "Primary Background", "Secondary Background"]),
        ("Accent Colors", ["Accent 1", "Accent 2", "Accent 3", "Accent 4"]),
        ("Semantic Colors", ["Success", "Error", "Warning", "Info"]),
    ] {
        ui.label(RichText::new(title).size(13.0).color(MUTED));
        ui.add_space(4.0);
        let width = ((ui.available_width() - 24.0) / 4.0).max(90.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for name in names {
                if let Some(c) = draft.theme.colors.iter_mut().find(|c| c.name == name) {
                    let label = if name == "Primary Background" { "Primary Backgr…" } else if name == "Secondary Background" { "Secondary Ba…" } else { name };
                    ui.push_id(name, |ui| color_card(ui, width, label, if dark { &mut c.dark } else { &mut c.light }));
                }
            }
        });
        ui.add_space(12.0);
    }
    ui.label(RichText::new("Common Colors").font(fullapp_ui::control::bold(13.0)).color(TEXT));
    ui.add_space(8.0);
    // Colours used on the project's widgets that aren't theme colours yet.
    let id = ui.make_persistent_id("theme-common-colors");
    let mut found: Option<Vec<[u8; 4]>> = ui.data(|d| d.get_temp(id));
    ui.vertical_centered(|ui| {
        if fullapp_ui::control::outlined_button(ui, Some('\u{e13d}'), "Find Common Colors", 32.0).clicked() {
            let json = serde_json::to_string(&project.pages).unwrap_or_default();
            let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
            for part in json.split('"') {
                if part.len() == 7 && part.starts_with('#') && part[1..].chars().all(|c| c.is_ascii_hexdigit()) {
                    *counts.entry(part.to_ascii_uppercase()).or_default() += 1;
                }
            }
            let mut list: Vec<_> = counts.into_iter().collect();
            list.sort_by(|a, b| b.1.cmp(&a.1));
            found = Some(list.into_iter().take(8).filter_map(|(h, _)| u32::from_str_radix(&h[1..], 16).ok().map(rgba)).collect());
        }
    });
    if let Some(colors) = &found {
        if colors.is_empty() { fullapp_ui::control::note(ui, "No colours outside the theme are used on your pages."); }
        ui.horizontal_wrapped(|ui| {
            for c in colors {
                let (rect, r) = ui.allocate_exact_size(vec2(28.0, 28.0), egui::Sense::click());
                ui.painter().rect_filled(rect, 6, crate::render::c32(*c));
                if r.on_hover_text(format!("Add {} as a custom colour", hex(*c))).clicked() {
                    let n = draft.theme.colors.len().saturating_sub(15);
                    draft.theme.colors.push(ThemeColor { name: format!("Custom Color {n}"), light: *c, dark: *c });
                }
            }
        });
    }
    ui.data_mut(|d| match found { Some(v) => d.insert_temp(id, v), None => d.remove::<Vec<[u8; 4]>>(id) });
}

fn preset_card(ui: &mut Ui, title: &str, heading: &str, body: &str, colors: [[u8; 4]; 8], selected: bool) -> bool {
    let mut clicked = false;
    egui::Frame::new().inner_margin(egui::Margin::symmetric(16, 14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).font(fullapp_ui::control::bold(13.0)).color(TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut on = selected;
                if ui.checkbox(&mut on, "").clicked() { clicked = true; }
            });
        });
        ui.add_space(10.0);
        let half = (ui.available_width() - 8.0) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (font, role, bold) in [(heading, "Headers", true), (body, "Body Font", false)] {
                let (rect, _) = ui.allocate_exact_size(vec2(half, 64.0), egui::Sense::hover());
                ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_ui::control::EDITOR_CARD_BORDER), egui::StrokeKind::Inside);
                ui.painter().text(rect.left_top() + vec2(10.0, 22.0), egui::Align2::LEFT_CENTER, font,
                    if bold { fullapp_ui::control::bold(18.0) } else { egui::FontId::proportional(16.0) }, TEXT);
                ui.painter().text(rect.left_top() + vec2(10.0, 47.0), egui::Align2::LEFT_CENTER, role, egui::FontId::proportional(12.0), MUTED);
            }
        });
        for (caption, start) in [("Brand Colors", 0usize), ("Utility Colors", 4)] {
            ui.add_space(10.0);
            ui.label(RichText::new(caption).size(12.5).color(MUTED));
            for row in 0..2 {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for col in 0..2 {
                        let i = start + if start == 0 { row * 2 + col } else { [[0, 1], [2, 3]][row][col] };
                        let (rect, _) = ui.allocate_exact_size(vec2(half, 44.0), egui::Sense::hover());
                        ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_ui::control::EDITOR_CARD_BORDER), egui::StrokeKind::Inside);
                        ui.painter().text(rect.left_center() + vec2(14.0, 0.0), egui::Align2::LEFT_CENTER, BRAND[i], egui::FontId::proportional(13.0), TEXT);
                        let sw = egui::Rect::from_center_size(rect.right_center() - vec2(22.0, 0.0), vec2(24.0, 24.0));
                        ui.painter().rect(sw, 6, crate::render::c32(colors[i]), Stroke::new(1.0, fullapp_ui::control::EDITOR_FIELD_BORDER), egui::StrokeKind::Inside);
                    }
                });
            }
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Accent Colors").size(12.5).color(MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(LUCIDE_CHEVRON_RIGHT.to_string()).font(egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into()))).color(MUTED));
            });
        });
    });
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment([r.left_top(), r.right_top()], Stroke::new(1.0, fullapp_ui::control::EDITOR_CARD_BORDER));
    clicked
}

fn explore_tab(ui: &mut Ui, draft: &mut Draft, current: &Theme) {
    // The utility colours in the order the cards show them.
    let order = ["Primary", "Secondary", "Tertiary", "Alternate", "Primary Text", "Primary Background", "Secondary Text", "Secondary Background"];
    let pick = |theme: &Theme| order.map(|n| theme.colors.iter().find(|c| c.name == n).map(|c| c.light).unwrap_or([0, 0, 0, 255]));
    egui::Frame::new().stroke(Stroke::new(1.0, fullapp_ui::control::EDITOR_CARD_BORDER)).corner_radius(10).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if preset_card(ui, "Current Theme", &current.heading_font, &current.body_font, pick(current), draft.preset.is_none()) {
            draft.preset = None;
            draft.theme = current.clone();
        }
        for (i, preset) in PRESETS.iter().enumerate() {
            ui.push_id(i, |ui| {
                if preset_card(ui, preset.name, preset.heading, preset.body, preset.colors.map(rgba), draft.preset == Some(i)) {
                    draft.preset = Some(i);
                    draft.theme = apply_preset(current, preset);
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_coolors_and_extraction_fill_the_brand_colours() {
        let theme = Theme::default();
        let next = apply_preset(&theme, &PRESETS[0]);
        assert_eq!(next.heading_font, "Outfit");
        assert_eq!(next.color("Primary", false), [0x6F, 0x61, 0xEF, 255]);
        assert_eq!(next.color("Accent 1", false)[3], 0x4C);
        let palette = parse_coolors("https://coolors.co/264653-2a9d8f-e9c46a-f4a261-e76f51");
        assert_eq!(palette.len(), 5);
        assert_eq!(apply_palette(&theme, &palette).color("Tertiary", false), [0xE9, 0xC4, 0x6A, 255]);
        let mut img = image::RgbaImage::new(40, 40);
        for (x, _, p) in img.enumerate_pixels_mut() { *p = if x < 20 { image::Rgba([200, 30, 40, 255]) } else { image::Rgba([30, 60, 200, 255]) }; }
        let colors = extract_colors(&img, 4);
        assert_eq!(colors.len(), 2);
        // Coolors' Object export becomes Custom colours, in order, named by its keys (round16).
        let entries = parse_coolors_object(COOLORS_EXAMPLE);
        let names: Vec<&str> = entries.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["Rich Black FOGRA 39", "Blue", "Turquoise", "Cultured", "Cerise"]);
        let mut imported = theme.clone();
        import_coolors(&mut imported, &entries);
        assert_eq!(imported.colors.len(), theme.colors.len() + 5);
        assert_eq!(imported.color("Primary", false), theme.color("Primary", false));
        let blue = imported.colors.iter().find(|c| c.name == "Blue").unwrap();
        assert_eq!(blue.light, [0x3A, 0x28, 0xDE, 255]);
    }
}
