use crate::export::codegen::{Gen, edge};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node, WidgetProps};
use serde_json::{Value, json};
use super::{PropSpec, PropType, WidgetSpec, choice_from, choice_value, color_from, color_value, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Container,
    label: "Container",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["spec.gradient_colors", "spec.gradient_stops", "spec.gradient_type", "spec.gradient_angle", "spec.gradient_radius",
        "spec.shadow_color", "spec.shadow_blur", "spec.shadow_spread", "spec.shadow_dx", "spec.shadow_dy",
        "spec.bg_type", "spec.bg_path", "spec.bg_fit", "spec.bg_cached", "spec.bg_align", "spec.bg_dark", "spec.child_align", "spec.anim_curve", "spec.anim_duration"],
    description: "A box: its size and limits, a fill colour or a gradient, a border, corners, a shadow and a background image; one child placed by alignment, inside the padding.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e967}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[("fillColor", "null"), ("width_mode", "\"Auto\""), ("height_mode", "\"Auto\"")],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fixed;
    p.width = 100.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 100.0;
    *p.fill_mut() = ColorRef::theme("Secondary Background");
}

const BORDER_STYLES: &[(&str, &str)] = &[("Solid", "solid"), ("Dashed", "dashed"), ("Dotted", "dotted"), ("Dashdotted", "dashdotted")];

const BORDER_STYLE_NAMES: &[&str] = &["solid", "dashed", "dotted", "dashdotted"];

pub const STYLED_BORDER_IMPORT: &str = "/«support_dir»/«styled_border_file»";

fn dash_style(style: &str) -> Option<&'static str> {
    match style { "Dashed" => Some("dashed"), "Dotted" => Some("dotted"), "Dashdotted" => Some("dashDotted"), _ => None }
}

pub fn uses_styled_border(root: &Node) -> bool {
    root.any(&|n| n.kind == Kind::Container && dash_style(&n.props.container().border_style).is_some() && has_border(&n.props))
}

fn width_given(p: &WidgetProps) -> bool {
    p.border_width() > 0.0 || p.bindings.contains_key("border_width")
}

pub fn colour_only_border(p: &WidgetProps) -> bool {
    !width_given(p) && (*p.border_color() != crate::core::model::ColorRef::None || p.bindings.contains_key("border_color"))
}

pub fn has_border(p: &WidgetProps) -> bool {
    width_given(p) || colour_only_border(p)
}

pub fn drawn_border_width(p: &WidgetProps) -> Option<f32> {
    if p.border_width() > 0.0 { Some(p.border_width()) } else if colour_only_border(p) { Some(1.0) } else { None }
}

const SHAPES: &[&str] = &["rectangle", "circle"];

const CLIPS: &[&str] = &["none", "antiAlias"];

const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];

const EDGES: [&str; 4] = ["top", "left", "right", "bottom"];

const CORNERS: [&str; 4] = ["topLeft", "topRight", "bottomLeft", "bottomRight"];

pub(crate) fn limit(p: &WidgetProps, key: &str) -> f32 {
    let c = p.container();
    match key { "min_width" => c.min_width, "min_height" => c.min_height, "max_width" => c.max_width, _ => c.max_height }
}

fn limit_mut<'a>(p: &'a mut WidgetProps, key: &str) -> &'a mut f32 {
    let c = p.container_mut();
    match key { "min_width" => &mut c.min_width, "min_height" => &mut c.min_height, "max_width" => &mut c.max_width, _ => &mut c.max_height }
}

fn limit_value(p: &WidgetProps, key: &str) -> Value {
    let v = limit(p, key);
    if p.spec.contains_key(&format!("{key}_unit")) { json!(format!("{v}%")) } else if v.is_infinite() { json!("infinity") } else { json!(v) }
}

fn set_limit(p: &mut WidgetProps, name: &str, key: &str, v: Value) -> Result<(), String> {
    let unit = format!("{key}_unit");
    let (value, percent) = match &v {
        Value::Null => (0.0, false),
        Value::String(s) if s == "infinity" => (f32::INFINITY, false),
        Value::String(s) if s.ends_with('%') => (s.trim_end_matches('%').trim().parse::<f32>().map_err(|_| format!("\"{name}\" can't be {v}"))?, true),
        _ => (from(name, v)?, false),
    };
    *limit_mut(p, key) = value;
    if percent { p.spec.insert(unit, "%".into()); } else { p.spec.remove(&unit); }
    Ok(())
}

