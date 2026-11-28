pub use fullapp_build_core::editor::property::app_bar::*;
use crate::editor::property::inspector::Fresh;
use crate::studio::*;
use crate::core::bindings::{Bindings, Choice};
use crate::core::model::*;
use crate::editor::property::{color_chip, matches_query, section, toggle};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use crate::editor::Editor;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub use crate::core::model::page_options::AppBarOptions as Options;

const VISIBILITY: (&str, &str) = ("Visibility", "conditional");
const APP_BAR: (&str, &str) = ("\0AppBar", "background color elevation show default button color");
const BEHAVIOR: (&str, &str) = ("AppBar Behavior", "collapsible sliverappbar pinned floating");
const LAYOUT: (&str, &str) = ("Layout Properties", "appbar height toolbar expanded collapsed bottom section");
const TITLE: (&str, &str) = ("Title Properties", "center title use flexible space title padding");
const BACKGROUND: (&str, &str) = ("Background Properties", "add background widget edit in ui builder");
const ADDITIONAL: (&str, &str) = ("Additional Flutter Properties", "flutter");
const CODE_OPEN: &str = "AppBar(";

pub fn selected(editor: &Editor, ctx: &egui::Context) -> bool {
    editor.selected.is_none() && editor.page().is_some_and(|pg| pg.app_bar.is_some()
        && crate::editor::property::page_element(ctx, pg.id).as_deref() == Some("AppBar"))
}

pub fn tabs() -> Vec<(RightTab, &'static str, &'static str)> {
    vec![(RightTab::Properties, "\u{e924}", "Properties"), (RightTab::Actions, "\u{e906}", "Actions"), (RightTab::Animations, "\u{e13c}", "Animations")]
}

pub fn rename(editor: &mut Editor, name: &str) {
    if let Some(bar) = editor.page_mut().and_then(|pg| pg.app_bar.as_mut()) {
        bar.options.name = if name == "AppBar" { String::new() } else { name.to_string() };
    }
}

pub fn current_name(editor: &Editor) -> String {
    editor.page().and_then(|pg| pg.app_bar.as_ref()).map(|bar| name(bar).to_string()).unwrap_or_default()
}

fn label_font() -> FontId { FontId::proportional(LABEL) }

fn label(ui: &mut Ui, text: &str, tip: Option<&str>) -> egui::Response {
    let muted = color(ui, Role::TextMuted);
    let r = ui.add(egui::Label::new(RichText::new(ff(text)).color(muted).font(label_font())).selectable(false).sense(Sense::click()));
    if let Some(tip) = tip {
        let at = pos2(r.rect.center().x, r.rect.top() - 6.0);
        crate::editor::left::tip_at(ui, &r, &ff(tip), at, Align2::CENTER_BOTTOM, TIP_WRAP);
    }
    r
}

#[allow(clippy::too_many_arguments)]
fn switch_row(ui: &mut Ui, text: &str, tip: Option<&str>, var: Option<(u64, &'static str, &mut Bindings, &[Choice])>, on: &mut bool) -> bool {
    switch_row_locked(ui, text, tip, var, on, false)
}

fn switch_row_locked(ui: &mut Ui, text: &str, tip: Option<&str>, var: Option<(u64, &'static str, &mut Bindings, &[Choice])>, on: &mut bool, locked: bool) -> bool {
    let mut changed = false;
    fullapp_ui::control::horizontal(ui, 34.0, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let l = label(ui, text, tip);
        let bound = match var {
            Some((id, key, bindings, choices)) => {
                crate::core::bindings::variable_button(ui, &ff(text), id, key, VarType::Boolean, bindings, choices);
                bindings.get(key).cloned()
            }
            None => None,
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(b) = bound {
                let accent = color(ui, Role::AccentHover);
                ui.label(RichText::new(crate::core::bindings::describe(&b)).color(accent).size(12.0));
            } else {
                let r = ui.add_enabled_ui(!locked, |ui| toggle(ui, on)).inner;
                let shown = ff(text);
                r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, !locked, *on, &shown));
                if r.changed() { changed = true; }
                if l.clicked() && !locked { *on = !*on; changed = true; }
            }
        });
    });
    changed
}

