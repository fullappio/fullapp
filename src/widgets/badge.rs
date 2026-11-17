//! Badge in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): Material's Badge with its label, the text
//! block's props shared with Text (crate::widgets::text) and the text block editor (right::text_block).
//!
//! The export writes neither Elevation nor Animate: Material's Badge has neither (the original's badges package has
//! both; PLAN_MIGRATION.md, bugs).

use super::panel::{Cell, Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::{edge, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, TextAlignment};
use egui::{FontId, RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Badge,
    description: "A small label (a count, a word) in a coloured bubble (Material's Badge), styled from a theme text style (Title Small unless set).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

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
        get: |p| json!(p.form.show_badge), set: |p, v| { p.form.show_badge = from("isLabelVisible", v)?; Ok(()) } },
    PropSpec { name: "backgroundColor", label: "Badge Color", ty: PropType::Color, optional: true, help: "", binding: None, fields: &["fill"],
        get: |p| color_value(&p.fill), set: |p, v| { p.fill = color_from("backgroundColor", v)?; Ok(()) } },
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "the bubble's shadow on the canvas (not exported)", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation), set: |p, v| { p.elevation = from("elevation", v)?; Ok(()) } },
    PropSpec { name: "alignment", label: "Position (Start or End)", ty: PropType::Choice(ALIGNMENTS), optional: false, help: "the corner the badge sits in (AlignmentDirectional.topStart or topEnd)", binding: None, fields: &["form.badge_start"],
        get: |p| json!(ALIGNMENTS[usize::from(!p.form.badge_start)]),
        set: |p, v| {
            let s: String = from("alignment", v)?;
            p.form.badge_start = match s.as_str() { "topStart" => true, "topEnd" => false, _ => return Err(format!("\"alignment\" is one of {}", ALIGNMENTS.join(", "))) };
            Ok(())
        } },
    // Not `padding`: the stored `padding` is the widget's own, around it.
    PropSpec { name: "badgePadding", label: "Padding", ty: PropType::Object, optional: false, help: "Flutter's padding, around the label inside the bubble: [start, top, end, bottom]", binding: None, fields: &["form.badge_padding"],
        get: |p| json!(p.form.badge_padding), set: |p, v| { p.form.badge_padding = from("badgePadding", v)?; Ok(()) } },
    PropSpec { name: "animate", label: "Animate", ty: PropType::Bool, optional: false, help: "not exported", binding: None, fields: &["form.animate"],
        get: |p| json!(p.form.animate), set: |p, v| { p.form.animate = from("animate", v)?; Ok(()) } },
];

/// The Badge Properties section (right/badge): "Text", the Text ⚙ field and the text block, Show Badge, Badge Color
/// | Elevation ⚙, Position (Start or End), Padding, Animate.
static PANEL: [Row; 8] = [
    Row::Editor(Editor::Custom(heading)),
    Row::Property("Text", Editor::TextLine("text")),
    Row::Editor(Editor::TextBlock),
    Row::Editor(Editor::Custom(show_badge)),
    Row::Columns([Cell::property("Badge Color", Editor::Color("backgroundColor", "bg", "")), Cell::property("Elevation", Editor::Value("elevation", "badge-elevation"))]),
    Row::Labeled("Position (Start or End)", "", Editor::Custom(position)),
    Row::Labeled("Padding", "", Editor::Custom(padding)),
    Row::Switch("animate", "Animate", ""),
];

fn heading(ui: &mut Ui, _: &mut PanelCtx) {
    ui.label(RichText::new("Text").font(FontId::new(13.5, crate::render::bold_family())).color(crate::app::TEXT));
}

/// "Show Badge" as a property row with a checkbox.
fn show_badge(ui: &mut Ui, ctx: &mut PanelCtx) {
    let f = &mut ctx.props.form;
    crate::bindings::row(ui, "Show Badge", ctx.kind, ctx.id, ctx.bindings, ctx.choices, |ui| { ui.checkbox(&mut f.show_badge, "Show Badge"); });
}

fn position(ui: &mut Ui, ctx: &mut PanelCtx) {
    let f = &mut ctx.props.form;
    if let Some(i) = crate::right::seg_bar(ui, ("badge-pos", ctx.id), &[('\u{e279}', "Start"), ('\u{e278}', "End")], if f.badge_start { 0 } else { 1 }) { f.badge_start = i == 0; }
}

fn padding(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::right::padding_editor(ui, &mut ctx.props.form.badge_padding, ctx.spacing_tokens);
}

/// `Badge(…)`: Show Badge, the label (the text with its Text Align and Text Overflow Replacement, in its style), the
/// colours, the padding and the corner; on one line, or with its child (the widget it sits on) after them.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let f = &p.form;
    let mut label = Call::new("Text").one_line().inline(g.bound_text(p, "text", &p.text))
        .arg_if(p.text_align != TextAlignment::Start, "textAlign", || {
            format!("TextAlign.{}", match p.text_align { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" })
        });
    if let Some(mode) = p.text_overflow {
        label = label.arg("overflow", mode.dart());
    }
    label = label.arg("style", g.text_style_code(p, if p.style.is_empty() { "Title Small" } else { &p.style }));
    let badge = Call::new("Badge")
        .arg("isLabelVisible", f.show_badge.to_string())
        .arg("label", label.flat())
        .arg("backgroundColor", g.bound_color(p, "fill", &p.fill))
        .arg("textColor", g.bound_color(p, "color", &p.color))
        .arg("padding", edge(&f.badge_padding))
        .arg("alignment", if f.badge_start { "AlignmentDirectional.topStart" } else { "AlignmentDirectional.topEnd" });
    match g.child_block(n, ind) {
        Some(child) => badge.children(child),
        None => badge.one_line(),
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Badge).unwrap();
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
        assert_eq!((n.props.form.badge_start, n.props.form.badge_padding, n.props.padding), (true, [4.0, 2.0, 4.0, 2.0], [1.0; 4]));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Padding(padding: EdgeInsets.all(1.0), child:\n              Badge(isLabelVisible: false, label: Text('99+', style: FlutterFlowTheme.of(context).bodySmall.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 11.0)), backgroundColor: Color(0xFFE53935), textColor: FlutterFlowTheme.of(context).primaryText, padding: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0), alignment: AlignmentDirectional.topStart),"), "{code}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": "bottomEnd" }) }).is_err());
    }

    /// The badge's child (the agent, an import) is written as Badge's child; Text Align and Text Overflow Replacement
    /// are the label's.
    #[test]
    fn child_alignment_and_overflow_are_exported() {
        let mut p = Project::blank("Badge");
        let mut badge = Node::new(Kind::Badge);
        badge.props.text_align = crate::model::TextAlignment::Center;
        badge.props.text_overflow = Some(crate::model::TextOverflowMode::Ellipsis);
        badge.children.push(Node::new(Kind::Icon));
        p.pages[0].root.children.push(badge);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("label: Text('1', textAlign: TextAlign.center, overflow: TextOverflow.ellipsis, style: FlutterFlowTheme.of(context).titleSmall"), "{code}");
        assert!(code.contains("alignment: AlignmentDirectional.topEnd,\n              child:\n                Icon("), "{code}");
    }
}
