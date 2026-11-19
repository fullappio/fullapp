//! Text in the widget registry (PLAN_MIGRATION.md, phase 3 pilot): its code, after the original's
//! TextCodeGen.textCodeBuild (0x41c35c).

use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::{color, style, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Node, Project, WidgetProps, TextAlignment, TextOverflowMode, VarType};
use serde_json::json;

pub(super) const ALIGNS: &[&str] = &["start", "center", "end", "justify"];

/// The text block's Text Align and Text Overflow Replacement as a Text's arguments (`textAlign`, `overflow`), each only
/// when set, as the Text arm writes them: the Timer's, ProgressBar's, Tooltip's and AudioPlayer's text.
pub(super) fn align_overflow(p: &WidgetProps) -> Vec<(&'static str, String)> {
    let mut args = vec![];
    if p.text_align() != TextAlignment::Start {
        args.push(("textAlign", format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" })));
    }
    if let Some(mode) = p.text_overflow() { args.push(("overflow", mode.dart().to_string())); }
    args
}

/// `, textAlign: …, overflow: …` (each only when set) to close a `Text(…` written on one line.
pub(super) fn align_overflow_tail(p: &WidgetProps) -> String {
    align_overflow(p).into_iter().map(|(name, value)| format!(", {name}: {value}")).collect()
}
pub(super) const OVERFLOWS: &[&str] = &["clip", "ellipsis", "fade", "visible"];

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: crate::model::Kind::Text,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A text, styled from a theme text style. Becomes Text, AutoSizeText (autoSize) or GradientText (gradient).",
    props: &PROPS,
    rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

fn no_gradient(p: &WidgetProps) -> bool { p.text_gradient().is_none() }

/// The rows of the text block Text shares with TextField (crate::widgets::text_field): Theme Text Style, Font Family,
/// Font Weight | Styling, Font Size ⚙ | Text Color ⚙ (an unset size shows the style's), Line Height ⚙ | Letter
/// Spacing ⚙.
pub(super) const THEME_STYLE_ROW: Row = Row::Property("Theme Text Style", Editor::ThemeStyle);
pub(super) const FONT_FAMILY_ROW: Row = Row::Labeled("Font Family", "", Editor::FontFamily);
pub(super) const WEIGHT_STYLING_ROW: Row = Row::Columns([Cell::new("Font Weight", Editor::FontWeight), Cell::new("Styling", Editor::Styling)]);
pub(super) const SIZE_COLOR_ROW: Row = Row::Columns([Cell::bound("Font Size", "font_size", VarType::Double, Editor::FontSize), Cell::bound("Text Color", "color", VarType::Color, Editor::Color("color", "tc", "Primary Text"))]);
pub(super) const SPACING_ROW: Row = Row::Columns([Cell::bound("Line Height", "line_height", VarType::Double, Editor::Number("lineHeight", "line-height")), Cell::bound("Letter Spacing", "letter_spacing", VarType::Double, Editor::Number("letterSpacing", "letter-spacing"))]);
/// "Text Overflow Replacement" with its help (TextProperties.build 0x24bc0d8).
pub(super) const OVERFLOW_ROW: Row = Row::Labeled("Text Overflow Replacement", "How overflowing text should be handled.\n\n- Clip: Clip the overflowing text to fit its container.\n- Ellipsis: Use an ellipsis (…) to indicate that the text has overflowed.\n- Fade: Fade the overflowing text to transparent.\n- Visible: Render overflowing text outside of its container.", Editor::Overflow);

/// The Text Properties section (FFTextClass.internalPropertyEditors 0xe28730, TextProperties.build 0x24bb58c; the
/// original's text block in right/strips/text).
static PANEL: [Row; 14] = [
    THEME_STYLE_ROW,
    FONT_FAMILY_ROW,
    WEIGHT_STYLING_ROW,
    // Font Size, Line Height, Letter Spacing and Max Lines carry ⚙; an unset size shows the style's.
    SIZE_COLOR_ROW,
    SPACING_ROW,
    // A gradient doesn't allow Max Lines.
    Row::Columns([Cell::new("Text Align", Editor::TextAlign), Cell::bound("Max Lines", "max_lines", VarType::Integer, Editor::Integer("maxLines", "max-lines")).when(no_gradient)]),
    Row::Editor(Editor::Shadows),
    Row::When(no_gradient, &[
        Row::Switch("autoSize", "Auto Size", ""),
        Row::When(|p| p.auto_size(), &[
            Row::Property("Min Font Size", Editor::OptionalNumber("minFontSize", "min-font-size")),
            Row::Note("The minimum font size this text will shrink to when there is insufficient space.  Note: The \"maximum\" font size is the font size set above."),
        ]),
    ]),
    OVERFLOW_ROW,
    Row::Switch("selectable", "Selectable", "Whether to make the text selectable"),
    Row::Separator,
    Row::Editor(Editor::Custom(gradient_header)),
    Row::When(|p| p.text_gradient().is_some(), &[Row::Editor(Editor::Custom(gradient_body))]),
    Row::Editor(Editor::Custom(animation)),
];

/// "Gradient", its copy and gradient icons, then the switch (right/strips/text).
fn gradient_header(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut on = p.text_gradient().is_some();
    let before = on;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Gradient").font(egui::FontId::new(13.5, crate::render::bold_family())).color(crate::app::TEXT))
            .on_hover_text("Text gradient color properties.  Note: This disables text Auto Size and doesn't allow using Max Lines.");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            crate::right::toggle(ui, &mut on);
            ui.add_space(6.0);
            ui.label(crate::right::lucide_text('\u{e1dd}', 14.0).color(crate::app::MUTED)).on_hover_text("Gradient colors");
            ui.label(crate::right::lucide_text('\u{e09e}', 14.0).color(crate::app::MUTED)).on_hover_text("Copy");
        });
    });
    if on != before { crate::model::set_text_gradient(p, on); }
}

