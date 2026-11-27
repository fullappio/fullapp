use crate::export::codegen::{Gen, app_text_selection, focus_border_props, style};
use crate::core::dart::Call;
use crate::core::model::{Action, ColorRef, Kind, Node, TextAlignment, Trigger, WidgetProps};
use serde_json::json;
use super::text::{BOLD, COLOR, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, TEXT, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, WidgetSpec, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::RichText,
    label: "RichText",
    new: new_rich_text_props,
    children: new_rich_text_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["options", "color", "style"],
    description: "A text made of RichTextSpan children, each with its own style and On Tap actions, over the RichText's theme text style.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9ae}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_rich_text_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.style_mut() = "Body Medium".into();
}

fn new_rich_text_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
    super::rich_text::DEFAULT_SPANS.iter().map(|(t, b, i, u)| super::rich_text::span(t, *b, *i, *u)).collect()
}

pub static SPAN: WidgetSpec = WidgetSpec {
    kind: Kind::RichTextSpan,
    label: "RichTextSpan",
    new: new_rich_text_span_props,
    children: Vec::new,
    dropped: |_| {},
    code: |_, _, _| super::Code::Line("const SizedBox(),".into()),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["button"],
    description: "One span of a RichText (only as its child): a text with its theme text style, colour, size, bold, italic and underline; On Tap actions make it tappable.",
    props: &SPAN_PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e59d}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_rich_text_span_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = "Hello World ".into();
    *p.style_mut() = "Body Medium".into();
}

