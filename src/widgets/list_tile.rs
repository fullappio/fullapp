//! ListTile in the widget registry (PLAN_MIGRATION.md, phase 4, family 4), and what CheckboxListTile and
//! SwitchListTile share with it (family 3): the tile around the control (round13/swlt, right/checkboxlisttile): its
//! Title and Subtitle with their own full text looks, Tile Color, Content Padding, the corners, Dense and Leading, in
//! a transparent Material. The control's value, onChanged and Disable Options are crate::widgets::toggle's.
//!
//! The ListTile itself (round19/code/ListTile.dart, right/strips/listtile) has the same Title and Subtitle sections,
//! its own Style Properties (Color, Content Padding, the corners, Dense), and leading and trailing icons. Its
//! "Slidable" switch makes it a SlidableListTile (crate::widgets::slidable_list_tile): the same tile, props, panel and
//! code, in a Slidable.

use super::panel::{Cell, Editor, PanelCtx, Row, Section};
use super::text::{ALIGNS, OVERFLOWS};
use super::{color_from, color_value, from, spec_prop, toggle, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::{MUTED, TEXT};
use crate::codegen::{color, edge, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, TextAlignment, TextLook, TextOverflowMode, VarType};
use egui::{vec2, FontId, RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ListTile,
    label: "ListTile",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(list_tile_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A list tile in a transparent Material: a title and a subtitle (empty for none) with their own text looks, a leading and a trailing icon, a tile colour, padding and corners. The Slidable switch of its panel makes it a SlidableListTile (the same tile, with the same props, in a Slidable).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &LIST_TILE_SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e6b5}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // round19/code/ListTile.dart.
    *p.text_mut() = "Title".into();
    *p.label_mut() = "Subtitle".into();
    *p.icon_mut() = "arrow_forward_ios_rounded".into();
    *p.icon_size_mut() = 24.0;
    *p.radius_mut() = 8.0;
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.color_mut() = ColorRef::theme("Secondary Text");
    p.width_mode = SizeMode::Fill;
}

/// A ListTile's Content Padding while it isn't set.
const DEFAULT_PADDING: [f32; 4] = [12.0, 0.0, 12.0, 0.0];

/// A ListTile's props, a SlidableListTile's too.
pub(super) static PROPS: [PropSpec; 13] = [
    TITLE,
    SUBTITLE,
    TITLE_STYLE,
    SUBTITLE_STYLE,
    PropSpec { label: "Color", help: "the tile's fill (null: transparent); from a variable with the binding \"fill\"", ..TILE_COLOR }.with_ff("listTile.colorValue").with_dart("tileColor|backgroundColor"),
    PropSpec { help: "[start, top, end, bottom], or null for 12, 0, 12, 0", ..CONTENT_PADDING },
    // Not the shared tile's `borderRadius` (list_tile.radius): a ListTile writes BorderRadius.circular of `radius`
    // unless its corners differ.
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false,
        help: "every corner (BorderRadius.circular), unless cornerRadii differ or one of them comes from a variable; while cornerRadii are set, it sets each of them too",
        binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| {
            *p.radius_mut() = from("borderRadius", v)?;
            if p.list_tile().radius.is_some() { p.list_tile_mut().radius = Some([p.radius(); 4]); }
            Ok(())
        }, ff: None, dart: None },
    PropSpec { name: "cornerRadii", label: "Border Radius", ty: PropType::Object, optional: true,
        help: "the corners the panel edits: null until set (the panel shows borderRadius in each until one is changed), every corner, or {\"topLeft\": …, \"topRight\": …, \"bottomLeft\": …, \"bottomRight\": …}; different corners, or one from a variable (bindings \"radius_tl\", \"radius_tr\", \"radius_bl\", \"radius_br\"), write BorderRadius.only of them",
        binding: None, fields: &["list_tile.radius"],
        get: |p| corners_value(&p.list_tile().radius), set: |p, v| { p.list_tile_mut().radius = set_corners("cornerRadii", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { binding: Some("dense"), ..DENSE },
    spec_prop!("leadingIcon", "Leading Icon Properties › Icon", PropType::Text, SpecValue::Text, "leading_icon", Some("leading_icon"),
        "the leading icon's name; null for none; a String variable on it keeps this icon (a String isn't IconData)"),
    PropSpec { name: "trailingIcon", label: "Trailing Icon Properties › Icon", ty: PropType::Text, optional: false, help: "the trailing icon's name; empty for none; a String variable on it keeps this icon (a String isn't IconData)",
        binding: Some("trailing_icon"), fields: &["icon"], get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("trailingIcon", v)?; Ok(()) }, ff: Some("listTile.trailingValue.inputValue.iconDataValue.inputValue"), dart: None },
    PropSpec { name: "trailingIconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "the trailing icon's size; 0 for 24", binding: None, fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("trailingIconSize", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "trailingIconColor", label: "Icon Color", ty: PropType::Color, optional: true, help: "the trailing icon's colour; null writes Secondary Text",
        binding: Some("color"), fields: &["color"], get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("trailingIconColor", v)?; Ok(()) }, ff: None, dart: None },
];

pub(super) const TITLE: PropSpec = PropSpec { name: "title", label: "Title › Text", ty: PropType::Text, optional: false, help: "the title's text", binding: Some("text"), fields: &["text"],
    get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("title", v)?; Ok(()) }, ff: None, dart: None };
