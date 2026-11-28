use crate::editor::code::custom::Parameter;
use crate::editor::data::sources::SourceFile;
use crate::editor::tone::ff;
use egui::{vec2, Align2, Color32, FontId, Rect, RichText, Sense, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, colors, Role};
use crate::editor::code::check::Checker;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use crate::editor::data::schema::SchemaUi;

const LUCIDE: &str = "lucide-light";

pub const FUNCTION_TYPES: &[&str] = &["Integer", "Double", "Boolean", "String", "ImagePath", "VideoPath", "AudioPath", "Color", "DocumentReference",
    "Document", "JSON", "DateTime", "TimestampRange", "LatLng", "GooglePlace", "Data Type", "Enum", "SQLiteRow", "UploadedFile", "Built-in Enum"];
pub const ACTION_TYPES: &[&str] = &["Integer", "Double", "Boolean", "String", "ImagePath", "VideoPath", "AudioPath", "Color", "DocumentReference",
    "Document", "JSON", "DateTime", "TimestampRange", "LatLng", "GooglePlace", "Data Type", "Enum", "SQLiteRow", "UploadedFile", "Built-in Enum", "Action"];
pub const WIDGET_TYPES: &[&str] = &["Icon", "Integer", "Double", "String", "ImagePath", "VideoPath", "AudioPath", "Boolean", "Color", "DocumentReference",
    "Document", "DateTime", "JSON", "TimestampRange", "LatLng", "GooglePlace", "Enum", "Data Type", "SQLite Row", "Uploaded File (Bytes)", "Action",
    "Widget Builder", "Child Widget", "Custom Class", "Custom Enum", "Built-in Enum"];

pub fn stored(label: &str) -> String {
    match label { "Integer" => "int", "Double" => "double", "Boolean" => "bool", other => other }.to_string()
}
pub fn label(ty: &str) -> &str {
    match ty { "int" => "Integer", "double" => "Double", "bool" => "Boolean", "" => "", other => other }
}

fn type_icon(label: &str) -> char {
    match label {
        "Integer" => '\u{e0ef}', "Double" => '\u{e132}', "Boolean" => '\u{e18b}', "String" => '\u{e198}', "ImagePath" => '\u{e0f6}',
        "VideoPath" => '\u{e1a5}', "AudioPath" => '\u{e55a}', "Color" => '\u{e1dd}', "DocumentReference" | "Document" => '\u{e0ad}',
        "JSON" | "Data Type" => '\u{e36a}', "DateTime" => '\u{e24e}', "TimestampRange" => '\u{e2bd}', "LatLng" => '\u{e111}', "GooglePlace" => '\u{e53d}',
        "Enum" | "Built-in Enum" => '\u{e106}', "SQLiteRow" | "SQLite Row" => '\u{e58a}', "UploadedFile" | "Uploaded File (Bytes)" => '\u{e32a}',
        "Action" => crate::studio::LUCIDE_ZAP, "Widget Builder" => '\u{e2ad}', "Child Widget" => '\u{e66c}', "Custom Class" | "Custom Enum" => '\u{e293}',
        "Icon" => '\u{e154}', _ => '\u{e198}',
    }
}

#[derive(Clone, Default)]
pub struct Draft {
    pub file: SourceFile,
    pub base: SourceFile,
    pub tab: usize,
    pub return_folded: bool,
    pub arguments_folded: bool,
    pub folded: Vec<bool>,
    pub delete_prompt: bool,
    pub duplicate_prompt: bool,
    pub discard_prompt: bool,
    pub boilerplate: bool,
    pub copilot: String,
    pub preview: [String; 2],
    pub error: Option<String>,
    pub index: usize,
    pub uses: usize,
}

fn kind(file: &SourceFile) -> (&'static str, &'static str) {
    match file.category.as_str() { "Widgets" => ("Widget", "widget"), "Functions" => ("Function", "function"), _ => ("Action", "action") }
}

fn draft_id(path: &str) -> egui::Id { egui::Id::new(("custom_editor", path.to_string())) }

pub fn audit(ctx: &egui::Context, editor: &mut Editor, index: usize, name: &str) {
    let saved = editor.project.custom_code[index].clone();
    let path = crate::editor::data::sources::source_path(&saved);
    let mut draft = Draft { file: saved.clone(), base: saved, preview: ["200.0".into(), "200.0".into()], ..Default::default() };
    if name.contains("-arg") || name.contains("-argtype") {
        draft.file.parameters.push(Parameter { name: String::new(), ty: "String".into(), is_list: false, nullable: true });
        draft.folded.push(false);
    }
    if name.contains("-return") { draft.file.return_type = String::new(); }
    if name.contains("-copilot") || name.contains("-preview") { draft.tab = 1; }
    draft.delete_prompt = name.contains("-delete");
    draft.duplicate_prompt = name.contains("-duplicate");
    draft.discard_prompt = name.contains("-discard");
    draft.boilerplate = name.contains("-boilerplate");
    ctx.data_mut(|d| {
        d.insert_temp(draft_id(&path), draft);
        if name.contains("-type") && !name.contains("-argtype") { d.insert_temp(egui::Id::new("custom_editor_open_menu"), "return".to_string()); }
        if name.contains("-argtype") { d.insert_temp(egui::Id::new("custom_editor_open_menu"), "arg0".to_string()); }
    });
}

fn lucide(ui: &Ui, pos: egui::Pos2, glyph: char, size: f32, color: Color32) {
    ui.painter().text(pos, Align2::CENTER_CENTER, glyph.to_string(), FontId::new(size, egui::FontFamily::Name(LUCIDE.into())), color);
}

fn icon_button(ui: &mut Ui, rect: Rect, glyph: char, tip: &str, id: impl std::hash::Hash) -> egui::Response {
    let r = ui.interact(rect, ui.id().with(("ce-icon", id)), Sense::click());
    let [hover, text, muted] = colors(ui, [Role::BuildCodeHover, Role::FormText, Role::BuildCodeMuted]);
    if r.hovered() { ui.painter().rect_filled(rect, 6, hover); }
    lucide(ui, rect.center(), glyph, 15.0, if r.hovered() { text } else { muted });
    r.on_hover_text(tip)
}