/// Type, then Radius or Direction, the colours and "Add Color".
fn gradient_body(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let (kind, id, theme, choices) = (ctx.kind, ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let Some(gradient) = ctx.props.text_gradient_mut().as_mut() else { return };
    crate::bindings::row(ui, "Type", kind, id, bindings, choices, |ui| {
        egui::ComboBox::from_id_salt(("text-grad-type", id)).selected_text(if gradient.radial { "Radial" } else { "Linear" }).show_ui(ui, |ui| {
            ui.selectable_value(&mut gradient.radial, false, "Linear");
            ui.selectable_value(&mut gradient.radial, true, "Radial");
        }).response.on_hover_text("Choose the type of text gradient");
    });
    if gradient.radial {
        crate::bindings::row(ui, "Radius", kind, id, bindings, choices, |ui| { ui.add(egui::DragValue::new(&mut gradient.radius).speed(0.05)); });
    } else {
        crate::bindings::row(ui, "Direction", kind, id, bindings, choices, |ui| {
            egui::ComboBox::from_id_salt(("text-grad-dir", id)).selected_text(format!("{:?}", gradient.direction).to_uppercase()).show_ui(ui, |ui| {
                for d in crate::model::GradientDirection::ALL {
                    ui.selectable_value(&mut gradient.direction, d, format!("{d:?}").to_uppercase());
                }
            }).response.on_hover_text("From where to start the text color gradient");
        });
    }
    let mut remove = None;
    for (i, c) in gradient.colors.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            crate::right::color_field(ui, ("text-grad-color", id, i), c, theme, false);
            if ui.small_button("×").clicked() { remove = Some(i); }
        });
    }
    if let Some(i) = remove { gradient.colors.remove(i); }
    if ui.button("Add Color").clicked() { gradient.colors.push(ColorRef::theme("Tertiary")); }
}