pub(super) const SUBTITLE: PropSpec = PropSpec { name: "subtitle", label: "Subtitle › Text", ty: PropType::Text, optional: false, help: "the subtitle's text; empty for none", binding: Some("label"), fields: &["label"],
    get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("subtitle", v)?; Ok(()) }, ff: None, dart: None };
pub(super) const TITLE_STYLE: PropSpec = PropSpec { name: "titleStyle", label: "Title", ty: PropType::Object, optional: false, help: LOOK_HELP, binding: None, fields: &["list_tile.title"],
    get: |p| look_value(&p.list_tile().title), set: |p, v| set_look(&mut p.list_tile_mut().title, "titleStyle", v), ff: None, dart: None };
pub(super) const SUBTITLE_STYLE: PropSpec = PropSpec { name: "subtitleStyle", label: "Subtitle", ty: PropType::Object, optional: false, help: LOOK_HELP, binding: None, fields: &["list_tile.subtitle"],
    get: |p| look_value(&p.list_tile().subtitle), set: |p, v| set_look(&mut p.list_tile_mut().subtitle, "subtitleStyle", v), ff: None, dart: None };
pub(super) const TILE_COLOR: PropSpec = PropSpec { name: "tileColor", label: "Tile Color", ty: PropType::Color, optional: true, help: "", binding: Some("fill"), fields: &["fill"],
    get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("tileColor", v)?; Ok(()) }, ff: None, dart: None };
pub(super) const CONTENT_PADDING: PropSpec = PropSpec { name: "contentPadding", label: "Content Padding", ty: PropType::Object, optional: true, help: "[start, top, end, bottom], or null for ListTile's own",
    binding: None, fields: &["list_tile.content_padding"],
    get: |p| json!(p.list_tile().content_padding), set: |p, v| { p.list_tile_mut().content_padding = from("contentPadding", v)?; Ok(()) }, ff: None, dart: None };
pub(super) const BORDER_RADIUS: PropSpec = PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: true,
    help: "the tile's corners (Flutter's shape): every corner, {\"topLeft\": …, \"topRight\": …, \"bottomLeft\": …, \"bottomRight\": …} for each one, or null for none; a corner can come from a variable (bindings \"radius_tl\", \"radius_tr\", \"radius_bl\", \"radius_br\")",
    binding: None, fields: &["list_tile.radius"],
    get: |p| corners_value(&p.list_tile().radius),
    set: |p, v| { p.list_tile_mut().radius = set_corners("borderRadius", v)?; Ok(()) }, ff: None, dart: None };
pub(super) const DENSE: PropSpec = PropSpec { name: "dense", label: "Dense", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["list_tile.dense"],
    get: |p| json!(p.list_tile().dense), set: |p, v| { p.list_tile_mut().dense = from("dense", v)?; Ok(()) }, ff: None, dart: None };
pub(super) const CONTROL_AFFINITY: PropSpec = PropSpec { name: "controlAffinity", label: "Leading", ty: PropType::Choice(&["trailing", "leading"]), optional: false,
    help: "where the control sits: leading (the panel's Leading switch) or trailing", binding: None, fields: &["list_tile.leading"],
    get: |p| json!(if p.list_tile().leading { "leading" } else { "trailing" }),
    set: |p, v| {
        let s: String = from("controlAffinity", v)?;
        p.list_tile_mut().leading = match s.as_str() { "leading" => true, "trailing" => false, _ => return Err("\"controlAffinity\" is one of trailing, leading".into()) };
        Ok(())
    }, ff: None, dart: None };

const CORNERS: [&str; 4] = ["topLeft", "topRight", "bottomLeft", "bottomRight"];

/// The corners as the agent reads them: null, one number when they are all the same, else each one.
pub(super) fn corners_value(r: &Option<[f32; 4]>) -> Value {
    match *r {
        None => Value::Null,
        Some(r) if r.iter().all(|v| *v == r[0]) => json!(r[0]),
        Some(r) => Value::Object(CORNERS.iter().zip(r).map(|(c, v)| (c.to_string(), json!(v))).collect()),
    }
}

/// The corners from the agent's null, number or object of corners (`name` is the prop's, for errors).
pub(super) fn set_corners(name: &str, v: Value) -> Result<Option<[f32; 4]>, String> {
    Ok(match v {
        Value::Null => None,
        Value::Object(o) => {
            let mut r = [0.0f32; 4];
            for (k, value) in o {
                let i = CORNERS.iter().position(|c| *c == k).ok_or_else(|| format!("\"{name}\" has the corners {}", CORNERS.join(", ")))?;
                r[i] = from(name, value)?;
            }
            Some(r)
        }
        v => Some([from(name, v)?; 4]),
    })
}

const LOOK_HELP: &str = "{\"themeStyle\": a theme text style, \"fontFamily\": \"\" for the style's, \"fontWeight\": 0 for the style's or 100–900, \"italic\", \"underline\", \"lineThrough\": bool, \"fontSize\": 0 for the style's, \"color\": colour or null, \"lineHeight\", \"letterSpacing\": number, \"textAlign\": start|center|end|justify, \"shadows\": [[x, y, blur]…], \"overflow\": clip|ellipsis|fade|visible or null}; keys left out stay as they are. Font size, colour, line height and letter spacing can come from variables (bindings \"title_font_size\", \"title_text_color\", \"title_line_height\", \"title_letter_spacing\", \"subtitle_…\")";