fn outline(ui: &mut Ui, glyph: char, text: &str) -> egui::Response {
    let font = FontId::proportional(13.0);
    let [ink, hover, edge] = colors(ui, [Role::FormText, Role::BuildCodeOutlineHover, Role::BuildCodeBorder]);
    let w = ui.painter().layout_no_wrap(text.into(), font.clone(), ink).size().x + 50.0;
    let (rect, r) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    if r.hovered() { ui.painter().rect_filled(rect, 6, hover); }
    ui.painter().rect_stroke(rect, 6, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    lucide(ui, egui::pos2(rect.left() + 23.0, rect.center().y), glyph, 14.0, ink);
    ui.painter().text(egui::pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, text, font, ink);
    r
}

fn section(ui: &mut Ui, title: &str, folded: &mut bool, id: &str) {
    let (row, r) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    let [text, muted] = colors(ui, [Role::FormText, Role::BuildCodeMuted]);
    ui.painter().text(row.left_center(), Align2::LEFT_CENTER, title, FontId::new(13.0, crate::render::bold_family()), text);
    lucide(ui, egui::pos2(row.right() - 8.0, row.center().y), if *folded { crate::studio::LUCIDE_CHEVRON_RIGHT } else { crate::studio::LUCIDE_CHEVRON_DOWN }, 14.0, muted);
    if ui.interact(row, ui.id().with(("ce-section", id)), Sense::click()).clicked() || r.clicked() { *folded = !*folded; }
}

fn small_label(ui: &mut Ui, text: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, text, FontId::proportional(12.0), color(ui, Role::BuildCodeMuted));
}

fn switch_row(ui: &mut Ui, id: &str, text: &str, bold: bool, tip: Option<&str>, on: &mut bool, height: f32) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let font = if bold { FontId::new(13.0, crate::render::bold_family()) } else { FontId::proportional(13.0) };
    let ink = color(ui, if bold { Role::FormText } else { Role::BuildCodeTextSoft });
    let t = ui.painter().text(row.left_center(), Align2::LEFT_CENTER, text, font, ink);
    if let Some(tip) = tip { ui.interact(t, ui.id().with(("ce-switch", id)), Sense::hover()).on_hover_text(tip); }
    let switch = Rect::from_center_size(egui::pos2(row.right() - 17.0, row.center().y), vec2(34.0, 20.0));
    crate::editor::property::toggle(&mut ui.new_child(egui::UiBuilder::new().max_rect(switch)), on);
}

fn type_field(ui: &mut Ui, value: &mut String, types: &[&str], menu: &str) -> bool {
    let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::click());
    let [edge, text, muted] = colors(ui, [Role::BuildCodeBorder, Role::FormText, Role::BuildCodeMuted]);
    ui.painter().rect_stroke(row, 6, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let shown = label(value).to_string();
    if shown.is_empty() {
        ui.painter().text(row.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, t!("build-code-select"), FontId::proportional(13.0), text);
    } else {
        lucide(ui, row.left_center() + vec2(18.0, 0.0), type_icon(&shown), 13.0, muted);
        ui.painter().text(row.left_center() + vec2(33.0, 0.0), Align2::LEFT_CENTER, ff(&shown), FontId::proportional(13.0), text);
    }
    lucide(ui, egui::pos2(row.right() - 15.0, row.center().y), crate::studio::LUCIDE_CHEVRON_DOWN, 14.0, muted);
    let open_id = egui::Id::new("custom_editor_open_menu");
    if ui.data(|d| d.get_temp::<String>(open_id)).as_deref() == Some(menu) {
        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&hit));
        ui.data_mut(|d| d.remove::<String>(open_id));
    }
    let mut changed = false;
    let frame = egui::Frame::new().fill(color(ui, Role::BuildCodeMenu)).stroke(egui::Stroke::new(1.0, color(ui, Role::BuildCodeCardEdge))).corner_radius(8).inner_margin(egui::Margin::same(4));
    egui::Popup::menu(&hit).width(row.width()).gap(4.0).frame(frame).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        let [hover, text, muted] = colors(ui, [Role::BuildCodeHover, Role::FormText, Role::BuildCodeMuted]);
        egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for ty in types {
                let (r, h) = ui.allocate_exact_size(vec2(row.width() - 8.0, 32.0), Sense::click());
                if h.hovered() || shown == *ty { ui.painter().rect_filled(r, 6, hover); }
                lucide(ui, egui::pos2(r.left() + 16.0, r.center().y), type_icon(ty), 13.0, muted);
                ui.painter().text(egui::pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER, ff(ty), FontId::proportional(13.0), text);
                if shown == *ty { ui.painter().text(egui::pos2(r.right() - 16.0, r.center().y), Align2::CENTER_CENTER, "✓", FontId::proportional(13.0), text); }
                if h.clicked() { *value = stored(ty); changed = true; ui.close(); }
            }
        });
    });
    changed
}

fn checks(ui: &mut Ui, list: &mut bool, nullable: &mut bool) -> bool {
    let before = (*list, *nullable);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        crate::editor::property::square_check(ui, list, &t!("build-code-is-list"), Role::BuildCodeTextSoft);
        crate::editor::property::square_check(ui, nullable, &t!("build-code-nullable"), Role::BuildCodeTextSoft);
    });
    before != (*list, *nullable)
}