/// "Animate Changes" (only without a gradient or auto size), then its duration (SliderOptions 0-3000, 0xe29bf4) and
/// curve.
fn animation(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let (kind, id, choices) = (ctx.kind, ctx.id, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let muted = |s: &str| egui::RichText::new(s).color(crate::app::MUTED).size(11.0);
    if p.text_gradient().is_some() {
        ui.label(muted("Turn off gradient to enable animation."));
    } else if p.auto_size() {
        ui.label(muted("Turn off auto size to enable animation."));
    } else {
        ui.separator();
        let mut on = p.text_animation().is_some();
        if crate::right::switch_line(ui, "Animate Changes", false, &mut on).on_hover_text("Whether to animate changes to the text. Any changes to the text, like the font color, size, style, and weight, will be automatically animated").changed() {
            *p.text_animation_mut() = on.then(crate::model::TextAnimation::default);
        }
    }
    if let Some(animation) = p.text_animation_mut().as_mut() {
        crate::bindings::row(ui, "Animation Duration (ms)", kind, id, bindings, choices, |ui| {
            ui.add(egui::Slider::new(&mut animation.duration_ms, 0.0..=3000.0).step_by(1.0));
        });
        crate::bindings::row(ui, "Animation Curve", kind, id, bindings, choices, |ui| {
            let shown = animation.curve.clone().unwrap_or_else(|| "Unset".into());
            egui::ComboBox::from_id_salt(("text-anim-curve", id)).selected_text(shown).show_ui(ui, |ui| {
                for curve in crate::actions::CURVE_CHOICES {
                    let value = (*curve != "Unset").then(|| curve.to_string());
                    ui.selectable_value(&mut animation.curve, value, *curve);
                }
            }).response.on_hover_text("Curves dictate how the animation behaves over the specified duration. FlutterFlow Studio only displays the most common animation curves, and defaults to the most common Ease-In-Out animation curve.\n\nDetails of each animation curve are listed here: https://api.flutter.dev/flutter/animation/Curves-class.html");
        });
    }
}

/// The props of the text block Text shares with the widgets showing a text (Badge: crate::widgets::badge).
pub(super) const TEXT: PropSpec = PropSpec { name: "text", label: "Text", ty: PropType::Text, optional: false, help: "", binding: Some("text"), fields: &["text"],
    get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("text", v)?; Ok(()) } };
pub(super) const THEME_STYLE: PropSpec = PropSpec { name: "themeStyle", label: "Theme Text Style", ty: PropType::Text, optional: false, help: "a theme text style: Display Large, Headline Medium, Title Small, Body Medium, Label Small…", binding: None, fields: &["style"],
    get: |p| json!(p.style()), set: |p, v| { *p.style_mut() = from("themeStyle", v)?; Ok(()) } };
pub(super) const COLOR: PropSpec = PropSpec { name: "color", label: "Text Color", ty: PropType::Color, optional: true, help: "", binding: Some("color"), fields: &["color"],
    get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("color", v)?; Ok(()) } };
pub(super) const FONT_SIZE: PropSpec = PropSpec { name: "fontSize", label: "Font Size", ty: PropType::Number, optional: false, help: "0 keeps the theme style's size", binding: Some("font_size"), fields: &["font_size"],
    get: |p| json!(p.font_size()), set: |p, v| { *p.font_size_mut() = from("fontSize", v)?; Ok(()) } };
pub(super) const FONT_WEIGHT: PropSpec = PropSpec { name: "fontWeight", label: "Font Weight", ty: PropType::Integer, optional: false, help: "100 to 900; 400 keeps the theme style's weight", binding: None, fields: &["button.font_weight"],
    get: |p| json!(p.button().font_weight), set: |p, v| { p.button_mut().font_weight = from("fontWeight", v)?; Ok(()) } };
pub(super) const BOLD: PropSpec = PropSpec { name: "bold", label: "Bold", ty: PropType::Bool, optional: false, help: "the same as fontWeight 600 (kept from imported projects)", binding: None, fields: &["bold"],
    get: |p| json!(p.bold()), set: |p, v| { *p.bold_mut() = from("bold", v)?; Ok(()) } };