/// A text look as the agent reads it: every key.
pub(super) fn look_value(l: &TextLook) -> Value {
    json!({ "themeStyle": l.style, "fontFamily": l.family, "fontWeight": l.weight, "italic": l.italic, "underline": l.underline, "lineThrough": l.strike,
        "fontSize": l.size, "color": color_value(&l.color), "lineHeight": l.line_height, "letterSpacing": l.letter_spacing,
        "textAlign": ALIGNS[l.align as usize], "shadows": l.shadows, "overflow": l.overflow.map(|m| OVERFLOWS[m as usize]) })
}

/// The keys the agent wrote over a text look.
pub(super) fn set_look(l: &mut TextLook, name: &str, v: Value) -> Result<(), String> {
    let Value::Object(o) = v else { return Err(format!("\"{name}\" is an object of themeStyle, fontFamily, fontWeight, italic, underline, lineThrough, fontSize, color, lineHeight, letterSpacing, textAlign, shadows, overflow")) };
    for (key, v) in o {
        let at = format!("{name}.{key}");
        match key.as_str() {
            "themeStyle" => l.style = from(&at, v)?,
            "fontFamily" => l.family = from(&at, v)?,
            "fontWeight" => l.weight = from(&at, v)?,
            "italic" => l.italic = from(&at, v)?,
            "underline" => l.underline = from(&at, v)?,
            "lineThrough" => l.strike = from(&at, v)?,
            "fontSize" => l.size = from(&at, v)?,
            "color" => l.color = color_from(&at, v)?,
            "lineHeight" => l.line_height = from(&at, v)?,
            "letterSpacing" => l.letter_spacing = from(&at, v)?,
            "textAlign" => {
                let s: String = from(&at, v)?;
                l.align = match s.as_str() { "start" => TextAlignment::Start, "center" => TextAlignment::Center, "end" => TextAlignment::End, "justify" => TextAlignment::Justify,
                    _ => return Err(format!("\"{at}\" is one of {}", ALIGNS.join(", "))) };
            }
            "shadows" => l.shadows = from(&at, v)?,
            "overflow" if v.is_null() => l.overflow = None,
            "overflow" => {
                let s: String = from(&at, v)?;
                l.overflow = Some(match s.as_str() { "clip" => TextOverflowMode::Clip, "ellipsis" => TextOverflowMode::Ellipsis, "fade" => TextOverflowMode::Fade, "visible" => TextOverflowMode::Visible,
                    _ => return Err(format!("\"{at}\" is one of {} or null", OVERFLOWS.join(", "))) });
            }
            _ => return Err(format!("\"{name}\" has no \"{key}\"")),
        }
    }
    Ok(())
}

/// "Tile Color ⚙" alone on its row.
pub(super) const TILE_COLOR_ROW: Row = Row::Columns([Cell::bound("Tile Color", "fill", VarType::Color, Editor::Color("tileColor", "ltc", "")), Cell::none()]);
/// "Content Padding" (empty while unset), then the corners with ⚙ in each (right/strips/switchlisttile).
pub(super) const PADDING_ROW: Row = Row::Editor(Editor::Custom(content_padding));
pub(super) const RADIUS_ROW: Row = Row::Editor(Editor::Custom(radius));
pub(super) const DENSE_ROW: Row = Row::Switch("dense", "Dense", "");
pub(super) const LEADING_ROW: Row = Row::Editor(Editor::Custom(leading));

/// "Title ⌄" and "Subtitle ⌄" after the tile's section, with Text ⚙ 文A and a full text look whose size, colour and
/// spacing carry ⚙ (right/strips/listtile, switchlisttile; ListTile's are the same).
pub(super) static SECTIONS: [Section; 2] = [TITLE_SECTION, SUBTITLE_SECTION];

const TITLE_SECTION: Section = Section::Titled("Title", "text style font", &[Row::Editor(Editor::Custom(title))]);
const SUBTITLE_SECTION: Section = Section::Titled("Subtitle", "text style font", &[Row::Editor(Editor::Custom(subtitle))]);

/// A ListTile's Style Properties (30-listtile/03-panneau-defile): Color ⚙ (the tile colour, a half's chip), Content
/// Padding (12, 0, 12, 0 while unset: its label on two lines beside the bar, the frame under them), Border Radius,
/// Dense ⚙.
pub(super) static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(style_properties))];

/// Title and Subtitle (Text ⚙ and the text rows), then « Leading Icon Properties ⚙ » and « Trailing Icon Properties ⚙ »
/// (30-listtile/04 … 08), their titles grey.
pub(super) static LIST_TILE_SECTIONS: [Section; 4] = [
    Section::Titled("Title", "text style font", &[Row::Editor(Editor::Custom(|ui, ctx| look_section(ui, ctx, true)))]),
    Section::Titled("Subtitle", "text style font", &[Row::Editor(Editor::Custom(|ui, ctx| look_section(ui, ctx, false)))]),
    Section::Untitled("Leading Icon Properties leading icon", &[Row::Editor(Editor::Custom(leading_icon_section))]),
    Section::Untitled("Trailing Icon Properties trailing icon color size", &[Row::Editor(Editor::Custom(trailing_icon_section))]),
];