fn names_on(names: &[&str; 4], on: [bool; 4]) -> Value {
    json!(names.iter().zip(on).filter(|(_, on)| *on).map(|(n, _)| *n).collect::<Vec<_>>())
}

fn names_from(name: &str, names: &[&str; 4], v: Value) -> Result<[bool; 4], String> {
    let list: Vec<String> = from(name, v)?;
    let mut on = [false; 4];
    for item in &list {
        let i = names.iter().position(|n| n == item).ok_or_else(|| format!("\"{name}\" lists some of {}", names.join(", ")))?;
        on[i] = true;
    }
    Ok(on)
}

pub(super) fn radii(p: &WidgetProps) -> [f64; 4] {
    match corners(p) {
        Some(v) => [v[0] as f64, v[1] as f64, v[3] as f64, v[2] as f64],
        None => [p.radius() as f64; 4],
    }
}

pub(crate) fn corners(p: &WidgetProps) -> Option<Vec<f32>> {
    p.spec.get("radii").map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect()).filter(|v: &Vec<f32>| v.len() == 4)
}

pub(super) const BORDER_RADIUS: PropSpec =
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false,
        help: "every corner, or {\"topLeft\": …, \"topRight\": …, \"bottomLeft\": …, \"bottomRight\": …} for each one", binding: Some("radius"), fields: &["radius", "spec.radii"],
        get: |p| match corners(p) {
            Some(v) => Value::Object(CORNERS.iter().zip(v).map(|(c, r)| (c.to_string(), json!(r))).collect()),
            None => json!(p.radius()),
        },
        set: |p, v| {
            match v {
                Value::Object(o) => {
                    let mut r = [0.0f32; 4];
                    for (k, value) in o {
                        let i = CORNERS.iter().position(|c| *c == k).ok_or_else(|| format!("\"borderRadius\" has the corners {}", CORNERS.join(", ")))?;
                        r[i] = from("borderRadius", value)?;
                    }
                    *p.radius_mut() = r.iter().copied().fold(0.0, f32::max);
                    p.spec.insert("radii".into(), format!("{},{},{},{}", r[0], r[1], r[2], r[3]));
                }
                v => {
                    *p.radius_mut() = from("borderRadius", v)?;
                    p.spec.remove("radii");
                }
            }
            Ok(())
        }, ff: None, dart: None };