pub(super) const FONT_FAMILY: PropSpec = PropSpec { name: "fontFamily", label: "Font Family", ty: PropType::Text, optional: false, help: "empty keeps the theme's family", binding: None, fields: &["button.font_family"],
    get: |p| json!(p.button().font_family), set: |p, v| { p.button_mut().font_family = from("fontFamily", v)?; Ok(()) } };
pub(super) const ITALIC: PropSpec = PropSpec { name: "italic", label: "Italic", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["italic"],
    get: |p| json!(p.italic()), set: |p, v| { *p.italic_mut() = from("italic", v)?; Ok(()) } };
pub(super) const UNDERLINE: PropSpec = PropSpec { name: "underline", label: "Underline", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["underline"],
    get: |p| json!(p.underline()), set: |p, v| { *p.underline_mut() = from("underline", v)?; Ok(()) } };
pub(super) const LINE_THROUGH: PropSpec = PropSpec { name: "lineThrough", label: "Strikethrough", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["button.strikethrough"],
    get: |p| json!(p.button().strikethrough), set: |p, v| { p.button_mut().strikethrough = from("lineThrough", v)?; Ok(()) } };
pub(super) const LETTER_SPACING: PropSpec = PropSpec { name: "letterSpacing", label: "Letter Spacing", ty: PropType::Number, optional: false, help: "", binding: Some("letter_spacing"), fields: &["button.letter_spacing"],
    get: |p| json!(p.button().letter_spacing), set: |p, v| { p.button_mut().letter_spacing = from("letterSpacing", v)?; Ok(()) } };
pub(super) const LINE_HEIGHT: PropSpec = PropSpec { name: "lineHeight", label: "Line Height", ty: PropType::Number, optional: false, help: "a multiple of the font size; 0 keeps the theme's", binding: Some("line_height"), fields: &["button.line_height"],
    get: |p| json!(p.button().line_height), set: |p, v| { p.button_mut().line_height = from("lineHeight", v)?; Ok(()) } };
pub(super) const TEXT_ALIGN: PropSpec = PropSpec { name: "textAlign", label: "Text Align", ty: PropType::Choice(ALIGNS), optional: false, help: "", binding: None, fields: &["text_align"],
    get: |p| json!(ALIGNS[p.text_align() as usize]),
    set: |p, v| {
        let s: String = from("textAlign", v)?;
        *p.text_align_mut() = match s.as_str() { "start" => TextAlignment::Start, "center" => TextAlignment::Center, "end" => TextAlignment::End, "justify" => TextAlignment::Justify,
            _ => return Err(format!("\"textAlign\" is one of {}", ALIGNS.join(", "))) };
        Ok(())
    } };
pub(super) const OVERFLOW: PropSpec = PropSpec { name: "overflow", label: "Text Overflow Replacement", ty: PropType::Choice(OVERFLOWS), optional: true, help: "", binding: None, fields: &["text_overflow"],
    get: |p| p.text_overflow().map(|m| json!(OVERFLOWS[m as usize])).unwrap_or(serde_json::Value::Null),
    set: |p, v| {
        if v.is_null() { *p.text_overflow_mut() = None; return Ok(()); }
        let s: String = from("overflow", v)?;
        *p.text_overflow_mut() = Some(match s.as_str() { "clip" => TextOverflowMode::Clip, "ellipsis" => TextOverflowMode::Ellipsis, "fade" => TextOverflowMode::Fade, "visible" => TextOverflowMode::Visible,
            _ => return Err(format!("\"overflow\" is one of {} or null", OVERFLOWS.join(", "))) });
        Ok(())
    } };
pub(super) const SHADOWS: PropSpec = PropSpec { name: "shadows", label: "Shadows", ty: PropType::Object, optional: false, help: "a list of [x, y, blur]", binding: None, fields: &["button.text_shadows"],
    get: |p| json!(p.button().text_shadows), set: |p, v| { p.button_mut().text_shadows = from("shadows", v)?; Ok(()) } };

