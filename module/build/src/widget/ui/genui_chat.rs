pub(crate) use crate::widget::genui_chat::*;
use crate::core::model::{Node, VarType};
use crate::editor::property::widget_specs as ws;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row, Section};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::GenUIChat, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

pub static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(ai_model))];
static PROMPT: [Row; 1] = [Row::Editor(Editor::Custom(system_prompt))];
static COMPONENTS: [Row; 1] = [Row::Editor(Editor::Custom(component_catalog))];
static FUNCTIONS: [Row; 1] = [Row::Editor(Editor::Custom(functions_catalog))];
static EVENTS: [Row; 1] = [Row::Editor(Editor::Custom(app_events))];
static STYLING: [Row; 1] = [Row::Editor(Editor::Custom(styling))];
static USER: [Row; 1] = [Row::Editor(Editor::Custom(user_bubble))];
static AI: [Row; 1] = [Row::Editor(Editor::Custom(ai_bubble))];
static SEND_BUTTON: [Row; 1] = [Row::Editor(Editor::Custom(send_button))];
static INPUT: [Row; 1] = [Row::Editor(Editor::Custom(input_area))];
static WELCOME: [Row; 1] = [Row::Editor(Editor::Custom(welcome))];
static STARTERS: [Row; 1] = [Row::Editor(Editor::Custom(starter_prompts))];
static FOLLOW: [Row; 1] = [Row::Editor(Editor::Custom(follow_ups))];
static HEADER: [Row; 1] = [Row::Editor(Editor::Custom(header))];
static AVATARS: [Row; 1] = [Row::Editor(Editor::Custom(avatars))];
static SCROLL: [Row; 1] = [Row::Editor(Editor::Custom(scroll))];
pub static SECTIONS: [Section; 15] = [
    Section::Titled("System Prompt", "system prompt thinking building message", &PROMPT),
    Section::Titled("Component Catalog", "component catalog", &COMPONENTS),
    Section::Titled("Functions Catalog", "functions catalog action blocks", &FUNCTIONS),
    Section::Titled("App Event Listeners", "app event listeners", &EVENTS),
    Section::Titled("Styling", "styling background color width height border radius padding max message width spacing", &STYLING),
    Section::Titled("User Message Bubble", "user message bubble background text color border radius", &USER),
    Section::Titled("AI Message Bubble", "ai message bubble background text color border radius", &AI),
    Section::Titled("Send Button", "send button icon background color", &SEND_BUTTON),
    Section::Titled("Input Area", "input area background color border radius padding placeholder text", &INPUT),
    Section::Titled("Welcome Message", "welcome message title subtitle icon color", &WELCOME),
    Section::Titled("Starter Prompts", "starter prompts add prompt", &STARTERS),
    Section::Titled("Follow-ups", "follow-ups suggest", &FOLLOW),
    Section::Titled("Header", "header title background text color icon", &HEADER),
    Section::Titled("Avatars", "avatars avatar size user ai image type path", &AVATARS),
    Section::Titled("Scroll Behavior", "scroll behavior auto-scroll animation duration", &SCROLL),
];
fn ai_model(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y -= 1.0;
        super::fine::spec_rows(ui, lay, ctx, &rows(&["model"]));
        lay.y -= 2.0;
    });
}
fn text_row(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str, extra: f32) {
    super::fine::spec_rows(ui, lay, ctx, &rows(&[key]));
    lay.space(extra);
}
fn system_prompt(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, UNDER};
    use egui::{pos2, vec2, Id, Rect};
    fine::body(ui, |ui, lay| {
        fine::label(ui, ctx, lay.x, lay.y, &ff("Custom System Prompt"), Some(("prompt", VarType::String)));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, 92.0));
        if !crate::editor::property::text_panel::bound_chip(ui, Rect::from_min_size(r.min, vec2(lay.w, fine::FIELD)), (ctx.id, "prompt"), ctx.bindings, "prompt") {
            if let Some(t) = fine::text_box(ui, r, Id::new(("genui-prompt", ctx.id)), &ws::text(ctx.props, K, "prompt"), &t!("build-panel-genui-chat-prompt-hint")) { ctx.props.spec.insert("prompt".into(), t); }
        }
        lay.y = r.bottom() + 25.0;
        lay.first = false;
        note(ui, lay, &t!("build-panel-genui-chat-note-augmented"));
        lay.space(15.0);
        text_row(ui, lay, ctx, "thinking", 16.0);
        text_row(ui, lay, ctx, "building", 0.0);
        lay.y -= 2.0;
    });
}
fn component_catalog(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y -= 1.0;
        note(ui, lay, &t!("build-panel-genui-chat-no-components"));
        lay.y -= 2.0;
        let _ = ctx;
    });
}
fn functions_catalog(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y -= 1.0;
        note(ui, lay, &t!("build-panel-genui-chat-expose-action-blocks"));
        lay.space(19.0);
        note(ui, lay, &t!("build-panel-genui-chat-no-action-blocks"));
        lay.y -= 2.0;
        let _ = ctx;
    });
}
fn app_events(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y -= 1.0;
        note(ui, lay, &t!("build-panel-genui-chat-app-event-fires"));
        lay.space(19.0);
        note(ui, lay, &t!("build-panel-genui-chat-no-local-events"));
        lay.y -= 2.0;
        let _ = ctx;
    });
}
fn note(ui: &mut Ui, lay: &mut super::fine::Lay, text: &str) {
    let bottom = fullapp_ui::control::text_block(ui, lay.x, lay.y, lay.w, text, 11.5, color(ui, Role::BuildPanelNote), 14.0);
    let h = bottom - lay.y;
    lay.next(h);
}
fn radius(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str) {
    let value = ws::opt(ctx.props, K, key);
    let right = lay.x + lay.w;
    if let Some(v) = super::fine::radius_row(ui, lay, ctx, key, value, right) {
        ctx.props.spec.insert(key.into(), v.map(|v| v.to_string()).unwrap_or_default());
    }
}
fn padding(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str, uniform: bool) {
    let mut p = ws::pad(ctx.props, K, key);
    let before = p;
    super::fine::padding_row(ui, lay, ctx, &ff("Padding"), key, &mut p, uniform);
    if p != before { ctx.props.spec.insert(key.into(), format!("{},{},{},{}", p[0], p[1], p[2], p[3])); }
}
fn styling(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, ROW};
    fine::body(ui, |ui, lay| {
        fine::spec_rows(ui, lay, ctx, &rows(&["bg"]));
        fine::size_pair(ui, lay, ctx, true);
        radius(ui, lay, ctx, "radius");
        padding(ui, lay, ctx, "padding", true);
        let raw = ws::raw(ctx.props, K, "max_width");
        let mut value = if raw.trim() == "inf" { Some(f32::INFINITY) } else { raw.trim().parse::<f32>().ok() };
        let mut percent = ctx.props.spec.get("max_width_unit").is_some_and(|u| u == "%");
        let (x, w, y) = (lay.x, lay.w, lay.y);
        if fine::size_cell(ui, ctx, x, w, y, &ff("Max Message Width"), Some(("max_width", VarType::Double)), &mut value, &mut percent, true) {
            ctx.props.spec.insert("max_width".into(), match value { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
            if percent { ctx.props.spec.insert("max_width_unit".into(), "%".into()); } else { ctx.props.spec.remove("max_width_unit"); }
        }
        lay.next(ROW);
        fine::spec_rows(ui, lay, ctx, &rows(&["spacing"]));
        lay.y -= 2.0;
    });
}
fn bubble(ui: &mut Ui, ctx: &mut PanelCtx, side: &str) {
    let (bg, text, rad): (&'static str, &'static str, &'static str) = if side == "user" { ("user_bg", "user_text", "user_radius") } else { ("ai_bg", "ai_text", "ai_radius") };
    super::fine::body(ui, |ui, lay| {
        super::fine::spec_rows(ui, lay, ctx, &rows(&[bg]));
        super::fine::spec_rows(ui, lay, ctx, &rows(&[text]));
        radius(ui, lay, ctx, rad);
    });
}
fn user_bubble(ui: &mut Ui, ctx: &mut PanelCtx) { bubble(ui, ctx, "user") }
fn ai_bubble(ui: &mut Ui, ctx: &mut PanelCtx) { bubble(ui, ctx, "ai") }
fn send_button(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        super::fine::spec_rows(ui, lay, ctx, &rows(&["send_icon"]));
        super::fine::spec_rows(ui, lay, ctx, &rows(&["send_bg"]));
        lay.y -= 2.0;
    });
}
fn input_area(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        super::fine::spec_rows(ui, lay, ctx, &rows(&["input_bg"]));
        radius(ui, lay, ctx, "input_radius");
        padding(ui, lay, ctx, "input_padding", false);
        super::fine::spec_rows(ui, lay, ctx, &rows(&["placeholder"]));
        lay.y -= 2.0;
    });
}
fn icon_select(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str, icons: &[(&str, &str)]) {
    use super::fine::{FIELD, ROW, UNDER};
    use egui::{pos2, vec2, Id, Rect};
    if !ws::visible(ctx.props, K, &row(key)) { return; }
    crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Icon"));
    let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER + 4.0), vec2(lay.w, FIELD));
    let labels: Vec<&str> = icons.iter().map(|(l, _)| *l).collect();
    let names: Vec<String> = labels.iter().map(|l| ff(l)).collect();
    let shown: Vec<&str> = names.iter().map(String::as_str).collect();
    let tint = color(ui, if ctx.props.spec.contains_key(key) { Role::FormText } else { Role::FormTextMuted });
    if let Some(i) = super::fine::plain_select_in(ui, r, Id::new(("genui-icon", ctx.id, key)), &ff(&ws::text(ctx.props, K, key)), &shown, tint) { ctx.props.spec.insert(key.into(), labels[i].into()); }
    lay.next(ROW + 4.0);
}
fn lead_switch(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str) {
    lay.y += 4.0;
    super::fine::spec_rows(ui, lay, ctx, &rows(&[key]));
    if ws::on(ctx.props, K, key) { lay.space(17.0); }
}
fn welcome(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lead_switch(ui, lay, ctx, "welcome");
        super::fine::spec_rows(ui, lay, ctx, &rows(&["welcome_title", "welcome_subtitle", "welcome_icon_on"]));
        icon_select(ui, lay, ctx, "welcome_icon", &WELCOME_ICONS);
        super::fine::spec_rows(ui, lay, ctx, &rows(&["welcome_icon_color"]));
        lay.y -= 2.0;
    });
}
fn starter_prompts(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, FIELD};
    use egui::{pos2, vec2, Align2, Id, Rect, Sense};
    fine::body(ui, |ui, lay| {
        let mut list = prompts(ctx.props);
        let mut remove = None;
        lay.y -= 4.0;
        for (i, prompt) in list.clone().iter().enumerate() {
            let r = Rect::from_min_size(pos2(lay.x, lay.y), vec2(lay.w - 30.0, FIELD));
            if let Some(t) = fine::text_field(ui, r, Id::new(("genui-prompt-line", ctx.id, i)), prompt, &ff("Prompt")) { list[i] = t.replace('\n', " "); }
            let x = Rect::from_center_size(pos2(lay.x + lay.w - 12.0, r.center().y), vec2(22.0, 22.0));
            ui.painter().text(x.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), fullapp_ui::control::lucide(14.0), color(ui, Role::FormTextMuted));
            if ui.interact(x, Id::new(("genui-prompt-x", ctx.id, i)), Sense::click()).clicked() { remove = Some(i); }
            lay.y += FIELD + 8.0;
        }
        if let Some(i) = remove { list.remove(i); }
        let add = Rect::from_min_size(pos2(lay.x, lay.y + 2.0), vec2(96.0, 28.0));
        let resp = ui.interact(add, Id::new(("genui-add-prompt", ctx.id)), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(add, 6, color(ui, Role::BuildPanelAddHover)); }
        ui.painter().text(pos2(add.left() + 8.0, add.center().y), Align2::LEFT_CENTER, ff("Add Prompt"), fullapp_ui::control::semibold(14.0), color(ui, Role::BuildPanelWarm));
        if resp.clicked() { list.push(String::new()); }
        lay.y = add.bottom() + fine::AFTER - 1.0;
        lay.first = false;
        if list != prompts(ctx.props) {
            if list.is_empty() { ctx.props.spec.remove("prompts"); } else { ctx.props.spec.insert("prompts".into(), list.join("\n")); }
        }
    });
}
fn follow_ups(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y += 4.0;
        super::fine::spec_rows(ui, lay, ctx, &rows(&["follow_ups"]));
        lay.trim = 0.0;
        lay.y -= 1.0;
    });
}
fn header(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lead_switch(ui, lay, ctx, "header");
        super::fine::spec_rows(ui, lay, ctx, &rows(&["header_title"]));
        super::fine::spec_rows(ui, lay, ctx, &rows(&["header_bg"]));
        ui.push_id("genui-header", |ui| super::fine::spec_rows(ui, lay, ctx, &rows(&["header_text", "header_icon_on"])));
        icon_select(ui, lay, ctx, "header_icon", &HEADER_ICONS);
        lay.y -= 1.0;
    });
}
fn avatars(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine;
    use egui::{pos2, Align2};
    fine::body(ui, |ui, lay| {
        lead_switch(ui, lay, ctx, "avatars");
        if !ws::on(ctx.props, K, "avatars") { return; }
        fine::spec_rows(ui, lay, ctx, &rows(&["avatar_size"]));
        for (title, kind_key, path_key) in [("User Avatar", "user_avatar_type", "user_avatar"), ("AI Avatar", "ai_avatar_type", "ai_avatar")] {
            lay.space(17.0);
            ui.painter().text(pos2(lay.x, lay.y), Align2::LEFT_TOP, ff(title), fullapp_ui::control::regular(13.0), color(ui, Role::FormTextMuted));
            lay.y += 31.0;
            let r = row(kind_key);
            let current = ws::text(ctx.props, K, kind_key);
            crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff(r.label));
            let field = egui::Rect::from_min_size(pos2(lay.x, lay.y + fine::UNDER), egui::vec2(lay.w, fine::FIELD));
            let names: Vec<String> = IMAGE_TYPES.iter().map(|name| ff(name)).collect();
            let shown: Vec<&str> = names.iter().map(String::as_str).collect();
            if let Some(i) = fine::select(ui, field, egui::Id::new(("genui-avatar-type", ctx.id, kind_key)), &ff(&current), &shown) { ctx.props.spec.insert(kind_key.into(), IMAGE_TYPES[i].into()); }
            lay.next(fine::ROW);
            fine::label(ui, ctx, lay.x, lay.y, &ff("Path"), Some((path_key, VarType::String)));
            let field = egui::Rect::from_min_size(pos2(lay.x, lay.y + fine::UNDER), egui::vec2(lay.w, fine::FIELD));
            if !crate::editor::property::text_panel::bound_chip(ui, field, (ctx.id, path_key), ctx.bindings, path_key) {
                if let Some(t) = fine::text_field(ui, field, egui::Id::new(("genui-avatar-path", ctx.id, path_key)), &ws::text(ctx.props, K, path_key), "") { ctx.props.spec.insert(path_key.into(), t); }
            }
            lay.next(fine::ROW);
        }
        lay.y -= 2.0;
    });
}
fn scroll(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lead_switch(ui, lay, ctx, "auto_scroll");
        super::fine::spec_rows(ui, lay, ctx, &rows(&["scroll_ms"]));
    });
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::{Axis, Edges};
    use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize};
    use crate::render::layout::text::TextAlign;
    use crate::render::layout::tree::{BoxShape, Decoration, Paint};
    use crate::render::layout::{compose, reserved, style};
    let p = &n.props;
    let color_or = |cx: &crate::render::layout::BuildCx, key: &str, default: u32| match ws::color(p, K, key) { crate::core::model::ColorRef::None => default, c => cx.color(&c) };
    let span = |text: String, size: f64, weight: u16, color: u32| style::material_span(text, style::BODY_MEDIUM, Some(size), weight, Some(color));
    let resolve = |cx: &crate::render::layout::BuildCx, key: &str| crate::render::resolve_text(cx.project, cx.rt, &ws::text(p, K, key));
    let mut rows = vec![];
    if ws::on(p, K, "header") {
        let ink = color_or(cx, "header_text", ACCENT);
        let mut parts = vec![];
        if ws::on(p, K, "header_icon_on") {
            parts.push(super::icon::icon_box(cx, icon_of(&HEADER_ICONS, &ws::text(p, K, "header_icon")), 24.0, ink));
            parts.push(compose::sized_box(&mut cx.tree, Some(8.0), None, None));
        }
        let title = reserved::span_text(cx, span(resolve(cx, "header_title"), 16.0, 600, ink), TextAlign::Start, Some(1));
        parts.push(compose::flexible(&mut cx.tree, 1, title));
        let row = compose::flex(&mut cx.tree, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &parts);
        let band = color_or(cx, "header_bg", HEADER_BAND);
        rows.push(compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(56.0), color: Some(band), padding: Some(Edges::symmetric(16.0, 0.0)), child: Some(row), ..Default::default() }));
    }
    let live = cx.rt.vals.get(&n.id).filter(|_| cx.preview());
    let sent = live.map(|v| v.text.clone()).filter(|t| !t.is_empty());
    let typing = live.is_some_and(|v| !v.draft.is_empty());
    let pad = ws::pad(p, K, "padding").map(f64::from);
    let edges = Edges::ltrb(pad[0], pad[1], pad[2], pad[3]);
    let body = if let Some(text) = sent {
        let spacing = num(p, "spacing") as f64;
        let avatars = ws::on(p, K, "avatars");
        let size = num(p, "avatar_size") as f64;
        let mut items = vec![];
        for (mine, text) in [(true, text), (false, resolve(cx, "thinking"))] {
            let (bg, ink, radius) = if mine { (color_or(cx, "user_bg", ACCENT), color_or(cx, "user_text", 0xFFFF_FFFF), num(p, "user_radius")) } else { (color_or(cx, "ai_bg", 0xFFFF_FFFF), color_or(cx, "ai_text", 0xDD00_0000), num(p, "ai_radius")) };
            let label = reserved::span_text(cx, span(text, 14.0, 400, ink), TextAlign::Start, None);
            let padded = compose::padding(&mut cx.tree, Edges::symmetric(14.0, 10.0), Some(label));
            let bubble = compose::decorated_box(&mut cx.tree, Decoration { color: Some(bg), border_radius: Some([radius as f64; 4]), ..Decoration::default() }, Some(padded));
            let bubble = compose::flexible(&mut cx.tree, 1, bubble);
            let mut parts = vec![bubble];
            if avatars {
                let glyph = super::icon::icon_box(cx, if mine { "person" } else { "smart_toy" }, size * 0.6, 0xFFFF_FFFF);
                let c = compose::center(&mut cx.tree, Some(glyph));
                let avatar = compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(size), height: Some(size), decoration: Some(Decoration { color: Some(if mine { ACCENT } else { 0xFF9E_9E9E }), shape: BoxShape::Circle, ..Decoration::default() }), child: Some(c), ..Default::default() });
                let gap = compose::sized_box(&mut cx.tree, Some(8.0), None, None);
                if mine { parts.extend([gap, avatar]); } else { parts.splice(0..0, [avatar, gap]); }
            }
            let row = compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Max, main_axis_alignment: if mine { crate::render::layout::prim::MainAxisAlignment::End } else { crate::render::layout::prim::MainAxisAlignment::Start }, cross_axis_alignment: CrossAxisAlignment::End, ..FlexSpec::default() }, &parts);
            if !items.is_empty() { items.push(compose::sized_box(&mut cx.tree, None, Some(spacing), None)); }
            items.push(row);
        }
        let list = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &items);
        let list = compose::padding(&mut cx.tree, edges, Some(list));
        let list = compose::scroll_view(&mut cx.tree, Axis::Vertical, 0.0, Some(list));
        cx.tree.node_mut(list).origin.flutter = "ListView";
        list
    } else if ws::on(p, K, "welcome") {
        let mut parts = vec![];
        if ws::on(p, K, "welcome_icon_on") {
            let ink = color_or(cx, "welcome_icon_color", ACCENT);
            parts.push(super::icon::icon_box(cx, icon_of(&WELCOME_ICONS, &ws::text(p, K, "welcome_icon")), 64.0, ink));
            parts.push(compose::sized_box(&mut cx.tree, None, Some(16.0), None));
        }
        let title = reserved::span_text(cx, span(resolve(cx, "welcome_title"), 20.0, 700, TITLE), TextAlign::Center, None);
        parts.push(title);
        parts.push(compose::sized_box(&mut cx.tree, None, Some(8.0), None));
        parts.push(reserved::span_text(cx, span(resolve(cx, "welcome_subtitle"), 14.0, 400, SUBTITLE), TextAlign::Center, None));
        let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &parts);
        let padded = compose::padding(&mut cx.tree, edges, Some(column));
        compose::center(&mut cx.tree, Some(padded))
    } else {
        compose::sized_box_shrink(&mut cx.tree, None)
    };
    rows.push(compose::expanded(&mut cx.tree, 1, body));
    let hint = if typing { String::new() } else { resolve(cx, "placeholder") };
    let hint = crate::render::layout::forms::text(cx, style::material_span(hint, style::BODY_LARGE, Some(16.0), 400, Some(HINT)), TextAlign::Start, Some(1), true, crate::render::layout::prim::TextOverflow::Ellipsis);
    let hint = compose::expanded(&mut cx.tree, 1, hint);
    cx.part(n.id, hint);
    let arrow = super::icon::icon_box(cx, "arrow_upward", 18.0, color_or(cx, "send_icon", 0xFFFF_FFFF));
    let arrow = compose::center(&mut cx.tree, Some(arrow));
    let send_bg = color_or(cx, "send_bg", SEND);
    let send = compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(32.0), height: Some(32.0), decoration: Some(Decoration { color: Some(send_bg), shape: BoxShape::Circle, ..Decoration::default() }), child: Some(arrow), ..Default::default() });
    let gap16 = compose::sized_box(&mut cx.tree, Some(16.0), None, None);
    let gap8 = compose::sized_box(&mut cx.tree, Some(8.0), None, None);
    let row = compose::flex(&mut cx.tree, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &[gap16, hint, send, gap8]);
    let ip = ws::pad(p, K, "input_padding").map(f64::from);
    let input_bg = color_or(cx, "input_bg", 0xFFFF_FFFF);
    let input = compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(50.0), padding: Some(Edges::ltrb(ip[0], ip[1], ip[2], ip[3])), decoration: Some(Decoration { color: Some(input_bg), border_radius: Some([num(p, "input_radius") as f64; 4]), ..Decoration::default() }), child: Some(row), ..Default::default() });
    rows.push(compose::padding(&mut cx.tree, Edges::ltrb(16.0, 0.0, 12.0, 12.0), Some(input)));
    let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &rows);
    let radius = num(p, "radius") as f64;
    let clipped = compose::proxy(&mut cx.tree, Paint::Clip { radius: (radius > 0.0).then_some([radius; 4]), oval: false }, Some(column), "ClipRRect");
    let height = cx.dimension(p, "height", p.height_mode, p.height).unwrap_or(HEIGHT);
    let bg = color_or(cx, "bg", 0xFFF5_F5F5);
    compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(height), decoration: Some(Decoration { color: Some(bg), border_radius: Some([radius; 4]), ..Decoration::default() }), child: Some(clipped), ..Default::default() })
}