fn field_title(ui: &mut Ui, text: &str, var: Option<(u64, &'static str, VarType, &mut Bindings, &[Choice])>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        label(ui, text, None);
        if let Some((id, key, ty, bindings, choices)) = var {
            crate::core::bindings::variable_button(ui, &ff(text), id, key, ty, bindings, choices);
        }
    });
}

fn bound_chip(ui: &mut Ui, key: &'static str, ty: VarType, bindings: &mut Bindings) -> bool {
    let Some(b) = bindings.get(key).cloned() else { return false };
    let chip = crate::core::bindings::chip(ui, key, crate::core::bindings::type_glyph(b.ty.unwrap_or(ty), false), &crate::core::bindings::describe(&b), false);
    if chip.removed { bindings.remove(key); }
    true
}

fn height_cell(ui: &mut Ui, bar: &mut AppBar, page: u64, key: &str, text: &str, tip: Option<&str>, infinity: bool) {
    ui.add_space(1.0);
    let top = ui.cursor().min;
    let width = ui.available_width();
    fullapp_ui::control::horizontal(ui, 21.0, |ui| { label(ui, text, tip); });
    let mut percent = in_percent(bar, key);
    let seg = Rect::from_min_size(pos2(top.x + width - 49.0, top.y + 2.0), vec2(49.0, 21.0));
    ui.painter().rect_filled(seg, 6, color(ui, Role::SurfaceRaised));
    for (i, (unit, pct)) in [("PX", false), ("%", true)].into_iter().enumerate() {
        let r = Rect::from_min_size(seg.min + vec2(2.0 + i as f32 * 23.0, 2.0), vec2(22.0, 17.0));
        let on = percent == pct;
        if on { ui.painter().rect_filled(r, 4, color(ui, Role::BuildPanelChosen)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, unit, FontId::new(10.5, crate::render::bold_family()), color(ui, if on { Role::Text } else { Role::TextMuted }));
        let resp = ui.interact(r, ui.make_persistent_id(("app-bar-unit", page, key, i)), Sense::click());
        let shown = ff(text);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, format!("{shown} {unit}")));
        if resp.clicked() && !on { percent = pct; }
    }
    let current = height(bar, key);
    let infinite = current == Some(Height::Infinite);
    let mut value = match current { Some(Height::Px(v) | Height::Percent(v)) => Some(v), _ => None };
    let edit_key = ui.make_persistent_id(("app-bar-height-text", page, key));
    let shown = value.map(|v| crate::render::shaders::dart_double(v as f64)).unwrap_or_default();
    let mut text_value: String = ui.data(|d| d.get_temp(edit_key)).unwrap_or(shown);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::PanelFieldEdge)), StrokeKind::Inside);
    let field = Rect::from_min_max(rect.min + vec2(6.0, 0.0), rect.max - vec2(if infinity { 30.0 } else { 6.0 }, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let response = child.add_sized(field.size(), egui::TextEdit::singleline(&mut text_value).frame(false).vertical_align(egui::Align::Center).id(edit_key.with("edit")));
    let mut infinite_now = infinite;
    if response.changed() {
        text_value = crate::editor::property::number_text(&text_value);
        value = text_value.trim().parse::<f32>().ok().filter(|v| v.is_finite());
        infinite_now = false;
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(edit_key, text_value.clone())); } else { ui.data_mut(|d| d.remove::<String>(edit_key)); }
    if infinity {
        let r = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(22.0, 22.0));
        let resp = ui.interact(r, ui.make_persistent_id(("app-bar-infinity", page, key)), Sense::click());
        ui.painter().text(r.center(), Align2::CENTER_CENTER, "∞", FontId::proportional(15.0), color(ui, if infinite_now { Role::Text } else { Role::TextMuted }));
        let shown = ff(text);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, infinite_now, format!("{shown} ∞")));
        if resp.clicked() { infinite_now = !infinite_now; if infinite_now { value = None; } }
    }
    if percent != in_percent(bar, key) || infinite_now != infinite || value != match current { Some(Height::Px(v) | Height::Percent(v)) => Some(v), _ => None } {
        set_height(bar, key, value, infinite_now, percent);
    }
}