static PROPS: [PropSpec; 10] = [
    PropSpec { help: "the theme text style under every span; empty for Body Medium", ..THEME_STYLE },
    PropSpec { name: "fontFamily", label: "Font Family", ty: PropType::Text, optional: false,
        help: "empty keeps the theme style's (shown as the theme's Secondary Family), \"Primary Family\" or \"Secondary Family\" for the theme's, or a font's name", binding: None, fields: &["button.font_family"],
        get: |p| json!(p.button().font_family), set: |p, v| { p.button_mut().font_family = from("fontFamily", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { help: "100 to 900, 0 (shown as 400) keeps the theme style's", ..FONT_WEIGHT },
    PropSpec { help: "Font Weight 600", ..BOLD },
    PropSpec { help: "0 keeps the theme style's size", ..FONT_SIZE },
    PropSpec { help: "null keeps the theme style's (shown as Primary Text)", binding: Some("text_color"), ..COLOR },
    LINE_HEIGHT,
    LETTER_SPACING,
    TEXT_ALIGN,
    PropSpec { name: "maxLines", label: "Max Lines", ty: PropType::Integer, optional: false, help: "0 for no limit", binding: Some("max_lines"), fields: &["max_lines"],
        get: |p| json!(p.max_lines()), set: |p, v| { *p.max_lines_mut() = from("maxLines", v)?; Ok(()) }, ff: None, dart: None },
];

static SPAN_PROPS: [PropSpec; 7] = [
    PropSpec { help: "the span's text", ..TEXT },
    THEME_STYLE,
    PropSpec { label: "Color", help: "null keeps the theme style's colour", ..COLOR }.with_ff("richTextSpan.textSpan.colorValue"),
    FONT_SIZE.with_ff("richTextSpan.textSpan.fontSizeValue"),
    PropSpec { help: "FontWeight.w700", ..BOLD },
    ITALIC.with_ff("richTextSpan.textSpan.italicValue"),
    UNDERLINE.with_ff("richTextSpan.textSpan.underline"),
];

fn span_style(g: &Gen, sp: &WidgetProps) -> String {
    let mut extra = Vec::new();
    if *sp.color() != ColorRef::None || sp.bindings.contains_key("color") {
        extra.push(format!("color: {}", g.bound_color(sp, "color", sp.color())));
    }
    if sp.font_size() > 0.0 || sp.bindings.contains_key("font_size") {
        extra.push(format!("fontSize: {:.1}", g.number(sp, "font_size", sp.font_size())));
    }
    let b = sp.button();
    let theme = &g.project.theme;
    let family = match b.font_family.as_str() { "Primary Family" => theme.heading_font.as_str(), "Secondary Family" => theme.body_font.as_str(), f => f };
    if !family.is_empty() {
        extra.push(format!("fontFamily: '{}'", family.replace('\'', "")));
    }
    if sp.bold() {
        extra.push("fontWeight: FontWeight.w700".into());
    } else if b.font_weight != 0 && b.font_weight != 400 {
        extra.push(format!("fontWeight: FontWeight.w{}", b.font_weight));
    } else if sp.spec.contains_key("weight_regular") {
        extra.push("fontWeight: FontWeight.w400".into());
    }
    if b.letter_spacing != 0.0 || sp.bindings.contains_key("letter_spacing") {
        extra.push(format!("letterSpacing: {}", g.number(sp, "letter_spacing", crate::export::codegen::dart_f32(b.letter_spacing))));
    }
    if sp.italic() {
        extra.push("fontStyle: FontStyle.italic".into());
    }
    match (sp.underline(), b.strikethrough) {
        (true, true) => extra.push("decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough])".into()),
        (true, false) => extra.push("decoration: TextDecoration.underline".into()),
        (false, true) => extra.push("decoration: TextDecoration.lineThrough".into()),
        _ => {}
    }
    if b.line_height > 0.0 || sp.bindings.contains_key("line_height") {
        extra.push(format!("lineHeight: {:.2}", g.number(sp, "line_height", b.line_height)));
    }
    if extra.is_empty() { style(sp.style()) } else { format!("{}.override({})", style(sp.style()), extra.join(", ")) }
}

fn span_code(g: &mut Gen, span: &Node, ind: usize) -> Call {
    let sp = &span.props;
    let acts: Vec<Action> = span.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    if let Some(focus) = crate::editor::property::inspector::shows_focus_border(span).then(|| span.inspector.focus_border.clone()).flatten() {
        let mut indicator = Call::new(g.names.focus_indicator);
        if !acts.is_empty() {
            indicator = indicator.arg_block(g.block(ind + 2, |g, at| {
                g.line(at, "onTap: () async {");
                g.actions(at + 1, &acts);
                g.line(at, "},");
            }));
        }
        for line in focus_border_props(g.names, &focus) {
            let (name, value) = line.split_once(": ").unwrap_or((&line, ""));
            indicator = indicator.arg(name, value.strip_suffix(',').unwrap_or(value));
        }
        indicator = indicator.arg("child", format!("Text({}, style: {},)", g.bound_text(sp, "text", sp.text()), span_style(g, sp)));
        return Call::new("WidgetSpan").arg("alignment", "PlaceholderAlignment.baseline").arg("baseline", "TextBaseline.alphabetic").arg_call("child", indicator);
    }
    let mut c = Call::new("TextSpan").arg("text", g.bound_text(sp, "text", sp.text())).arg("style", span_style(g, sp));
    if !acts.is_empty() {
        c = c.arg("mouseCursor", "SystemMouseCursors.click");
        c = c.arg_block(g.block(ind + 1, |g, at| {
            g.line(at, "recognizer: TapGestureRecognizer()..onTap = () async {");
            g.actions(at + 1, &acts);
            g.line(at, "},");
        }));
    }
    c
}

fn rich_style(g: &Gen, p: &WidgetProps) -> String {
    let b = p.button();
    let mut extra: Vec<String> = vec![];
    if *p.color() != ColorRef::None || p.bindings.contains_key("text_color") {
        extra.push(format!("color: {}", g.bound_color(p, "text_color", p.color())));
    }
    if p.font_size() > 0.0 || p.bindings.contains_key("font_size") {
        extra.push(format!("fontSize: {:.1}", g.number(p, "font_size", p.font_size())));
    }
    if p.bold() {
        extra.push("fontWeight: FontWeight.w600".into());
    } else if b.font_weight != 400 && b.font_weight != 0 {
        extra.push(format!("fontWeight: FontWeight.w{}", b.font_weight));
    }
    let theme = &g.project.theme;
    let family = match b.font_family.as_str() { "Primary Family" => theme.heading_font.as_str(), "Secondary Family" => theme.body_font.as_str(), f => f };
    if !family.is_empty() {
        extra.push(format!("fontFamily: '{}'", family.replace('\'', "")));
    }
    if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") {
        extra.push(format!("letterSpacing: {}", g.number(p, "letter_spacing", crate::export::codegen::dart_f32(b.letter_spacing))));
    }
    if b.line_height > 0.0 || p.bindings.contains_key("line_height") {
        extra.push(format!("lineHeight: {:.2}", g.number(p, "line_height", b.line_height)));
    }
    let base = style(if p.style().is_empty() { "Body Medium" } else { p.style() });
    if extra.is_empty() { base } else { format!("{base}.override({})", extra.join(", ")) }
}

pub const GESTURES_IMPORT: &str = "package:flutter/gestures.dart";

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let selectable = app_text_selection(g.project);
    let at = if selectable { ind + 1 } else { ind };
    let spans: Vec<Call> = n.children.iter().filter(|c| c.kind == Kind::RichTextSpan).map(|s| span_code(g, s, at + 3)).collect();
    let mut rich = Call::new("RichText").arg("textScaler", "MediaQuery.of(context).textScaler");
    if selectable {
        rich = rich.arg("selectionRegistrar", "selectionRegistrar")
            .arg("selectionColor", "DefaultSelectionStyle.of(context).selectionColor ?? DefaultSelectionStyle.defaultColor");
    }
    rich = rich.arg_call("text", Call::new("TextSpan").arg_list("children", spans).arg("style", rich_style(g, p)))
        .arg_if(p.text_align() != TextAlignment::Start, "textAlign", || format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" }))
        .arg_if(p.max_lines() > 0 || p.bindings.contains_key("max_lines"), "maxLines", || g.integer(p, "max_lines", p.max_lines()));
    if !selectable {
        return rich;
    }
    let body = g.block(at, |g, at| {
        g.line(at, "final selectionRegistrar = SelectionContainer.maybeOf(context);");
        g.call(&rich.statement("final richText = "), at);
        g.line(at, "if (selectionRegistrar == null) {");
        g.line(at + 1, "return richText;");
        g.line(at, "}");
        let region = Call::new("MouseRegion").arg("cursor", "DefaultSelectionStyle.of(context).mouseCursor ?? SystemMouseCursors.text").arg("child", "richText");
        g.call(&region.statement("return "), at);
    });
    Call::new("Builder").function("builder: (context)", body)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Action, ColorRef, Kind, Node, Project, TextAlignment};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::RichText).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["themeStyle"]["default"], json!("Body Medium"));
        assert_eq!(props["textAlign"]["choices"], json!(["start", "center", "end", "justify"]));
        assert_eq!(props["color"]["bindable"], json!("text_color"));
        assert_eq!(props["maxLines"]["bindable"], json!("max_lines"));
        assert_eq!(props["fontFamily"]["default"], json!(""));
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::RichTextSpan).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPAN.props.len());
        assert_eq!(props["text"]["default"], json!("Hello World "));
        assert_eq!(props["text"]["bindable"], json!("text"));
        assert_eq!(props["color"]["label"], json!("Color"));
        assert_eq!(props["color"]["default"], serde_json::Value::Null);
        assert_eq!(props["fontSize"]["bindable"], json!("font_size"));
        assert_eq!(props["bold"]["default"], json!(false));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Rich");
        let mut rich = Node::new(Kind::RichText);
        rich.children.truncate(2);
        let (id, first, second) = (rich.id, rich.children[0].id, rich.children[1].id);
        rich.children[1] = rich.children[1].clone().on_tap(Action::NavigateBack);
        p.pages[0].root.children.push(rich);
        let set = |p: &mut Project, widget_id: u64, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id, props });
        set(&mut p, id, json!({ "themeStyle": "Title Large", "textAlign": "center", "maxLines": 3, "fontSize": 20, "color": "Primary", "fontFamily": "Inter" })).unwrap();
        set(&mut p, first, json!({ "text": "Hi ", "themeStyle": "Body Large", "color": "#FF5722", "fontSize": 18, "italic": true, "underline": true })).unwrap();
        set(&mut p, second, json!({ "text": "there", "bold": false, "color": "Secondary" })).unwrap();
        let rich = p.pages[0].root.find(id).unwrap();
        assert_eq!((rich.props.style().as_str(), rich.props.text_align(), rich.props.max_lines(), rich.props.button().font_family.as_str()), ("Title Large", TextAlignment::Center, 3, "Inter"));
        assert_eq!(*rich.children[0].props.color(), ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            RichText(
              textScaler: MediaQuery.of(context).textScaler,
              text: TextSpan(
                children: [
                  TextSpan(
                    text: 'Hi ',
                    style: context.appTextStyles.bodyLarge.override(color: Color(0xFFFF5722), fontSize: 18.0, fontStyle: FontStyle.italic, decoration: TextDecoration.underline),
                  ),
                  TextSpan(
                    text: 'there',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondary),
                    mouseCursor: SystemMouseCursors.click,
                    recognizer: TapGestureRecognizer()..onTap = () async {
                      context.safePop();
                    },
                  ),
                ],
                style: context.appTextStyles.titleLarge.override(color: context.appColors.primary, fontSize: 20.0, fontFamily: 'Inter'),
              ),
              textAlign: TextAlign.center,
              maxLines: 3,
            ),
