//! Badge in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): the badges package's Badge, as the original's
//! BadgeCodeGen writes it (round19/code/Badge.dart), with its label, the text block's props shared with Text
//! (crate::widgets::text) and the text block editor (right::text_block). The package (badges, the original's 2.0.2)
//! is named in its registry entry (`WidgetSpec::packages`); pages and components import it with the `badges` prefix (`IMPORT`), as Material has a
//! Badge too.

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::{edge, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, TextAlignment};
use egui::Ui;
use serde_json::json;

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
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e974}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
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
    // Not `padding`: the stored `padding` is the widget's own, around it.
    PropSpec { name: "badgePadding", label: "Padding", ty: PropType::Object, optional: false, help: "Flutter's padding, around the label inside the bubble: [start, top, end, bottom]", binding: None, fields: &["form.badge_padding"],
        get: |p| json!(p.form().badge_padding), set: |p, v| { p.form_mut().badge_padding = from("badgePadding", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "animate", label: "Animate", ty: PropType::Bool, optional: false, help: "the bubble scales in when it appears (badges' toAnimate)", binding: None, fields: &["form.animate"],
        get: |p| json!(p.form().animate), set: |p, v| { p.form_mut().animate = from("animate", v)?; Ok(()) }, ff: Some("badge.animationValue"), dart: None },
];

/// The Badge Properties section (right/badge): "Text", the Text ⚙ field and the text block, Show Badge, Badge Color
/// | Elevation ⚙, Position (Start or End), Padding, Animate.
/// Badge Properties (52-badge/03…08): « Text » folding the Text ⚙ field and the text block (White, no Styling), Show
/// Badge ⚙ with its checkbox, Badge Color ⚙ | Elevation ⚙, Position (Start or End), Padding beside its modes, Animate ⚙;
/// at the original's measures (crate::widgets::fine).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, Lay, HALF, ROW, UNDER, FIELD};
    use egui::{pos2, vec2, Id, Rect};
    use crate::model::VarType;
    fine::body(ui, |ui, lay: &mut Lay| {
        if fine::sub_head(ui, lay, Id::new(("badge-text", ctx.id)), "Text", fine::TEXT, true) {
            fine::label(ui, ctx, lay.x, lay.y, "Text", Some(("text", VarType::String)));
            let field = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
            if !crate::text_panel::bound_chip(ui, field, (ctx.id, "text"), ctx.bindings, "text") {
                if let Some(t) = fine::text_field(ui, field, Id::new(("badge-text-field", ctx.id)), ctx.props.text(), "") { *ctx.props.text_mut() = t; }
            }
            lay.next(ROW);
            fine::text_block(ui, lay, ctx, fine::TextBlock { styling: false, color: "White" });
        }
        let mut show = ctx.props.form().show_badge;
        if fine::check_row(ui, lay, ctx, "Show Badge", Some(("show_badge", VarType::Boolean)), &mut show) { ctx.props.form_mut().show_badge = show; }
        // Badge Color ⚙ | Elevation ⚙
        fine::label(ui, ctx, lay.col(0), lay.y, "Badge Color", Some(("fill", VarType::Color)));
        fine::label(ui, ctx, lay.col(1), lay.y, "Elevation", Some(("elevation", VarType::Double)));
        let color_r = Rect::from_min_size(pos2(lay.col(0), lay.y + UNDER), vec2(HALF, FIELD));
        if !crate::text_panel::bound_chip(ui, color_r, (ctx.id, "fill"), ctx.bindings, "fill") {
            let default = crate::model::ColorRef::theme("Primary");
            let mut c = ctx.props.fill().clone();
            let clear = c != default;
            if fine::color(ui, color_r, Id::new(("badge-color", ctx.id)), &mut c, ctx.theme, default, clear) { *ctx.props.fill_mut() = c; }
        }
        let elevation_r = Rect::from_min_size(pos2(lay.col(1), lay.y + UNDER), vec2(HALF, FIELD));
        if !crate::text_panel::bound_chip(ui, elevation_r, (ctx.id, "elevation"), ctx.bindings, "elevation") {
            if let Some(v) = fine::number_field(ui, elevation_r, Id::new(("badge-elevation", ctx.id)), &fine::decimal(ctx.props.elevation())) { *ctx.props.elevation_mut() = v.unwrap_or(0.0).max(0.0); }
        }
        lay.next(ROW);
        // Position (Start or End): the two corners (52-badge/08).
        crate::text_panel::label(ui, lay.x, lay.y, "Position (Start or End)");
        // The bar 24 under the label's capitals, Padding 73 under them (52-badge/05).
        let bar = Rect::from_min_size(pos2(lay.x, lay.y + UNDER + 5.0), vec2(lay.w, FIELD));
        let at = if ctx.props.form().badge_start { 0 } else { 1 };
        if let Some(i) = fine::icon_bar(ui, bar, Id::new(("badge-pos", ctx.id)), &[('\u{e274}', "Start"), ('\u{e273}', "End")], at) { ctx.props.form_mut().badge_start = i == 0; }
        lay.next(ROW + 3.0);
        let mut padding = ctx.props.form().badge_padding;
        fine::padding_row(ui, lay, ctx, "Padding", "badge", &mut padding, false);
        if padding != ctx.props.form().badge_padding { ctx.props.form_mut().badge_padding = padding; }
        let mut animate = ctx.props.form().animate;
        if fine::switch_row(ui, lay, ctx, "Animate", Some(("animate", VarType::Boolean)), &mut animate, true) { ctx.props.form_mut().animate = animate; }
    });
}