fn style_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    let cap = f.line();
    fr::label_var(ui, f.x, cap, "Color", Some(("fill", VarType::Color)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "fill", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.fill().clone();
        if super::fine::color(ui, cell, egui::Id::new(("lt-color", id)), &mut c, ctx.theme, ColorRef::None, true) { *ctx.props.fill_mut() = c; }
    }
    let lt = ctx.props.list_tile_mut();
    let mut pad = lt.content_padding.unwrap_or(DEFAULT_PADDING);
    let before = pad;
    super::button::padding_block_at(ui, &mut f, egui::Id::new(("lt-padding", id)), "Content", &mut pad, ctx.spacing_tokens, 26.0, 50.0);
    if pad != before { ctx.props.list_tile_mut().content_padding = Some(pad); }
    // Border Radius: the corners (each in spec « radii » once they differ), Border Radius following the top left one.
    let shown = ctx.props.list_tile().radius.unwrap_or([ctx.props.radius(); 4]);
    if shown.iter().all(|v| *v == shown[0]) { ctx.props.spec.remove("radii"); } else { ctx.props.spec.insert("radii".into(), shown.map(|v| fr::decimal(v as f64)).join(",")); }
    ctx.props.spec.insert("radius".into(), fr::decimal(shown[0] as f64));
    fr::border_radius(ui, ctx, &mut f, "radius", true, true);
    let all = ctx.props.spec.remove("radius").and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    let corners = fr::corners(ctx.props, Kind::ListTile, "radii-none");
    let radii = ctx.props.spec.remove("radii");
    let next = match radii.as_deref().map(|r| r.split(',').map(|v| v.trim().parse::<f32>().unwrap_or(0.0)).collect::<Vec<_>>()) {
        Some(v) if v.len() == 4 => [v[0], v[1], v[2], v[3]],
        _ => [all; 4],
    };
    let _ = corners;
    if next != shown { ctx.props.list_tile_mut().radius = Some(next); *ctx.props.radius_mut() = next[0]; }
    let cap = f.switch();
    fr::label_var(ui, f.x, cap, "Dense", Some(("dense", VarType::Boolean)), id, ctx.bindings, ctx.choices);
    let mut on = ctx.props.list_tile().dense;
    if fr::switch(ui, egui::Id::new(("lt-dense", id)), f.x + f.w, cap + 4.5, &mut on).changed() { ctx.props.list_tile_mut().dense = on; }
    f.space(1.0);
    f.finish(ui);
}

/// A Title or Subtitle section's body: « Text ⚙ » and its field 25 under the body's top, the text rows from 88 under it
/// (Font Weight | Styling, Text Align, Shadows, Text Overflow Replacement), the rule 10 under the last list.
fn look_section(ui: &mut Ui, ctx: &mut PanelCtx, title: bool) {
    use super::text_rows::{self as tr, Rows};
    use crate::text_panel as tp;
    ui.spacing_mut().item_spacing.y = 0.0;
    let id = ctx.id;
    let key: &'static str = if title { "text" } else { "label" };
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 3000.0))));
    let field = egui::Rect::from_min_size(egui::pos2(x, top + 25.0), vec2(w, 32.0));
    let l = tp::label(&child, x, field.top() - 22.0, "Text");
    tp::variable(&mut child, l, "Text", id, key, VarType::String, ctx.bindings, ctx.choices);
    if !tp::bound_chip(&mut child, field, (id, key), ctx.bindings, key) {
        let mut text = if title { ctx.props.text().clone() } else { ctx.props.label().clone() };
        if tp::line(&mut child, field, egui::Id::new(("lt-text", id, key)), &mut text, "Type something...").changed() {
            if title { *ctx.props.text_mut() = text; } else { *ctx.props.label_mut() = text; }
        }
    }
    let keys = crate::right::look_keys(key);
    let look = if title { ctx.props.list_tile().title.clone() } else { ctx.props.list_tile().subtitle.clone() };
    let mut q = tr::look_props(&look);
    let rows = Rows { styling: true, align: true, max_lines: false, shadows: true, overflow: true, color: if title { "Primary Text" } else { "Secondary Text" },
        keys: [Some(keys[0]), Some(keys[1]), Some(keys[2]), Some(keys[3]), None] };
    let bottom = tr::draw(&mut child, x, w, top + 88.0, id, if title { 1 } else { 2 }, &mut q, ctx.theme, ctx.bindings, ctx.choices, rows);
    let mut next = look.clone();
    tr::set_look(&mut next, &q);
    // A colour put back to the block's own is the look's colour again (not unset).
    if next.color == ColorRef::None { next.color = look.color.clone(); }
    if next != look { if title { ctx.props.list_tile_mut().title = next; } else { ctx.props.list_tile_mut().subtitle = next; } }
    ui.allocate_exact_size(vec2(w, bottom + 10.0 - top), egui::Sense::hover());
}

