use crate::export::codegen::{Gen, color, edge};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node, TextAlignment, TextLook, TextOverflowMode, VarType};
use serde_json::{Value, json};
use super::text::{ALIGNS, OVERFLOWS};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, color_from, color_value, from, spec_prop, toggle};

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
    icon: super::WidgetIcon::new("material", '\u{e6b5}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[("title", "\"\""), ("subtitle", "\"\""), ("trailingIcon", "\"\"")],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = "Title".into();
    *p.label_mut() = "Subtitle".into();
    *p.icon_mut() = "arrow_forward_ios_rounded".into();
    *p.icon_size_mut() = 24.0;
    *p.radius_mut() = 8.0;
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.color_mut() = ColorRef::theme("Secondary Text");
    p.width_mode = SizeMode::Fill;
}

pub(crate) const DEFAULT_PADDING: [f32; 4] = [12.0, 0.0, 12.0, 0.0];

pub(super) static PROPS: [PropSpec; 13] = [
    TITLE,
    SUBTITLE,
    TITLE_STYLE,
    SUBTITLE_STYLE,
    PropSpec { label: "Color", help: "the tile's fill (null: transparent); from a variable with the binding \"fill\"", ..TILE_COLOR }.with_ff("listTile.colorValue").with_dart("tileColor|backgroundColor"),
    PropSpec { help: "[start, top, end, bottom], or null for 12, 0, 12, 0", ..CONTENT_PADDING },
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

pub(super) fn corners_value(r: &Option<[f32; 4]>) -> Value {
    match *r {
        None => Value::Null,
        Some(r) if r.iter().all(|v| *v == r[0]) => json!(r[0]),
        Some(r) => Value::Object(CORNERS.iter().zip(r).map(|(c, v)| (c.to_string(), json!(v))).collect()),
    }
}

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

pub(super) fn look_value(l: &TextLook) -> Value {
    json!({ "themeStyle": l.style, "fontFamily": l.family, "fontWeight": l.weight, "italic": l.italic, "underline": l.underline, "lineThrough": l.strike,
        "fontSize": l.size, "color": color_value(&l.color), "lineHeight": l.line_height, "letterSpacing": l.letter_spacing,
        "textAlign": ALIGNS[l.align as usize], "shadows": l.shadows, "overflow": l.overflow.map(|m| OVERFLOWS[m as usize]) })
}

pub(crate) fn set_look(l: &mut TextLook, name: &str, v: Value) -> Result<(), String> {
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

pub(crate) fn code(g: &Gen, n: &Node, name: &str, control: impl FnOnce(Call) -> Call) -> Call {
    let p = &n.props;
    let lt = p.list_tile();
    let (head, body) = toggle::on_changed(g, n);
    let tile = Call::new(name)
        .arg("value", toggle::value(g, n))
        .arg_callback("onChanged", head, body)
        .arg("title", g.bound_look(p, &g.bound_text(p, "text", p.text()), &lt.title, "text"))
        .arg_if(!p.label().is_empty() || p.bindings.contains_key("label"), "subtitle", || g.bound_look(p, &g.bound_text(p, "label", p.label()), &lt.subtitle, "label"))
        .arg_if(*p.fill() != ColorRef::None || p.bindings.contains_key("fill"), "tileColor", || g.bound_color(p, "fill", p.fill()));
    let k = crate::widget::RADIUS_KEYS;
    let corner_bound = k.iter().any(|key| p.bindings.contains_key(*key));
    let tile = control(tile)
        .arg("dense", lt.dense.to_string())
        .arg("controlAffinity", format!("ListTileControlAffinity.{}", if lt.leading { "leading" } else { "trailing" }))
        .arg_if(lt.content_padding.is_some(), "contentPadding", || edge(&lt.content_padding.unwrap_or_default()))
        .arg_if(lt.radius.is_some() || corner_bound || p.bindings.contains_key("radius"), "shape", || {
            if p.bindings.contains_key("radius") && !corner_bound {
                return format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", g.number(p, "radius", lt.radius.map(|r| r[0]).unwrap_or(p.radius())));
            }
            let r = lt.radius.unwrap_or([0.0; 4]);
            format!("RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1})))",
                g.number(p, k[0], r[0]), g.number(p, k[1], r[1]), g.number(p, k[2], r[2]), g.number(p, k[3], r[3]))
        });
    Call::new("Material").inline("color: Colors.transparent").child_same_joined(tile)
}

pub(crate) fn list_tile_code(g: &Gen, n: &Node) -> Call {
    Call::new("Material").inline("color: Colors.transparent").child_open(tile_call(g, n))
}

pub(super) fn tile_call(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let lt = p.list_tile();
    let mut tile = Call::new("ListTile")
        .arg("title", g.bound_look(p, &g.bound_text(p, "text", p.text()), &lt.title, "text"))
        .arg_if(!p.label().is_empty() || p.bindings.contains_key("label"), "subtitle", || g.bound_look(p, &g.bound_text(p, "label", p.label()), &lt.subtitle, "label"));
    let chosen = p.spec.get("leading_icon").filter(|i| !i.is_empty());
    let from_string = p.bindings.get("leading_icon").is_some_and(|b| b.ty == Some(VarType::String));
    if let Some(leading) = crate::core::bindings::dart_value(g.project, p, "leading_icon").filter(|_| !from_string) {
        tile = tile.arg("leading", format!("Icon({leading})"));
    } else if let Some(leading) = chosen {
        tile = tile.arg("leading", format!("Icon({})", g.bound_icon(p, "leading_icon", leading)));
    }
    let trailing_bound = p.bindings.get("trailing_icon").is_some_and(|b| b.ty != Some(VarType::String));
    if !p.icon().is_empty() || trailing_bound {
        let size = if p.icon_size() > 0.0 { p.icon_size() } else { 24.0 };
        let colour = if *p.color() == ColorRef::None && !p.bindings.contains_key("color") { color(&ColorRef::theme("Secondary Text")) } else { g.bound_color(p, "color", p.color()) };
        tile = tile.arg("trailing", format!("Icon({}, color: {colour}, size: {size:.1})", g.bound_icon(p, "trailing_icon", p.icon())));
    }
    let k = crate::widget::RADIUS_KEYS;
    let corner_bound = k.iter().any(|key| p.bindings.contains_key(*key));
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
        .arg("dense", crate::core::bindings::dart_value(g.project, p, "dense").unwrap_or_else(|| lt.dense.to_string()))
        .arg("contentPadding", edge(&lt.content_padding.unwrap_or(DEFAULT_PADDING)))
        .arg("shape", shape)
}