static PROPS: [PropSpec; 21] = [
    TEXT,
    THEME_STYLE,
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
    TEXT_ALIGN,
    PropSpec { name: "maxLines", label: "Max Lines", ty: PropType::Integer, optional: false, help: "0 for no limit; not with a gradient", binding: Some("max_lines"), fields: &["max_lines"],
        get: |p| json!(p.max_lines()), set: |p, v| { *p.max_lines_mut() = from("maxLines", v)?; Ok(()) } },
    OVERFLOW,
    SHADOWS,
    PropSpec { name: "autoSize", label: "Auto Size", ty: PropType::Bool, optional: false, help: "shrink the text to fit (AutoSizeText); not with a gradient", binding: None, fields: &["auto_size"],
        get: |p| json!(p.auto_size()), set: |p, v| { *p.auto_size_mut() = from("autoSize", v)?; Ok(()) } },
    PropSpec { name: "minFontSize", label: "Min Font Size", ty: PropType::Number, optional: true, help: "with autoSize", binding: None, fields: &["min_font_size"],
        get: |p| json!(p.min_font_size()), set: |p, v| { *p.min_font_size_mut() = from("minFontSize", v)?; Ok(()) } },
    PropSpec { name: "selectable", label: "Selectable", ty: PropType::Bool, optional: false, help: "the person can select the text; no actions then", binding: None, fields: &["selectable"],
        get: |p| json!(p.selectable()), set: |p, v| { *p.selectable_mut() = from("selectable", v)?; Ok(()) } },
    PropSpec { name: "textGradient", label: "Gradient", ty: PropType::Object, optional: true, help: "{\"colors\": [colour, …], \"direction\": \"Ltr\"|\"Rtl\"|\"Ttb\"|\"Btt\", \"radial\": bool, \"radius\": number}; turns autoSize off", binding: None, fields: &["text_gradient", "auto_size"],
        get: |p| p.text_gradient().as_ref().map(|g| json!({ "colors": g.colors.iter().map(color_value).collect::<Vec<_>>(), "direction": g.direction, "radial": g.radial, "radius": g.radius })).unwrap_or(serde_json::Value::Null),
        set: |p, v| {
            let serde_json::Value::Object(mut o) = v else { crate::model::set_text_gradient(p, false); return Ok(()) };
            let colors = match o.remove("colors") {
                Some(serde_json::Value::Array(a)) => a.into_iter().map(|c| color_from("textGradient.colors", c)).collect::<Result<Vec<_>, _>>()?,
                _ => crate::model::TextGradient::default().colors,
            };
            let mut g: crate::model::TextGradient = from("textGradient", serde_json::Value::Object(o))?;
            g.colors = colors;
            crate::model::set_text_gradient(p, true);
            *p.text_gradient_mut() = Some(g);
            Ok(())
        } },
    PropSpec { name: "animation", label: "Animate Changes", ty: PropType::Object, optional: true, help: "{\"duration_ms\": number, \"curve\": a curve name or null}; not with a gradient or autoSize", binding: None, fields: &["text_animation"],
        get: |p| json!(p.text_animation()), set: |p, v| { *p.text_animation_mut() = from("animation", v)?; Ok(()) } },
];

/// TextCodeGen.projectErrorsInternal (0x4e4800).
fn rules(_: &Project, n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    if n.props.selectable() && n.flows.iter().any(|f| !f.actions.is_empty()) {
        v.push((2, "Text widget cannot have actions when selectable.".into()));
    }
    v
}

pub const AUTO_SIZE_IMPORT: &str = "package:auto_size_text/auto_size_text.dart";
pub const GRADIENT_IMPORT: &str = "package:simple_gradient_text/simple_gradient_text.dart";