/// Where the ⚙ after a section's title goes, from the cursor before the section.
fn title_button(ui: &Ui, title: &str) -> egui::Rect {
    let w = ui.painter().layout_no_wrap(title.to_string(), FontId::new(13.5, crate::render::bold_family()), TEXT).size().x;
    let top = ui.cursor().min + vec2(0.0, 6.0);
    egui::Rect::from_min_size(egui::pos2(top.x + w + 2.0, top.y + 2.5), vec2(23.0, 21.0))
}

/// « Leading Icon Properties ⚙ » (grey): the icon (spec "leading_icon", removed when cleared), « None » while unset.
fn leading_icon_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    if !super::button::icon_head(ui, ctx, "Leading Icon Properties", ("leading_icon", VarType::String)) { crate::right::section_rule(ui); return; }
    let mut f = Form::begin(ui);
    let cap = f.custom(12.0, 21.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, "Icon", fr::MUTED);
    let r = egui::Rect::from_min_size(egui::pos2(f.x, cap + 21.0), vec2(132.0, FIELD));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let mut icon = ctx.props.spec.get("leading_icon").cloned().unwrap_or_default();
    if crate::icon_picker::button_clearable(&mut c, ("lt-leading", id), &mut icon, ctx.custom_icons) {
        if icon.is_empty() { ctx.props.spec.remove("leading_icon"); } else { ctx.props.spec.insert("leading_icon".into(), icon); }
    }
    f.finish(ui);
    crate::right::section_rule(ui);
}

