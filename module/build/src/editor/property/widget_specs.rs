//! Settings of the specialised widgets, as the live captures of the test page "My App ›
//! ModulesTest" show them (evidence/original-screens20261113/right/<widget>/, read with
//! page-view-deep20261113/ocr_sections.py: labels in order, the values shown by default, switch
//! states). Each row is drawn by right.rs (`spec_ui`) and its value kept in `WidgetProps::spec` as text;
//! the export reads the values back with the accessors below. Defaults are the captures' unless a
//! row says it is estimated.

use crate::core::model::{ColorRef, Kind, WidgetProps};

/// What a row edits.
#[derive(Clone, Copy, Debug)]
pub enum F {
    /// A bold sub-title.
    Head,
    Switch(bool),
    /// A number always shown ("0.0" too).
    Num(f32),
    /// A number left empty while unset.
    Opt,
    /// A whole number (durations in ms, counts).
    Int(i64),
    /// A decimal kept as written (map coordinates).
    Dec(&'static str),
    Text(&'static str),
    Long(&'static str),
    /// Options, then the default.
    Choice(&'static [&'static str], &'static str),
    /// A segmented control (glyph, label), then the default label.
    Seg(&'static [(char, &'static str)], &'static str),
    /// A theme colour name, "#rrggbbaa", or "" (Unset).
    Color(&'static str),
    /// A theme text style name.
    Style(&'static str),
    /// A Material icon name.
    Icon(&'static str),
    /// Four values: start, top, end, bottom.
    Pad(f32, f32, f32, f32),
    /// Width and height (size modes) of the widget itself.
    Size,
    /// The widget's shared text block, under this heading ("" for none).
    TextBlock,
    /// The widget's main text (`WidgetProps::text`) in a one-line field.
    MainText,
    /// Muted help text.
    Note,
    /// A path or URL in a field that wraps onto more lines (right/strips/videoplayer, lottieanimation).
    Path(&'static str),
    /// Box Fit as the original's seven icons (FIT_ICONS), then the default.
    Fit(&'static str),
    /// A checkbox under its label (Auto Animate: right/strips/lottieanimation, riveanimation).
    Check(bool),
    /// The artboards of the Rive file at "path" (crate::render::rive::file), then the default.
    RiveArtboard(&'static str),
    /// The chosen artboard's animations as checkboxes (comma separated), then "Preview Animations".
    RiveAnimations(&'static str),
    /// Text shadows ("x,y,blur;..."): bold "Shadows", each shadow, "+ Add Shadow"
    /// (right/live/chart-xaxis-open).
    Shadows,
}

#[derive(Clone, Copy, Debug)]
pub struct R {
    pub label: &'static str,
    pub key: &'static str,
    pub f: F,
    /// Two half rows side by side.
    pub half: bool,
    /// Cells per line for side-by-side rows: 2 (half) or 4 (quarter, the chart's Axis Bounds).
    pub cols: u8,
    /// Shown only when this key is on ("key") or has this value ("key=value").
    pub when: &'static str,
}

pub(crate) const fn r(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: false, cols: 1, when: "" } }
pub(crate) const fn h(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: true, cols: 2, when: "" } }
pub(crate) const fn head(label: &'static str) -> R { R { label, key: "", f: F::Head, half: false, cols: 1, when: "" } }
/// A head whose title carries ⚙ for `key` ("Icon ⚙").
pub(crate) const fn head_var(label: &'static str, key: &'static str) -> R { R { label, key, f: F::Head, half: false, cols: 1, when: "" } }
impl R {
    pub(crate) const fn when(self, when: &'static str) -> R { R { when, ..self } }
}

/// Lucide glyphs of the six main-axis alignments (lucide_icons_flutter codepoints.json).
pub const MAIN6: &[(char, &str)] = &[('\u{e274}', "Start"), ('\u{e272}', "Center"), ('\u{e273}', "End"),
    ('\u{e03c}', "Space Evenly"), ('\u{e275}', "Space Around"), ('\u{e276}', "Space Between")];
pub(crate) const CURVES: &[&str] = &["Unset", "Linear", "Ease", "Ease In", "Ease Out", "Ease In Out", "Fast Out Slow In", "Bounce In", "Bounce Out", "Elastic In", "Elastic Out"];
/// Box Fit in the original's order and icons (lucide_icons_flutter codepoints.json: move e121,
/// square e167, scan e257, move-horizontal e1c6, move-vertical e1c7, x e1b2, shrink e220), as
/// the Image panel (right/strips/riveanimation zoomed: four-way arrows, four inward arrows).
pub const FIT_ICONS: &[(char, &str)] = &[('\u{e121}', "Fill"), ('\u{e167}', "Contain"), ('\u{e257}', "Cover"), ('\u{e1c6}', "Fit Width"),
    ('\u{e1c7}', "Fit Height"), ('\u{e1b2}', "None"), ('\u{e220}', "Scale Down")];
pub(crate) const SOURCE: &[&str] = &["Network", "Asset"];

/// The rows of a widget kind (empty for widgets drawn by their own code): the registry's (`WidgetSpec::rows`).
pub fn rows(kind: Kind) -> &'static [R] {
    crate::widget::spec(kind).map_or(&[], |s| s.rows)
}

/// The section title of a spec-drawn widget (captures), when it differs from "<Kind> Properties" (`WidgetSpec::title`).
pub fn title(kind: Kind) -> Option<&'static str> {
    crate::widget::spec(kind).and_then(|s| s.title)
}

fn row(kind: Kind, key: &str) -> Option<&'static R> {
    // A head_var carries the key for its ⚙ only; the default is on the row under it.
    rows(kind).iter().find(|r| r.key == key && !matches!(r.f, F::Head))
}

pub fn plain_half(kind: Kind, key: &str) -> bool { crate::widget::spec(kind).is_some_and(|s| s.plain_half.contains(&key)) }
pub fn variable_switch(kind: Kind, label: &str) -> bool { crate::widget::spec(kind).is_some_and(|s| s.bound_switches.contains(&label)) }

/// Whether a row carries the ⚙ that binds its key to a variable: numbers, colours, texts and icons, and the switches
/// the original marks (`variable_switch`); not the chart's Axis Bounds (quarter rows), the half-wide optional numbers
/// (`plain_half`) nor the chart's Data Source, whose variables are in its own list. A head with a key carries the ⚙ of
/// the icon under it.
pub fn bindable(kind: Kind, row: &R) -> bool {
    !row.key.is_empty() && row.cols != 4 && !plain_half(kind, row.key) && !crate::widget::chart::is_data_source(kind, row.key) && match row.f {
        F::Head => true,
        F::Num(_) | F::Int(_) | F::Dec(_) | F::Opt | F::Color(_) | F::Text(_) | F::Long(_) | F::Path(_) => true,
        // An icon without a label sits under a head that carries its ⚙.
        F::Icon(_) => !row.label.is_empty(),
        F::Switch(_) | F::Check(_) => variable_switch(kind, row.label),
        _ => false,
    }
}

pub fn raw(p: &WidgetProps, kind: Kind, key: &str) -> String {
    if let Some(v) = p.spec.get(key) { return v.clone(); }
    // An old chart keeps its type in the stored hint (Bar, Pie; another one is a line) until Chart Type is chosen.
    if kind == Kind::Chart && key == "type" && !p.hint().is_empty() {
        return if matches!(p.hint().as_str(), "Bar" | "Pie") { p.hint().clone() } else { "Line".into() };
    }
    // A chart's extra series ("values@1"...) default to the first series' rows.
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
/// A width or height as Dart: double.infinity for ∞, a share of the screen in % mode, else the number.
pub fn dim(p: &WidgetProps, kind: Kind, key: &str) -> String {
    let v = num(p, kind, key);
    let axis = if key.starts_with('w') { "width" } else { "height" };
    if v.is_infinite() { "double.infinity".into() }
    else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).{axis} * {:.2}", v / 100.0) }
    else { format!("{v:.1}") }
}
/// `dim` with the variable on the row's ⚙ (a double), or None while the field is emptied (the argument is left out,
/// as FlutterFlow leaves out a size it isn't given).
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

/// Whether a row shows, given its `when`: "key" (on), "key=value", "key!=value", several joined
/// by "&" (all of them).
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

/// A row label's hover text in the original.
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
        // Every key is unique within its widget, so a value never answers two rows.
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