/// The import of the badges package in a page or component with a Badge (BadgeCodeGen's `badges` prefix).
pub const IMPORT: &str = "import 'package:badges/badges.dart' as badges;";

/// `badges.Badge(…)` in the original's order (round19/code/Badge.dart): the label (the text with its Text Align and
/// Text Overflow Replacement, in its style, which carries the text colour), Show Badge, the circle shape, the colour,
/// Elevation (⚙), the padding, the corner, the scale animation and Animate; on one line, or with its child (the
/// widget it sits on) after them.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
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
        .arg("showBadge", crate::bindings::dart_value(g.project, p, "show_badge").unwrap_or_else(|| f.show_badge.to_string()))
        .arg("shape", "badges.BadgeShape.circle")
        .arg("badgeColor", g.bound_color(p, "fill", p.fill()))
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", p.elevation())))
        .arg("padding", edge(&f.badge_padding))
        .arg("position", if f.badge_start { "badges.BadgePosition.topStart()" } else { "badges.BadgePosition.topEnd()" })
        .arg("animationType", "badges.BadgeAnimationType.scale")
        .arg("toAnimate", crate::bindings::dart_value(g.project, p, "animate").unwrap_or_else(|| f.animate.to_string()));
    match g.child_block(n, ind) {
        Some(child) => badge.children(child),
        None => badge.one_line(),
    }
}