";
        assert!(code.contains(expected), "{code}");
        assert!(code.contains("import 'package:flutter/gestures.dart';"));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((view["props"]["themeStyle"].clone(), view["props"]["textAlign"].clone(), view["props"]["color"].clone()), (json!("Title Large"), json!("center"), json!("Primary")));
        assert_eq!(view["children"][0]["props"]["color"], json!("#FF5722"));
        assert_eq!(view["children"][0]["props"]["fontSize"], json!(18.0));
        assert_eq!(view["children"][0]["props"]["text"], json!("Hi "));
        for props in [&view["props"], &view["children"][0]["props"]] {
            let o = props.as_object().unwrap();
            assert!(!o.contains_key("style") && !o.contains_key("font_size") && !o.contains_key("button"), "{props}");
        }
        let e = set(&mut p, id, json!({ "textAlign": "middle" })).unwrap_err();
        assert!(e.contains("\"textAlign\" is one of start, center, end, justify"), "{e}");
        let e = set(&mut p, first, json!({ "fontSize": "big" })).unwrap_err();
        assert!(e.contains("\"fontSize\" can't be \"big\""), "{e}");
    }

    #[test]
    fn the_rich_text_style_is_exported() {
        let mut p = Project::blank("Rich");
        p.app_state.push(crate::core::model::Variable::new("size", crate::core::model::VarType::Double, "20"));
        p.app_state.push(crate::core::model::Variable::new("lines", crate::core::model::VarType::Integer, "2"));
        let mut rich = Node::new(Kind::RichText);
        *rich.props.style_mut() = String::new();
        *rich.props.color_mut() = ColorRef::theme("Primary");
        rich.props.button_mut().font_family = "Primary Family".into();
        rich.props.button_mut().font_weight = 300;
        rich.props.button_mut().line_height = 1.5;
        rich.props.button_mut().letter_spacing = 0.5;
        for (key, name, ty) in [("font_size", "size", "Double"), ("max_lines", "lines", "Integer")] {
            rich.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        p.pages[0].root.children.push(rich);
        let heading = p.theme.heading_font.clone();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let style = format!("style: context.appTextStyles.bodyMedium.override(color: context.appColors.primary, fontSize: (size).toDouble(), fontWeight: FontWeight.w300, fontFamily: '{heading}', letterSpacing: 0.5, lineHeight: 1.50),");
        assert!(code.contains(&style), "{code}");
        assert!(code.contains("maxLines: (lines).toInt(),"), "{code}");
    }
}

pub const DEFAULT_SPANS: [(&str, bool, bool, bool); 7] = [
    ("RichText allows for various styles and features to be customized within one set of text, such as ", false, false, false),
    ("bold", true, false, false),
    (", ", false, false, false),
    ("italics", false, true, false),
    (", and ", false, false, false),
    ("underline", false, false, true),
    (", unlike plain text.", false, false, false),
];

pub fn span(text: &str, bold: bool, italic: bool, underline: bool) -> Node {
    Node::new(Kind::RichTextSpan).with(|p| {
        *p.text_mut() = text.into();
        *p.bold_mut() = bold;
        *p.italic_mut() = italic;
        *p.underline_mut() = underline;
    })
}

pub fn upgrade_spans(project: &mut crate::core::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::RichText && n.children.is_empty() && !n.props.options().is_empty() {
            let accent = n.props.color().clone();
            let style = n.props.style().clone();
            n.children = std::mem::take(n.props.options_mut())
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let mut span = span(t, i % 2 == 1, false, false);
                    *span.props.style_mut() = style.clone();
                    if i % 2 == 1 {
                        *span.props.color_mut() = accent.clone();
                    }
                    span
                })
                .collect();
            *n.props.color_mut() = ColorRef::None;
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}