static PROPS: [PropSpec; 21] = [
    PropSpec { name: "shape", label: "Shape", ty: PropType::Choice(SHAPES), optional: false, help: "a circle has no corners", binding: None, fields: &["circular"],
        get: |p| json!(SHAPES[usize::from(p.circular())]),
        set: |p, v| { *p.circular_mut() = choice_from("shape", &[("rectangle", "rectangle"), ("circle", "circle")], v)? == "circle"; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "BoxDecoration's color; the gradient's first colour", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) }, ff: None, dart: Some("color|backgroundColor") },
    PropSpec { name: "gradient", label: "Gradient", ty: PropType::Bool, optional: false, help: "a LinearGradient from fillColor at the top to gradientTo at the bottom", binding: None, fields: &["gradient"],
        get: |p| json!(p.gradient()), set: |p, v| { *p.gradient_mut() = from("gradient", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "gradientTo", label: "Gradient To", ty: PropType::Color, optional: true, help: "the gradient's last colour", binding: Some("gradient_to"), fields: &["gradient_to"],
        get: |p| color_value(p.gradient_to()), set: |p, v| { *p.gradient_to_mut() = color_from("gradientTo", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "0 for none, or 1 px with a Border Color (FlutterFlow's `Border.all(color: …)`)", binding: Some("border_width"), fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "borderStyle", label: "Border Style", ty: PropType::Choice(BORDER_STYLE_NAMES), optional: false, help: "dashed, dotted and dashdotted export «styled_border» (dashes 6, gaps 4, as the original)", binding: None, fields: &["container.border_style"],
        get: |p| choice_value(BORDER_STYLES, &p.container().border_style), set: |p, v| { p.container_mut().border_style = choice_from("borderStyle", BORDER_STYLES, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "borderSides", label: "Border Sides", ty: PropType::Object, optional: false, help: "the sides with a border, among [\"top\", \"right\", \"bottom\", \"left\"]", binding: None, fields: &["container.border_sides"],
        get: |p| names_on(&SIDES, p.container().border_sides), set: |p, v| { p.container_mut().border_sides = names_from("borderSides", &SIDES, v)?; Ok(()) }, ff: None, dart: None },
    BORDER_RADIUS,
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "the shadow's offset (its blur is 3×); 0 for no shadow", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) }, ff: Some("container.elevationValue"), dart: None },
    PropSpec { name: "boxShadow", label: "Box Shadow", ty: PropType::Bool, optional: false, help: "its own shadow, whatever the elevation (blur 4, offset 0 × 2 until set in the panel)", binding: None, fields: &["container.box_shadow"],
        get: |p| json!(p.container().box_shadow), set: |p, v| { p.container_mut().box_shadow = from("boxShadow", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "minWidth", label: "Min W", ty: PropType::Number, optional: true, help: "a number, \"infinity\" or \"<n>%\" of the screen; 0 for none", binding: Some("min_width"),
        fields: &["container.min_width", "spec.min_width_unit"],
        get: |p| limit_value(p, "min_width"), set: |p, v| set_limit(p, "minWidth", "min_width", v), ff: Some("container.minDimensions.width.pixelsValue"), dart: None },
    PropSpec { name: "minHeight", label: "Min H", ty: PropType::Number, optional: true, help: "a number, \"infinity\" or \"<n>%\" of the screen; 0 for none", binding: Some("min_height"),
        fields: &["container.min_height", "spec.min_height_unit"],
        get: |p| limit_value(p, "min_height"), set: |p, v| set_limit(p, "minHeight", "min_height", v), ff: Some("container.minDimensions.height.pixelsValue"), dart: None },
    PropSpec { name: "maxWidth", label: "Max W", ty: PropType::Number, optional: true, help: "a number, \"infinity\" or \"<n>%\" of the screen; 0 for none", binding: Some("max_width"),
        fields: &["container.max_width", "spec.max_width_unit"],
        get: |p| limit_value(p, "max_width"), set: |p, v| set_limit(p, "maxWidth", "max_width", v), ff: Some("container.maxDimensions.width.pixelsValue"), dart: None },
    PropSpec { name: "maxHeight", label: "Max H", ty: PropType::Number, optional: true, help: "a number, \"infinity\" or \"<n>%\" of the screen; 0 for none", binding: Some("max_height"),
        fields: &["container.max_height", "spec.max_height_unit"],
        get: |p| limit_value(p, "max_height"), set: |p, v| set_limit(p, "maxHeight", "max_height", v), ff: Some("container.maxDimensions.height.pixelsValue"), dart: None },
    PropSpec { name: "clipBehavior", label: "Clip Content", ty: PropType::Choice(CLIPS), optional: false, help: "", binding: None, fields: &["container.clip"],
        get: |p| json!(CLIPS[usize::from(p.container().clip)]),
        set: |p, v| { p.container_mut().clip = choice_from("clipBehavior", &[("none", "none"), ("antiAlias", "antiAlias")], v)? == "antiAlias"; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "image", label: "Background Image", ty: PropType::Text, optional: true, help: "an image asset of the project, covering the box; null for none", binding: None, fields: &["container.background_image"],
        get: |p| if p.container().background_image.is_empty() { Value::Null } else { json!(p.container().background_image) },
        set: |p, v| { p.container_mut().background_image = from::<Option<String>>("image", v)?.unwrap_or_default(); Ok(()) }, ff: None, dart: None },
    PropSpec { label: "Child Alignment", help: "where the child sits; {\"x\": …, \"y\": …} for another AlignmentDirectional", ..super::stack::ALIGNMENT },
    PropSpec { name: "animated", label: "Implicit Animated", ty: PropType::Bool, optional: false, help: "an AnimatedContainer (100 ms, easeInOut)", binding: None, fields: &["container.implicit_animated"],
        get: |p| json!(p.container().implicit_animated), set: |p, v| { p.container_mut().implicit_animated = from("animated", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "safeArea", label: "Safe Area", ty: PropType::Bool, optional: false, help: "in a SafeArea", binding: None, fields: &["container.safe_area"],
        get: |p| json!(p.container().safe_area), set: |p, v| { p.container_mut().safe_area = from("safeArea", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "safeAreaEdges", label: "Safe Area", ty: PropType::Object, optional: true, help: "the SafeArea's edges, among [\"top\", \"left\", \"right\", \"bottom\"]; null for all of them", binding: None,
        fields: &["spec.safe_edges"],
        get: |p| match p.spec.get("safe_edges") {
            Some(e) => {
                let on: Vec<bool> = e.split(',').map(|x| x.trim() == "1").collect();
                names_on(&EDGES, [0, 1, 2, 3].map(|i| on.get(i).copied().unwrap_or(false)))
            }
            None => Value::Null,
        },
        set: |p, v| {
            match v {
                Value::Null => { p.spec.remove("safe_edges"); }
                v => {
                    let on = names_from("safeAreaEdges", &EDGES, v)?;
                    p.spec.insert("safe_edges".into(), on.iter().map(|e| if *e { "1" } else { "0" }).collect::<Vec<_>>().join(","));
                }
            }
            Ok(())
        }, ff: None, dart: None },
];

pub(crate) fn corners_of(p: &WidgetProps) -> Option<[f32; 4]> {
    corners(p).map(|v| [v[0], v[1], v[2], v[3]])
}

pub(crate) fn shadow_values(p: &WidgetProps) -> (ColorRef, f32, Option<f32>, f32, f32) {
    let f = |k: &str| crate::editor::property::widget_specs::spec_f32(p, k);
    (crate::editor::property::widget_specs::spec_color(p, "shadow_color", ColorRef::Custom([0, 0, 0, 0x33])), f("shadow_blur").unwrap_or(4.0), f("shadow_spread"), f("shadow_dx").unwrap_or(0.0), f("shadow_dy").unwrap_or(2.0))
}

pub(crate) fn shadow_code(p: &WidgetProps) -> String {
    let (c, blur, spread, dx, dy) = shadow_values(p);
    let spread = spread.map(|s| format!(", spreadRadius: {s:.1}")).unwrap_or_default();
    format!("BoxShadow(blurRadius: {blur:.1}, color: {}, offset: Offset({dx:.1}, {dy:.1}){spread})", crate::export::codegen::color(&c))
}

pub(crate) fn gradient_code(_: &crate::export::codegen::Names, p: &WidgetProps) -> String {
    gradient_with(p, &|_, c| crate::export::codegen::color(c))
}

fn gradient_with(p: &WidgetProps, color: &dyn Fn(usize, &ColorRef) -> String) -> String {
    let colors = crate::editor::property::widget_specs::gradient_colors(p);
    let list: Vec<String> = colors.iter().enumerate().map(|(i, c)| color(i, c)).collect();
    let set = p.spec.contains_key("gradient_stops");
    let stops: Vec<f32> = crate::editor::property::widget_specs::gradient_stops(p, colors.len()).iter().enumerate()
        .map(|(i, s)| s.unwrap_or(if colors.len() > 1 { i as f32 / (colors.len() - 1) as f32 } else { 0.0 })).collect();
    let stops = if set { format!(", stops: [{}]", stops.iter().map(|s| format!("{s:.1}")).collect::<Vec<_>>().join(", ")) } else { String::new() };
    if p.spec.get("gradient_type").is_some_and(|t| t == "radial") {
        let radius = crate::editor::property::widget_specs::spec_f32(p, "gradient_radius").map(|r| format!(", radius: {r:.1}")).unwrap_or_default();
        return format!("RadialGradient(colors: [{}]{stops}{radius})", list.join(", "));
    }
    match crate::editor::property::widget_specs::spec_f32(p, "gradient_angle").filter(|a| *a != 0.0) {
        Some(a) => {
            let r = (a as f64).to_radians();
            let (sx, cy) = (r.sin(), r.cos());
            format!("LinearGradient(colors: [{}]{stops}, begin: AlignmentDirectional({:.2}, {:.2}), end: AlignmentDirectional({:.2}, {:.2}))", list.join(", "), -sx, -cy, sx, cy)
        }
        None => format!("LinearGradient(colors: [{}]{stops}, begin: AlignmentDirectional(0.0, -1.0), end: AlignmentDirectional(0, 1.0))", list.join(", ")),
    }
}

pub fn background_dark(p: &WidgetProps) -> Option<&str> {
    p.spec.get("bg_dark").map(|d| d.trim()).filter(|d| !d.is_empty() && !crate::render::media::is_remote(d))
}

pub fn background_cached(p: &WidgetProps) -> bool {
    let x = p.container();
    !x.background_image.is_empty() && !p.spec.get("bg_type").is_some_and(|t| t == "asset") && x.background_image.contains("://")
        && p.spec.get("bg_cached").is_some_and(|v| v == "true")
}

fn background_code(p: &WidgetProps) -> Option<String> {
    let x = p.container();
    if x.background_image.is_empty() { return None; }
    let fit = p.spec.get("bg_fit").cloned().unwrap_or_else(|| "cover".into());
    let asset = p.spec.get("bg_type").is_some_and(|t| t == "asset") || !x.background_image.contains("://");
    let dark = p.spec.get("bg_dark").map(|d| d.trim()).filter(|d| !d.is_empty() && asset && !d.contains("://"));
    let image = if asset {
        let file = |f: &str| format!("'assets/images/{}'", crate::render::media::name(f).replace('\'', ""));
        match dark {
            Some(d) => format!("Image.asset(Theme.of(context).brightness == Brightness.dark ? {} : {}).image", file(d), file(x.background_image.as_str())),
            None => format!("Image.asset({}).image", file(x.background_image.as_str())),
        }
    } else if p.spec.get("bg_cached").is_some_and(|v| v == "true") {
        format!("CachedNetworkImageProvider('{}')", x.background_image.replace('\'', "\\'"))
    } else {
        format!("Image.network('{}').image", x.background_image.replace('\'', "\\'"))
    };
    let align = crate::editor::property::widget_specs::spec_align(p, "bg_align").map(|(ax, ay)| format!(", alignment: AlignmentDirectional({ax:.1}, {ay:.1})")).unwrap_or_default();
    Some(format!("DecorationImage(fit: BoxFit.{fit}{align}, image: {image})"))
}

pub(crate) fn decoration(g: &Gen, p: &WidgetProps) -> Call {
    let x = p.container();
    let mut d = Call::new("BoxDecoration");
    if let Some(image) = background_code(p) { d = d.arg("image", image); }
    d = d.arg_if(p.circular(), "shape", || "BoxShape.circle".into());
    d = if p.gradient() {
        let listed = p.spec.contains_key("gradient_colors");
        d.arg("gradient", gradient_with(p, &|i, c| if listed { crate::export::codegen::color(c) } else if i == 0 { g.bound_color(p, "fill", p.fill()) } else { g.bound_color(p, "gradient_to", p.gradient_to()) }))
    } else {
        d.arg("color", g.bound_color(p, "fill", p.fill()))
    };
    if x.box_shadow {
        d = d.arg("boxShadow", format!("[{}]", shadow_code(p)));
    } else if p.elevation() > 0.0 || p.bindings.contains_key("elevation") {
        let elevation = p.elevation();
        d = d.arg("boxShadow", format!("[BoxShadow(blurRadius: {:.1}, color: Color(0x33000000), offset: Offset(0.0, {:.1}))]", elevation * 3.0, g.number(p, "elevation", elevation)));
    }
    let rounded = p.radius() > 0.0 || p.bindings.contains_key("radius") || p.spec.contains_key("radii") || crate::widget::RADIUS_KEYS.iter().any(|k| p.bindings.contains_key(*k));
    d = d.arg_if(!p.circular() && rounded, "borderRadius", || g.radius_code(p));
    if has_border(p) {
        let colour = g.bound_color(p, "border_color", p.border_color());
        let colour_only = colour_only_border(p);
        let side = if colour_only { format!("BorderSide(color: {colour})") } else { format!("BorderSide(color: {colour}, width: {:.1})", g.number(p, "border_width", p.border_width())) };
        d = if let Some(style) = dash_style(&x.border_style) {
            let mut parts = vec![format!("side: {side}"), format!("style: {dash_style}.{style}", dash_style = g.names.dash_style)];
            if style != "dotted" { parts.push("dashLength: 6.0".into()); }
            parts.push("dashGap: 4.0".into());
            for (name, on) in ["showTop", "showRight", "showBottom", "showLeft"].iter().zip(x.border_sides) { if !on { parts.push(format!("{name}: false")); } }
            d.arg("border", format!("{styled_border}({})", parts.join(", "), styled_border = g.names.styled_border)).import(STYLED_BORDER_IMPORT)
        } else if x.border_sides == [true; 4] && colour_only {
            d.arg("border", format!("Border.all(color: {colour})"))
        } else if x.border_sides == [true; 4] {
            d.arg("border", format!("Border.fromBorderSide({side})"))
        } else {
            let parts: Vec<String> = SIDES.iter().zip(x.border_sides).filter(|(_, on)| *on).map(|(k, _)| format!("{k}: {side}")).collect();
            d.arg("border", format!("Border({})", parts.join(", ")))
        };
    }
    d
}

pub(crate) fn constraints(g: &Gen, p: &WidgetProps) -> Option<String> {
    let limits = [("minWidth", "min_width"), ("minHeight", "min_height"), ("maxWidth", "max_width"), ("maxHeight", "max_height")];
    let parts: Vec<String> = limits.iter().filter_map(|(arg, key)| {
        let v = limit(p, key);
        let value = if let Some(var) = crate::core::bindings::dart_value(g.project, p, key) { var }
            else if v == 0.0 { return None }
            else if v.is_infinite() { "double.infinity".into() }
            else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
                format!("MediaQuery.sizeOf(context).{} * {:.2}", if key.ends_with("width") { "width" } else { "height" }, v / 100.0)
            } else { format!("{v:.1}") };
        Some(format!("{arg}: {value}"))
    }).collect();
    (!parts.is_empty()).then(|| format!("BoxConstraints({})", parts.join(", ")))
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let x = p.container();
    let mut c = Call::new(if x.implicit_animated { "AnimatedContainer" } else { "Container" });
    if x.implicit_animated {
        let ms = crate::editor::property::widget_specs::spec_f32(p, "anim_duration").unwrap_or(100.0).round() as i64;
        let curve = p.spec.get("anim_curve").map(|c| format!("Curves.{}", crate::action::curve_name(c))).unwrap_or_else(|| "Curves.easeInOut".into());
        c = c.arg("duration", format!("const Duration(milliseconds: {ms})")).arg("curve", curve);
    }
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { c = c.arg("width", w); }
    if let Some(h) = g.dimension(p, "height", p.height_mode, p.height) { c = c.arg("height", h); }
    if let Some(limits) = constraints(g, p) { c = c.arg("constraints", limits); }
    c = c.arg_if(x.clip, "clipBehavior", || "Clip.antiAlias".into());
    c = c.arg_call("decoration", decoration(g, p));
    c = c.arg_if(p.padding != [0.0; 4], "padding", || edge(&p.padding));
    c = c.arg_if(!n.children.is_empty(), "alignment", || p.align().dart());
    if let Some(child) = g.child_block(n, ind) { c = c.children(child); }
    if !x.safe_area { return c; }
    let safe = match p.spec.get("safe_edges") {
        Some(e) => {
            let on: Vec<bool> = e.split(',').map(|x| x.trim() == "1").collect();
            let at = |i: usize| on.get(i).copied().unwrap_or(true);
            Call::new("SafeArea").inline(format!("top: {}, left: {}, right: {}, bottom: {}", at(0), at(1), at(2), at(3)))
        }
        None => Call::new("SafeArea"),
    };
    safe.child_same(c)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Align9, ColorRef, Kind, Node, Project};
    use serde_json::json;

    fn agent_view(n: &Node) -> serde_json::Map<String, serde_json::Value> {
        let v = crate::ai::builder::compact_node(n);
        v["props"].as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Container).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["fillColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["fillColor"]["bindable"], json!("fill"));
        assert_eq!(props["shape"]["choices"], json!(["rectangle", "circle"]));
        assert_eq!(props["borderRadius"]["default"], json!(0.0));
        assert_eq!(props["borderSides"]["default"], json!(["top", "right", "bottom", "left"]));
        assert_eq!(props["borderStyle"]["default"], json!("solid"));
        assert_eq!(props["alignment"]["label"], json!("Child Alignment"));
        assert_eq!(props["alignment"]["default"], json!("center"));
        assert_eq!(props["minWidth"]["default"], json!(0.0));
        assert_eq!(props["clipBehavior"]["default"], json!("none"));
        assert_eq!(props["image"]["default"], serde_json::Value::Null);
        assert_eq!(props["safeAreaEdges"]["nullable"], json!(true));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Container");
        let mut boxed = Node::new(Kind::Container);
        boxed.children.push(Node::new(Kind::Text));
        let id = boxed.id;
        p.pages[0].root.children.push(boxed);
        let set = |p: &mut Project, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({
            "fillColor": "#FF5722", "borderColor": "Primary", "borderWidth": 2, "borderSides": ["top", "bottom"], "borderStyle": "dashed",
            "borderRadius": { "topLeft": 4, "topRight": 8, "bottomLeft": 12, "bottomRight": 16 }, "elevation": 3, "boxShadow": true,
            "minWidth": "50%", "maxWidth": 200, "maxHeight": 300, "clipBehavior": "antiAlias", "image": "assets/images/photo.png",
            "alignment": "bottomCenter", "animated": true, "safeArea": true, "safeAreaEdges": ["top", "right", "bottom"],
        })).unwrap();
        let stored = p.pages[0].root.find(id).unwrap().props.clone();
        assert_eq!(*stored.fill(), ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]));
        assert_eq!((stored.container().border_sides, stored.container().border_style.as_str()), ([true, false, true, false], "Dashed"));
        assert_eq!((stored.radius(), stored.spec.get("radii").map(String::as_str)), (16.0, Some("4,8,12,16")));
        assert_eq!((stored.container().min_width, stored.spec.get("min_width_unit").map(String::as_str)), (50.0, Some("%")));
        assert_eq!(stored.align(), Align9 { x: 0, y: 1 });
        assert_eq!(stored.spec.get("safe_edges").map(String::as_str), Some("1,0,1,1"));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "SafeArea(top: true, left: false, right: true, bottom: true, child:
            AnimatedContainer(
              duration: const Duration(milliseconds: 100),
              curve: Curves.easeInOut,
              width: 100.0,
              height: 100.0,
              constraints: BoxConstraints(minWidth: MediaQuery.sizeOf(context).width * 0.50, maxWidth: 200.0, maxHeight: 300.0),
              clipBehavior: Clip.antiAlias,
              decoration: BoxDecoration(
                image: DecorationImage(fit: BoxFit.cover, image: Image.asset('assets/images/photo.png').image),
                color: Color(0xFFFF5722),
                boxShadow: [BoxShadow(blurRadius: 4.0, color: Color(0x33000000), offset: Offset(0.0, 2.0))],
                borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0)),
                border: FullStyledBorder(side: BorderSide(color: context.appColors.primary, width: 2.0), style: FullDashStyle.dashed, dashLength: 6.0, dashGap: 4.0, showRight: false, showLeft: false),
              ),
              alignment: AlignmentDirectional(0.0, 1.0),
              child:
";
        assert!(code.contains(expected), "{code}");
        assert!(code.contains("import '/core/widgets/full_styled_border.dart';"), "{code}");
        assert!(crate::export::codegen::all_files(&p).iter().any(|f| f.path == "lib/core/widgets/full_styled_border.dart"));
        for (style, border) in [("dotted", "style: FullDashStyle.dotted, dashGap: 4.0, showRight"), ("dashdotted", "style: FullDashStyle.dashDotted, dashLength: 6.0, dashGap: 4.0"),
            ("solid", "border: Border(top: BorderSide(color: context.appColors.primary, width: 2.0), bottom:")] {
            set(&mut p, json!({ "borderStyle": style })).unwrap();
            let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
            assert!(code.contains(border), "{style}: {code}");
            assert_eq!(code.contains("full_styled_border.dart"), style != "solid", "{style}");
        }
        let view = agent_view(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["borderRadius"], json!({ "topLeft": 4.0, "topRight": 8.0, "bottomLeft": 12.0, "bottomRight": 16.0 }));
        assert_eq!(view["minWidth"], json!("50%"));
        assert_eq!(view["maxWidth"], json!(200.0));
        assert_eq!(view["safeAreaEdges"], json!(["top", "right", "bottom"]));
        assert!(!view.contains_key("spec") && !view.contains_key("container") && !view.contains_key("fill"), "{view:?}");
        set(&mut p, json!({ "borderRadius": 8, "minWidth": null, "maxWidth": 0, "shape": "circle", "safeAreaEdges": null, "gradient": true, "gradientTo": null })).unwrap();
        let stored = p.pages[0].root.find(id).unwrap().props.clone();
        assert_eq!((stored.radius(), stored.spec.contains_key("radii"), stored.spec.contains_key("min_width_unit"), stored.spec.contains_key("safe_edges")), (8.0, false, false, false));
        assert!(stored.circular() && stored.gradient());
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SafeArea(child:\n            AnimatedContainer(\n") && code.contains("constraints: BoxConstraints(maxHeight: 300.0),\n"), "{code}");
        assert!(code.contains("shape: BoxShape.circle,\n                gradient: LinearGradient(colors: [Color(0xFFFF5722), Colors.transparent]"), "{code}");
        let mut props = crate::core::model::WidgetProps::default();
        let max_width = super::SPEC.props.iter().find(|p| p.name == "maxWidth").unwrap();
        for value in [json!("infinity"), json!("inf%"), json!("12.5%"), json!(0.0), json!(320.0)] {
            (max_width.set)(&mut props, value.clone()).unwrap();
            assert_eq!((max_width.get)(&props), value);
        }
        (max_width.set)(&mut props, serde_json::Value::Null).unwrap();
        assert_eq!(((max_width.get)(&props), props.spec.contains_key("max_width_unit")), (json!(0.0), false));
        let e = set(&mut p, json!({ "borderSides": ["middle"] })).unwrap_err();
        assert!(e.contains("\"borderSides\" lists some of top, right, bottom, left"), "{e}");
        let e = set(&mut p, json!({ "borderRadius": { "top": 3 } })).unwrap_err();
        assert!(e.contains("\"borderRadius\" has the corners topLeft"), "{e}");
        let e = set(&mut p, json!({ "shape": "oval" })).unwrap_err();
        assert!(e.contains("\"shape\" is one of rectangle, circle"), "{e}");
    }

    #[test]
    fn a_border_colour_alone_is_a_one_pixel_border() {
        let mut p = Project::blank("Container");
        let mut boxed = Node::new(Kind::Container);
        *boxed.props.border_color_mut() = ColorRef::theme("Alternate");
        let id = boxed.id;
        p.pages[0].root.children.push(boxed);
        let props = |p: &Project| p.pages[0].root.find(id).unwrap().props.clone();
        assert_eq!((super::drawn_border_width(&props(&p)), super::has_border(&props(&p))), (Some(1.0), true));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("border: Border.all(color: context.appColors.alternate),"), "{code}");
        p.pages[0].root.find_mut(id).unwrap().props.container_mut().border_sides = [true, false, true, false];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("border: Border(top: BorderSide(color: context.appColors.alternate), bottom: BorderSide(color: context.appColors.alternate)),"), "{code}");
        *p.pages[0].root.find_mut(id).unwrap().props.border_width_mut() = 2.0;
        assert_eq!(super::drawn_border_width(&props(&p)), Some(2.0));
        let n = p.pages[0].root.find_mut(id).unwrap();
        *n.props.border_width_mut() = 0.0;
        *n.props.border_color_mut() = ColorRef::None;
        assert_eq!((super::drawn_border_width(&props(&p)), super::has_border(&props(&p))), (None, false));
        assert!(!crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("border:"));
    }
}
