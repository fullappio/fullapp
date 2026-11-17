//! ListTile in the widget registry (PLAN_MIGRATION.md, phase 4, family 4), and what CheckboxListTile and
//! SwitchListTile share with it (family 3): the tile around the control (round13/swlt, right/checkboxlisttile): its
//! Title and Subtitle with their own full text looks, Tile Color, Content Padding, the corners, Dense and Leading, in
//! a transparent Material. The control's value, onChanged and Disable Options are crate::widgets::toggle's.
//!
//! The ListTile itself (round19/code/ListTile.dart, right/strips/listtile) has the same Title and Subtitle sections,
//! its own Style Properties (Color, Content Padding, the corners, Dense), and leading and trailing icons. Its
//! "Slidable" switch makes it a SlidableListTile (crate::widgets::slidable_list_tile).

use super::panel::{Cell, Editor, PanelCtx, Row, Section};
use super::text::{ALIGNS, OVERFLOWS};
use super::{color_from, color_value, from, spec_prop, toggle, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::{MUTED, TEXT};
use crate::codegen::{color, edge, icon, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, TextAlignment, TextLook, TextOverflowMode, VarType};
use egui::{vec2, FontId, RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ListTile,
    description: "A list tile in a transparent Material: a title and a subtitle (empty for none) with their own text looks, a leading and a trailing icon, a tile colour, padding and corners. The Slidable switch of its panel makes it a SlidableListTile.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &LIST_TILE_SECTIONS,
};

/// A ListTile's Content Padding while it isn't set.
const DEFAULT_PADDING: [f32; 4] = [12.0, 0.0, 12.0, 0.0];

static PROPS: [PropSpec; 13] = [
    TITLE,
    SUBTITLE,
    TITLE_STYLE,
    SUBTITLE_STYLE,
    // The panel's ⚙ of Color is stored on "color" (Icon Color's), which the export writes on the trailing icon.
    PropSpec { label: "Color", help: "the tile's fill (null: transparent); from a variable with the binding \"fill\" (the panel's ⚙ of Color sets trailingIconColor's)", ..TILE_COLOR },
    PropSpec { help: "[start, top, end, bottom], or null for 12, 0, 12, 0", ..CONTENT_PADDING },
    // Not the shared tile's `borderRadius` (list_tile.radius): a ListTile writes BorderRadius.circular of `radius`
    // unless its corners differ.
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false,
        help: "every corner (BorderRadius.circular), unless cornerRadii differ or one of them comes from a variable; the panel sets it to cornerRadii's top left corner",
        binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius), set: |p, v| { p.radius = from("borderRadius", v)?; Ok(()) } },
    PropSpec { name: "cornerRadii", label: "Border Radius", ty: PropType::Object, optional: true,
        help: "the corners the panel edits: null until set (the panel then copies borderRadius into them), every corner, or {\"topLeft\": …, \"topRight\": …, \"bottomLeft\": …, \"bottomRight\": …}; different corners, or one from a variable (bindings \"radius_tl\", \"radius_tr\", \"radius_bl\", \"radius_br\"), write BorderRadius.only of them",
        binding: None, fields: &["list_tile.radius"],
        get: |p| corners_value(&p.list_tile.radius), set: |p, v| { p.list_tile.radius = set_corners("cornerRadii", v)?; Ok(()) } },
    PropSpec { help: "its variable isn't exported", binding: Some("dense"), ..DENSE },
    spec_prop!("leadingIcon", "Leading Icon Properties › Icon", PropType::Text, SpecValue::Text, "leading_icon", Some("leading_icon"),
        "the leading icon's name; null for none; a String variable on it keeps this icon (a String isn't IconData)"),
    PropSpec { name: "trailingIcon", label: "Trailing Icon Properties › Icon", ty: PropType::Text, optional: false, help: "the trailing icon's name; empty for none; its variable isn't exported",
        binding: Some("trailing_icon"), fields: &["icon"], get: |p| json!(p.icon), set: |p, v| { p.icon = from("trailingIcon", v)?; Ok(()) } },
    PropSpec { name: "trailingIconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "the trailing icon's size; 0 for 24", binding: None, fields: &["icon_size"],
        get: |p| json!(p.icon_size), set: |p, v| { p.icon_size = from("trailingIconSize", v)?; Ok(()) } },
    PropSpec { name: "trailingIconColor", label: "Icon Color", ty: PropType::Color, optional: true, help: "the trailing icon's colour; null writes Secondary Text (a variable is then ignored)",
        binding: Some("color"), fields: &["color"], get: |p| color_value(&p.color), set: |p, v| { p.color = color_from("trailingIconColor", v)?; Ok(()) } },
];

