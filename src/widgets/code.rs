//! Code helpers shared by several widgets' `code()`: their Text styles and looks, icons, corner radii, and the values
//! of their spec rows (crate::widget_specs) or the variables set on them.

use crate::codegen::*;
use crate::model::*;

/// A TextLook's style expression alone (chip labels).
pub(crate) fn text_look_style(look: &crate::model::TextLook) -> String {
    let full = text_look_widget("''", look);
    let inner = &full["Text('', style: ".len()..full.len() - 1];
    // Drop the Text's own arguments that follow the style.
    let mut depth = 0i32;
    for (i, c) in inner.char_indices() {
        match c { '(' => depth += 1, ')' => depth -= 1, ',' if depth == 0 => return inner[..i].to_string(), _ => {} }
    }
    inner.to_string()
}

/// A Text with a full TextLook (the list tiles' Title and Subtitle).
fn text_look_widget(text: &str, look: &crate::model::TextLook) -> String {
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

/// Whether a Text under `root` has one of these settings.
pub fn uses_text(root: &Node, test: impl Fn(&WidgetProps) -> bool) -> bool {
    root.any(&|n| n.kind == Kind::Text && test(&n.props))
}

/// Whether any page or component has a Text with one of these settings.
pub fn project_uses_text(project: &Project, test: impl Fn(&WidgetProps) -> bool) -> bool {
    // The app bars' titles are Texts too (crate::app_bar_title): among the pages' slots.
    project.roots().into_iter().any(|root| uses_text(root, &test))
}

impl Gen<'_> {
    /// An icon's IconData: its binding when that gives one, else the icon set. An icon passed to a
    /// component by name (an imported widget-property parameter, typed String) can't become
    /// IconData in Dart, so the generated widget keeps the icon set on it.
    pub(crate) fn icon_code(&self, p: &WidgetProps) -> String {
        self.bound_icon(p, "icon", p.icon())
    }

    /// The IconData of the icon `name` or of the variable on `key`, as `icon_code` (an icon from a String variable
    /// keeps `name`).
    pub(crate) fn bound_icon(&self, p: &WidgetProps, key: &str, name: &str) -> String {
        if let Some(b) = p.bindings.get(key).filter(|b| b.ty == Some(VarType::String)) {
            return self.passed_icon(p, key, b, name).unwrap_or_else(|| icon(name));
        }
        crate::bindings::dart_value(self.project, p, key).unwrap_or_else(|| icon(name))
    }

    /// An icon a component's String parameter names (an imported widget-property parameter): the icons the project's
    /// instances pass to it, in a table by name, the widget's own icon for any other. The app drew the widget's own
    /// icon for all of them (VocoStar's ButtonSettings rows: a gear for Create Account, Language, Terms of use…),
    /// where the canvas and FlutterFlow show each row's.
    fn passed_icon(&self, p: &WidgetProps, key: &str, b: &crate::bindings::Binding, name: &str) -> Option<String> {
        if b.source != crate::bindings::Source::ComponentParameter { return None; }
        let mut names: Vec<String> = vec![];
        let roots = self.project.roots().into_iter();
        for root in roots {
            root.walk(&mut |n| {
                if n.kind != Kind::ComponentRef || b.page.is_some_and(|c| n.props.component() != c) { return; }
                let value = match n.inspector.component_arguments.get(&b.name) {
                    Some(input) if input.variable.is_none() => Some(input.value.clone()),
                    Some(_) => None,
                    None => n.props.custom_args().get(&b.name).cloned(),
                };
                if let Some(v) = value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty() && crate::icon_picker::known(v)) {
                    if !names.contains(&v) { names.push(v); }
                }
            });
        }
        if names.is_empty() { return None; }
        let entries: Vec<String> = names.iter().map(|n| format!("{}: {}", state_literal(VarType::String, n), icon(n))).collect();
        let value = crate::bindings::dart_value(self.project, p, key)?;
        Some(format!("(<String, IconData>{{{}}}[{value}] ?? {})", entries.join(", "), icon(name)))
    }

    /// A widget's Border Radius: each corner (spec "radii", or a corner set from a variable) as
    /// BorderRadius.only, else BorderRadius.circular of the radius or its variable (Container, Card).
    pub(crate) fn radius_code(&self, p: &WidgetProps) -> String {
        let corners: Option<Vec<f32>> = p.spec.get("radii").map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect()).filter(|v: &Vec<f32>| v.len() == 4);
        let corner_bound = crate::widgets::RADIUS_KEYS.iter().any(|k| p.bindings.contains_key(*k));
        if corners.is_some() || corner_bound {
            let v = corners.unwrap_or_else(|| vec![p.radius(); 4]);
            let names = ["topLeft", "topRight", "bottomLeft", "bottomRight"];
            let parts: Vec<String> = (0..4).map(|i| format!("{}: Radius.circular({:.1})", names[i], self.number(p, crate::widgets::RADIUS_KEYS[i], v[i]))).collect();
            format!("BorderRadius.only({})", parts.join(", "))
        } else {
            format!("BorderRadius.circular({:.1})", self.number(p, "radius", p.radius()))
        }
    }

    /// A list tile's Title / Subtitle with the variables set on its Font Size, Text Color, Line
    /// Height and Letter Spacing.
    pub(crate) fn bound_look(&self, p: &WidgetProps, text: &str, look: &crate::model::TextLook, text_key: &str) -> String {
        let keys = crate::right::look_keys(text_key);
        let names = ["fontSize", "color", "lineHeight", "letterSpacing"];
        let values = keys.map(|k| crate::bindings::dart_value(self.project, p, k));
        let extra: Vec<String> = values.iter().zip(names).filter_map(|(v, n)| v.as_ref().map(|v| format!("{n}: {v}"))).collect();
        // A bound value replaces the style's own (Dart refuses the same argument twice).
        let mut look = look.clone();
        if values[0].is_some() { look.size = 0.0; }
        if values[1].is_some() { look.color = ColorRef::None; }
        if values[2].is_some() { look.line_height = 0.0; }
        if values[3].is_some() { look.letter_spacing = 0.0; }
        let look = &look;
        let base = text_look_widget(text, look);
        if extra.is_empty() { return base; }
        // Bound values join the style's override (or start one).
        let style = style(&look.style);
        if let Some(at) = base.find(&format!("{style}.override(")) {
            let open = at + style.len() + ".override(".len();
            format!("{}{}, {}", &base[..open], extra.join(", "), &base[open..])
        } else {
            base.replacen(&style, &format!("{style}.override({})", extra.join(", ")), 1)
        }
    }

    /// A generated list's items expression and item variable name.
    /// A spec colour (widget_specs.rs) as Dart, or None while Unset.
    pub(crate) fn spec_color(&self, p: &WidgetProps, kind: Kind, key: &str) -> Option<String> {
        // A colour row set from a variable (its ⚙ in the panel) exports the variable.
        if let Some(v) = crate::bindings::dart_value(self.project, p, key) { return Some(v); }
        let c = crate::widget_specs::color(p, kind, key);
        (c != ColorRef::None).then(|| color(&c))
    }

    /// A switch row of a widget's table, or the variable set on it.
    pub(crate) fn spec_on(&self, p: &WidgetProps, kind: Kind, key: &str) -> String {
        crate::bindings::dart_value(self.project, p, key).unwrap_or_else(|| crate::widget_specs::on(p, kind, key).to_string())
    }

    /// A text row of a widget's table as a Dart string, or the variable set on it.
    pub(crate) fn spec_text(&self, p: &WidgetProps, kind: Kind, key: &str) -> String {
        crate::bindings::dart_value(self.project, p, key).unwrap_or_else(|| dart_str(&crate::widget_specs::text(p, kind, key)))
    }

    /// A short custom style (Theme Text Style, Font Size, Text Color) kept under `prefix` in the spec.
    pub(crate) fn spec_style(&self, p: &WidgetProps, kind: Kind, prefix: &str) -> String {
        use crate::widget_specs as ws;
        let mut extra = vec![];
        // Font Size, or the variable set on it (its ⚙).
        let size_key = format!("{prefix}.size");
        if p.bindings.contains_key(&size_key) { extra.push(format!("fontSize: {}", self.number(p, &size_key, 0.0))); }
        else if let Some(size) = ws::opt(p, kind, &size_key) { extra.push(format!("fontSize: {size:.1}")); }
        if let Some(c) = self.spec_color(p, kind, &format!("{prefix}.color")) { extra.push(format!("color: {c}")); }
        let base = style(&ws::text(p, kind, &format!("{prefix}.style")));
        if extra.is_empty() { base } else { format!("{base}.override({})", extra.join(", ")) }
    }

    /// A text style with the Text block's settings (colour, size, weight, family, styling, letter
    /// spacing, line height, shadows) over a theme style, as the Text arm writes it.
    pub(crate) fn text_style_code(&self, p: &WidgetProps, base: &str) -> String {
        let mut extra = String::new();
        if *p.color() != ColorRef::None || p.bindings.contains_key("color") { extra.push_str(&format!("color: {}, ", self.bound_color(p, "color", p.color()))); }
        if p.font_size() > 0.0 || p.bindings.contains_key("font_size") { extra.push_str(&format!("fontSize: {:.1}, ", self.number(p, "font_size", p.font_size()))); }
        let b = p.button();
        if p.bold() { extra.push_str("fontWeight: FontWeight.w600, "); } else if b.font_weight != 400 && b.font_weight != 0 { extra.push_str(&format!("fontWeight: FontWeight.w{}, ", b.font_weight)); }
        if !b.font_family.is_empty() { extra.push_str(&format!("fontFamily: '{}', ", b.font_family.replace('\'', ""))); }
        if p.italic() { extra.push_str("fontStyle: FontStyle.italic, "); }
        match (p.underline(), b.strikethrough) {
            (true, true) => extra.push_str("decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), "),
            (true, false) => extra.push_str("decoration: TextDecoration.underline, "),
            (false, true) => extra.push_str("decoration: TextDecoration.lineThrough, "),
            _ => {}
        }
        if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") { extra.push_str(&format!("letterSpacing: {}, ", self.number(p, "letter_spacing", dart_f32(b.letter_spacing)))); }
        if b.line_height > 0.0 || p.bindings.contains_key("line_height") { extra.push_str(&format!("lineHeight: {:.2}, ", self.number(p, "line_height", b.line_height))); }
        if !b.text_shadows.is_empty() {
            let shadows: Vec<String> = b.text_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
            extra.push_str(&format!("shadows: [{}], ", shadows.join(", ")));
        }
        if extra.is_empty() { style(base) } else { format!("{}.override({})", style(base), extra.trim_end_matches(", ")) }
    }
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