/// « Trailing Icon Properties ⚙ » (grey): the icon, Icon Size ⚙ (24 while 0) | Icon Color ⚙ (on "color").
fn trailing_icon_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    if !super::button::icon_head(ui, ctx, "Trailing Icon Properties", ("trailing_icon", VarType::String)) { crate::right::section_rule(ui); return; }
    let mut f = Form::begin(ui);
    let cap = f.custom(12.0, 21.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, "Icon", fr::MUTED);
    let r = egui::Rect::from_min_size(egui::pos2(f.x, cap + 21.0), vec2(132.0, FIELD));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    crate::icon_picker::button_clearable(&mut c, ("lt-icon", id), ctx.props.icon_mut(), ctx.custom_icons);
    if ctx.props.icon().is_empty() && !ctx.bindings.contains_key("trailing_icon") {
        f.finish(ui);
        crate::right::section_rule(ui);
        return;
    }
    let cap = f.custom(14.0, 19.0 + FIELD, 10.0);
    fr::label_var(ui, f.x, cap, "Icon Size", Some(("icon_size", VarType::Double)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, "Icon Color", Some(("color", VarType::Color)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "icon_size", VarType::Double, ctx.bindings) {
        let v = ctx.props.icon_size();
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("lt-icon-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { *ctx.props.icon_size_mut() = t.parse().unwrap_or(0.0); }
    }
    let cell = f.right(cap + 19.0);
    if !fr::bound_chip(ui, cell, "color", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.color().clone();
        if super::fine::color(ui, cell, egui::Id::new(("lt-icon-color", id)), &mut c, ctx.theme, ColorRef::None, true) { *ctx.props.color_mut() = c; }
    }
    f.finish(ui);
    crate::right::section_rule(ui);
}

fn content_padding(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let lt = ctx.props.list_tile_mut();
    let mut pad = lt.content_padding.unwrap_or([0.0; 4]);
    crate::right::padding_editor_labeled(ui, Some("Content\nPadding"), &mut pad, ctx.spacing_tokens);
    if pad != lt.content_padding.unwrap_or([0.0; 4]) { lt.content_padding = Some(pad); }
}

fn radius(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    crate::right::corner_radius_editor_bound(ui, ("lt-radius", id), &mut ctx.props.list_tile_mut().radius, Some((id, &mut *ctx.bindings, ctx.choices)));
}

fn leading(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    crate::right::switch_line(ui, "Leading", false, &mut ctx.props.list_tile_mut().leading);
}

fn title(ui: &mut Ui, ctx: &mut PanelCtx) {
    look_section(ui, ctx, true);
}

fn subtitle(ui: &mut Ui, ctx: &mut PanelCtx) {
    look_section(ui, ctx, false);
}

/// The list tile `name` in its transparent Material (round19/code), for a call written at `ind`: its value,
/// onChanged, the title and subtitle with their looks and variables, Tile Color, then the control's own arguments
/// (`control`), Dense, Leading, Content Padding and the corners (each one or its variable).
pub(super) fn code(g: &Gen, n: &Node, name: &str, control: impl FnOnce(Call) -> Call) -> Call {
    let p = &n.props;
    let lt = p.list_tile();
    let (head, body) = toggle::on_changed(g, n);
    let tile = Call::new(name)
        .arg("value", toggle::value(g, n))
        .arg_callback("onChanged", head, body)
        .arg("title", g.bound_look(p, &g.bound_text(p, "text", p.text()), &lt.title, "text"))
        .arg_if(!p.label().is_empty() || p.bindings.contains_key("label"), "subtitle", || g.bound_look(p, &g.bound_text(p, "label", p.label()), &lt.subtitle, "label"))
        .arg_if(*p.fill() != ColorRef::None || p.bindings.contains_key("fill"), "tileColor", || g.bound_color(p, "fill", p.fill()));
    let k = crate::widgets::RADIUS_KEYS;
    let corner_bound = k.iter().any(|key| p.bindings.contains_key(*key));
    let tile = control(tile)
        .arg("dense", lt.dense.to_string())
        .arg("controlAffinity", format!("ListTileControlAffinity.{}", if lt.leading { "leading" } else { "trailing" }))
        .arg_if(lt.content_padding.is_some(), "contentPadding", || edge(&lt.content_padding.unwrap_or_default()))
        .arg_if(lt.radius.is_some() || corner_bound || p.bindings.contains_key("radius"), "shape", || {
            // "All corners" with its ⚙ ("radius") and no corner of its own from a variable.
            if p.bindings.contains_key("radius") && !corner_bound {
                return format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", g.number(p, "radius", lt.radius.map(|r| r[0]).unwrap_or(p.radius())));
            }
            let r = lt.radius.unwrap_or([0.0; 4]);
            format!("RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1})))",
                g.number(p, k[0], r[0]), g.number(p, k[1], r[1]), g.number(p, k[2], r[2]), g.number(p, k[3], r[3]))
        });
    Call::new("Material").inline("color: Colors.transparent").child_same_joined(tile)
}

/// The ListTile in its transparent Material, opened on the same line (round19/code/ListTile.dart).
pub fn list_tile_code(g: &Gen, n: &Node) -> Call {
    Call::new("Material").inline("color: Colors.transparent").child_open(tile_call(g, n))
}

/// The ListTile of a ListTile or a SlidableListTile (ListTileCodeGen 0x45ab84): the title and subtitle with their
/// looks and variables, the leading icon (a String variable keeps the icon set), the trailing icon (24 and Secondary
/// Text by default), Tile Color, Dense, Content Padding (12 / 0 / 12 / 0 while unset), then the corners when they
/// differ or one comes from a variable, else Border Radius or its variable.
pub(super) fn tile_call(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let lt = p.list_tile();
    let mut tile = Call::new("ListTile")
        .arg("title", g.bound_look(p, &g.bound_text(p, "text", p.text()), &lt.title, "text"))
        .arg_if(!p.label().is_empty() || p.bindings.contains_key("label"), "subtitle", || g.bound_look(p, &g.bound_text(p, "label", p.label()), &lt.subtitle, "label"));
    // A String variable can't be IconData: the icon set stays (Gen::bound_icon), none without one.
    let chosen = p.spec.get("leading_icon").filter(|i| !i.is_empty());
    let from_string = p.bindings.get("leading_icon").is_some_and(|b| b.ty == Some(VarType::String));
    if let Some(leading) = crate::bindings::dart_value(g.project, p, "leading_icon").filter(|_| !from_string) {
        tile = tile.arg("leading", format!("Icon({leading})"));
    } else if let Some(leading) = chosen {
        tile = tile.arg("leading", format!("Icon({})", g.bound_icon(p, "leading_icon", leading)));
    }
    // The trailing icon or its variable (as the leading one: a String variable keeps the icon set), its colour or the
    // colour's variable (Secondary Text while neither is set).
    let trailing_bound = p.bindings.get("trailing_icon").is_some_and(|b| b.ty != Some(VarType::String));
    if !p.icon().is_empty() || trailing_bound {
        let size = if p.icon_size() > 0.0 { p.icon_size() } else { 24.0 };
        let colour = if *p.color() == ColorRef::None && !p.bindings.contains_key("color") { color(&ColorRef::theme("Secondary Text")) } else { g.bound_color(p, "color", p.color()) };
        tile = tile.arg("trailing", format!("Icon({}, color: {colour}, size: {size:.1})", g.bound_icon(p, "trailing_icon", p.icon())));
    }
    let k = crate::widgets::RADIUS_KEYS;
    let corner_bound = k.iter().any(|key| p.bindings.contains_key(*key));
    // Corners never set are Border Radius in each, as the panel shows them.
    let r = lt.radius.unwrap_or([p.radius(); 4]);
    let shape = if r.iter().any(|v| *v != r[0]) || corner_bound {
        format!(
            "RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1})))",
            g.number(p, k[0], r[0]), g.number(p, k[1], r[1]), g.number(p, k[2], r[2]), g.number(p, k[3], r[3]))
    } else {
        format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", g.number(p, "radius", r[0]))
    };
    tile
        .arg("tileColor", g.bound_color(p, "fill", p.fill()))
        .arg("dense", crate::bindings::dart_value(g.project, p, "dense").unwrap_or_else(|| lt.dense.to_string()))
        .arg("contentPadding", edge(&lt.content_padding.unwrap_or(DEFAULT_PADDING)))
        .arg("shape", shape)
}

/// `code()` lowered (conception § 3.5, step 6): `Material(transparent)` › ListTile, read from the exported call.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let g = Gen::new(cx.project);
    let call = crate::layout::forms::Dart::parse(&list_tile_code(&g, n).flat()).unwrap_or_default();
    tile_build(cx, n, &call, "ListTile", None)
}

/// A list tile of the exported Dart (`ListTile`, `CheckboxListTile`, `SwitchListTile.adaptive`, found in `call`'s
/// child chain) with its control (`CheckboxListTile` / `SwitchListTile`: the leading or trailing box): the title and
/// subtitle in Material 3's `bodyLarge` / `bodyMedium`, the icons (24, drawn by `paint`), the tile's colour, shape,
/// padding, density.
pub(super) fn tile_build(cx: &mut crate::layout::BuildCx, n: &Node, call: &crate::layout::forms::Dart, name: &str, control: Option<crate::layout::BoxId>) -> crate::layout::BoxId {
    use crate::layout::forms::{self as f, Dart};
    use crate::layout::geom::Size;
    use crate::layout::style::{BODY_LARGE, BODY_MEDIUM};
    let p = &n.props;
    let d = call.find(name).unwrap_or_default();
    let text = |cx: &mut crate::layout::BuildCx, arg: &str, value: &str, inherit: crate::layout::style::Inherited| -> Option<crate::layout::BoxId> {
        let t = Dart::parse(d.get(arg)?)?;
        let s = crate::render::resolve_text(cx.project, cx.rt, value);
        let span = crate::layout::style::dart_span(cx, t.get("style").unwrap_or(""), s, inherit);
        let align = match t.get("textAlign") {
            Some("TextAlign.center") => crate::layout::text::TextAlign::Center,
            Some("TextAlign.end") => crate::layout::text::TextAlign::End,
            Some("TextAlign.justify") => crate::layout::text::TextAlign::Justify,
            _ => crate::layout::text::TextAlign::Start,
        };
        let overflow = match t.get("overflow") {
            Some("TextOverflow.ellipsis") => crate::layout::prim::TextOverflow::Ellipsis,
            Some("TextOverflow.fade") => crate::layout::prim::TextOverflow::Fade,
            Some("TextOverflow.visible") => crate::layout::prim::TextOverflow::Visible,
            _ => crate::layout::prim::TextOverflow::Clip,
        };
        Some(f::text(cx, span, align, None, true, overflow))
    };
    // The canvas's Material 2 lines are as high as their font (72-checkboxlisttile/01, 74-switchlisttile/01).
    let m2 = f::canvas_m2(cx);
    let line = |i: crate::layout::style::Inherited| if m2 { crate::layout::style::Inherited { height: None, leading_distribution: None, ..i } } else { i };
    let (body_large, body_medium) = (line(BODY_LARGE), line(BODY_MEDIUM));
    let title = match text(cx, "title", p.text(), body_large) {
        Some(b) => b,
        None => crate::layout::compose::sized_box_shrink(&mut cx.tree, None),
    };
    let subtitle = text(cx, "subtitle", p.label(), body_medium);
    // An Icon is `SizedBox(size, size)` (24 from the IconTheme when not set).
    let icon = |cx: &mut crate::layout::BuildCx, arg: &str, part: u8| {
        let i = Dart::parse(d.get(arg)?)?;
        let size = i.num("size").unwrap_or(24.0);
        Some(f::painted_leaf(cx, n, Size::new(size, size), part, "Icon"))
    };
    let mut leading = icon(cx, "leading", 1);
    let mut trailing = icon(cx, "trailing", 2);
    if let Some(c) = control {
        if d.get("controlAffinity") == Some("ListTileControlAffinity.leading") { leading = Some(c) } else { trailing = Some(c) }
    }
    let compact = d.get("visualDensity") == Some("VisualDensity.compact");
    let density = if compact { (-2.0, -2.0) } else { (0.0, 0.0) };
    let radius = d.call("shape").and_then(|s| s.get("borderRadius").and_then(f::dart_radius));
    f::list_tile(cx, f::Tile {
        leading,
        title,
        subtitle,
        trailing,
        dense: d.flag("dense").unwrap_or(false),
        density,
        padding: d.get("contentPadding").and_then(f::dart_edges),
        color: d.get("tileColor").and_then(|c| crate::layout::style::dart_color(cx, c)),
        radius,
    })
}

/// The parts of a ListTile the canvas draws (conception § 3.7), in their boxes: 1 the leading icon (the tile's icon
/// colour, Material 3's `onSurfaceVariant`), 2 the trailing icon (its colour, Secondary Text by default).
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    let p = &n.props;
    let (name, color) = match part {
        1 => (p.spec.get("leading_icon").cloned().unwrap_or_default(), egui::Color32::from_rgb(0x49, 0x45, 0x4F)),
        _ => (p.icon().clone(), if *p.color() == ColorRef::None { r.tc("Secondary Text") } else { r.color(p.color()) }),
    };
    paint_icon(r, &name, rect, color);
}