/// Packages the project's Texts need (TextCodeGen.requiredPackagesInternal 0x40c4a0): name, version, what for.
/// auto_size_text is pinned as in round16/deps; simple_gradient_text's version is estimated (not in that table).
pub fn packages(p: &crate::model::Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if crate::widgets::code::project_uses_text(p, |t| t.auto_size() && t.text_gradient().is_none()) { v.push(("auto_size_text", "3.0.0", "Text Auto Size")); }
    if crate::widgets::code::project_uses_text(p, |t| t.text_gradient().is_some()) { v.push(("simple_gradient_text", "^1.3.0", "Text Gradient")); }
    v
}

/// The Text widget's own code, without the wrappers every widget gets (padding, alignment, gestures…).
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    // A selectable text sits in a SelectionArea unless the whole app already is one
    // (projectHasAppWideTextSelection 0x41d0a4).
    if p.selectable() && !crate::codegen::app_text_selection(g.project) {
        let mut plain = n.clone();
        *plain.props.selectable_mut() = false;
        return Call::new("SelectionArea").child_inline(code(g, &plain));
    }
    // "Animate Changes" (0x41ccc4-0x41cea4): the style moves to an AnimatedDefaultTextStyle with the duration and,
    // when set, the curve. A gradient or auto size turns it off.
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
            animated = animated.arg("curve", format!("Curves.{}", crate::actions::curve_name(curve)));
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
    // A gradient doesn't allow Max Lines (0xe28730); Max Lines can be a variable.
    c = c.arg_if((p.max_lines() > 0 || p.bindings.contains_key("max_lines")) && p.text_gradient().is_none(), "maxLines", || g.integer(p, "max_lines", p.max_lines() as i32));
    // _maybeOverflowReplacementCode (0x41d310): only when set.
    if let Some(mode) = p.text_overflow() {
        c = c.arg("overflow", mode.dart());
    }
    if let Some(min) = p.min_font_size().filter(|_| p.auto_size() && p.text_gradient().is_none()) {
        c = c.arg("minFontSize", format!("{min:.1}"));
    }
    if let Some(gradient) = p.text_gradient() {
        c = c.arg("colors", format!("[{}]", gradient.colors.iter().map(|c| color(g.names, c)).collect::<Vec<_>>().join(",")));
        c = c.arg_if(!gradient.radial, "gradientDirection", || gradient.direction.dart().to_string());
        c = c.arg("gradientType", if gradient.radial { "GradientType.radial" } else { "GradientType.linear" });
        // The radius as Dart prints the double (0x41c8b0).
        c = c.arg_if(gradient.radial, "radius", || crate::shaders::dart_double(gradient.radius as f64));
    }
    c.arg("style", text_style(g, n))
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5): [SelectionArea] › [AnimatedDefaultTextStyle] ›
/// `RichText`, with the style the app resolves (`layout::style`). AutoSizeText is its `LayoutBuilder` finding the
/// size that fits (`ParagraphBox::auto_size`, minFontSize 12 unless set); GradientText is simple_gradient_text's
/// `ShaderMask(shaderCallback: gradient over the box) › Text(style: style.copyWith(color: white), textScaler: 1)`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::Alignment;
    use crate::layout::prim::{ParagraphBox, TextOverflow, TextWidthBasis};
    use crate::layout::text::{ParagraphSpec, TextAlign};
    use crate::layout::tree::{GradientKind, Paint, ShaderGradient};
    let p = &n.props;
    let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
    let mut span = crate::layout::style::span(cx, p, text);
    let gradient = p.text_gradient().as_ref().map(|g| {
        // GradientDirection.alignment of simple_gradient_text 1.4.0 (its ttb and btt are each other's).
        let (begin, end) = match g.direction {
            crate::model::GradientDirection::Ltr => (Alignment::CENTER_LEFT, Alignment::CENTER_RIGHT),
            crate::model::GradientDirection::Rtl => (Alignment::CENTER_RIGHT, Alignment::CENTER_LEFT),
            crate::model::GradientDirection::Ttb => (Alignment::BOTTOM_CENTER, Alignment::TOP_CENTER),
            crate::model::GradientDirection::Btt => (Alignment::TOP_CENTER, Alignment::BOTTOM_CENTER),
        };
        let kind = if g.radial { GradientKind::Radial { center: Alignment::CENTER, radius: g.radius as f64 } } else { GradientKind::Linear { begin, end } };
        ShaderGradient { kind, colors: span.gradient.take().unwrap_or_default(), stops: None, transform: None }
    });
    if gradient.is_some() {
        span.color = Some(0xFFFF_FFFF);
    }
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.align = match p.text_align() {
        TextAlignment::Start => TextAlign::Start,
        TextAlignment::Center => TextAlign::Center,
        TextAlignment::End => TextAlign::End,
        TextAlignment::Justify => TextAlign::Justify,
    };
    spec.max_lines = (p.max_lines() > 0 && p.text_gradient().is_none()).then_some(p.max_lines() as u32);
    // GradientText: `textScaler: TextScaler.linear(textScaleFactor)`, 1 by default.
    spec.text_scale = if gradient.is_some() { 1.0 } else { cx.media.text_scale };
    let overflow = match p.text_overflow() {
        None | Some(TextOverflowMode::Clip) => TextOverflow::Clip,
        Some(TextOverflowMode::Ellipsis) => TextOverflow::Ellipsis,
        Some(TextOverflowMode::Fade) => TextOverflow::Fade,
        Some(TextOverflowMode::Visible) => TextOverflow::Visible,
    };
    let paragraph = if p.auto_size() && gradient.is_none() {
        ParagraphBox::auto_size(cx.text, spec, p.min_font_size().map_or(12.0, |v| v as f64), f64::INFINITY, 1.0, overflow)
    } else {
        ParagraphBox::new(cx.text, spec, true, overflow, TextWidthBasis::Parent)
    };
    let mut b = compose::paragraph(&mut cx.tree, paragraph);
    let name = if p.text_gradient().is_some() { "Text" } else if p.auto_size() { "AutoSizeText" } else { "Text" };
    cx.tree.node_mut(b).origin.flutter = name;
    if let Some(g) = gradient {
        b = compose::proxy(&mut cx.tree, Paint::ShaderMask(g, crate::layout::tree::MaskBlend::Modulate), Some(b), "GradientText");
    }
    if p.text_animation().is_some() && p.text_gradient().is_none() && !p.auto_size() {
        b = compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(b), "AnimatedDefaultTextStyle");
    }
    if p.selectable() && !crate::codegen::app_text_selection(cx.project) {
        b = compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(b), "SelectionArea");
    }
    b
}