pub fn workspace(local: &mut LocalRun, schema: &mut SchemaUi, code_check: &mut Checker, editor: &mut Editor, ui: &mut Ui, index: usize) {
    let saved = editor.project.custom_code[index].clone();
    let path = crate::editor::data::sources::source_path(&saved);
    let id = draft_id(&path);
    let mut draft: Draft = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| Draft { file: saved.clone(), base: saved.clone(), preview: ["200.0".into(), "200.0".into()], ..Default::default() });
    if draft.base != saved {
        if draft.file == draft.base { draft.file = saved.clone(); }
        draft.base = saved.clone();
    }
    let (noun, lower) = kind(&saved);
    draft.index = index;
    draft.uses = crate::editor::code::custom::editor_usages(editor, &saved).len();
    let widget = saved.category == "Widgets";
    let dirty = draft.file != saved;
    let bounds = ui.available_rect_before_wrap();
    let right = Rect::from_min_max(egui::pos2(bounds.right() - 338.0, bounds.top()), bounds.max);
    let left = Rect::from_min_max(bounds.min, egui::pos2(right.left() - 7.0, bounds.bottom()));
    let mut save = false;
    let mut remove = false;
    let mut duplicate = false;
    let mut toast: Option<String> = None;
    let check_state = code_check.state();
    let mut recheck = false;
    let goto = editor.file_editor.goto_line.take_if(|(p, _)| *p == path).map(|(_, line)| line);
    if goto.is_some() {
        draft.tab = 0;
    }

    let [surface, border, text, muted, accent, on_accent, edge, red] = colors(ui, [Role::FormSurface, Role::BuildCodeBorder, Role::FormText, Role::BuildCodeMuted, Role::Accent, Role::AccentText, Role::BuildCodeBorder, Role::BuildEditorRed]);
    ui.scope_builder(egui::UiBuilder::new().id_salt(("custom_settings", &path)).max_rect(right), |ui| {
        ui.set_clip_rect(right);
        egui::Frame::new().fill(surface).stroke(egui::Stroke::new(1.0, border)).corner_radius(12).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_min_height((right.height() - 2.0).max(0.0));
            ui.set_width((right.width() - 2.0).max(0.0));
            let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
            let mut x = head.left() + 24.0;
            let y = head.center().y;
            if icon_button(ui, Rect::from_center_size(egui::pos2(x, y), vec2(26.0, 30.0)), '\u{e0cb}', &crate::editor::code::file_editor::references_tip(), "refs").clicked() {
                editor.file_editor.references = !editor.file_editor.references;
            }
            x += 32.0;
            if icon_button(ui, Rect::from_center_size(egui::pos2(x, y), vec2(26.0, 30.0)), '\u{e129}', &t!("build-code-manage-project-dependencies"), "deps").clicked() { toast = Some(t!("build-code-dependencies-are-managed-in-settings")); }
            x += 32.0;
            let vs = Rect::from_center_size(egui::pos2(x, y), vec2(26.0, 30.0));
            let vr = ui.interact(vs, ui.id().with("ce-vscode"), Sense::click());
            let stroke = egui::Stroke::new(1.6, if vr.hovered() { text } else { muted });
            let c = vs.center();
            for (a, b) in [((5.0, -7.0), (5.0, 7.0)), ((5.0, -7.0), (-4.0, 1.5)), ((5.0, 7.0), (-4.0, -1.5)), ((-6.5, -3.5), (-4.0, -1.5)), ((-6.5, 3.5), (-4.0, 1.5))] {
                ui.painter().line_segment([c + vec2(a.0, a.1), c + vec2(b.0, b.1)], stroke);
            }
            if vr.on_hover_text(t!("build-code-open-in-vs-code")).clicked() { toast = Some(t!("build-code-vs-code-needs-extension")); }
            if saved.category != "Functions" {
                x += 32.0;
                if icon_button(ui, Rect::from_center_size(egui::pos2(x, y), vec2(26.0, 30.0)), '\u{e206}', &t!("build-code-view-boilerplate-code"), "boiler").clicked() { draft.boilerplate = true; }
            }
            let save_rect = Rect::from_min_size(egui::pos2(head.right() - 70.0, y - 16.0), vec2(62.0, 32.0));
            let s = ui.interact(save_rect, ui.id().with("ce-save"), Sense::click());
            ui.painter().rect_filled(save_rect, 6, if dirty { accent } else { color(ui, Role::BuildCodeSaveDisabled) });
            ui.painter().text(save_rect.center(), Align2::CENTER_CENTER, t!("save"), FontId::proportional(13.5), if dirty { on_accent } else { color(ui, Role::BuildCodeSaveDisabledText) });
            if s.on_hover_text(t!("build-code-save-shortcut")).clicked() && dirty { save = true; }
            if dirty {
                let cancel = Rect::from_min_size(egui::pos2(save_rect.left() - 84.0, y - 16.0), vec2(76.0, 32.0));
                let c = ui.interact(cancel, ui.id().with("ce-cancel"), Sense::click());
                ui.painter().rect_stroke(cancel, 6, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
                ui.painter().text(cancel.center(), Align2::CENTER_CENTER, t!("cancel"), FontId::proportional(13.5), text);
                if c.clicked() { draft.discard_prompt = true; }
            }
            if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) && dirty { save = true; }
            egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 6, bottom: 12 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::vertical().id_salt(("ce-settings", &path)).auto_shrink([false, false]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if widget && draft.tab == 1 {
                        preview_settings(ui, &mut draft);
                    } else {
                        settings(ui, &mut draft, noun, &mut duplicate);
                    }
                    if let Some(error) = &draft.error { ui.add_space(8.0); ui.colored_label(red, RichText::new(error).size(12.0)); }
                });
            });
        });
    });

    ui.scope_builder(egui::UiBuilder::new().id_salt(("custom_code", &path)).max_rect(left), |ui| {
        ui.set_clip_rect(left);
        egui::Frame::new().fill(surface).stroke(egui::Stroke::new(1.0, border)).corner_radius(12).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_min_height((left.height() - 2.0).max(0.0));
            ui.set_width((left.width() - 2.0).max(0.0));
            let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
            let second = if widget { t!("build-code-preview-widget") } else { t!("build-code-code-copilot") };
            let first = match noun { "Widget" => t!("build-code-widget-code"), "Function" => t!("build-code-function-code"), _ => t!("build-code-action-code") };
            let mut tx = bar.left() + 16.0;
            for (i, name) in [first, second].iter().enumerate() {
                let on = draft.tab == i;
                let font = if on { FontId::new(13.0, crate::render::bold_family()) } else { FontId::proportional(13.0) };
                let w = ui.painter().layout_no_wrap(name.clone(), font.clone(), text).size().x;
                let r = Rect::from_min_size(egui::pos2(tx, bar.top()), vec2(w, bar.height()));
                ui.painter().text(egui::pos2(tx, bar.center().y - 2.0), Align2::LEFT_CENTER, name, font, if on { text } else { muted });
                if on { ui.painter().line_segment([egui::pos2(tx, bar.bottom() - 1.0), egui::pos2(tx + w, bar.bottom() - 1.0)], egui::Stroke::new(2.0, accent)); }
                if ui.interact(r, ui.id().with(("ce-tab", i)), Sense::click()).clicked() { draft.tab = i; }
                tx += w + 24.0;
            }
            let iy = bar.center().y;
            if widget && draft.tab == 1 {
                icon_button(ui, Rect::from_center_size(egui::pos2(bar.right() - 24.0, iy), vec2(28.0, 28.0)), '\u{e145}', &t!("build-code-recompile-preview"), "recompile");
            } else {
                let analyzer = match &check_state {
                    crate::editor::code::check::State::Idle => t!("build-code-analyzer-checks-on-save"),
                    crate::editor::code::check::State::Running => t!("build-code-analyzer-checking"),
                    crate::editor::code::check::State::Done { errors: 0, .. } => t!("build-code-analyzer-no-errors"),
                    crate::editor::code::check::State::Done { errors: 1, .. } => t!("build-code-analyzer-one-error"),
                    crate::editor::code::check::State::Done { errors, .. } => t!("build-code-analyzer-errors", count = errors.to_string()),
                    crate::editor::code::check::State::NoSdk => no_sdk_note(),
                    crate::editor::code::check::State::Failed(e) => t!("build-code-analyzer-failed", error = e.clone()),
                };
                let analyzer_rect = Rect::from_center_size(egui::pos2(bar.right() - 104.0, iy), vec2(28.0, 28.0));
                if check_state == crate::editor::code::check::State::Running {
                    egui::Spinner::new().size(14.0).color(muted).paint_at(ui, Rect::from_center_size(analyzer_rect.center(), vec2(14.0, 14.0)));
                    ui.interact(analyzer_rect, ui.id().with("ce-analyzer-busy"), Sense::hover()).on_hover_text(&analyzer);
                } else {
                    icon_button(ui, analyzer_rect, '\u{e06c}', &analyzer, "analyzer");
                }
                if icon_button(ui, Rect::from_center_size(egui::pos2(bar.right() - 64.0, iy), vec2(28.0, 28.0)), '\u{e148}', &t!("build-code-restart-analyzer"), "restart").clicked() { recheck = true; }
                if icon_button(ui, Rect::from_center_size(egui::pos2(bar.right() - 24.0, iy), vec2(28.0, 28.0)), '\u{e182}', &t!("build-code-format-code"), "format").clicked() {
                    draft.file.source = draft.file.source.lines().map(|l| l.trim_end()).collect::<Vec<_>>().join("\n") + "\n";
                }
            }
            ui.painter().hline(bar.left()..=bar.right(), bar.bottom(), egui::Stroke::new(1.0, border));
            if draft.tab == 0 {
                let mut marks: std::collections::BTreeMap<usize, Vec<String>> = std::collections::BTreeMap::new();
                if draft.file.source == saved.source {
                    for (line, errors) in crate::editor::code::check::errors_in(&editor.project, &saved.name) {
                        marks.entry(line).or_default().extend(errors.iter().map(|e| format!("{} ({})", e.message, e.code)));
                    }
                }
                if crate::export::codegen::custom_rewrite::is_dart(&draft.file) {
                    for (line, message) in crate::export::codegen::custom_rewrite::leftovers(&editor.project, &draft.file.source) {
                        marks.entry(line).or_default().push(message);
                    }
                }
                if let Some(error) = crate::editor::code::custom::syntax_error(&draft.file.source) {
                    let line = error.strip_prefix("line ").and_then(|r| r.split(':').next()).and_then(|n| n.parse::<usize>().ok()).unwrap_or(1);
                    let message = error.split_once(": ").map(|(_, m)| m.to_string()).unwrap_or(error.clone());
                    marks.entry(line).or_default().push(message);
                }
                let note = (check_state == crate::editor::code::check::State::NoSdk).then(no_sdk_note);
                code(ui, &mut draft.file.source, &path, &marks, note.as_deref(), goto);
            } else if widget {
                preview(ui, &mut toast);
            } else {
                copilot(ui, &mut draft.copilot, lower, &mut toast);
            }
        });
    });

    if draft.discard_prompt {
        let mut close = false;
        egui::Modal::new(egui::Id::new(("ce-discard", &path))).show(ui.ctx(), |ui| {
            ui.set_width(330.0);
            let [text, accent, on_accent] = colors(ui, [Role::FormText, Role::Accent, Role::AccentText]);
            ui.label(RichText::new(t!("build-code-discard-current-changes")).font(FontId::new(14.0, crate::render::bold_family())).color(text));
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(t!("yes")).color(on_accent)).fill(accent).min_size(vec2(54.0, 32.0))).clicked() { draft.file = saved.clone(); draft.folded = vec![false; saved.parameters.len()]; draft.error = None; close = true; }
                if ui.add(egui::Button::new(t!("cancel")).min_size(vec2(76.0, 32.0))).clicked() { close = true; }
            });
        });
        if close { draft.discard_prompt = false; }
    }
    if draft.duplicate_prompt {
        let mut close = false;
        egui::Modal::new(egui::Id::new(("ce-duplicate", &path))).show(ui.ctx(), |ui| {
            ui.set_width(350.0);
            let [text, accent, on_accent] = colors(ui, [Role::FormText, Role::Accent, Role::AccentText]);
            let question = match lower { "widget" => t!("build-code-duplicate-widget-question", name = saved.name.clone()), "function" => t!("build-code-duplicate-function-question", name = saved.name.clone()), _ => t!("build-code-duplicate-action-question", name = saved.name.clone()) };
            ui.label(RichText::new(question).font(FontId::new(14.0, crate::render::bold_family())).color(text));
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(t!("yes")).color(on_accent)).fill(accent).min_size(vec2(54.0, 32.0))).clicked() { duplicate = true; close = true; }
                if ui.add(egui::Button::new(t!("cancel")).min_size(vec2(76.0, 32.0))).clicked() { close = true; }
            });
        });
        if close { draft.duplicate_prompt = false; }
    }
    if draft.delete_prompt {
        let mut close = false;
        let shown = if widget { let mut c = saved.name.chars(); c.next().map(|f| f.to_lowercase().collect::<String>() + c.as_str()).unwrap_or_default() } else { saved.name.clone() };
        egui::Modal::new(egui::Id::new(("ce-delete", &path))).show(ui.ctx(), |ui| {
            ui.set_width(350.0);
            let [text, soft, on_accent, danger] = colors(ui, [Role::FormText, Role::TextMuted, Role::AccentText, Role::BuildCodeDanger]);
            let question = match lower { "widget" => t!("build-code-delete-widget-question", name = shown.clone()), "function" => t!("build-code-delete-function-question", name = shown.clone()), _ => t!("build-code-delete-action-question", name = shown.clone()) };
            ui.label(RichText::new(question).font(FontId::new(14.0, crate::render::bold_family())).color(text));
            if draft.uses > 0 { ui.add_space(6.0); ui.label(RichText::new(t!("build-code-uses", count = draft.uses.to_string())).size(12.5).color(soft)); }
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let delete = ui.add_enabled(draft.uses == 0, egui::Button::new(RichText::new(t!("delete")).color(on_accent)).fill(danger).min_size(vec2(72.0, 32.0)))
                    .on_disabled_hover_text(t!("build-code-remove-uses-before-deleting"));
                if delete.clicked() { remove = true; close = true; }
                if ui.add(egui::Button::new(t!("cancel")).min_size(vec2(76.0, 32.0))).clicked() { close = true; }
            });
        });
        if close { draft.delete_prompt = false; }
    }
    if draft.boilerplate {
        let mut close = false;
        let code_text = crate::editor::code::custom::boilerplate(&crate::export::codegen::Names::STANDARD, &draft.file);
        egui::Modal::new(egui::Id::new(("ce-boilerplate", &path))).show(ui.ctx(), |ui| {
            ui.set_width(786.0);
            let [text, muted, soft, edge, accent, on_accent] = colors(ui, [Role::FormText, Role::BuildCodeMuted, Role::BuildCodeTextSoft, Role::BuildCodeBorder, Role::Accent, Role::AccentText]);
            let (title, signature) = match lower {
                "widget" => (t!("build-code-boilerplate-widget-code"), t!("build-code-widget-signature-expected")),
                "function" => (t!("build-code-boilerplate-function-code"), t!("build-code-function-signature-expected")),
                _ => (t!("build-code-boilerplate-action-code"), t!("build-code-action-signature-expected")),
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).font(FontId::new(19.0, crate::render::bold_family())).color(text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new(crate::studio::LUCIDE_X.to_string()).family(egui::FontFamily::Name(LUCIDE.into())).size(16.0).color(muted)).frame(false)).clicked() { close = true; }
                });
            });
            ui.add_space(14.0);
            ui.label(RichText::new(signature).size(13.0).color(soft));
            ui.add_space(14.0);
            let orange = color(ui, Role::BuildCodeCaution);
            egui::Frame::new().fill(orange.gamma_multiply(0.08)).stroke(egui::Stroke::new(1.0, orange.gamma_multiply(0.35))).corner_radius(8).inner_margin(egui::Margin { left: 14, right: 14, top: 11, bottom: 11 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::studio::LUCIDE_TRIANGLE_ALERT.to_string()).family(egui::FontFamily::Name(LUCIDE.into())).size(15.0).color(orange));
                    ui.label(RichText::new(t!("build-code-replaces-all-existing-code")).size(13.0).color(text));
                });
            });
            ui.add_space(16.0);
            egui::Frame::new().stroke(egui::Stroke::new(1.0, edge)).corner_radius(8).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(450.0);
                egui::ScrollArea::vertical().id_salt("ce-boilerplate-scroll").max_height(450.0).auto_shrink([false, true]).show(ui, |ui| ui.horizontal_top(|ui| {
                    let numbers = (1..=code_text.lines().count().max(1)).map(|n| n.to_string()).collect::<Vec<_>>().join("\n");
                    let mut job = egui::text::LayoutJob::simple(numbers, FontId::monospace(12.0), muted, f32::INFINITY);
                    job.sections[0].format.line_height = Some(18.0);
                    ui.label(job);
                    ui.add_space(18.0);
                    let highlighted = crate::editor::code::file_editor::source_highlight(ui.visuals(), &code_text);
                    ui.add(egui::Label::new(highlighted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if ui.add(egui::Button::new(RichText::new(crate::studio::LUCIDE_COPY.to_string()).family(egui::FontFamily::Name(LUCIDE.into())).size(14.0).color(muted))).on_hover_text(t!("copy")).clicked() { ui.ctx().copy_text(code_text.clone()); }
                    });
                }));
            });
            ui.add_space(24.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(t!("build-code-copy-to-editor")).color(on_accent)).fill(accent).min_size(vec2(140.0, 32.0))).clicked() { draft.file.source = code_text.clone(); draft.tab = 0; close = true; }
                if ui.add(egui::Button::new(t!("cancel")).min_size(vec2(76.0, 32.0))).clicked() { close = true; }
            });
        });
        if close { draft.boilerplate = false; }
    }

    if let Some(text) = toast { editor.toast(text); }
    if recheck {
        crate::editor::code::check::request_for_app(local, code_check, editor, true, Some(ui.ctx().clone()));
        editor.toast(t!("build-code-analyzer-restarted"));
    }
    if remove {
        editor.project.scope().custom_code.remove(index);
        ui.data_mut(|d| d.remove::<Draft>(id));
        crate::editor::code::file_editor::close(editor);
        return;
    }
    if duplicate {
        let mut copy = saved.clone();
        let taken = |n: &str| editor.project.custom_code.iter().any(|f| f.name == n);
        copy.name = (1..).map(|i| if i == 1 { format!("{}Copy", saved.name) } else { format!("{}Copy{i}", saved.name) }).find(|n| !taken(n)).unwrap();
        if copy.category == "Functions" { crate::editor::code::custom::managed_function(&crate::export::codegen::Names::STANDARD, &mut copy); }
        editor.project.scope().custom_code.push(copy);
        ui.data_mut(|d| d.insert_temp(id, draft));
        return;
    }
    if save {
        let mut file = draft.file.clone();
        if file.name != saved.name && file.category != "Functions" {
            let (old, new) = if file.category == "Widgets" { (crate::export::codegen::pascal(&saved.name), crate::export::codegen::pascal(&file.name)) } else { (saved.name.clone(), file.name.clone()) };
            file.source = crate::editor::data::sources::rename_identifier(&file.source, &old, &new);
        }
        if file.category == "Functions" { crate::editor::code::custom::managed_function(&crate::export::codegen::Names::STANDARD, &mut file); }
        if crate::export::codegen::custom_rewrite::is_dart(&file) {
            let (text, changes) = crate::export::codegen::custom_rewrite::to_standard(&editor.project, &file.source);
            if !changes.is_empty() {
                file.source = text;
                editor.toast(t!("build-code-saved-with-standard-names", names = changes.join(", ")));
            }
        }
        let others: Vec<SourceFile> = editor.project.custom_code.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, f)| f.clone()).chain(std::iter::once(file.clone())).collect();
        match crate::editor::data::sources::source_error(&file, &others) {
            Some(error) => draft.error = Some(error.to_string()),
            None => {
                if file.name != saved.name {
                    crate::editor::code::custom::rename_references(editor.project.scope(), &file.category, &saved.name, &file.name);
                    crate::editor::code::file_editor::rename_editor_references(&mut editor.file_editor, &file.category, &saved.name, &file.name);
                }
                editor.project.scope().custom_code[index] = file.clone();
                draft.file = file.clone();
                draft.base = file.clone();
                draft.error = None;
                editor.save();
                crate::editor::code::check::request_for_app(local, code_check, editor, false, Some(ui.ctx().clone()));
                let new_path = crate::editor::data::sources::source_path(&file);
                if new_path != path { ui.data_mut(|d| d.remove::<Draft>(id)); ui.data_mut(|d| d.insert_temp(draft_id(&new_path), draft)); crate::editor::code::file_editor::open(schema, editor, &new_path); return; }
            }
        }
    } else if draft.file.category == "Functions" && draft.file != saved && draft.tab == 0 {
        crate::editor::code::custom::managed_function(&crate::export::codegen::Names::STANDARD, &mut draft.file);
    }
    ui.data_mut(|d| d.insert_temp(id, draft));
}