/// An icon glyph filling its box (`Icon`: the glyph at the box's size, centred).
pub(super) fn paint_icon(r: &crate::render::Renderer, name: &str, rect: egui::Rect, color: egui::Color32) {
    if name.is_empty() {
        return;
    }
    let size = rect.width().min(rect.height());
    r.painter.text(rect.center(), egui::Align2::CENTER_CENTER, crate::render::icon_glyph(name), crate::render::atlas_safe_font(r.painter.ctx(), crate::icon_picker::font(name, size)), color);
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ListTile).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["title"]["default"], json!("Title"));
        assert_eq!(props["subtitle"]["bindable"], json!("label"));
        assert_eq!(props["titleStyle"]["default"]["themeStyle"], json!("Title Large"));
        assert_eq!(props["tileColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["tileColor"]["bindable"], json!("fill"));
        assert_eq!(props["contentPadding"]["default"], json!(null));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["borderRadius"]["bindable"], json!("radius"));
        assert_eq!(props["cornerRadii"]["default"], json!(null));
        assert_eq!(props["dense"]["default"], json!(false));
        assert_eq!(props["leadingIcon"]["default"], json!(null));
        assert_eq!(props["trailingIcon"]["default"], json!("arrow_forward_ios_rounded"));
        assert_eq!(props["trailingIconSize"]["default"], json!(24.0));
        assert_eq!(props["trailingIconColor"]["default"], json!("Secondary Text"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("ListTile");
        let tile = Node::new(Kind::ListTile);
        let id = tile.id;
        p.pages[0].root.children.push(tile);
        let set = json!({ "title": "Inbox", "subtitle": "", "titleStyle": { "fontSize": 18 }, "tileColor": null, "contentPadding": [8, 0, 8, 0], "borderRadius": 6,
            "dense": true, "leadingIcon": "home", "trailingIcon": "star", "trailingIconSize": 20, "trailingIconColor": "Primary" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.radius(), n.props.list_tile().radius, n.props.spec.get("leading_icon").map(String::as_str)), (6.0, None, Some("home")));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            Material(color: Colors.transparent, child: ListTile(\n              title: Text('Inbox', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText, fontSize: 18.0)),\n              leading: Icon(Icons.home),\n              trailing: Icon(Icons.star, color: context.appColors.primary, size: 20.0),\n              tileColor: Colors.transparent,\n              dense: true,\n              contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6.0)),\n            )),\n";
        assert!(code.contains(expected), "{code}");
        // Different corners write each one; null takes the leading icon out.
        let set = json!({ "cornerRadii": { "topLeft": 4, "bottomRight": 4 }, "leadingIcon": null });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(0.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(4.0))),"), "{code}");
        assert!(!code.contains("leading:"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["cornerRadii"], json!({ "topLeft": 4.0, "topRight": 0.0, "bottomLeft": 0.0, "bottomRight": 4.0 }));
        assert_eq!((view["props"]["trailingIcon"].clone(), view["props"]["borderRadius"].clone()), (json!("star"), json!(6.0)));
        for wrong in [json!({ "cornerRadii": { "top": 1 } }), json!({ "leadingIcon": 3 }), json!({ "trailingIconColor": "#12" })] {
            assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: wrong.clone() }).is_err(), "{wrong}");
        }
    }

    fn bind(p: &mut crate::model::WidgetProps, key: &str, name: &str, ty: &str) {
        p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    /// The tile's ⚙ the panel shows are exported: Icon Color's while the colour is unset, Dense's, a corner's while
    /// the corners were never set (Border Radius in the others), the trailing icon's when its variable gives an icon.
    #[test]
    fn the_tile_variables_reach_the_dart() {
        use crate::model::{ColorRef, VarType, Variable};
        let mut p = Project::blank("ListTile");
        p.app_state.push(Variable::new("tint", VarType::Color, "#FF5722"));
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(Variable::new("value", VarType::Double, "4"));
        let mut tile = Node::new(Kind::ListTile);
        *tile.props.color_mut() = ColorRef::None;
        tile.props.list_tile_mut().radius = None;
        *tile.props.radius_mut() = 12.0;
        bind(&mut tile.props, "color", "tint", "Color");
        bind(&mut tile.props, "dense", "flag", "Boolean");
        bind(&mut tile.props, "radius_tl", "value", "Double");
        let mut no_icon = Node::new(Kind::ListTile);
        no_icon.props.icon_mut().clear();
        // An icon that isn't a String (an imported icon parameter).
        bind(&mut no_icon.props, "trailing_icon", "glyph", "Json");
        p.pages[0].root.children = vec![tile, no_icon];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["trailing: Icon(Icons.arrow_forward_ios_rounded, color: tint, size: 24.0),", "dense: flag,",
            "trailing: Icon(glyph, color: context.appColors.secondaryText, size: 24.0),",
            "shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular((value).toDouble()), topRight: Radius.circular(12.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(12.0))),"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert_eq!(code.matches("trailing: Icon(").count(), 2, "{code}");
    }

    /// The ListTile panel: Color's ⚙ is the tile colour's ("fill"), not Icon Color's (no egui id drawn twice); drawing
    /// it leaves corners never set as they are.
    #[test]
    fn the_panel_binds_the_tile_colour_and_changes_nothing() {
        use crate::app::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let mut tile = Node::new(Kind::ListTile);
        tile.props.list_tile_mut().radius = None;
        *tile.props.radius_mut() = 12.0;
        let id = tile.id;
        project.pages[0].root.children.push(tile);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        let before = app.project.pages[0].root.find(id).unwrap().props.clone();
        for _ in 0..4 {
            let out = crate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 9000.0], vec![]);
            assert!(!out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text.contains("First use of widget ID"))));
        }
        assert!(ctx.read_response(crate::bindings::button_id(id, "fill")).is_some());
        assert_eq!(app.project.pages[0].root.find(id).unwrap().props, before);
    }
}
