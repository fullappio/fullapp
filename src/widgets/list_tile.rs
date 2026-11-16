//! What CheckboxListTile and SwitchListTile share in the widget registry (PLAN_MIGRATION.md, phase 4, family 3):
//! the tile around the control (round13/swlt, right/checkboxlisttile): its Title and Subtitle with their own full
//! text looks, Tile Color, Content Padding, the corners, Dense and Leading, in a transparent Material. The control's
//! value, onChanged and Disable Options are crate::widgets::toggle's.

use super::panel::{Cell, Editor, PanelCtx, Row, Section};
use super::text::{ALIGNS, OVERFLOWS};
use super::{color_from, color_value, from, toggle, PropSpec, PropType};
use crate::codegen::{edge, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Node, TextAlignment, TextLook, TextOverflowMode, VarType};
use serde_json::{json, Value};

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
    get: |p| match p.list_tile.radius {
        None => Value::Null,
        Some(r) if r.iter().all(|v| *v == r[0]) => json!(r[0]),
        Some(r) => Value::Object(CORNERS.iter().zip(r).map(|(c, v)| (c.to_string(), json!(v))).collect()),
    },
    set: |p, v| {
        p.list_tile.radius = match v {
            Value::Null => None,
            Value::Object(o) => {
                let mut r = [0.0f32; 4];
                for (k, value) in o {
                    let i = CORNERS.iter().position(|c| *c == k).ok_or_else(|| format!("\"borderRadius\" has the corners {}", CORNERS.join(", ")))?;
                    r[i] = from("borderRadius", value)?;
                }
                Some(r)
            }
            v => Some([from("borderRadius", v)?; 4]),
        };
        Ok(())
    } };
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
/// spacing carry ⚙ (right/strips/listtile, switchlisttile; ListTile has the same, still in right.rs).
pub(super) static SECTIONS: [Section; 2] = [
    Section::Titled("Title", "text style font", &[Row::Editor(Editor::Custom(title))]),
    Section::Titled("Subtitle", "text style font", &[Row::Editor(Editor::Custom(subtitle))]),
];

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

fn title(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    crate::right::list_tile_text(ui, ctx.id, "text", ctx.props, ctx.theme, ctx.bindings, ctx.choices);
}

fn subtitle(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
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
        .arg_if(lt.radius.is_some() || corner_bound, "shape", || {
            let r = lt.radius.unwrap_or([0.0; 4]);
            format!("RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1})))",
                g.number(p, k[0], r[0]), g.number(p, k[1], r[1]), g.number(p, k[2], r[2]), g.number(p, k[3], r[3]))
        });
    Call::new("Material").inline("color: Colors.transparent").child_same_joined(tile)
}