fn settings(ui: &mut Ui, draft: &mut Draft, noun: &str, _duplicate: &mut bool) {
    let file = &mut draft.file;
    let (title, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let glyph = match file.category.as_str() { "Widgets" => '\u{e29c}', "Functions" => '\u{e22d}', _ => '\u{e425}' };
    let [text, muted, edge] = colors(ui, [Role::FormText, Role::BuildCodeMuted, Role::BuildCodeBorder]);
    let (heading, duplicate, delete) = match noun {
        "Widget" => (t!("build-code-custom-widget"), t!("build-code-duplicate-widget"), t!("build-code-delete-widget")),
        "Function" => (t!("build-code-custom-function-title"), t!("build-code-duplicate-function"), t!("build-code-delete-function")),
        _ => (t!("build-code-custom-action"), t!("build-code-duplicate-action"), t!("build-code-delete-action")),
    };
    lucide(ui, egui::pos2(title.left() + 7.0, title.center().y), glyph, 14.0, text);
    ui.painter().text(egui::pos2(title.left() + 22.0, title.center().y), Align2::LEFT_CENTER, heading, FontId::new(14.0, crate::render::bold_family()), text);
    ui.add_space(4.0);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let name_rect = Rect::from_min_max(row.min, egui::pos2(row.right() - 76.0, row.bottom()));
    ui.put(name_rect, egui::TextEdit::singleline(&mut file.name).id(egui::Id::new(("source_name_input", draft.index))).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(9, 0)));
    for (k, (glyph, tip)) in [(crate::studio::LUCIDE_COPY, duplicate), (crate::studio::LUCIDE_TRASH, delete)].iter().enumerate() {
        let r = Rect::from_min_size(egui::pos2(row.right() - 68.0 + k as f32 * 36.0, row.top()), vec2(32.0, 32.0));
        let h = ui.interact(r, ui.id().with(("ce-namebtn", k)), Sense::click());
        ui.painter().rect_stroke(r, 6, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
        lucide(ui, r.center(), *glyph, 14.0, if h.hovered() { text } else { muted });
        if h.on_hover_text(tip).clicked() { if k == 0 { draft.duplicate_prompt = true; } else { draft.delete_prompt = true; } }
    }
    ui.add_space(12.0);
    let file = &mut draft.file;
    ui.add_sized([ui.available_width(), 63.0], egui::TextEdit::multiline(&mut file.description).desired_rows(2).hint_text(t!("build-code-describe-your-custom-code")).margin(egui::Margin::symmetric(9, 8)));
    ui.add_space(if file.category == "Functions" { 14.0 } else { 9.0 });
    match file.category.as_str() {
        "Functions" => {
            let salt = "return";
            section(ui, &t!("build-code-return-value"), &mut draft.return_folded, salt);
            if !draft.return_folded {
                ui.add_space(5.0);
                small_label(ui, &t!("build-code-type"));
                ui.add_space(1.0);
                type_field(ui, &mut file.return_type, FUNCTION_TYPES, "return");
                ui.add_space(15.0);
                checks(ui, &mut file.return_list, &mut file.return_nullable);
            }
            ui.add_space(16.0);
            arguments(ui, draft, &t!("build-code-define-arguments"), None, false, FUNCTION_TYPES, 1);
        }
        "Widgets" => {
            switch_row(ui, "Exclude from compilation", &t!("build-code-exclude-from-compilation"), false, Some(t!("build-code-exclude-tip").as_str()), &mut file.exclude, 40.0);
            ui.add_space(6.0);
            arguments(ui, draft, &t!("build-code-define-parameters"), Some(t!("build-code-widget-must-accept-parameters").as_str()), true, WIDGET_TYPES, 2);
        }
        _ => {
            switch_row(ui, "Exclude from compilation", &t!("build-code-exclude-from-compilation"), false, Some(t!("build-code-exclude-tip").as_str()), &mut file.exclude, 40.0);
            ui.add_space(4.0);
            switch_row(ui, "Include BuildContext", &t!("build-code-include-build-context"), false, Some(t!("build-code-include-build-context-tip").as_str()), &mut file.include_context, 40.0);
            let mut on = file.return_type != "void";
            let before = on;
            ui.add_space(-3.0);
            switch_row(ui, "Return Value", &t!("build-code-return-value"), true, None, &mut on, 34.0);
            if on != before { file.return_type = if on { String::new() } else { "void".into() }; file.return_list = false; file.return_nullable = false; }
            if on {
                small_label(ui, &t!("build-code-type"));
                ui.add_space(1.0);
                type_field(ui, &mut file.return_type, FUNCTION_TYPES, "return");
                ui.add_space(15.0);
                checks(ui, &mut file.return_list, &mut file.return_nullable);
                ui.add_space(14.0);
            }
            ui.add_space(6.0);
            arguments(ui, draft, &t!("build-code-define-arguments"), Some(t!("build-code-action-must-accept-parameters").as_str()), false, ACTION_TYPES, 1);
        }
    }
}

fn no_sdk_note() -> String {
    t!("build-code-no-sdk-note")
}

fn arguments(ui: &mut Ui, draft: &mut Draft, title: &str, note: Option<&str>, parameters: bool, types: &[&str], first: usize) {
    let [text, muted, soft, card] = colors(ui, [Role::FormText, Role::BuildCodeMuted, Role::BuildCodeTextSoft, Role::BuildCodeCardEdge]);
    let salt = "arguments";
    section(ui, title, &mut draft.arguments_folded, salt);
    if draft.arguments_folded { return; }
    match note { Some(note) => { ui.add_space(5.0); small_label(ui, note); ui.add_space(8.0); } None => ui.add_space(6.0) }
    if draft.file.category == "Widgets" {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
        ui.painter().rect_stroke(r, 8, egui::Stroke::new(1.0, card), egui::StrokeKind::Inside);
        ui.painter().text(r.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, t!("build-code-width-and-height-required"), FontId::proportional(13.0), soft);
        ui.add_space(8.0);
    }
    draft.folded.resize(draft.file.parameters.len(), false);
    let mut remove = None;
    for i in 0..draft.file.parameters.len() {
        ui.push_id(("ce-arg", i), |ui| {
            egui::Frame::new().stroke(egui::Stroke::new(1.0, card)).corner_radius(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                let number = (i + first).to_string();
                let card_title = if parameters { t!("build-code-parameter-number", number = number) } else { t!("build-code-argument-number", number = number) };
                ui.painter().text(head.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, card_title, FontId::new(13.0, crate::render::bold_family()), text);
                let chevron = Rect::from_center_size(egui::pos2(head.right() - 20.0, head.center().y), vec2(22.0, 22.0));
                lucide(ui, chevron.center(), if draft.folded[i] { crate::studio::LUCIDE_CHEVRON_RIGHT } else { crate::studio::LUCIDE_CHEVRON_DOWN }, 14.0, muted);
                if ui.interact(chevron, ui.id().with("fold"), Sense::click()).clicked() { draft.folded[i] = !draft.folded[i]; }
                if !draft.folded[i] {
                    let trash = Rect::from_center_size(egui::pos2(head.right() - 46.0, head.center().y), vec2(22.0, 22.0));
                    let t = ui.interact(trash, ui.id().with("trash"), Sense::click());
                    lucide(ui, trash.center(), crate::studio::LUCIDE_TRASH, 13.0, if t.hovered() { text } else { muted });
                    if t.on_hover_text(t!("remove")).clicked() { remove = Some(i); }
                    ui.painter().hline(head.left()..=head.right(), head.bottom(), egui::Stroke::new(1.0, card));
                    egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 12, bottom: 14 }).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let p = &mut draft.file.parameters[i];
                        small_label(ui, &t!("build-code-name"));
                        ui.add_space(6.0);
                        ui.add_sized([ui.available_width(), 31.0], egui::TextEdit::singleline(&mut p.name).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(9, 0)));
                        ui.add_space(14.0);
                        small_label(ui, &t!("build-code-type"));
                        ui.add_space(6.0);
                        type_field(ui, &mut p.ty, types, &format!("arg{i}"));
                        ui.add_space(10.0);
                        checks(ui, &mut p.is_list, &mut p.nullable);
                    });
                }
            });
        });
        ui.add_space(8.0);
    }
    if let Some(i) = remove { draft.file.parameters.remove(i); draft.folded.remove(i); }
    let add = if draft.file.category == "Widgets" { t!("build-code-add-parameters") } else { t!("build-code-add-arguments") };
    if outline(ui, '\u{e13d}', &add).clicked() {
        draft.file.parameters.push(Parameter { name: String::new(), ty: "String".into(), is_list: false, nullable: true });
        draft.folded.push(false);
    }
}

