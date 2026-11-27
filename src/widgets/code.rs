use crate::codegen::*;
use crate::model::*;

pub(crate) fn text_look_style(look: &crate::model::TextLook) -> String {
    let full = text_look_widget("''", look);
    let inner = &full["Text('', style: ".len()..full.len() - 1];
    let mut depth = 0i32;
    for (i, c) in inner.char_indices() {
        match c { '(' => depth += 1, ')' => depth -= 1, ',' if depth == 0 => return inner[..i].to_string(), _ => {} }
    }
    inner.to_string()
}

pub(crate) fn text_look_widget(text: &str, look: &crate::model::TextLook) -> String {
    let mut extra = String::new();
    if look.color != ColorRef::None { extra.push_str(&format!("color: {}, ", color(&look.color))); }
    if look.size > 0.0 { extra.push_str(&format!("fontSize: {:.1}, ", look.size)); }
    if look.weight != 0 { extra.push_str(&format!("fontWeight: FontWeight.w{}, ", look.weight)); }
    if !look.family.is_empty() && !matches!(look.family.as_str(), "Primary Family" | "Secondary Family") { extra.push_str(&format!("fontFamily: '{}', ", look.family.replace('\'', ""))); }
    if look.italic { extra.push_str("fontStyle: FontStyle.italic, "); }
    match (look.underline, look.strike) {
        (true, true) => extra.push_str("decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), "),
        (true, false) => extra.push_str("decoration: TextDecoration.underline, "),
        (false, true) => extra.push_str("decoration: TextDecoration.lineThrough, "),
        _ => {}
    }
    if look.letter_spacing != 0.0 { extra.push_str(&format!("letterSpacing: {:.1}, ", look.letter_spacing)); }
    if look.line_height > 0.0 { extra.push_str(&format!("lineHeight: {:.2}, ", look.line_height)); }
    if !look.shadows.is_empty() {
        let shadows: Vec<String> = look.shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
        extra.push_str(&format!("shadows: [{}], ", shadows.join(", ")));
    }
    let style = if extra.is_empty() { style(&look.style) } else { format!("{}.override({})", style(&look.style), extra.trim_end_matches(", ")) };
    let mut rest = String::new();
    match look.align {
        TextAlignment::Center => rest.push_str(", textAlign: TextAlign.center"),
        TextAlignment::End => rest.push_str(", textAlign: TextAlign.end"),
        TextAlignment::Justify => rest.push_str(", textAlign: TextAlign.justify"),
        TextAlignment::Start => {}
    }
    if let Some(mode) = look.overflow { rest.push_str(&format!(", overflow: {}", mode.dart())); }
    format!("Text({text}, style: {style}{rest})")
}

pub fn uses_text(root: &Node, test: impl Fn(&WidgetProps) -> bool) -> bool {
    root.any(&|n| n.kind == Kind::Text && test(&n.props))
}

pub fn project_uses_text(project: &Project, test: impl Fn(&WidgetProps) -> bool) -> bool {
    project.roots().into_iter().any(|root| uses_text(root, &test))
}

pub fn decimal(v: f64) -> String { crate::shaders::dart_double(v) }

pub fn corners(p: &WidgetProps, kind: Kind, key: &str) -> [Option<f32>; 4] {
    if let Some(v) = p.spec.get("radii") {
        let v: Vec<Option<f32>> = v.split(',').map(|s| s.trim().parse().ok()).collect();
        if v.len() == 4 { return [v[0], v[1], v[2], v[3]]; }
    }
    let all = crate::widget_specs::opt(p, kind, key);
    [all; 4]
}

pub fn radius_dart(g: &crate::codegen::Gen, p: &WidgetProps, kind: Kind, key: &str, all: &str) -> String {
    let keys = crate::widgets::RADIUS_KEYS;
    if p.spec.contains_key("radii") || keys.iter().any(|k| p.bindings.contains_key(*k)) {
        let c = corners(p, kind, key);
        let v = |i: usize| match crate::bindings::dart_value(g.project, p, keys[i]) {
            Some(var) => format!("({var}).toDouble()"),
            None => decimal(c[i].unwrap_or(0.0) as f64),
        };
        return format!("BorderRadius.only(topLeft: Radius.circular({}), topRight: Radius.circular({}), bottomLeft: Radius.circular({}), bottomRight: Radius.circular({}))", v(0), v(1), v(2), v(3));
    }
    format!("BorderRadius.circular({all})")
}

pub fn dart_type(label: &str) -> &'static str {
    match label {
        "Integer" => "int",
        "Double" => "double",
        "Boolean" => "bool",
        "String" | "ImagePath" | "VideoPath" | "AudioPath" => "String",
        "Color" => "Color",
        "DateTime" => "DateTime",
        _ => "Object",
    }
}
