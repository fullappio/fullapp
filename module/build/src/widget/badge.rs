use crate::export::codegen::{Gen, edge};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, TextAlignment};
use serde_json::json;
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Badge,
    label: "Badge",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &["badges"],
    stored: &[],
    description: "A small label (a count, a word) in a coloured bubble (the badges package's Badge, as the original), styled from a theme text style (Title Small unless set).",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e974}'),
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
    *p.style_mut() = "Title Small".into();
    *p.elevation_mut() = 4.0;
    *p.text_mut() = "1".into();
    *p.fill_mut() = ColorRef::theme("Primary");
    *p.color_mut() = ColorRef::Custom([255, 255, 255, 255]);
}

const ALIGNMENTS: &[&str] = &["topStart", "topEnd"];

static PROPS: [PropSpec; 21] = [
    TEXT,
    PropSpec { help: "a theme text style; empty for Title Small", ..THEME_STYLE },
    COLOR,
    FONT_SIZE,
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    PropSpec { help: "the label's", ..TEXT_ALIGN },
    PropSpec { help: "the label's", ..OVERFLOW },
    SHADOWS,
    PropSpec { name: "isLabelVisible", label: "Show Badge", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["form.show_badge"],
        get: |p| json!(p.form().show_badge), set: |p, v| { p.form_mut().show_badge = from("isLabelVisible", v)?; Ok(()) }, ff: Some("badge.showBadgeValue"), dart: None },
    PropSpec { name: "backgroundColor", label: "Badge Color", ty: PropType::Color, optional: true, help: "", binding: None, fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("backgroundColor", v)?; Ok(()) }, ff: Some("badge.colorValue"), dart: None },
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "the bubble's shadow (badges' elevation)", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) }, ff: Some("badge.elevationValue"), dart: None },
    PropSpec { name: "alignment", label: "Position (Start or End)", ty: PropType::Choice(ALIGNMENTS), optional: false, help: "the corner the badge sits in (badges.BadgePosition.topStart() or topEnd())", binding: None, fields: &["form.badge_start"],
        get: |p| json!(ALIGNMENTS[usize::from(!p.form().badge_start)]),
        set: |p, v| {
            let s: String = from("alignment", v)?;
            p.form_mut().badge_start = match s.as_str() { "topStart" => true, "topEnd" => false, _ => return Err(format!("\"alignment\" is one of {}", ALIGNMENTS.join(", "))) };
            Ok(())
        }, ff: None, dart: None },
    PropSpec { name: "badgePadding", label: "Padding", ty: PropType::Object, optional: false, help: "Flutter's padding, around the label inside the bubble: [start, top, end, bottom]", binding: None, fields: &["form.badge_padding"],
        get: |p| json!(p.form().badge_padding), set: |p, v| { p.form_mut().badge_padding = from("badgePadding", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "animate", label: "Animate", ty: PropType::Bool, optional: false, help: "the bubble scales in when it appears (badges' toAnimate)", binding: None, fields: &["form.animate"],
        get: |p| json!(p.form().animate), set: |p, v| { p.form_mut().animate = from("animate", v)?; Ok(()) }, ff: Some("badge.animationValue"), dart: None },
];

pub const IMPORT: &str = "import 'package:badges/badges.dart' as badges;";

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let f = p.form();
    let mut label = Call::new("Text").one_line().inline(g.bound_text(p, "text", p.text()))
        .arg_if(p.text_align() != TextAlignment::Start, "textAlign", || {
            format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" })
        });
    if let Some(mode) = p.text_overflow() {
        label = label.arg("overflow", mode.dart());
    }
    label = label.arg("style", g.text_style_code(p, if p.style().is_empty() { "Title Small" } else { p.style() }));
    let badge = Call::new("badges.Badge")
        .arg("badgeContent", label.flat())
        .arg("showBadge", crate::core::bindings::dart_value(g.project, p, "show_badge").unwrap_or_else(|| f.show_badge.to_string()))
        .arg("shape", "badges.BadgeShape.circle")
        .arg("badgeColor", g.bound_color(p, "fill", p.fill()))
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", p.elevation())))
        .arg("padding", edge(&f.badge_padding))
        .arg("position", if f.badge_start { "badges.BadgePosition.topStart()" } else { "badges.BadgePosition.topEnd()" })
        .arg("animationType", "badges.BadgeAnimationType.scale")
        .arg("toAnimate", crate::core::bindings::dart_value(g.project, p, "animate").unwrap_or_else(|| f.animate.to_string()));
    match g.child_block(n, ind) {
        Some(child) => badge.children(child),
        None => badge.one_line(),
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Badge).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["text"]["default"], serde_json::json!("1"));
        assert_eq!(props["themeStyle"]["default"], serde_json::json!("Title Small"));
        assert_eq!(props["alignment"]["default"], serde_json::json!("topEnd"));
        assert_eq!(props["badgePadding"]["default"], serde_json::json!([8.0, 8.0, 8.0, 8.0]));
        assert_eq!(props["isLabelVisible"]["default"], serde_json::json!(true));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Badge");
        let badge = Node::new(Kind::Badge);
        let id = badge.id;
        p.pages[0].root.children.push(badge);
        let set = serde_json::json!({ "text": "99+", "themeStyle": "Body Small", "fontSize": 11, "color": "Primary Text", "isLabelVisible": false, "backgroundColor": "#E53935",
            "alignment": "topStart", "badgePadding": [4, 2, 4, 2], "padding": [1, 1, 1, 1] });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.form().badge_start, n.props.form().badge_padding, n.props.padding), (true, [4.0, 2.0, 4.0, 2.0], [1.0; 4]));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Padding(padding: EdgeInsets.all(1.0), child:\n              badges.Badge(badgeContent: Text('99+', style: context.appTextStyles.bodySmall.override(color: context.appColors.primaryText, fontSize: 11.0)), showBadge: false, shape: badges.BadgeShape.circle, badgeColor: Color(0xFFE53935), elevation: 4.0, padding: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0), position: badges.BadgePosition.topStart(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),"), "{code}");
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": "bottomEnd" }) }).is_err());
    }

    #[test]
    fn elevation_and_animate_are_exported_with_the_badges_package() {
        let mut p = Project::blank("Badge");
        p.app_state.push(crate::core::model::Variable::new("lift", crate::core::model::VarType::Double, "3"));
        let mut badge = Node::new(Kind::Badge);
        badge.props.form_mut().animate = false;
        badge.props.form_mut().badge_start = true;
        badge.props.bindings.insert("elevation".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "lift", "ty": "Double" })).unwrap());
        p.pages[0].root.children = vec![Node::new(Kind::Badge), badge];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("import 'package:badges/badges.dart' as badges;\nimport 'package:flutter/material.dart';"), "{code}");
        assert!(code.contains("badges.Badge(badgeContent: Text('1', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: context.appColors.primary, elevation: 4.0, padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),"), "{code}");
        assert!(code.contains("elevation: (lift).toDouble(), padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topStart(), animationType: badges.BadgeAnimationType.scale, toAnimate: false),"), "{code}");
        assert!(crate::export::codegen::pubspec(&p).text.contains("  badges: 2.0.2\n"));
        let mut c = Project::blank("Badge");
        c.components.push(crate::core::model::Component { id: crate::core::model::new_id(), name: "Tag".into(), root: Node::new(Kind::Column) });
        c.components[0].root.children.push(Node::new(Kind::Badge));
        let component = crate::export::codegen::widgets_component_file(&c, &c.components[0]).text;
        assert!(component.contains("import 'package:badges/badges.dart' as badges;\nimport 'package:flutter/material.dart';") && component.contains("badges.Badge(badgeContent:"), "{component}");
    }

    #[test]
    fn child_alignment_and_overflow_are_exported() {
        let mut p = Project::blank("Badge");
        let mut badge = Node::new(Kind::Badge);
        *badge.props.text_align_mut() = crate::core::model::TextAlignment::Center;
        *badge.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);
        badge.children.push(Node::new(Kind::Icon));
        p.pages[0].root.children.push(badge);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("badgeContent: Text('1', textAlign: TextAlign.center, overflow: TextOverflow.ellipsis, style: context.appTextStyles.titleSmall"), "{code}");
        assert!(code.contains("toAnimate: true,\n              child:\n                Icon("), "{code}");
    }
}