fn preview_settings(ui: &mut Ui, draft: &mut Draft) {
    let (title, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let [text, soft] = colors(ui, [Role::FormText, Role::BuildCodeTextSoft]);
    lucide(ui, egui::pos2(title.left() + 7.0, title.center().y), '\u{e29c}', 14.0, text);
    ui.painter().text(egui::pos2(title.left() + 22.0, title.center().y), Align2::LEFT_CENTER, t!("build-code-custom-widget"), FontId::proportional(13.5), text);
    small_label(ui, &t!("build-code-set-preview-parameter-values"));
    ui.add_space(20.0);
    let (h, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    ui.painter().text(h.left_center(), Align2::LEFT_CENTER, t!("build-code-parameter-values"), FontId::new(14.5, crate::render::bold_family()), text);
    ui.add_space(8.0);
    ui.columns(2, |cols| {
        for (k, label) in [t!("build-code-width-double"), t!("build-code-height-double")].iter().enumerate() {
            cols[k].spacing_mut().item_spacing.y = 0.0;
            cols[k].label(RichText::new(label).size(13.0).color(soft));
            cols[k].add_space(6.0);
            cols[k].add_sized([cols[k].available_width(), 31.0], egui::TextEdit::singleline(&mut draft.preview[k]).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(9, 0)));
        }
    });
}

fn code(ui: &mut Ui, source: &mut String, path: &str, marks: &std::collections::BTreeMap<usize, Vec<String>>, note: Option<&str>, goto: Option<usize>) {
    let [red, muted] = colors(ui, [Role::BuildEditorRed, Role::BuildCodeMuted]);
    if !marks.is_empty() || note.is_some() {
        egui::Frame::new().fill(red.gamma_multiply(0.08)).inner_margin(egui::Margin { left: 16, right: 16, top: 8, bottom: 8 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 3.0;
            for (line, messages) in marks.iter().take(8) {
                for m in messages {
                    ui.label(RichText::new(t!("build-code-line-message", line = line.to_string(), message = m.clone())).size(12.0).color(red));
                }
            }
            if marks.len() > 8 { ui.label(RichText::new(t!("build-code-and-more-lines", count = (marks.len() - 8).to_string())).size(12.0).color(red)); }
            if let Some(note) = note { ui.label(RichText::new(note).size(11.5).color(muted)); }
        });
    }
    egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 12, bottom: 12 }).show(ui, |ui| {
        egui::ScrollArea::both().id_salt(("ce-code", path)).auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                let lines = source.lines().count().max(1);
                let mut job = egui::text::LayoutJob::default();
                for n in 1..=lines {
                    let color = if marks.contains_key(&n) { red } else { muted };
                    let text = if n == lines { format!("{n:>3}") } else { format!("{n:>3}\n") };
                    job.append(&text, 0.0, egui::TextFormat { font_id: FontId::monospace(12.0), color, line_height: Some(18.0), ..Default::default() });
                }
                let numbers = ui.label(job);
                if let Some(hover) = ui.ctx().pointer_hover_pos().filter(|p| numbers.rect.contains(*p)) {
                    let line = ((hover.y - numbers.rect.top()) / 18.0) as usize + 1;
                    if let Some(messages) = marks.get(&line) {
                        numbers.on_hover_text(messages.join("\n"));
                    }
                }
                ui.add_space(24.0);
                let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _w: f32| {
                    let job = underline_lines(crate::editor::code::file_editor::source_highlight(ui.visuals(), text.as_str()), text.as_str(), marks, red);
                    ui.fonts_mut(|f| f.layout_job(job))
                };
                let id = egui::Id::new(("ce-source", path));
                let out = egui::TextEdit::multiline(source).id(id).code_editor().frame(false).font(FontId::monospace(13.0))
                    .layouter(&mut layouter).desired_width((ui.available_width() - 8.0).max(240.0)).desired_rows(40).margin(egui::Margin::ZERO).show(ui);
                if let Some(line) = goto {
                    let at = egui::text::CCursor::new(line_start(source, line));
                    let mut state = out.state;
                    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(at)));
                    state.store(ui.ctx(), id);
                    out.response.request_focus();
                    let row = out.galley.pos_from_cursor(at).translate(out.galley_pos.to_vec2());
                    ui.scroll_to_rect(row.expand2(vec2(0.0, 36.0)), Some(egui::Align::Center));
                }
            });
        });
    });
}