/// The theme style with the Text's own settings over it: `FlutterFlowTheme.of(context).bodyMedium.override(…)`.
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
        // 0 is the style's weight, as 400.
        extra.push(format!("fontWeight: FontWeight.w{}", b.font_weight));
    } else if p.spec.contains_key("weight_regular") && g.project.theme.style(p.style()).bold {
        // Written lighter than its bold theme style (an import's w400).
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
        extra.push(format!("letterSpacing: {:.1}", g.number(p, "letter_spacing", b.letter_spacing)));
    }
    if b.line_height > 0.0 || p.bindings.contains_key("line_height") {
        extra.push(format!("lineHeight: {:.2}", g.number(p, "line_height", b.line_height)));
    }
    if !b.text_shadows.is_empty() {
        let shadows: Vec<String> = b.text_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
        extra.push(format!("shadows: [{}]", shadows.join(", ")));
    }
    if extra.is_empty() { style(g.names, p.style()) } else { format!("{}.override({})", style(g.names, p.style()), extra.join(", ")) }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    fn page_code(text: Node) -> String {
        let mut p = Project::blank("Wrappers");
        p.pages[0].root.children.push(text);
        crate::codegen::page_file(&p, &p.pages[0]).text
    }

    /// A selectable or animated Text used to get its wrappers twice: Padding(SelectionArea(Padding(Text))).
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
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::Text).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["textAlign"]["choices"], serde_json::json!(["start", "center", "end", "justify"]));
        assert_eq!(props["text"]["default"], serde_json::json!("Hello World"));
    }
}
