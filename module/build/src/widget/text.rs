use crate::export::codegen::{Gen, color, style};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Node, Project, TextAlignment, TextOverflowMode, WidgetProps};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from};

pub(super) const ALIGNS: &[&str] = &["start", "center", "end", "justify"];

pub(super) fn align_overflow(p: &WidgetProps) -> Vec<(&'static str, String)> {
    let mut args = vec![];
    if p.text_align() != TextAlignment::Start {
        args.push(("textAlign", format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" })));
    }
    if let Some(mode) = p.text_overflow() { args.push(("overflow", mode.dart().to_string())); }
    args
}

pub(super) fn align_overflow_tail(p: &WidgetProps) -> String {
    align_overflow(p).into_iter().map(|(name, value)| format!(", {name}: {value}")).collect()
}

pub(super) const OVERFLOWS: &[&str] = &["clip", "ellipsis", "fade", "visible"];

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: crate::core::model::Kind::Text,
    label: "Text",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A text, styled from a theme text style. Becomes Text, AutoSizeText (autoSize) or GradientText (gradient).",
    props: &PROPS,
    rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e935}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::text::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = "Hello World".into();
    *p.color_mut() = ColorRef::theme("Primary Text");
}

pub(super) const TEXT: PropSpec = PropSpec { name: "text", label: "Text", ty: PropType::Text, optional: false, help: "", binding: Some("text"), fields: &["text"],
    get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("text", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const THEME_STYLE: PropSpec = PropSpec { name: "themeStyle", label: "Theme Text Style", ty: PropType::Text, optional: false, help: "a theme text style: Display Large, Headline Medium, Title Small, Body Medium, Label Small…", binding: None, fields: &["style"],
    get: |p| json!(p.style()), set: |p, v| { *p.style_mut() = from("themeStyle", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const COLOR: PropSpec = PropSpec { name: "color", label: "Text Color", ty: PropType::Color, optional: true, help: "", binding: Some("color"), fields: &["color"],
    get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("color", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const FONT_SIZE: PropSpec = PropSpec { name: "fontSize", label: "Font Size", ty: PropType::Number, optional: false, help: "0 keeps the theme style's size", binding: Some("font_size"), fields: &["font_size"],
    get: |p| json!(p.font_size()), set: |p, v| { *p.font_size_mut() = from("fontSize", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const FONT_WEIGHT: PropSpec = PropSpec { name: "fontWeight", label: "Font Weight", ty: PropType::Integer, optional: false, help: "100 to 900; 400 keeps the theme style's weight", binding: None, fields: &["button.font_weight"],
    get: |p| json!(p.button().font_weight), set: |p, v| { p.button_mut().font_weight = from("fontWeight", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const BOLD: PropSpec = PropSpec { name: "bold", label: "Bold", ty: PropType::Bool, optional: false, help: "the same as fontWeight 600 (kept from imported projects)", binding: None, fields: &["bold"],
    get: |p| json!(p.bold()), set: |p, v| { *p.bold_mut() = from("bold", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const FONT_FAMILY: PropSpec = PropSpec { name: "fontFamily", label: "Font Family", ty: PropType::Text, optional: false, help: "empty keeps the theme's family", binding: None, fields: &["button.font_family"],
    get: |p| json!(p.button().font_family), set: |p, v| { p.button_mut().font_family = from("fontFamily", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const ITALIC: PropSpec = PropSpec { name: "italic", label: "Italic", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["italic"],
    get: |p| json!(p.italic()), set: |p, v| { *p.italic_mut() = from("italic", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const UNDERLINE: PropSpec = PropSpec { name: "underline", label: "Underline", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["underline"],
    get: |p| json!(p.underline()), set: |p, v| { *p.underline_mut() = from("underline", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const LINE_THROUGH: PropSpec = PropSpec { name: "lineThrough", label: "Strikethrough", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["button.strikethrough"],
    get: |p| json!(p.button().strikethrough), set: |p, v| { p.button_mut().strikethrough = from("lineThrough", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const LETTER_SPACING: PropSpec = PropSpec { name: "letterSpacing", label: "Letter Spacing", ty: PropType::Number, optional: false, help: "", binding: Some("letter_spacing"), fields: &["button.letter_spacing"],
    get: |p| json!(p.button().letter_spacing), set: |p, v| { p.button_mut().letter_spacing = from("letterSpacing", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const LINE_HEIGHT: PropSpec = PropSpec { name: "lineHeight", label: "Line Height", ty: PropType::Number, optional: false, help: "a multiple of the font size; 0 keeps the theme's", binding: Some("line_height"), fields: &["button.line_height"],
    get: |p| json!(p.button().line_height), set: |p, v| { p.button_mut().line_height = from("lineHeight", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const TEXT_ALIGN: PropSpec = PropSpec { name: "textAlign", label: "Text Align", ty: PropType::Choice(ALIGNS), optional: false, help: "", binding: None, fields: &["text_align"],
    get: |p| json!(ALIGNS[p.text_align() as usize]),
    set: |p, v| {
        let s: String = from("textAlign", v)?;
        *p.text_align_mut() = match s.as_str() { "start" => TextAlignment::Start, "center" => TextAlignment::Center, "end" => TextAlignment::End, "justify" => TextAlignment::Justify,
            _ => return Err(format!("\"textAlign\" is one of {}", ALIGNS.join(", "))) };
        Ok(())
    }, ff: None, dart: None };

pub(super) const OVERFLOW: PropSpec = PropSpec { name: "overflow", label: "Text Overflow Replacement", ty: PropType::Choice(OVERFLOWS), optional: true, help: "", binding: None, fields: &["text_overflow"],
    get: |p| p.text_overflow().map(|m| json!(OVERFLOWS[m as usize])).unwrap_or(serde_json::Value::Null),
    set: |p, v| {
        if v.is_null() { *p.text_overflow_mut() = None; return Ok(()); }
        let s: String = from("overflow", v)?;
        *p.text_overflow_mut() = Some(match s.as_str() { "clip" => TextOverflowMode::Clip, "ellipsis" => TextOverflowMode::Ellipsis, "fade" => TextOverflowMode::Fade, "visible" => TextOverflowMode::Visible,
            _ => return Err(format!("\"overflow\" is one of {} or null", OVERFLOWS.join(", "))) });
        Ok(())
    }, ff: None, dart: None };

pub(super) const SHADOWS: PropSpec = PropSpec { name: "shadows", label: "Shadows", ty: PropType::Object, optional: false, help: "a list of [x, y, blur]", binding: None, fields: &["button.text_shadows"],
    get: |p| json!(p.button().text_shadows), set: |p, v| { p.button_mut().text_shadows = from("shadows", v)?; Ok(()) }, ff: None, dart: None };

static PROPS: [PropSpec; 21] = [
    TEXT,
    THEME_STYLE,
    COLOR,
    FONT_SIZE.with_ff("text.fontSizeValue"),
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC.with_ff("text.italicValue"),
    UNDERLINE.with_ff("text.underline"),
    LINE_THROUGH.with_ff("text.strikethrough"),
    LETTER_SPACING,
    LINE_HEIGHT,
    TEXT_ALIGN,
    PropSpec { name: "maxLines", label: "Max Lines", ty: PropType::Integer, optional: false, help: "0 for no limit; not with a gradient", binding: Some("max_lines"), fields: &["max_lines"],
        get: |p| json!(p.max_lines()), set: |p, v| { *p.max_lines_mut() = from("maxLines", v)?; Ok(()) }, ff: Some("text.maxLinesValue"), dart: None },
    OVERFLOW,
    SHADOWS,
    PropSpec { name: "autoSize", label: "Auto Size", ty: PropType::Bool, optional: false, help: "shrink the text to fit (AutoSizeText); not with a gradient", binding: None, fields: &["auto_size"],
        get: |p| json!(p.auto_size()), set: |p, v| { *p.auto_size_mut() = from("autoSize", v)?; Ok(()) }, ff: Some("text.autoSize"), dart: None },
    PropSpec { name: "minFontSize", label: "Min Font Size", ty: PropType::Number, optional: true, help: "with autoSize", binding: None, fields: &["min_font_size"],
        get: |p| json!(p.min_font_size()), set: |p, v| { *p.min_font_size_mut() = from("minFontSize", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "selectable", label: "Selectable", ty: PropType::Bool, optional: false, help: "the person can select the text; no actions then", binding: None, fields: &["selectable"],
        get: |p| json!(p.selectable()), set: |p, v| { *p.selectable_mut() = from("selectable", v)?; Ok(()) }, ff: Some("text.selectable"), dart: None },
    PropSpec { name: "textGradient", label: "Gradient", ty: PropType::Object, optional: true, help: "{\"colors\": [colour, …], \"direction\": \"Ltr\"|\"Rtl\"|\"Ttb\"|\"Btt\", \"radial\": bool, \"radius\": number}; turns autoSize off", binding: None, fields: &["text_gradient", "auto_size"],
        get: |p| p.text_gradient().as_ref().map(|g| json!({ "colors": g.colors.iter().map(color_value).collect::<Vec<_>>(), "direction": g.direction, "radial": g.radial, "radius": g.radius })).unwrap_or(serde_json::Value::Null),
        set: |p, v| {
            let serde_json::Value::Object(mut o) = v else { crate::core::model::set_text_gradient(p, false); return Ok(()) };
            let colors = match o.remove("colors") {
                Some(serde_json::Value::Array(a)) => a.into_iter().map(|c| color_from("textGradient.colors", c)).collect::<Result<Vec<_>, _>>()?,
                _ => crate::core::model::TextGradient::default().colors,
            };
            let mut g: crate::core::model::TextGradient = from("textGradient", serde_json::Value::Object(o))?;
            g.colors = colors;
            crate::core::model::set_text_gradient(p, true);
            *p.text_gradient_mut() = Some(g);
            Ok(())
        }, ff: None, dart: None },
    PropSpec { name: "animation", label: "Animate Changes", ty: PropType::Object, optional: true, help: "{\"duration_ms\": number, \"curve\": a curve name or null}; not with a gradient or autoSize", binding: None, fields: &["text_animation"],
        get: |p| json!(p.text_animation()), set: |p, v| { *p.text_animation_mut() = from("animation", v)?; Ok(()) }, ff: None, dart: None },
];

fn rules(_: &Project, n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    if n.props.selectable() && n.flows.iter().any(|f| !f.actions.is_empty()) {
        v.push((2, "Text widget cannot have actions when selectable.".into()));
    }
    v
}

pub const AUTO_SIZE_IMPORT: &str = "package:auto_size_text/auto_size_text.dart";

pub const GRADIENT_IMPORT: &str = "package:simple_gradient_text/simple_gradient_text.dart";

pub fn packages(p: &crate::core::model::Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if crate::widget::code::project_uses_text(p, |t| t.auto_size() && t.text_gradient().is_none()) { v.push(("auto_size_text", "3.0.0", "Text Auto Size")); }
    if crate::widget::code::project_uses_text(p, |t| t.text_gradient().is_some()) { v.push(("simple_gradient_text", "^1.3.0", "Text Gradient")); }
    v
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    if p.selectable() && !crate::export::codegen::app_text_selection(g.project) {
        let mut plain = n.clone();
        *plain.props.selectable_mut() = false;
        return Call::new("SelectionArea").child_inline(code(g, &plain));
    }
    if let Some(animation) = p.text_animation().as_ref().filter(|_| p.text_gradient().is_none() && !p.auto_size()) {
        let mut plain = n.clone();
        *plain.props.text_animation_mut() = None;
        let mut text = code(g, &plain);
        let mut animated = Call::new("AnimatedDefaultTextStyle");
        if let Some(style) = text.take_arg("style") {
            animated = animated.arg("style", style);
        }
        animated = animated.arg("duration", format!("Duration(milliseconds: {})", animation.duration_ms.round() as i64));
        if let Some(curve) = &animation.curve {
            animated = animated.arg("curve", format!("Curves.{}", crate::action::curve_name(curve)));
        }
        return animated.child_line(text);
    }
    let name = if p.text_gradient().is_some() { "GradientText" } else if p.auto_size() { "AutoSizeText" } else { "Text" };
    let mut c = Call::new(name).inline(g.bound_text(p, "text", p.text()));
    if p.text_gradient().is_some() {
        c = c.import(GRADIENT_IMPORT);
    } else if p.auto_size() {
        c = c.import(AUTO_SIZE_IMPORT);
    }
    c = c.arg_if(p.text_align() != TextAlignment::Start, "textAlign", || {
        format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" })
    });
    c = c.arg_if((p.max_lines() > 0 || p.bindings.contains_key("max_lines")) && p.text_gradient().is_none(), "maxLines", || g.integer(p, "max_lines", p.max_lines() as i32));
    if let Some(mode) = p.text_overflow() {
        c = c.arg("overflow", mode.dart());
    }
    if let Some(min) = p.min_font_size().filter(|_| p.auto_size() && p.text_gradient().is_none()) {
        c = c.arg("minFontSize", format!("{min:.1}"));
    }
    if let Some(gradient) = p.text_gradient() {
        c = c.arg("colors", format!("[{}]", gradient.colors.iter().map(|c| color(c)).collect::<Vec<_>>().join(",")));
        c = c.arg_if(!gradient.radial, "gradientDirection", || gradient.direction.dart().to_string());
        c = c.arg("gradientType", if gradient.radial { "GradientType.radial" } else { "GradientType.linear" });
        c = c.arg_if(gradient.radial, "radius", || crate::render::shaders::dart_double(gradient.radius as f64));
    }
    c.arg("style", text_style(g, n))
}

pub(crate) fn text_style(g: &Gen, n: &Node) -> String {
    let p = &n.props;
    let b = p.button();
    let mut extra: Vec<String> = vec![];
    if *p.color() != ColorRef::None || p.bindings.contains_key("color") {
        extra.push(format!("color: {}", g.bound_color(p, "color", p.color())));
    }
    if p.font_size() > 0.0 || p.bindings.contains_key("font_size") {
        extra.push(format!("fontSize: {:.1}", g.number(p, "font_size", p.font_size())));
    }
    if p.bold() {
        extra.push("fontWeight: FontWeight.w600".into());
    } else if b.font_weight != 400 && b.font_weight != 0 {
        extra.push(format!("fontWeight: FontWeight.w{}", b.font_weight));
    } else if p.spec.contains_key("weight_regular") {
        extra.push("fontWeight: FontWeight.w400".into());
    }
    if !b.font_family.is_empty() {
        extra.push(format!("fontFamily: '{}'", b.font_family.replace('\'', "")));
    }
    if p.italic() {
        extra.push("fontStyle: FontStyle.italic".into());
    }
    match (p.underline(), b.strikethrough) {
        (true, true) => extra.push("decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough])".into()),
        (true, false) => extra.push("decoration: TextDecoration.underline".into()),
        (false, true) => extra.push("decoration: TextDecoration.lineThrough".into()),
        _ => {}
    }
    if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") {
        extra.push(format!("letterSpacing: {}", g.number(p, "letter_spacing", crate::export::codegen::dart_f32(b.letter_spacing))));
    }
    if b.line_height > 0.0 || p.bindings.contains_key("line_height") {
        extra.push(format!("lineHeight: {:.2}", g.number(p, "line_height", b.line_height)));
    }
    if !b.text_shadows.is_empty() {
        let shadows: Vec<String> = b.text_shadows.iter().enumerate().map(|(i, s)| {
            let c = b.text_shadow_colors.get(i).filter(|c| **c != ColorRef::None).map(color).unwrap_or_else(|| "Color(0x40000000)".into());
            format!("Shadow(color: {c}, offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])
        }).collect();
        extra.push(format!("shadows: [{}]", shadows.join(", ")));
    }
    if extra.is_empty() { style(p.style()) } else { format!("{}.override({})", style(p.style()), extra.join(", ")) }
}

pub const ADVANCED: &[super::Field] = &[super::Field::new("overflow", "Text Overflow", crate::core::model::VarType::String, "clip", &["clip", "ellipsis", "fade", "visible"], "TextOverflow")];

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};

    fn page_code(text: Node) -> String {
        let mut p = Project::blank("Wrappers");
        p.pages[0].root.children.push(text);
        crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    #[test]
    fn selectable_and_animated_texts_get_their_padding_once() {
        let mut selectable = Node::new(Kind::Text);
        *selectable.props.selectable_mut() = true;
        selectable.props.padding = [8.0; 4];
        let code = page_code(selectable);
        assert_eq!(code.matches("Padding(padding: EdgeInsets.all(8.0)").count(), 1, "{code}");
        assert!(code.contains("SelectionArea(child:"), "{code}");

        let mut animated = Node::new(Kind::Text);
        *animated.props.text_animation_mut() = Some(Default::default());
        animated.props.padding = [4.0; 4];
        let code = page_code(animated);
        assert_eq!(code.matches("Padding(padding: EdgeInsets.all(4.0)").count(), 1, "{code}");
        assert!(code.contains("AnimatedDefaultTextStyle("), "{code}");
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Text).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["textAlign"]["choices"], serde_json::json!(["start", "center", "end", "justify"]));
        assert_eq!(props["text"]["default"], serde_json::json!("Hello World"));
    }
}