pub(crate) fn line_start(text: &str, line: usize) -> usize {
    let mut index = 0;
    for (n, l) in text.split('\n').enumerate() {
        if n + 1 >= line {
            return index;
        }
        index += l.chars().count() + 1;
    }
    text.chars().count()
}

fn underline_lines(mut job: egui::text::LayoutJob, text: &str, marks: &std::collections::BTreeMap<usize, Vec<String>>, red: Color32) -> egui::text::LayoutJob {
    if marks.is_empty() {
        return job;
    }
    let starts: Vec<usize> = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
    for section in &mut job.sections {
        let line = starts.partition_point(|s| *s <= section.byte_range.start);
        if marks.contains_key(&line) && !text[section.byte_range.clone()].trim().is_empty() {
            section.format.underline = egui::Stroke::new(1.0, red);
        }
    }
    job
}

fn copilot(ui: &mut Ui, prompt: &mut String, lower: &str, toast: &mut Option<String>) {
    egui::Frame::new().inner_margin(egui::Margin { left: 24, right: 24, top: 22, bottom: 12 }).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let [text, soft, accent, on_accent, faint, hovered, hint] = colors(ui, [Role::FormText, Role::BuildCodeTextSoft, Role::Accent, Role::AccentText, Role::TextMuted, Role::BuildCodeTextHover, Role::BuildCodeHint]);
        let (describe, describe_first) = match lower {
            "widget" => (t!("build-code-describe-the-widget"), t!("build-code-describe-the-widget-first")),
            "function" => (t!("build-code-describe-the-function"), t!("build-code-describe-the-function-first")),
            _ => (t!("build-code-describe-the-action"), t!("build-code-describe-the-action-first")),
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new('\u{e412}'.to_string()).family(egui::FontFamily::Name(LUCIDE.into())).size(15.0).color(text));
            ui.label(RichText::new(t!("build-code-ai-code-assistant")).font(FontId::new(15.0, crate::render::bold_family())).color(text));
        });
        ui.add_space(10.0);
        ui.add(egui::Label::new(RichText::new(t!("build-code-copilot-sidekick")).size(13.0).color(soft)).wrap());
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            let w = ui.available_width() - 120.0;
            ui.add_sized([w, 32.0], egui::TextEdit::singleline(prompt).hint_text(describe).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(12, 0)));
            let generate = t!("build-code-generate", glyph = '\u{e412}'.to_string());
            if ui.add(egui::Button::new(RichText::new(generate).color(on_accent)).fill(accent).min_size(vec2(110.0, 32.0))).clicked() {
                *toast = Some(if prompt.trim().is_empty() { describe_first } else { t!("build-code-copilot-needs-ai-service") });
            }
        });
        ui.add_space(30.0);
        ui.label(RichText::new(t!("build-code-examples")).font(FontId::new(13.0, crate::render::bold_family())).color(text));
        ui.add_space(8.0);
        for example in [t!("build-code-example-distance"), t!("build-code-example-palindrome"), t!("build-code-example-average-rating")] {
            let (r, h) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::click());
            lucide(ui, egui::pos2(r.left() + 6.0, r.center().y), '\u{e0a2}', 13.0, faint);
            ui.painter().text(egui::pos2(r.left() + 21.0, r.center().y), Align2::LEFT_CENTER, &example, FontId::proportional(13.0), if h.hovered() { hovered } else { text });
            if h.clicked() { *prompt = example.clone(); }
        }
        ui.add_space(10.0);
        if outline(ui, '\u{e145}', &t!("build-code-more-examples")).clicked() { *toast = Some(t!("build-code-more-examples-come-from-ai")); }
        ui.add_space(26.0);
        ui.label(RichText::new(t!("build-code-results-also-depend")).size(12.0).color(hint));
    });
}

