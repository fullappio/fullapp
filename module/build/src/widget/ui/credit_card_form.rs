pub(crate) use crate::widget::credit_card_form::*;
use crate::export::codegen::Gen;
use crate::core::model::{Kind, Node, VarType};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row, Section};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::CreditCardForm, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 2] = [
    Section::Titled("Text Style", "text style font", &[Row::Editor(Editor::Custom(text_style))]),
    Section::Titled("Input Decoration Properties", "input border type filled border color fill color width radius content padding dense", &[Row::Editor(Editor::Custom(decoration))]),
];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        lay.y += 5.0;
        switch(ui, lay, ctx, "Obscure Card Number", "obscure_number", true);
        lay.space(2.0);
        switch(ui, lay, ctx, "Obscure CVV", "obscure_cvv", true);
        lay.space(3.0);
        let v = crate::editor::property::widget_specs::opt(ctx.props, Kind::CreditCardForm, "spacing");
        if let Some(v) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Line Spacing"), Some(("spacing", VarType::Double)), v, false) {
            ctx.props.spec.insert("spacing".into(), v.map(|v| v.to_string()).unwrap_or_default());
        }
        lay.next(ROW);
        lay.space(-10.0);
    });
}
fn text_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: false, color: "Primary Text" }));
}
fn decoration(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    use crate::editor::property::widget_specs as ws;
    let k = Kind::CreditCardForm;
    fine::body(ui, |ui, lay| {
        let types = ["Underline", "Outline", "None"];
        let current = ws::text(ctx.props, k, "border_type");
        let at = types.iter().position(|t| *t == current).unwrap_or(1);
        let names = types.map(ff);
        let shown = [names[0].as_str(), names[1].as_str(), names[2].as_str()];
        if let Some(i) = b::list_row(ui, lay, ctx, &ff("Input Border Type"), None, &shown, at) { ctx.props.spec.insert("border_type".into(), types[i].into()); }
        switch(ui, lay, ctx, "Filled", "filled", false);
        let mut border = ws::color(ctx.props, k, "border");
        if b::color(ui, lay, ctx, lay.x, &ff("Border Color"), Some(("border", VarType::Color)), &mut border) { ctx.props.spec.insert("border".into(), ws::encode_color(&border)); }
        if ws::on(ctx.props, k, "filled") {
            let mut fill = ws::color(ctx.props, k, "fill");
            let r = b::right(lay);
            if b::color(ui, lay, ctx, r, &ff("Fill Color"), None, &mut fill) { ctx.props.spec.insert("fill".into(), ws::encode_color(&fill)); }
        }
        lay.next(ROW);
        let w = ws::opt(ctx.props, k, "border_w");
        if let Some(v) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Border Width"), Some(("border_w", VarType::Double)), w, false) {
            ctx.props.spec.insert("border_w".into(), v.map(|v| v.to_string()).unwrap_or_default());
        }
        lay.next(ROW);
        b::radius_spec(ui, lay, ctx, "radius");
        let mut pad = ws::pad(ctx.props, k, "content_pad");
        if b::padding(ui, lay, ctx, &[ff("Content").as_str(), ff("Padding").as_str()], "card-content-padding", &mut pad) {
            ctx.props.spec.insert("content_pad".into(), pad.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","));
        }
        switch(ui, lay, ctx, "Dense", "dense", false);
    });
}
fn switch(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, label: &str, key: &'static str, var: bool) {
    let mut on = crate::editor::property::widget_specs::on(ctx.props, Kind::CreditCardForm, key);
    if super::form_b::switch(ui, lay, ctx, &ff(label), var.then_some((key, VarType::Boolean)), &mut on) { ctx.props.spec.insert(key.into(), on.to_string()); }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::forms::{self as f, Dart};
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let spacing = d.num("spacing").unwrap_or(12.0);
    let style = d.get("textStyle").map(str::to_string).unwrap_or_else(|| crate::export::codegen::style("bodyMedium"));
    let align = d.get("textAlign").unwrap_or("TextAlign.start").to_string();
    let side = format!("BorderSide(color: {}, width: {})", d.get("borderColor").unwrap_or("Color(0x00000000)"), d.get("borderWidth").unwrap_or("1.0"));
    let unbordered = !cx.preview() && d.get("borderColor").is_none();
    let border = match d.get("borderType").and_then(f::dart_string).as_deref() {
        _ if unbordered => format!("UnderlineInputBorder(borderSide: {side})"),
        Some("None") => "InputBorder.none".to_string(),
        Some("Underline") => format!("UnderlineInputBorder(borderSide: {side})"),
        _ => format!("OutlineInputBorder(borderSide: {side}, borderRadius: BorderRadius.circular({}))", d.get("borderRadius").unwrap_or("8.0")),
    };
    let editor = !cx.preview();
    let field = |cx: &mut crate::render::layout::BuildCx, label: &str, obscure: bool, sample: &str| {
        let decoration = format!(
            "InputDecoration(labelText: '{label}', filled: {}, fillColor: {}, border: {border}, enabledBorder: {border}, contentPadding: {}, isDense: {})",
            d.get("filled").unwrap_or("true"),
            d.get("fillColor").unwrap_or("null"),
            d.get("contentPadding").unwrap_or("null"),
            d.get("dense").unwrap_or("false"),
        );
        let tff = Dart::parse(&format!("TextFormField(obscureText: {obscure}, style: {style}, textAlign: {align}, decoration: {decoration})")).unwrap_or_default();
        let field = f::text_form_field(cx, &tff, if editor { sample } else { "" }, None, None);
        if !editor { return field; }
        let mut span = crate::render::layout::style::dart_span(cx, &style, label.to_string(), crate::render::layout::style::BODY_MEDIUM);
        span.font_size = 12.0;
        span.letter_spacing = None;
        let text = f::text(cx, span, crate::render::layout::text::TextAlign::Start, Some(1), false, crate::render::layout::prim::TextOverflow::Clip);
        let text = compose::positioned(&mut cx.tree, crate::render::layout::tree::Positioned { left: Some(12.0), top: Some(8.0), ..Default::default() }, text);
        compose::stack(&mut cx.tree, crate::render::layout::prim::StackSpec { alignment: crate::render::layout::Alignment::new(-1.0, -1.0), fit: crate::render::layout::prim::StackFit::Loose, clip: false }, &[field, text])
    };
    let number = field(cx, "Card number", d.flag("obscureNumber").unwrap_or(true), "4242424242424242");
    let gap = compose::sized_box(&mut cx.tree, None, Some(spacing), None);
    let expiry = field(cx, if editor { "Exp. Date" } else { "MM/YY" }, false, "12/34");
    let expiry = compose::expanded(&mut cx.tree, 1, expiry);
    let between = compose::sized_box(&mut cx.tree, Some(spacing), None, None);
    let cvv = field(cx, "CVV", d.flag("obscureCvv").unwrap_or(false), "123");
    let cvv = compose::expanded(&mut cx.tree, 1, cvv);
    let row = compose::flex(&mut cx.tree, crate::render::layout::prim::FlexSpec::default(), &[expiry, between, cvv]);
    f::column_min(cx, &[number, gap, row])
}