fn number_field(ui: &mut Ui, salt: impl std::hash::Hash, width: f32, value: &mut f32) {
    let key = ui.make_persistent_id(("app-bar-number", salt));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| crate::render::shaders::dart_double(*value as f64));
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::PanelFieldEdge)), StrokeKind::Inside);
    let field = Rect::from_min_max(rect.min + vec2(6.0, 0.0), rect.max - vec2(6.0, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let response = child.add_sized(field.size(), egui::TextEdit::singleline(&mut text).frame(false).vertical_align(egui::Align::Center).id(key.with("edit")));
    if response.changed() {
        text = crate::editor::property::number_text(&text);
        if let Ok(v) = text.trim().parse::<f32>() { if v.is_finite() { *value = v; } }
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
}

pub fn properties(editor: &mut Editor, ui: &mut Ui) {
    let theme = editor.project.theme.clone();
    let q = editor.prop_query.clone();
    let choices = crate::editor::property::inspector::scoped_choices(editor);
    let spacing_tokens: Vec<(String, f32)> = crate::editor::theme::token_rows(&editor.project, &crate::core::project_setting::theme::SPACING).into_iter()
        .filter_map(|r| Some((r.first()?.clone(), r.get(1)?.parse::<f32>().ok()?))).collect();
    ui.data_mut(|d| d.insert_temp(egui::Id::new("right_panel_kind"), "AppBar".to_string()));
    let Some(pg) = editor.page_mut() else { return };
    let page = pg.id;
    let bindings = &mut pg.bindings;
    let Some(bar) = pg.app_bar.as_mut() else { return };
    let mut background_added = false;

    let add = |ui: &mut Ui| {
        ui.add_space(-6.0);
        let mut on = bar.options.conditional;
        if switch_row(ui, "Conditional", None, None, &mut on) {
            bar.options.conditional = on;
            if !on { bindings.remove(VISIBLE); }
        }
        if bar.options.conditional {
            crate::core::bindings::condition_box(ui, page, VISIBLE, bindings, &choices);
        }
    };
    section(ui, &q, VISIBILITY.0, VISIBILITY.1, add);

    let add = |ui: &mut Ui| {
        ui.add_space(1.0);
        if matches_query(&q, "Background Color") || matches_query(&q, "AppBar") {
            field_title(ui, "Background Color", Some((page, FILL, VarType::Color, bindings, &choices)));
            if !bound_chip(ui, FILL, VarType::Color, bindings) {
                ui.add_space(-3.0);
                ui.allocate_ui(vec2(131.0, 30.0), |ui| color_chip(ui, ("app-bar-fill", page), &mut bar.fill, &theme, ColorRef::theme("Primary")));
            }
            ui.add_space(2.0);
        }
        if matches_query(&q, "Elevation") || matches_query(&q, "AppBar") {
            field_title(ui, "Elevation", Some((page, ELEVATION, VarType::Double, bindings, &choices)));
            if !bound_chip(ui, ELEVATION, VarType::Double, bindings) {
                ui.add_space(-2.0);
                number_field(ui, ("app-bar-elevation", page), 131.0, &mut bar.elevation);
            }
            ui.add_space(4.0);
        }
        if matches_query(&q, "Show Default Button") || matches_query(&q, "AppBar") {
            switch_row(ui, "Show Default Button", Some(SHOW_DEFAULT_BUTTON_TIP), Some((page, BACK_BUTTON, bindings, &choices)), &mut bar.back_button);
            if bar.back_button || bindings.contains_key(BACK_BUTTON) {
                field_title(ui, "Default Button Color", Some((page, BUTTON_COLOR, VarType::Color, bindings, &choices)));
                if !bound_chip(ui, BUTTON_COLOR, VarType::Color, bindings) {
                    ui.add_space(-5.0);
                    ui.allocate_ui(vec2(131.0, 30.0), |ui| color_chip(ui, ("app-bar-button", page), &mut bar.button_color, &theme, ColorRef::None));
                }
            }
        }
        ui.add_space(if bar.back_button || bindings.contains_key(BACK_BUTTON) { -7.0 } else { LAST_ROW - 9.0 });
    };
    section(ui, &q, APP_BAR.0, APP_BAR.1, add);

    let add = |ui: &mut Ui| {
        switch_row(ui, "Collapsible (SliverAppBar)", Some(COLLAPSIBLE_TIP), None, &mut bar.options.collapsible);
        if bar.options.collapsible {
            switch_row(ui, "Pinned", Some(PINNED_TIP), Some((page, PINNED, bindings, &choices)), &mut bar.options.pinned);
            switch_row(ui, "Floating", Some(FLOATING_TIP), None, &mut bar.options.floating);
            if bar.options.floating { switch_row(ui, "Snap", Some(SNAP_TIP), None, &mut bar.options.snap); }
        }
        ui.add_space(LAST_ROW);
    };
    section(ui, &q, BEHAVIOR.0, BEHAVIOR.1, add);

    let add = |ui: &mut Ui| {
        if bar.options.collapsible {
            height_cell(ui, bar, page, "expanded", "Expanded Height", Some(EXPANDED_HEIGHT_TIP), true);
            height_cell(ui, bar, page, "collapsed", "Collapsed Height", Some(COLLAPSED_HEIGHT_TIP), true);
        } else {
            height_cell(ui, bar, page, "appbar", "AppBar Height", None, false);
        }
        height_cell(ui, bar, page, "toolbar", "Toolbar Height", None, true);
        let mut bottom = bar.options.bottom_height.is_some() || bar.options.infinite.iter().any(|k| k == "bottom");
        ui.add_space(1.0);
        if switch_row(ui, "Add Bottom Section", None, None, &mut bottom) {
            if bottom { set_height(bar, "bottom", Some(BOTTOM_HEIGHT), false, false); } else { set_height(bar, "bottom", None, false, false); }
        }
        if bottom { height_cell(ui, bar, page, "bottom", "Bottom Height", None, false); }
    };
    section(ui, &q, LAYOUT.0, LAYOUT.1, add);

    let add = |ui: &mut Ui| {
        switch_row(ui, "Center Title", None, Some((page, CENTER_TITLE, bindings, &choices)), &mut bar.center_title);
        if switch_row(ui, "Use Flexible Space", None, None, &mut bar.options.flexible_space) && !bar.options.flexible_space {
            bar.options.title_padding = None;
        }
        if bar.options.flexible_space {
            let mut padding = bar.options.title_padding.unwrap_or_else(|| default_title_padding(bar.center_title));
            let before = padding;
            crate::editor::property::padding_editor_labeled(ui, Some(t!("build-props-title-padding").as_str()), &mut padding, &spacing_tokens);
            if padding != before { bar.options.title_padding = Some(padding); }
        } else {
            ui.add_space(LAST_ROW);
        }
    };
    section(ui, &q, TITLE.0, TITLE.1, add);

    let add = |ui: &mut Ui| {
        let mut on = bar.options.background.is_some();
        if on {
            switch_row_locked(ui, "Add Background Widget", Some(BACKGROUND_TIP), None, &mut on, true);
            switch_row(ui, "Edit in UI Builder", None, None, &mut bar.options.edit_background);
        } else if switch_row(ui, "Add Background Widget", Some(BACKGROUND_TIP), None, &mut on) && on {
            bar.options.background = Some(Box::new(new_background()));
            background_added = true;
        }
        ui.add_space(LAST_ROW);
    };
    section(ui, &q, BACKGROUND.0, BACKGROUND.1, add);

    let add = |ui: &mut Ui| {
        additional_editor(ui, &mut bar.options.additional);
    };
    section(ui, &q, ADDITIONAL.0, ADDITIONAL.1, add);
    let _ = background_added;
}

fn additional_editor(ui: &mut Ui, text: &mut String) {
    let mono = FontId::monospace(12.0);
    let [fill, edge, keyword, muted] = fullapp_theme::colors(ui, [Role::BuildPropsCodeFill, Role::BuildPropsCodeEdge, Role::BuildPropsCodeKeyword, Role::BuildPropsCodeMuted]);
    egui::Frame::new().fill(fill).stroke(Stroke::new(1.0, edge))
        .corner_radius(8).inner_margin(egui::Margin { left: 10, right: 10, top: 5, bottom: 5 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(CODE_OPEN).font(mono.clone()).color(keyword));
        ui.label(RichText::new("  ...").font(mono.clone()).color(muted));
        ui.add(egui::TextEdit::multiline(text).frame(false).font(mono.clone()).desired_rows(1).desired_width(f32::INFINITY));
        ui.label(RichText::new(")").font(mono).color(keyword));
    });
}

pub fn actions(editor: &mut Editor, ui: &mut Ui) {
    ui.add_space(2.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(8), Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
    let font = FontId::new(13.0, crate::render::bold_family());
    let text = color(ui, Role::Text);
    let blocks = t!("build-props-action-blocks");
    let w = ui.painter().layout_no_wrap(blocks.clone(), font.clone(), text).size().x;
    let start = rect.center().x - (w + 22.0) / 2.0;
    ui.painter().text(pos2(start + 7.0, rect.center().y), Align2::CENTER_CENTER, "\u{e914}", FontId::new(14.0, egui::FontFamily::Name("flutterflow-icons".into())), text);
    ui.painter().text(pos2(start + 22.0, rect.center().y), Align2::LEFT_CENTER, blocks, font, text);
    ui.add_space(12.0);
    crate::editor::property::action_blocks_view(editor, ui);
}

pub fn animations(ui: &mut Ui) {
    ui.add_space(3.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let amber = color(ui, Role::Warning);
    ui.painter().rect(rect, CornerRadius::same(8), color(ui, Role::BuildPropsNoticeFill), Stroke::new(1.0, color(ui, Role::BuildPropsNoticeEdge)), StrokeKind::Inside);
    ui.painter().text(rect.left_center() + vec2(20.0, 0.0), Align2::CENTER_CENTER, "\u{e193}", FontId::new(16.0, egui::FontFamily::Name("lucide-light".into())), amber);
    ui.painter().text(rect.left_center() + vec2(38.0, 0.0), Align2::LEFT_CENTER, t!("build-props-animations-not-allowed-for-appbar"), FontId::proportional(13.0), color(ui, Role::Text));
}

pub fn convert_to_component(editor: &mut Editor) {
    let Some(page) = editor.page() else { return };
    let Some(bar) = page.app_bar.as_ref() else { return };
    let mut root = Node::new(Kind::Container);
    root.props.width_mode = SizeMode::Fill;
    root.props.height = height(bar, "toolbar").map(|h| h.points(56.0)).filter(|h| h.is_finite()).unwrap_or(56.0);
    *root.props.fill_mut() = bar.fill.clone();
    root.props.padding = [16.0, 0.0, 16.0, 0.0];
    *root.props.align_mut() = Align9 { x: -1, y: 0 };
    let title = crate::editor::property::app_bar_title::node(&editor.project, bar).map(|t| t.into_owned().cloned_fresh());
    if bar.leading.is_none() && bar.actions.is_empty() {
        root.children.extend(title);
    } else {
        let mut row = Node::new(Kind::Row);
        row.props.width_mode = SizeMode::Fill;
        row.children.extend(bar.leading.as_deref().map(Node::cloned_fresh));
        row.children.extend(title.map(|mut t| { t.props.flex = 1; t }));
        row.children.extend(bar.actions.iter().map(Node::cloned_fresh));
        root.children.push(row);
    }
    let name = crate::core::document_names::unique(&editor.project, "AppBarComponent", "Component", false);
    editor.project.scope().components.push(Component { id: new_id(), name: name.clone(), root });
    editor.toast(t!("build-props-converted-appbar-to", name = name));
}

pub fn save_as_template(editor: &mut Editor) {
    let Some(page) = editor.page() else { return };
    let mut template = page.clone();
    template.name = name(page.app_bar.as_ref().expect("selected")).to_string();
    template.root = Node::new(Kind::Column);
    match crate::marketplace::save(&editor.project, crate::marketplace::ItemKind::Page, &template.name.clone(), "", crate::marketplace::Content::Page(template)) {
        Ok(name) => editor.toast(t!("build-props-saved-template", name = name)),
        Err(error) => editor.toast(error),
    }
}

pub fn title_anchor(bar: &AppBar, row: Rect, whole: Rect, x: f32, s: f32) -> (egui::Pos2, Align2) {
    if bar.options.flexible_space {
        let [left, _, right, bottom] = bar.options.title_padding.unwrap_or_else(|| default_title_padding(bar.center_title));
        let y = whole.bottom() - bottom * s;
        return if bar.center_title { (pos2(whole.center().x + (left - right) * s / 2.0, y), Align2::CENTER_BOTTOM) }
            else { (pos2(whole.left() + left * s, y), Align2::LEFT_BOTTOM) };
    }
    if bar.center_title { (row.center(), Align2::CENTER_CENTER) } else { (pos2(x, row.center().y), Align2::LEFT_CENTER) }
}

pub fn paint_background(painter: &egui::Painter, bar: &AppBar, rect: Rect, corners: CornerRadius) {
    let Some(image) = bar.options.background.as_ref().and_then(|b| b.children.first()).filter(|n| n.kind == Kind::Image) else { return };
    let source = if image.props.image_path().is_empty() { crate::widget::image::sample_photo(&image.props) } else { image.props.image_path().clone() };
    let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    crate::render::media::paint(&clip, &source, rect, ImageFit::Cover, 0.0);
    let _ = corners;
}

pub fn paint_selection(painter: &egui::Painter, rect: Rect, name: &str) {
    let [teal, white] = fullapp_theme::colors(painter.ctx(), [Role::BuildCanvasSelectionTeal, Role::AccentText]);
    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, teal), StrokeKind::Inside);
    let g = painter.layout_no_wrap(name.to_string(), FontId::new(11.5, crate::render::bold_family()), white);
    let tag = Rect::from_min_size(rect.min, g.size() + vec2(12.0, 2.0));
    painter.rect_filled(tag, CornerRadius { nw: 2, ne: 0, sw: 0, se: 4 }, teal);
    painter.galley(tag.min + vec2(6.0, 1.0), g, white);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        p.pages.push(crate::core::model::page_from_template("Blank", "SecondPage"));
        p
    }

    fn page_code(p: &Project) -> String { crate::export::codegen::page_file(p, &p.pages[1]).text }

    #[test]
    fn an_unchanged_bar_saves_as_before_and_an_older_one_reads_the_same() {
        let p = project();
        let json = crate::core::model::project_to_json(&p);
        assert!(!json.contains("\"options\""), "{json}");
        let back = crate::core::model::project_from_json(&json).unwrap();
        assert_eq!(back.pages[1].app_bar, p.pages[1].app_bar);
    }

    #[test]
    fn the_panels_settings_are_saved_and_read_back() {
        let mut p = project();
        let bar = p.pages[1].app_bar.as_mut().unwrap();
        bar.options.name = "TopBar".into();
        bar.options.conditional = true;
        bar.options.collapsible = true;
        bar.options.pinned = true;
        bar.options.floating = true;
        set_height(bar, "expanded", Some(200.0), false, false);
        set_height(bar, "collapsed", None, true, false);
        set_height(bar, "toolbar", Some(10.0), false, true);
        set_height(bar, "bottom", Some(BOTTOM_HEIGHT), false, false);
        bar.options.flexible_space = true;
        bar.options.title_padding = Some([24.0, 0.0, 0.0, 12.0]);
        bar.options.background = Some(Box::new(new_background()));
        bar.options.edit_background = true;
        bar.options.additional = "scrolledUnderElevation: 0.0,".into();
        let saved = bar.clone();
        let dir = std::env::temp_dir().join(format!("fullapp-app-bar-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("mytesta.json");
        crate::studio::save_project(&file, &p).unwrap();
        let back = crate::core::model::project_from_json(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let read = back.pages[1].app_bar.as_ref().unwrap();
        assert_eq!(read.options, saved.options);
        assert_eq!(height(read, "collapsed"), Some(Height::Infinite));
        assert_eq!(height(read, "toolbar"), Some(Height::Percent(10.0)));
        assert_eq!(name(read), "TopBar");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn heights_on_the_canvas() {
        let mut bar = AppBar::default();
        assert_eq!(canvas_heights(&bar, 56.0, 800.0), (56.0, 0.0));
        set_height(&mut bar, "bottom", Some(BOTTOM_HEIGHT), false, false);
        assert_eq!(canvas_heights(&bar, 56.0, 800.0), (56.0, 70.0));
        set_height(&mut bar, "toolbar", Some(10.0), false, true);
        assert_eq!(canvas_heights(&bar, 56.0, 800.0), (80.0, 70.0));
        set_height(&mut bar, "toolbar", None, true, false);
        assert_eq!(canvas_heights(&bar, 56.0, 800.0).0, 800.0);
        let mut bar = AppBar::default();
        bar.options.collapsible = true;
        set_height(&mut bar, "expanded", Some(150.0), false, false);
        assert_eq!(canvas_heights(&bar, 56.0, 800.0), (56.0, 94.0));
        let row = Rect::from_min_size(pos2(0.0, 0.0), vec2(390.0, 56.0));
        assert_eq!(title_anchor(&bar, row, row, 16.0, 1.0), (pos2(16.0, 28.0), Align2::LEFT_CENTER));
        bar.options.flexible_space = true;
        assert_eq!(title_anchor(&bar, row, row, 16.0, 1.0), (pos2(72.0, 40.0), Align2::LEFT_BOTTOM));
        bar.center_title = true;
        assert_eq!(title_anchor(&bar, row, row, 16.0, 1.0), (pos2(195.0, 40.0), Align2::CENTER_BOTTOM));
    }

    #[test]
    fn each_setting_changes_the_exported_bar() {
        let mut p = project();
        let plain = page_code(&p);
        assert!(plain.contains("        appBar: AppBar(\n          backgroundColor: "), "{plain}");
        assert!(plain.contains("          centerTitle: false,\n          elevation: 2.0,\n        ),\n"), "{plain}");
        let edit = |p: &mut Project, f: &dyn Fn(&mut AppBar)| f(p.pages[1].app_bar.as_mut().unwrap());
        edit(&mut p, &|b| set_height(b, "bottom", Some(BOTTOM_HEIGHT), false, false));
        let code = page_code(&p);
        assert!(code.contains("bottom: const PreferredSize(\n            preferredSize: Size.fromHeight(70.0),\n            child: SizedBox(),\n          ),"), "{code}");
        edit(&mut p, &|b| set_height(b, "toolbar", Some(10.0), false, true));
        assert!(page_code(&p).contains("toolbarHeight: MediaQuery.sizeOf(context).height * 0.1,"));
        edit(&mut p, &|b| set_height(b, "appbar", Some(90.0), false, false));
        assert!(page_code(&p).contains("appBar: PreferredSize(preferredSize: Size.fromHeight(90.0), child: AppBar("));
        edit(&mut p, &|b| { b.center_title = true; b.options.flexible_space = true; });
        let code = page_code(&p);
        assert!(code.contains("flexibleSpace: FlexibleSpaceBar(\n            title: Text("), "{code}");
        assert!(code.contains("centerTitle: true,\n            expandedTitleScale: 1.0,\n          ),"), "{code}");
        assert!(!code.contains("\n          title: Text("), "the title moves into the flexible space: {code}");
        edit(&mut p, &|b| b.options.background = Some(Box::new(new_background())));
        assert!(page_code(&p).contains("background: "), "{}", page_code(&p));
        edit(&mut p, &|b| b.options.additional = "scrolledUnderElevation: 0.0,".into());
        assert!(page_code(&p).contains("          scrolledUnderElevation: 0.0,\n"));
        edit(&mut p, &|b| { b.options.collapsible = true; b.options.pinned = true; set_height(b, "expanded", Some(200.0), false, false); });
        let code = page_code(&p);
        assert!(!code.contains("appBar:"), "{code}");
        assert!(code.contains("body: NestedScrollView(\n          floatHeaderSlivers: false,\n          headerSliverBuilder: (context, _) => [\n            SliverAppBar(\n              pinned: true,\n              floating: false,\n              expandedHeight: 200.0,"), "{code}");
        assert!(code.contains("          body: Builder(\n            builder: (context) {\n              return "), "{code}");
    }

    #[test]
    fn a_conditional_bar_is_written_with_its_condition() {
        let mut p = project();
        p.app_state.push(Variable::new("showBar", VarType::Boolean, "true"));
        let page = &mut p.pages[1];
        page.app_bar.as_mut().unwrap().options.conditional = true;
        page.bindings.insert(VISIBLE.into(), crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "showBar"));
        let code = page_code(&p);
        assert!(code.contains("appBar: ") && code.contains("\n          ? AppBar(") && code.contains("          : null,\n"), "{code}");
    }

    #[test]
    #[ignore]
    fn write_sample() {
        let Some(file) = std::env::var_os("FULLAPP_APP_BAR_SAMPLE") else { return };
        let mut p = project();
        p.app_state.push(Variable::new("showBar", VarType::Boolean, "true"));
        let second = crate::core::model::page_from_template("Blank", "ThirdPage");
        p.pages.push(second);
        {
            let page = &mut p.pages[1];
            page.bindings.insert(VISIBLE.into(), crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "showBar"));
            let b = page.app_bar.as_mut().unwrap();
            b.options.conditional = true;
            b.back_button = true;
            set_height(b, "bottom", Some(BOTTOM_HEIGHT), false, false);
            set_height(b, "toolbar", Some(10.0), false, true);
            set_height(b, "appbar", Some(120.0), false, false);
            b.options.flexible_space = true;
            b.options.title_padding = Some([24.0, 0.0, 0.0, 12.0]);
            b.options.background = Some(Box::new(new_background()));
            b.options.additional = "scrolledUnderElevation: 0.0,".into();
        }
        {
            let page = &mut p.pages[2];
            page.bindings.insert(VISIBLE.into(), crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "showBar"));
            let b = page.app_bar.as_mut().unwrap();
            b.options.conditional = true;
            b.options.collapsible = true;
            b.options.pinned = true;
            b.options.floating = true;
            b.center_title = true;
            set_height(b, "expanded", Some(200.0), false, false);
            set_height(b, "collapsed", Some(60.0), false, false);
            set_height(b, "bottom", Some(30.0), false, true);
            b.options.background = Some(Box::new(new_background()));
        }
        std::fs::write(file, crate::core::model::project_to_json(&p)).unwrap();
    }
}
