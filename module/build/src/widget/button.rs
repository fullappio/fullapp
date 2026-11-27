use crate::export::codegen::{Gen, color, edge, style};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node, Trigger};
use serde_json::json;
use super::container::BORDER_RADIUS;
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Button,
    label: "Button",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["spec.outer_padding"],
    description: "A button with a text and an optional icon, exported as Flutter's ElevatedButton (ElevatedButton.icon) in a SizedBox of its size, its look in ElevatedButton.styleFrom («button» when its loading spinner can show); its On Tap actions run on onPressed.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e962}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = "Button".into();
    *p.fill_mut() = ColorRef::theme("Primary");
    *p.color_mut() = ColorRef::Custom([255, 255, 255, 255]);
    *p.radius_mut() = 8.0;
    p.width_mode = SizeMode::Auto;
    p.height_mode = SizeMode::Fixed;
    p.height = 40.0;
    p.padding = [16.0, 0.0, 16.0, 0.0];
    *p.style_mut() = "Title Small".into();
    *p.elevation_mut() = 0.0;
    *p.icon_mut() = String::new();
}

const ICON_ALIGNMENTS: &[&str] = &["start", "end"];

macro_rules! state_color {
    ($name:literal, $label:literal, $help:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &[concat!("button.", stringify!($field))],
            get: |p| color_value(&p.button().$field), set: |p, v| { p.button_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

static PROPS: [PropSpec; 35] = [
    TEXT,
    PropSpec { help: "a theme text style (Title Small on a new button)", ..THEME_STYLE },
    PropSpec { help: "the text's colour (textStyle); the button's colour is fillColor", ..COLOR }.with_ff("button.text.colorValue").with_dart("color|foregroundColor|textColor"),
    FONT_SIZE.with_ff("button.text.fontSizeValue"),
    PropSpec { help: "100 to 900; 400 keeps the theme style's weight (or bold's)", ..FONT_WEIGHT },
    PropSpec { help: "the same as fontWeight 600 while fontWeight keeps the theme style's (a theme widget style sets it)", ..BOLD },
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    SHADOWS,
    PropSpec { help: "the button's text (its Text's overflow)", ..OVERFLOW },
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: "a Material icon name, \"fa:<name>\" for Font Awesome, or empty for no icon", binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "iconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("iconSize", v)?; Ok(()) }, ff: Some("button.iconValue.inputValue.sizeValue"), dart: None },
    PropSpec { name: "iconColor", label: "Icon Color", ty: PropType::Color, optional: true, help: "null keeps the text's colour", binding: Some("icon_color"), fields: &["button.icon_color"],
        get: |p| color_value(&p.button().icon_color), set: |p, v| { p.button_mut().icon_color = color_from("iconColor", v)?; Ok(()) }, ff: Some("button.iconValue.inputValue.colorValue"), dart: None },
    PropSpec { name: "iconAlignment", label: "Icon Position", ty: PropType::Choice(ICON_ALIGNMENTS), optional: false, help: "the icon before the text (start, Leading) or after it (end, Trailing)", binding: None, fields: &["button.icon_trailing"],
        get: |p| json!(ICON_ALIGNMENTS[usize::from(p.button().icon_trailing)]),
        set: |p, v| {
            let s: String = from("iconAlignment", v)?;
            p.button_mut().icon_trailing = match s.as_str() { "start" => false, "end" => true, _ => return Err(format!("\"iconAlignment\" is one of {}", ICON_ALIGNMENTS.join(", "))) };
            Ok(())
        }, ff: None, dart: None },
    PropSpec { name: "iconPadding", label: "Icon Padding", ty: PropType::Object, optional: false, help: "around the icon: [start, top, end, bottom]", binding: None, fields: &["button.icon_padding"],
        get: |p| json!(p.button().icon_padding), set: |p, v| { p.button_mut().icon_padding = from("iconPadding", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "the button's colour (styleFrom's backgroundColor)", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) }, ff: Some("button.fillColorValue"), dart: Some("backgroundColor") },
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) }, ff: Some("button.elevationValue"), dart: None },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "the borderSide's colour", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) }, ff: Some("button.borderColorValue"), dart: None },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "the borderSide's width; 0 for no border", binding: Some("border_width"), fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) }, ff: Some("button.borderWidthValue"), dart: None },
    BORDER_RADIUS,
    PropSpec { name: "buttonPadding", label: "Button Padding", ty: PropType::Object, optional: false, help: "the padding around the text inside the button (styleFrom's padding): [start, top, end, bottom]", binding: None, fields: &["padding"],
        get: |p| json!(p.padding), set: |p, v| { p.padding = from("buttonPadding", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "showLoadingIndicator", label: "Show Loading Indicator", ty: PropType::Bool, optional: false, help: "a spinner while the actions run", binding: Some("show_loading"), fields: &["button.show_loading"],
        get: |p| json!(p.button().show_loading), set: |p, v| { p.button_mut().show_loading = from("showLoadingIndicator", v)?; Ok(()) }, ff: Some("button.showLoadingIndicatorValue"), dart: None },
    PropSpec { name: "disableOptions", label: "Button Disable Options", ty: PropType::Bool, optional: false, help: "the button is disabled (no onPressed, its disabled colours) while the condition bound to \"disabled\" holds", binding: Some("disabled"), fields: &["button.disable_options"],
        get: |p| json!(p.button().disable_options), set: |p, v| { p.button_mut().disable_options = from("disableOptions", v)?; Ok(()) }, ff: None, dart: None },
    state_color!("disabledColor", "Disabled Color", "with disableOptions", disabled_color).with_ff("button.disabledColorValue"),
    state_color!("disabledTextColor", "Text/Icon Color", "with disableOptions: the text's and icon's", disabled_text_color).with_ff("button.disabledTextColorValue"),
    PropSpec { name: "disablePreview", label: "Preview in UI Builder", ty: PropType::Bool, optional: false, help: "the canvas shows the button disabled (not exported)", binding: None, fields: &["button.disable_preview"],
        get: |p| json!(p.button().disable_preview), set: |p, v| { p.button_mut().disable_preview = from("disablePreview", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "hoverStyle", label: "Button Hover Style", ty: PropType::Bool, optional: false, help: "use the hover colours and elevation under the pointer", binding: None, fields: &["button.hover_style"],
        get: |p| json!(p.button().hover_style), set: |p, v| { p.button_mut().hover_style = from("hoverStyle", v)?; Ok(()) }, ff: Some("button.hasHoverStyle"), dart: None },
    state_color!("hoverColor", "Fill Color", "with hoverStyle", hover_color).with_ff("button.hoverColorValue"),
    state_color!("hoverBorderColor", "Border Color", "with hoverStyle: the hoverBorderSide's colour (1 wide)", hover_border_color).with_ff("button.hoverBorderColorValue"),
    state_color!("hoverTextColor", "Text/Icon Color", "with hoverStyle: the text's and icon's", hover_text_color).with_ff("button.hoverTextColorValue"),
    PropSpec { name: "hoverElevation", label: "Elevation", ty: PropType::Number, optional: true, help: "with hoverStyle", binding: None, fields: &["button.hover_elevation"],
        get: |p| json!(p.button().hover_elevation), set: |p, v| { p.button_mut().hover_elevation = from("hoverElevation", v)?; Ok(()) }, ff: Some("button.hoverElevationValue"), dart: None },
];

pub(crate) fn weight(bold: bool, font_weight: u16) -> Option<u16> {
    match font_weight {
        0 | 400 => bold.then_some(600),
        w => Some(w),
    }
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    standard_code(g, n, ind)
}

fn standard_code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let b = p.button();
    let acts: Vec<crate::core::model::Action> = n.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    let condition = if b.disable_options { crate::core::bindings::dart_value(g.project, p, "disabled") } else { None };
    let on_pressed = g.block(ind + 1, |g, at| {
        match &condition {
            Some(c) => g.line(at, &format!("onPressed: ({c}) ? null : () async {{")),
            None => g.line(at, "onPressed: () async {"),
        }
        g.actions(at + 1, &acts);
        g.line(at, "},");
    });
    let waits = on_pressed.iter().any(|(_, line)| line.contains("await "));
    let loading = match crate::core::bindings::dart_value(g.project, p, "show_loading") {
        Some(v) => Some(Some(v)),
        None if b.show_loading && waits => Some(None),
        None => None,
    };
    let text_color = g.bound_color(p, "color", p.color());
    let mut label = Call::new("Text").one_line().inline(g.bound_text(p, "text", p.text())).arg("style", text_style(g, n));
    if let Some(m) = p.text_overflow() { label = label.arg("overflow", m.dart()); }
    let icon = (!p.icon().is_empty()).then(|| {
        let mut icon = Call::new("Icon").one_line().inline(g.icon_code(p));
        if b.icon_color != ColorRef::None || p.bindings.contains_key("icon_color") { icon = icon.arg("color", g.bound_color(p, "icon_color", &b.icon_color)); }
        let icon = icon.arg("size", format!("{:.1}", g.number(p, "icon_size", p.icon_size()))).flat();
        if b.icon_padding == [0.0; 4] { icon } else { format!("Padding(padding: {}, child: {icon})", edge(&b.icon_padding)) }
    });
    let name = match (&loading, &icon) {
        (Some(_), _) => g.names.button,
        (None, None) => "ElevatedButton",
        (None, Some(_)) => "ElevatedButton.icon",
    };
    let mut button = Call::new(name).arg_block(on_pressed).arg_call("style", button_style(g, n, &text_color));
    if let Some(icon) = icon { button = button.arg("icon", icon); }
    if b.icon_trailing && !p.icon().is_empty() { button = button.arg("iconAlignment", "IconAlignment.end"); }
    match loading {
        Some(show) => {
            if let Some(v) = show { button = button.arg("showLoadingIndicator", v); }
            button = button.arg("loadingColor", text_color.clone()).arg("child", label.flat());
        }
        None => button = button.arg(if p.icon().is_empty() { "child" } else { "label" }, label.flat()),
    }
    let mut sized = Call::new("SizedBox");
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { sized = sized.inline(format!("width: {w}")); }
    sized.inline(format!("height: {:.1}", g.number(p, "height", p.height))).child_open(button)
}

fn button_style(g: &Gen, n: &Node, text_color: &str) -> Call {
    let p = &n.props;
    let b = p.button();
    let elevation = format!("{:.1}", g.number(p, "elevation", p.elevation()));
    let side = (p.border_width() > 0.0 || p.bindings.contains_key("border_width"))
        .then(|| format!("BorderSide(color: {}, width: {:.1})", g.bound_color(p, "border_color", p.border_color()), g.number(p, "border_width", p.border_width())));
    let shape = match &side {
        Some(side) => format!("RoundedRectangleBorder(borderRadius: {}, side: {side})", g.radius_code(p)),
        None => format!("RoundedRectangleBorder(borderRadius: {})", g.radius_code(p)),
    };
    let style = Call::new("ElevatedButton.styleFrom")
        .arg("backgroundColor", g.bound_color(p, "fill", p.fill()))
        .arg("foregroundColor", text_color)
        .arg_if(b.disabled_color != ColorRef::None, "disabledBackgroundColor", || color(&b.disabled_color))
        .arg_if(b.disabled_text_color != ColorRef::None, "disabledForegroundColor", || color(&b.disabled_text_color))
        .arg("elevation", elevation.clone())
        .arg("padding", edge(&p.padding))
        .arg("shape", shape);
    if !b.hover_style { return style; }
    let hovered = |on: String, off: String| format!("WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? {on} : {off})");
    let hover = Call::new(&format!("{}.copyWith", style.flat()))
        .arg_if(b.hover_color != ColorRef::None, "overlayColor", || format!("WidgetStatePropertyAll({})", color(&b.hover_color)))
        .arg_if(b.hover_border_color != ColorRef::None, "side", || hovered(format!("BorderSide(color: {}, width: 1.0)", color(&b.hover_border_color)), side.clone().unwrap_or_else(|| "null".into())));
    let hover = match b.hover_elevation { Some(e) => hover.arg("elevation", hovered(format!("{e:.1}"), elevation)), None => hover };
    let hover = hover.arg_if(b.hover_text_color != ColorRef::None, "foregroundColor", || hovered(color(&b.hover_text_color), text_color.to_string()));
    if hover.args.is_empty() { style } else { hover }
}

fn text_style(g: &Gen, n: &Node) -> String {
    let p = &n.props;
    let b = p.button();
    let mut extra = String::new();
    if !b.font_family.is_empty() { extra.push_str(&format!(", fontFamily: '{}'", b.font_family.replace('\'', ""))); }
    if let Some(w) = weight(p.bold(), b.font_weight) { extra.push_str(&format!(", fontWeight: FontWeight.w{w}")); }
    if p.font_size() > 0.0 || p.bindings.contains_key("font_size") { extra.push_str(&format!(", fontSize: {:.1}", g.number(p, "font_size", p.font_size()))); }
    if p.italic() { extra.push_str(", fontStyle: FontStyle.italic"); }
    match (p.underline(), b.strikethrough) {
        (true, true) => extra.push_str(", decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough])"),
        (true, false) => extra.push_str(", decoration: TextDecoration.underline"),
        (false, true) => extra.push_str(", decoration: TextDecoration.lineThrough"),
        _ => {}
    }
    if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") { extra.push_str(&format!(", letterSpacing: {}", g.number(p, "letter_spacing", crate::export::codegen::dart_f32(b.letter_spacing)))); }
    if b.line_height > 0.0 || p.bindings.contains_key("line_height") { extra.push_str(&format!(", lineHeight: {:.2}", g.number(p, "line_height", b.line_height))); }
    if !b.text_shadows.is_empty() {
        let shadows: Vec<String> = b.text_shadows.iter().enumerate().map(|(i, s)| {
            let c = b.text_shadow_colors.get(i).filter(|c| **c != ColorRef::None).map(color).unwrap_or_else(|| "Color(0x40000000)".into());
            format!("Shadow(color: {c}, offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])
        }).collect();
        extra.push_str(&format!(", shadows: [{}]", shadows.join(", ")));
    }
    format!("{}.override(color: {}{extra})", style(p.style()), g.bound_color(p, "color", p.color()))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Button).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["text"]["default"], serde_json::json!("Button"));
        assert_eq!(props["themeStyle"]["default"], serde_json::json!("Title Small"));
        assert_eq!(props["fillColor"]["default"], serde_json::json!("Primary"));
        assert_eq!(props["color"]["default"], serde_json::json!("#FFFFFF"));
        assert_eq!(props["buttonPadding"]["default"], serde_json::json!([16.0, 0.0, 16.0, 0.0]));
        assert_eq!(props["showLoadingIndicator"]["default"], serde_json::json!(true));
        assert_eq!(props["iconAlignment"]["choices"], serde_json::json!(["start", "end"]));
        assert_eq!(props["disableOptions"]["bindable"], serde_json::json!("disabled"));
        assert_eq!(props["hoverElevation"]["nullable"], serde_json::json!(true));
        assert_eq!(props["borderRadius"]["default"], serde_json::json!(8.0));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Button");
        let button = Node::new(Kind::Button).on_tap(crate::core::model::Action::NavigateBack);
        let id = button.id;
        p.pages[0].root.children.push(button);
        let set = serde_json::json!({ "text": "Pay", "themeStyle": "Body Large", "color": "Primary Text", "fontSize": 16, "fontWeight": 700, "italic": true,
            "icon": "star", "iconSize": 18, "iconColor": "#112233", "iconAlignment": "end", "iconPadding": [4, 0, 0, 0],
            "fillColor": "Secondary", "elevation": 2, "borderColor": "Primary", "borderWidth": 1.5, "borderRadius": { "topLeft": 4, "topRight": 4, "bottomLeft": 0, "bottomRight": 0 },
            "buttonPadding": [24, 8, 24, 8], "padding": [24, 8, 24, 8], "showLoadingIndicator": false, "disableOptions": true, "disabledColor": "Alternate",
            "hoverStyle": true, "hoverColor": "#445566", "hoverBorderColor": "Primary", "hoverElevation": 4 });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.padding, n.props.button().icon_trailing, n.props.button().hover_elevation), ([24.0, 8.0, 24.0, 8.0], true, Some(4.0)));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "SizedBox(height: 40.0, child: ElevatedButton.icon(\n              onPressed: () async {\n                context.safePop();\n              },\n              style: ElevatedButton.styleFrom(backgroundColor: context.appColors.secondary, foregroundColor: context.appColors.primaryText, disabledBackgroundColor: context.appColors.alternate, elevation: 2.0, padding: EdgeInsetsDirectional.fromSTEB(24.0, 8.0, 24.0, 8.0), shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(4.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(0.0)), side: BorderSide(color: context.appColors.primary, width: 1.5))).copyWith(\n                overlayColor: WidgetStatePropertyAll(Color(0xFF445566)),\n                side: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? BorderSide(color: context.appColors.primary, width: 1.0) : BorderSide(color: context.appColors.primary, width: 1.5)),\n                elevation: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? 4.0 : 2.0),\n              ),\n              icon: Padding(padding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 0.0, 0.0), child: Icon(Icons.star, color: Color(0xFF112233), size: 18.0)),\n              iconAlignment: IconAlignment.end,\n              label: Text('Pay', style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText, fontWeight: FontWeight.w700, fontSize: 16.0, fontStyle: FontStyle.italic)),\n            )),";
        assert!(code.contains(expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["iconAlignment"], serde_json::json!("end"));
        assert_eq!(view["props"]["buttonPadding"], serde_json::json!([24.0, 8.0, 24.0, 8.0]));
        assert!(view["props"].get("padding").is_none(), "{view}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "iconAlignment": "left" }) }).is_err());
    }

    #[test]
    fn bold_is_exported() {
        let mut p = Project::blank("Button");
        let mut bold = Node::new(Kind::Button);
        *bold.props.bold_mut() = true;
        let mut light = Node::new(Kind::Button);
        *light.props.bold_mut() = true;
        light.props.button_mut().font_weight = 300;
        p.pages[0].root.children.extend([bold, light]);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF), fontWeight: FontWeight.w600)),"), "{code}");
        assert!(code.contains("child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF), fontWeight: FontWeight.w300)),"), "{code}");
    }

    #[test]
    fn text_overflow_is_exported() {
        let mut p = Project::blank("Button");
        let mut button = Node::new(Kind::Button);
        *button.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);
        p.pages[0].root.children.push(button);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)), overflow: TextOverflow.ellipsis),"), "{code}");
    }
}
