use crate::core::model::{ColorRef, Kind, WidgetProps};

#[derive(Clone, Copy, Debug)]
pub enum F {
    Head,
    Switch(bool),
    Num(f32),
    Opt,
    Int(i64),
    Dec(&'static str),
    Text(&'static str),
    Long(&'static str),
    Choice(&'static [&'static str], &'static str),
    Seg(&'static [(char, &'static str)], &'static str),
    Color(&'static str),
    Style(&'static str),
    Icon(&'static str),
    Pad(f32, f32, f32, f32),
    Size,
    TextBlock,
    MainText,
    Note,
    Path(&'static str),
    Fit(&'static str),
    Check(bool),
    RiveArtboard(&'static str),
    RiveAnimations(&'static str),
    Shadows,
}

#[derive(Clone, Copy, Debug)]
pub struct R {
    pub label: &'static str,
    pub key: &'static str,
    pub f: F,
    pub half: bool,
    pub cols: u8,
    pub when: &'static str,
}

pub(crate) const fn r(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: false, cols: 1, when: "" } }
pub(crate) const fn h(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: true, cols: 2, when: "" } }
pub(crate) const fn head(label: &'static str) -> R { R { label, key: "", f: F::Head, half: false, cols: 1, when: "" } }
pub(crate) const fn head_var(label: &'static str, key: &'static str) -> R { R { label, key, f: F::Head, half: false, cols: 1, when: "" } }
impl R {
    pub(crate) const fn when(self, when: &'static str) -> R { R { when, ..self } }
}

pub const MAIN6: &[(char, &str)] = &[('\u{e274}', "Start"), ('\u{e272}', "Center"), ('\u{e273}', "End"),
    ('\u{e03c}', "Space Evenly"), ('\u{e275}', "Space Around"), ('\u{e276}', "Space Between")];
pub(crate) const CURVES: &[&str] = &["Unset", "Linear", "Ease", "Ease In", "Ease Out", "Ease In Out", "Fast Out Slow In", "Bounce In", "Bounce Out", "Elastic In", "Elastic Out"];
pub const FIT_ICONS: &[(char, &str)] = &[('\u{e121}', "Fill"), ('\u{e167}', "Contain"), ('\u{e257}', "Cover"), ('\u{e1c6}', "Fit Width"),
    ('\u{e1c7}', "Fit Height"), ('\u{e1b2}', "None"), ('\u{e220}', "Scale Down")];
pub(crate) const SOURCE: &[&str] = &["Network", "Asset"];

pub fn rows(kind: Kind) -> &'static [R] {
    crate::widget::spec(kind).map_or(&[], |s| s.rows)
}

pub fn title(kind: Kind) -> Option<&'static str> {
    crate::widget::spec(kind).and_then(|s| s.title)
}

fn row(kind: Kind, key: &str) -> Option<&'static R> {
    rows(kind).iter().find(|r| r.key == key && !matches!(r.f, F::Head))
}

pub fn plain_half(kind: Kind, key: &str) -> bool { crate::widget::spec(kind).is_some_and(|s| s.plain_half.contains(&key)) }
pub fn variable_switch(kind: Kind, label: &str) -> bool { crate::widget::spec(kind).is_some_and(|s| s.bound_switches.contains(&label)) }

pub fn bindable(kind: Kind, row: &R) -> bool {
    !row.key.is_empty() && row.cols != 4 && !plain_half(kind, row.key) && !crate::widget::chart::is_data_source(kind, row.key) && match row.f {
        F::Head => true,
        F::Num(_) | F::Int(_) | F::Dec(_) | F::Opt | F::Color(_) | F::Text(_) | F::Long(_) | F::Path(_) => true,
        F::Icon(_) => !row.label.is_empty(),
        F::Switch(_) | F::Check(_) => variable_switch(kind, row.label),
        _ => false,
    }
}

pub fn raw(p: &WidgetProps, kind: Kind, key: &str) -> String {
    if let Some(v) = p.spec.get(key) { return v.clone(); }
    if kind == Kind::Chart && key == "type" && !p.hint().is_empty() {
        return if matches!(p.hint().as_str(), "Bar" | "Pie") { p.hint().clone() } else { "Line".into() };
    }
    let key = key.split_once('@').map(|(base, _)| base).unwrap_or(key);
    match row(kind, key).map(|r| r.f) {
        Some(F::Switch(v)) | Some(F::Check(v)) => v.to_string(),
        Some(F::Num(v)) => v.to_string(),
        Some(F::Int(v)) => v.to_string(),
        Some(F::Dec(v)) => v.to_string(),
        Some(F::Path(v)) | Some(F::Fit(v)) | Some(F::RiveArtboard(v)) | Some(F::RiveAnimations(v)) => v.to_string(),
        Some(F::Text(v)) | Some(F::Long(v)) | Some(F::Choice(_, v)) | Some(F::Seg(_, v)) | Some(F::Color(v)) | Some(F::Style(v)) | Some(F::Icon(v)) => v.to_string(),
        Some(F::Pad(a, b, c, d)) => format!("{a},{b},{c},{d}"),
        _ => String::new(),
    }
}

pub fn on(p: &WidgetProps, kind: Kind, key: &str) -> bool { raw(p, kind, key) == "true" }
pub fn num(p: &WidgetProps, kind: Kind, key: &str) -> f32 { raw(p, kind, key).trim().parse().unwrap_or(0.0) }
pub fn dim(p: &WidgetProps, kind: Kind, key: &str) -> String {
    let v = num(p, kind, key);
    let axis = if key.starts_with('w') { "width" } else { "height" };
    if v.is_infinite() { "double.infinity".into() }
    else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).{axis} * {:.2}", v / 100.0) }
    else { format!("{v:.1}") }
}
pub fn bound_dim(project: &crate::core::model::Project, p: &WidgetProps, kind: Kind, key: &str) -> Option<String> {
    if let Some(v) = crate::core::bindings::dart_value(project, p, key) { return Some(format!("({v}).toDouble()")); }
    if raw(p, kind, key).trim().is_empty() { return None; }
    Some(dim(p, kind, key))
}
pub fn opt(p: &WidgetProps, kind: Kind, key: &str) -> Option<f32> { raw(p, kind, key).trim().parse().ok().filter(|v: &f32| v.is_finite()) }
pub fn text(p: &WidgetProps, kind: Kind, key: &str) -> String { raw(p, kind, key) }
pub fn pad(p: &WidgetProps, kind: Kind, key: &str) -> [f32; 4] {
    let v: Vec<f32> = raw(p, kind, key).split(',').map(|s| s.trim().parse().unwrap_or(0.0)).collect();
    [v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(0.0), v.get(3).copied().unwrap_or(0.0)]
}
pub fn color(p: &WidgetProps, kind: Kind, key: &str) -> ColorRef { decode_color(&raw(p, kind, key)) }

pub fn decode_color(s: &str) -> ColorRef {
    let s = s.trim();
    if s.is_empty() { return ColorRef::None; }
    if let Some(hex) = s.strip_prefix('#') {
        let n = |i: usize| u8::from_str_radix(hex.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255);
        return ColorRef::Custom([n(0), n(2), n(4), if hex.len() >= 8 { n(6) } else { 255 }]);
    }
    ColorRef::theme(s)
}

pub fn encode_color(c: &ColorRef) -> String {
    match c {
        ColorRef::None => String::new(),
        ColorRef::Theme(n) => n.clone(),
        ColorRef::Custom(v) => format!("#{:02x}{:02x}{:02x}{:02x}", v[0], v[1], v[2], v[3]),
    }
}

pub fn visible(p: &WidgetProps, kind: Kind, row: &R) -> bool {
    if row.when.is_empty() { return true; }
    row.when.split('&').all(|condition| {
        if let Some((key, value)) = condition.split_once("!=") { return raw(p, kind, key) != value; }
        match condition.split_once('=') {
            Some((key, value)) => raw(p, kind, key) == value,
            None => on(p, kind, condition),
        }
    })
}

pub fn tip(kind: Kind, key: &str) -> Option<&'static str> {
    match (kind, key) {
        (Kind::GoogleMap, "marker_type") => Some("Set whether to populate these markers from Firestore Document(s), LatLng(s), or Data Type(s). Documents and data types must include a LatLng field."),
        (Kind::GoogleMap, "marker_color") => Some("NOTE: Marker color does not work in Flutter web, but will render correctly on mobile."),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Node;

    #[test]
    fn defaults_come_from_the_captures_and_values_round_trip() {
        let mut node = Node::new(Kind::PinCode);
        assert_eq!(text(&node.props, Kind::PinCode, "animation"), "Slide");
        assert!(on(&node.props, Kind::PinCode, "autofocus"));
        assert_eq!(num(&node.props, Kind::PinCode, "field_h"), 44.0);
        assert_eq!(color(&node.props, Kind::PinCode, "selected"), ColorRef::theme("Primary"));
        assert_eq!(opt(&node.props, Kind::PinCode, "error_w"), None);
        node.props.spec.insert("error_w".into(), "3".into());
        assert_eq!(opt(&node.props, Kind::PinCode, "error_w"), Some(3.0));
        assert_eq!(decode_color(&encode_color(&ColorRef::Custom([1, 2, 3, 0]))), ColorRef::Custom([1, 2, 3, 0]));
        assert!(!visible(&node.props, Kind::Transform, &crate::widget::transform::ROWS[2]));
        for kind in [Kind::PinCode, Kind::CheckboxGroup, Kind::Calendar, Kind::Chart, Kind::GoogleMap, Kind::TextField, Kind::RadioButton] {
            let keys: Vec<_> = rows(kind).iter().filter(|r| !r.key.is_empty()).map(|r| r.key).collect();
            let unique: std::collections::HashSet<_> = keys.iter().collect();
            assert_eq!(keys.len(), unique.len(), "{kind:?}");
        }
    }
}

pub struct StyleKeys { pub size: &'static str, pub color: &'static str, pub line_height: &'static str, pub letter_spacing: &'static str }
pub const OWN: StyleKeys = StyleKeys { size: "font_size", color: "color", line_height: "line_height", letter_spacing: "letter_spacing" };
pub fn prefixed(prefix: &str) -> StyleKeys {
    macro_rules! k { ($p:literal) => { StyleKeys { size: concat!($p, ".size"), color: concat!($p, ".color"), line_height: concat!($p, ".line_height"), letter_spacing: concat!($p, ".letter_spacing") } }; }
    match prefix {
        "label" => k!("label"), "hint" => k!("hint"), "error" => k!("error"), "selected" => k!("selected"), "unselected" => k!("unselected"),
        "checked" => k!("checked"), "unchecked" => k!("unchecked"), "title" => k!("title"), "subtitle" => k!("subtitle"), "option" => k!("option"),
        "substring" => k!("substring"),
        _ => k!("text"),
    }
}
pub fn style_color(style: &str) -> ColorRef { crate::core::model::ColorRef::theme(if style.starts_with("Label") { "Secondary Text" } else { "Primary Text" }) }
pub fn spec_style(p: &WidgetProps, kind: Kind, prefix: &str) -> WidgetProps {
    use crate::editor::property::widget_specs as ws;
    let k = |s: &str| format!("{prefix}.{s}");
    let get = |s: &str| p.spec.get(&k(s)).cloned().unwrap_or_default();
    let mut s = WidgetProps::default();
    *s.style_mut() = ws::text(p, kind, &k("style"));
    *s.font_size_mut() = ws::opt(p, kind, &k("size")).unwrap_or(0.0);
    *s.color_mut() = ws::color(p, kind, &k("color"));
    let b = s.button_mut();
    b.font_family = get("family");
    b.font_weight = get("weight").parse().unwrap_or(0);
    b.strikethrough = get("strike") == "true";
    b.line_height = get("line_height").parse().unwrap_or(0.0);
    b.letter_spacing = get("letter_spacing").parse().unwrap_or(0.0);
    if let Ok(list) = serde_json::from_str::<Vec<(f32, f32, f32, String)>>(&get("shadows")) {
        for (x, y, blur, c) in list { b.text_shadows.push([x, y, blur]); b.text_shadow_colors.push(ws::decode_color(&c)); }
    }
    *s.italic_mut() = get("italic") == "true";
    *s.underline_mut() = get("underline") == "true";
    *s.text_overflow_mut() = crate::core::model::TextOverflowMode::ALL.iter().copied().find(|m| m.label() == get("overflow"));
    let keys = prefixed(prefix);
    for (from, to) in [(keys.size, "font_size"), (keys.color, "color"), (keys.line_height, "line_height"), (keys.letter_spacing, "letter_spacing")] {
        if let Some(b) = p.bindings.get(from) { s.bindings.insert(to.into(), b.clone()); }
    }
    s
}

pub fn spec_f32(p: &WidgetProps, key: &str) -> Option<f32> {
    p.spec.get(key).and_then(|v| v.trim().parse::<f32>().ok())
}
pub fn set_spec_f32(p: &mut WidgetProps, key: &str, v: Option<f32>) {
    match v {
        Some(v) => { p.spec.insert(key.into(), crate::export::codegen::dart_f32(v)); }
        None => { p.spec.remove(key); }
    }
}
pub fn spec_color(p: &WidgetProps, key: &str, default: ColorRef) -> ColorRef {
    match p.spec.get(key) {
        Some(s) if s.is_empty() => ColorRef::None,
        Some(s) => crate::widget::color_from(key, serde_json::json!(s)).unwrap_or(default),
        None => default,
    }
}
pub fn set_spec_color(p: &mut WidgetProps, key: &str, c: &ColorRef) {
    let v = match crate::widget::color_value(c) { serde_json::Value::String(s) => s, _ => String::new() };
    p.spec.insert(key.into(), v);
}
pub fn spec_align(p: &WidgetProps, key: &str) -> Option<(f32, f32)> {
    p.spec.get(key).and_then(|v| v.split_once(',')).and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)))
}
pub fn set_spec_align(p: &mut WidgetProps, key: &str, v: Option<(f32, f32)>) {
    match v {
        Some((x, y)) => { p.spec.insert(key.into(), format!("{x},{y}")); }
        None => { p.spec.remove(key); }
    }
}
pub fn gradient_colors(p: &WidgetProps) -> Vec<ColorRef> {
    match p.spec.get("gradient_colors") {
        Some(list) => list.split(';').map(|c| if c.is_empty() { ColorRef::None } else { crate::widget::color_from("gradient", serde_json::json!(c)).unwrap_or(ColorRef::None) }).collect(),
        None => vec![p.fill().clone(), p.gradient_to().clone()],
    }
}
pub fn set_gradient_colors(p: &mut WidgetProps, colors: &[ColorRef]) {
    let list: Vec<String> = colors.iter().map(|c| match crate::widget::color_value(c) { serde_json::Value::String(s) => s, _ => String::new() }).collect();
    p.spec.insert("gradient_colors".into(), list.join(";"));
}
pub fn gradient_stops(p: &WidgetProps, n: usize) -> Vec<Option<f32>> {
    let set: Vec<Option<f32>> = p.spec.get("gradient_stops").map(|s| s.split(',').map(|v| v.trim().parse().ok()).collect()).unwrap_or_default();
    (0..n).map(|i| set.get(i).copied().flatten()).collect()
}