pub(super) const TITLE: PropSpec = PropSpec { name: "title", label: "Title › Text", ty: PropType::Text, optional: false, help: "the title's text", binding: Some("text"), fields: &["text"],
    get: |p| json!(p.text), set: |p, v| { p.text = from("title", v)?; Ok(()) } };
pub(super) const SUBTITLE: PropSpec = PropSpec { name: "subtitle", label: "Subtitle › Text", ty: PropType::Text, optional: false, help: "the subtitle's text; empty for none", binding: Some("label"), fields: &["label"],
    get: |p| json!(p.label), set: |p, v| { p.label = from("subtitle", v)?; Ok(()) } };
pub(super) const TITLE_STYLE: PropSpec = PropSpec { name: "titleStyle", label: "Title", ty: PropType::Object, optional: false, help: LOOK_HELP, binding: None, fields: &["list_tile.title"],
    get: |p| look_value(&p.list_tile.title), set: |p, v| set_look(&mut p.list_tile.title, "titleStyle", v) };
pub(super) const SUBTITLE_STYLE: PropSpec = PropSpec { name: "subtitleStyle", label: "Subtitle", ty: PropType::Object, optional: false, help: LOOK_HELP, binding: None, fields: &["list_tile.subtitle"],
    get: |p| look_value(&p.list_tile.subtitle), set: |p, v| set_look(&mut p.list_tile.subtitle, "subtitleStyle", v) };
pub(super) const TILE_COLOR: PropSpec = PropSpec { name: "tileColor", label: "Tile Color", ty: PropType::Color, optional: true, help: "", binding: Some("fill"), fields: &["fill"],
    get: |p| color_value(&p.fill), set: |p, v| { p.fill = color_from("tileColor", v)?; Ok(()) } };
pub(super) const CONTENT_PADDING: PropSpec = PropSpec { name: "contentPadding", label: "Content Padding", ty: PropType::Object, optional: true, help: "[start, top, end, bottom], or null for ListTile's own",
    binding: None, fields: &["list_tile.content_padding"],
    get: |p| json!(p.list_tile.content_padding), set: |p, v| { p.list_tile.content_padding = from("contentPadding", v)?; Ok(()) } };
pub(super) const BORDER_RADIUS: PropSpec = PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: true,
    help: "the tile's corners (Flutter's shape): every corner, {\"topLeft\": …, \"topRight\": …, \"bottomLeft\": …, \"bottomRight\": …} for each one, or null for none; a corner can come from a variable (bindings \"radius_tl\", \"radius_tr\", \"radius_bl\", \"radius_br\")",
    binding: None, fields: &["list_tile.radius"],
    get: |p| corners_value(&p.list_tile.radius),
    set: |p, v| { p.list_tile.radius = set_corners("borderRadius", v)?; Ok(()) } };
pub(super) const DENSE: PropSpec = PropSpec { name: "dense", label: "Dense", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["list_tile.dense"],
    get: |p| json!(p.list_tile.dense), set: |p, v| { p.list_tile.dense = from("dense", v)?; Ok(()) } };
pub(super) const CONTROL_AFFINITY: PropSpec = PropSpec { name: "controlAffinity", label: "Leading", ty: PropType::Choice(&["trailing", "leading"]), optional: false,
    help: "where the control sits: leading (the panel's Leading switch) or trailing", binding: None, fields: &["list_tile.leading"],
    get: |p| json!(if p.list_tile.leading { "leading" } else { "trailing" }),
    set: |p, v| {
        let s: String = from("controlAffinity", v)?;
        p.list_tile.leading = match s.as_str() { "leading" => true, "trailing" => false, _ => return Err("\"controlAffinity\" is one of trailing, leading".into()) };
        Ok(())
    } };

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