fn preview(ui: &mut Ui, toast: &mut Option<String>) {
    let rect = ui.available_rect_before_wrap();
    let c = rect.center();
    let [text, soft, accent, accent_hover, on_accent] = colors(ui, [Role::FormText, Role::BuildCodeTextSoft, Role::Accent, Role::AccentHover, Role::AccentText]);
    lucide(ui, c + vec2(0.0, -40.0), crate::studio::LUCIDE_EYE, 26.0, text);
    ui.painter().text(c + vec2(0.0, -2.0), Align2::CENTER_CENTER, t!("build-code-preview-not-ready"), FontId::new(16.0, crate::render::bold_family()), text);
    let job = egui::text::LayoutJob::simple(t!("build-code-compile-to-preview"), FontId::proportional(14.0), soft, 420.0);
    let galley = ui.painter().layout_job(job);
    let mut job2 = (*galley.job).clone();
    job2.halign = egui::Align::Center;
    let g = ui.painter().layout_job(job2);
    ui.painter().galley(c + vec2(0.0, 17.0), g, soft);
    let button = Rect::from_center_size(c + vec2(0.0, 86.0), vec2(82.0, 32.0));
    let b = ui.interact(button, ui.id().with("ce-compile"), Sense::click());
    ui.painter().rect_filled(button, 6, if b.hovered() { accent_hover } else { accent });
    ui.painter().text(button.center(), Align2::CENTER_CENTER, t!("build-code-compile"), FontId::proportional(13.5), on_accent);
    if b.clicked() { *toast = Some(t!("build-code-compiling-needs-flutter")); }
    ui.allocate_rect(rect, Sense::hover());
}