/// `badges.Badge(…)` of badges 2.0.2 (`BadgeState.build`): without a child, the badge alone; with one,
/// `Stack(fit: loose, alignment: center, clipBehavior: none, [child, BadgePositioned(position) › badge])`, the badge
/// `PositionedDirectional(top: -8, end: -10)` (topEnd) or `(top: -5, start: -10)` (topStart). The badge:
/// [`ScaleTransition` with Animate (scale 1 at rest)] › `AnimatedOpacity(showBadge ? 1 : 0)` ›
/// `Material(CircleBorder, elevation, color)` › `Padding(padding)` › the label (`Text` in the Material's
/// `bodyMedium`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, MaterialSpec};
    use crate::layout::prim::{ParagraphBox, StackSpec, TextOverflow, TextWidthBasis};
    use crate::layout::text::{ParagraphSpec, TextAlign};
    use crate::layout::tree::{Paint, Positioned};
    use crate::model::TextOverflowMode;
    let p = &n.props;
    let f = p.form();
    let child = n.children.first().map(|c| cx.child(c));
    let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
    let style = if p.style().is_empty() { "Title Small" } else { p.style().as_str() };
    let mut span = crate::layout::style::span_in(cx, p, style, text, crate::layout::style::BODY_MEDIUM);
    span.gradient = None;
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.text_scale = cx.media.text_scale;
    spec.align = match p.text_align() {
        TextAlignment::Start => TextAlign::Start,
        TextAlignment::Center => TextAlign::Center,
        TextAlignment::End => TextAlign::End,
        TextAlignment::Justify => TextAlign::Justify,
    };
    let overflow = match p.text_overflow() {
        None | Some(TextOverflowMode::Clip) => TextOverflow::Clip,
        Some(TextOverflowMode::Ellipsis) => TextOverflow::Ellipsis,
        Some(TextOverflowMode::Fade) => TextOverflow::Fade,
        Some(TextOverflowMode::Visible) => TextOverflow::Visible,
    };
    let label = compose::paragraph(&mut cx.tree, ParagraphBox::new(cx.text, spec, true, overflow, TextWidthBasis::Parent));
    cx.tree.node_mut(label).origin.flutter = "Text";
    let padded = compose::padding(&mut cx.tree, crate::layout::wrap::edges(f.badge_padding), Some(label));
    let fill = cx.color(p.fill());
    let material = compose::material(&mut cx.tree, MaterialSpec { color: fill, elevation: p.elevation() as f64, circle: true, ..MaterialSpec::default() }, Some(padded));
    let mut badge = compose::opacity(&mut cx.tree, if f.show_badge { 1.0 } else { 0.0 }, Some(material));
    cx.tree.node_mut(badge).origin.flutter = "AnimatedOpacity";
    if f.animate {
        badge = compose::proxy(&mut cx.tree, Paint::None, Some(badge), "ScaleTransition");
    }
    // 52-badge/01: on the canvas, a Badge without its child sits on the original's « Add Here » slot (grey, 4 in).
    let child = child.or_else(|| (!cx.preview()).then(|| {
        let mut span = crate::layout::style::span_in(cx, p, "Body Medium", "Add Here".to_string(), crate::layout::style::BODY_MEDIUM);
        span.color = Some(0xFF85_8A90);
        span.gradient = None;
        let mut spec = ParagraphSpec::new(vec![span]);
        spec.text_scale = cx.media.text_scale;
        let text = compose::paragraph(&mut cx.tree, ParagraphBox::new(cx.text, spec, true, TextOverflow::Clip, TextWidthBasis::Parent));
        compose::padding(&mut cx.tree, crate::layout::geom::Edges::all(4.0), Some(text))
    }));
    let Some(child) = child else {
        cx.tree.node_mut(badge).origin.flutter = "Badge";
        return badge;
    };
    let at = if f.badge_start {
        Positioned { top: Some(-5.0), left: Some(-10.0), ..Positioned::default() }
    } else {
        Positioned { top: Some(-8.0), right: Some(-10.0), ..Positioned::default() }
    };
    let badge = compose::positioned(&mut cx.tree, at, badge);
    let b = compose::stack(&mut cx.tree, StackSpec { alignment: crate::layout::Alignment::CENTER, clip: false, ..StackSpec::default() }, &[child, badge]);
    cx.tree.node_mut(b).origin.flutter = "Badge";
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Badge).unwrap();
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
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.form().badge_start, n.props.form().badge_padding, n.props.padding), (true, [4.0, 2.0, 4.0, 2.0], [1.0; 4]));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Padding(padding: EdgeInsets.all(1.0), child:\n              badges.Badge(badgeContent: Text('99+', style: context.appTextStyles.bodySmall.override(color: context.appColors.primaryText, fontSize: 11.0)), showBadge: false, shape: badges.BadgeShape.circle, badgeColor: Color(0xFFE53935), elevation: 4.0, padding: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0), position: badges.BadgePosition.topStart(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),"), "{code}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": "bottomEnd" }) }).is_err());
    }

    /// The original's badges package (round19/code/Badge.dart, BadgeCodeGen): Elevation (and its ⚙) and Animate are
    /// exported (bug: Material's Badge has neither, they were shown and saved, never exported); the package is in
    /// pubspec.yaml and imported with the `badges` prefix.
    #[test]
    fn elevation_and_animate_are_exported_with_the_badges_package() {
        let mut p = Project::blank("Badge");
        p.app_state.push(crate::model::Variable::new("lift", crate::model::VarType::Double, "3"));
        let mut badge = Node::new(Kind::Badge);
        badge.props.form_mut().animate = false;
        badge.props.form_mut().badge_start = true;
        badge.props.bindings.insert("elevation".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "lift", "ty": "Double" })).unwrap());
        p.pages[0].root.children = vec![Node::new(Kind::Badge), badge];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("import 'package:badges/badges.dart' as badges;\nimport 'package:flutter/material.dart';"), "{code}");
        assert!(code.contains("badges.Badge(badgeContent: Text('1', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: context.appColors.primary, elevation: 4.0, padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),"), "{code}");
        assert!(code.contains("elevation: (lift).toDouble(), padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topStart(), animationType: badges.BadgeAnimationType.scale, toAnimate: false),"), "{code}");
        assert!(crate::codegen::pubspec(&p).text.contains("  badges: 2.0.2\n"));
        let mut c = Project::blank("Badge");
        c.components.push(crate::model::Component { id: crate::model::new_id(), name: "Tag".into(), root: Node::new(Kind::Column) });
        c.components[0].root.children.push(Node::new(Kind::Badge));
        let component = crate::codegen::widgets_component_file(&c, &c.components[0]).text;
        assert!(component.contains("import 'package:badges/badges.dart' as badges;\nimport 'package:flutter/material.dart';") && component.contains("badges.Badge(badgeContent:"), "{component}");
    }

    /// The badge's child (the agent, an import) is written as Badge's child; Text Align and Text Overflow Replacement
    /// are the label's.
    #[test]
    fn child_alignment_and_overflow_are_exported() {
        let mut p = Project::blank("Badge");
        let mut badge = Node::new(Kind::Badge);
        *badge.props.text_align_mut() = crate::model::TextAlignment::Center;
        *badge.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        badge.children.push(Node::new(Kind::Icon));
        p.pages[0].root.children.push(badge);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("badgeContent: Text('1', textAlign: TextAlign.center, overflow: TextOverflow.ellipsis, style: context.appTextStyles.titleSmall"), "{code}");
        assert!(code.contains("toAnimate: true,\n              child:\n                Icon("), "{code}");
    }
}