/// A ListTile's Style Properties (right/strips/listtile): Color (its ⚙ on "color"), Content Padding (12, 0, 12, 0
/// while unset), Border Radius with ⚙ in each corner, Dense ⚙.
static PANEL: [Row; 4] = [
    Row::Property("Color", Editor::Color("tileColor", "ltc", "")),
    Row::Editor(Editor::Custom(tile_padding)),
    Row::Editor(Editor::Custom(tile_radius)),
    Row::BoundSwitch("Dense", "dense", VarType::Boolean, "dense"),
];

/// Title and Subtitle, then "Leading Icon Properties ⚙" and "Trailing Icon Properties ⚙" (right/strips/listtile),
/// whose ⚙ follow the title and are drawn after the section, whatever the search.
static LIST_TILE_SECTIONS: [Section; 4] = [
    TITLE_SECTION,
    SUBTITLE_SECTION,
    Section::Always(&[Row::Editor(Editor::Custom(leading_icon_section))]),
    Section::Always(&[Row::Editor(Editor::Custom(trailing_icon_section))]),
];

/// Content Padding, 12 / 0 / 12 / 0 while unset; set once changed.
fn tile_padding(ui: &mut Ui, ctx: &mut PanelCtx) {
    let lt = &mut ctx.props.list_tile;
    let mut pad = lt.content_padding.unwrap_or(DEFAULT_PADDING);
    crate::right::padding_editor_labeled(ui, Some("Content\nPadding"), &mut pad, ctx.spacing_tokens);
    if pad != lt.content_padding.unwrap_or(DEFAULT_PADDING) { lt.content_padding = Some(pad); }
}

/// The corners, Border Radius copied into them while unset, and Border Radius then following the top left one.
fn tile_radius(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let p = &mut *ctx.props;
    let lt = &mut p.list_tile;
    if lt.radius.is_none() { lt.radius = Some([p.radius; 4]); }
    crate::right::corner_radius_editor_bound(ui, ("lt-radius", id), &mut lt.radius, Some((id, &mut *ctx.bindings, ctx.choices)));
    p.radius = lt.radius.map(|r| r[0]).unwrap_or(p.radius);
}

/// Where the ⚙ after a section's title goes, from the cursor before the section.
fn title_button(ui: &Ui, title: &str) -> egui::Rect {
    let w = ui.painter().layout_no_wrap(title.to_string(), FontId::new(13.5, crate::render::bold_family()), TEXT).size().x;
    let top = ui.cursor().min + vec2(0.0, 6.0);
    egui::Rect::from_min_size(egui::pos2(top.x + w + 2.0, top.y + 2.5), vec2(23.0, 21.0))
}

/// "Leading Icon Properties ⚙": the icon (spec "leading_icon", removed when cleared), the ⚙ on "leading_icon".
fn leading_icon_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, custom_icons) = (ctx.id, ctx.custom_icons);
    let at = title_button(ui, "Leading Icon Properties");
    let p = &mut *ctx.props;
    crate::right::section(ui, ctx.query, "Leading Icon Properties", "leading icon", |ui| {
        ui.label(RichText::new("Icon").color(MUTED).size(12.5));
        let mut icon = p.spec.get("leading_icon").cloned().unwrap_or_default();
        if crate::icon_picker::button_clearable(ui, ("lt-leading", id), &mut icon, custom_icons) {
            if icon.is_empty() { p.spec.remove("leading_icon"); } else { p.spec.insert("leading_icon".into(), icon); }
        }
    });
    crate::bindings::variable_button_at(ui, at, "Leading Icon", id, "leading_icon", VarType::String, ctx.bindings, ctx.choices);
}

/// "Trailing Icon Properties ⚙": the icon, Icon Size (24 while 0) | Icon Color ⚙ (on "color"), the ⚙ on
/// "trailing_icon".
fn trailing_icon_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (kind, id, theme, choices, custom_icons) = (ctx.kind, ctx.id, ctx.theme, ctx.choices, ctx.custom_icons);
    let at = title_button(ui, "Trailing Icon Properties");
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    crate::right::section(ui, ctx.query, "Trailing Icon Properties", "trailing icon color size", |ui| {
        ui.label(RichText::new("Icon").color(MUTED).size(12.5));
        crate::icon_picker::button_clearable(ui, ("lt-icon", id), &mut p.icon, custom_icons);
        ui.columns(2, |cols| {
            crate::bindings::row(&mut cols[0], "Icon Size", kind, id, bindings, choices, |ui| {
                let mut size = if p.icon_size > 0.0 { p.icon_size } else { 24.0 };
                if crate::right::value_box(ui, ("lt-icon-size", id), &mut size) { p.icon_size = size; }
            });
            crate::bindings::row(&mut cols[1], "Icon Color", kind, id, bindings, choices, |ui| crate::right::color_chip(ui, ("lt-icon-color", id), &mut p.color, theme, ColorRef::None));
        });
    });
    crate::bindings::variable_button_at(ui, at, "Trailing Icon", id, "trailing_icon", VarType::String, bindings, choices);
}

fn content_padding(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let lt = &mut ctx.props.list_tile;
    let mut pad = lt.content_padding.unwrap_or([0.0; 4]);
    crate::right::padding_editor_labeled(ui, Some("Content\nPadding"), &mut pad, ctx.spacing_tokens);
    if pad != lt.content_padding.unwrap_or([0.0; 4]) { lt.content_padding = Some(pad); }
}

fn radius(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    crate::right::corner_radius_editor_bound(ui, ("lt-radius", id), &mut ctx.props.list_tile.radius, Some((id, &mut *ctx.bindings, ctx.choices)));
}

fn leading(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    crate::right::switch_line(ui, "Leading", false, &mut ctx.props.list_tile.leading);
}

fn title(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::right::list_tile_text(ui, ctx.id, "text", ctx.props, ctx.theme, ctx.bindings, ctx.choices);
}

fn subtitle(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::right::list_tile_text(ui, ctx.id, "label", ctx.props, ctx.theme, ctx.bindings, ctx.choices);
}

/// The list tile `name` in its transparent Material (round19/code), for a call written at `ind`: its value,
/// onChanged, the title and subtitle with their looks and variables, Tile Color, then the control's own arguments
/// (`control`), Dense, Leading, Content Padding and the corners (each one or its variable).
pub(super) fn code(g: &Gen, n: &Node, name: &str, control: impl FnOnce(Call) -> Call) -> Call {
    let p = &n.props;
    let lt = &p.list_tile;
    let (head, body) = toggle::on_changed(g, n);
    let tile = Call::new(name)
        .arg("value", toggle::value(g, n))
        .arg_callback("onChanged", head, body)
        .arg("title", g.bound_look(p, &g.bound_text(p, "text", &p.text), &lt.title, "text"))
        .arg_if(!p.label.is_empty() || p.bindings.contains_key("label"), "subtitle", || g.bound_look(p, &g.bound_text(p, "label", &p.label), &lt.subtitle, "label"))
        .arg_if(p.fill != ColorRef::None || p.bindings.contains_key("fill"), "tileColor", || g.bound_color(p, "fill", &p.fill));
    let k = crate::right::RADIUS_KEYS;
    let corner_bound = k.iter().any(|key| p.bindings.contains_key(*key));
    let tile = control(tile)
        .arg("dense", lt.dense.to_string())
        .arg("controlAffinity", format!("ListTileControlAffinity.{}", if lt.leading { "leading" } else { "trailing" }))
        .arg_if(lt.content_padding.is_some(), "contentPadding", || edge(&lt.content_padding.unwrap_or_default()))
        .arg_if(lt.radius.is_some() || corner_bound || p.bindings.contains_key("radius"), "shape", || {
            // "All corners" with its ⚙ ("radius") and no corner of its own from a variable.
            if p.bindings.contains_key("radius") && !corner_bound {
                return format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", g.number(p, "radius", lt.radius.map(|r| r[0]).unwrap_or(p.radius)));
            }
            let r = lt.radius.unwrap_or([0.0; 4]);
            format!("RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1})))",
                g.number(p, k[0], r[0]), g.number(p, k[1], r[1]), g.number(p, k[2], r[2]), g.number(p, k[3], r[3]))
        });
    Call::new("Material").inline("color: Colors.transparent").child_same_joined(tile)
}

/// The ListTile in its transparent Material, opened on the same line (round19/code/ListTile.dart): the title and
/// subtitle with their looks and variables, the leading icon (a String variable keeps the icon set), the trailing icon
/// (24 and Secondary Text by default), Tile Color, Dense, Content Padding (12 / 0 / 12 / 0 while unset), then the
/// corners when they differ or one comes from a variable, else Border Radius or its variable.
pub fn list_tile_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let lt = &p.list_tile;
    let mut tile = Call::new("ListTile")
        .arg("title", g.bound_look(p, &g.bound_text(p, "text", &p.text), &lt.title, "text"))
        .arg_if(!p.label.is_empty() || p.bindings.contains_key("label"), "subtitle", || g.bound_look(p, &g.bound_text(p, "label", &p.label), &lt.subtitle, "label"));
    // A String variable can't be IconData: the icon set stays (Gen::bound_icon), none without one.
    let chosen = p.spec.get("leading_icon").filter(|i| !i.is_empty());
    let from_string = p.bindings.get("leading_icon").is_some_and(|b| b.ty == Some(VarType::String));
    if let Some(leading) = crate::bindings::dart_value(g.project, p, "leading_icon").filter(|_| !from_string) {
        tile = tile.arg("leading", format!("Icon({leading})"));
    } else if let Some(leading) = chosen {
        tile = tile.arg("leading", format!("Icon({})", g.bound_icon(p, "leading_icon", leading)));
    }
    if !p.icon.is_empty() {
        let size = if p.icon_size > 0.0 { p.icon_size } else { 24.0 };
        let colour = if p.color == ColorRef::None { color(&ColorRef::theme("Secondary Text")) } else { g.bound_color(p, "color", &p.color) };
        tile = tile.arg("trailing", format!("Icon({}, color: {colour}, size: {size:.1})", icon(&p.icon)));
    }
    let k = crate::right::RADIUS_KEYS;
    let corner_bound = k.iter().any(|key| p.bindings.contains_key(*key));
    let shape = match lt.radius {
        Some(r) if r.iter().any(|v| *v != r[0]) || corner_bound => format!(
            "RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1})))",
            g.number(p, k[0], r[0]), g.number(p, k[1], r[1]), g.number(p, k[2], r[2]), g.number(p, k[3], r[3])),
        _ => format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", g.number(p, "radius", p.radius)),
    };
    let tile = tile
        .arg("tileColor", g.bound_color(p, "fill", &p.fill))
        .arg("dense", lt.dense.to_string())
        .arg("contentPadding", edge(&lt.content_padding.unwrap_or(DEFAULT_PADDING)))
        .arg("shape", shape);
    Call::new("Material").inline("color: Colors.transparent").child_open(tile)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::ListTile).unwrap();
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
        assert_eq!((n.props.radius, n.props.list_tile.radius, n.props.spec.get("leading_icon").map(String::as_str)), (6.0, None, Some("home")));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = "            Material(color: Colors.transparent, child: ListTile(\n              title: Text('Inbox', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 18.0)),\n              leading: Icon(Icons.home),\n              trailing: Icon(Icons.star, color: FlutterFlowTheme.of(context).primary, size: 20.0),\n              tileColor: Colors.transparent,\n              dense: true,\n              contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6.0)),\n            )),\n";
        assert!(code.contains(expected), "{code}");
        // Different corners write each one; null takes the leading icon out.
        let set = json!({ "cornerRadii": { "topLeft": 4, "bottomRight": 4 }, "leadingIcon": null });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(0.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(4.0))),"), "{code}");
        assert!(!code.contains("leading:"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["cornerRadii"], json!({ "topLeft": 4.0, "topRight": 0.0, "bottomLeft": 0.0, "bottomRight": 4.0 }));
        assert_eq!((view["props"]["trailingIcon"].clone(), view["props"]["borderRadius"].clone()), (json!("star"), json!(6.0)));
        for wrong in [json!({ "cornerRadii": { "top": 1 } }), json!({ "leadingIcon": 3 }), json!({ "trailingIconColor": "#12" })] {
            assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: wrong.clone() }).is_err(), "{wrong}");
        }
    }
}
