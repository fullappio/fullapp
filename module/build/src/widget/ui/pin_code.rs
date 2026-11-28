pub(crate) use crate::widget::pin_code::*;
use crate::export::codegen::Gen;
use crate::core::model::{Kind, Node, VarType};
use crate::editor::property::widget_specs::{CURVES, MAIN6};
use crate::editor::tone::ff;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::PinCode, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 1] = [Section::Titled("Pin Code Text Style", "text style font", &[Row::Editor(Editor::Custom(text_style))])];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    use crate::editor::property::widget_specs as ws;
    let k = Kind::PinCode;
    fine::body(ui, |ui, lay| {
        let len = ctx.props.columns() as f32;
        if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Pin Length"), Some(("columns", VarType::Integer)), Some(len), true) { *ctx.props.columns_mut() = v.max(1.0) as _; }
        lay.next(ROW);
        for (label, key, options) in [("Keyboard Type", "keyboard", &["Number", "Visible Password"][..]), ("Animation", "animation", &["Slide", "Fade", "Scale", "None"][..]), ("Animation Curve", "curve", CURVES)] {
            choice(ui, lay, ctx, label, key, options);
        }
        let duration = ws::opt(ctx.props, k, "duration");
        if let Some(v) = b::slider_row(ui, lay, ctx, &ff("Animation Duration (ms)"), Some(("duration", VarType::Integer)), duration, 2000.0) {
            ctx.props.spec.insert("duration".into(), v.map(|v| (v as i64).to_string()).unwrap_or_default());
        }
        switch(ui, lay, ctx, "Obscure Text", "obscure", true);
        choice(ui, lay, ctx, "Obscuring Character", "obscuring", &["*", "●", "•", "#"]);
        switch(ui, lay, ctx, "Blink When Obscuring", "blink", true);
        number(ui, lay, ctx, lay.x, "Blink Duration", "blink_ms", true, true);
        lay.next(ROW);
        switch(ui, lay, ctx, "Hint Text", "hint", false);
        if ws::on(ctx.props, k, "hint") { choice(ui, lay, ctx, "Hint Character", "hint_char", &["●", "*", "-", "_"]); }
        switch(ui, lay, ctx, "Auto Focus", "autofocus", false);
        switch(ui, lay, ctx, "Auto Fill", "autofill", false);
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Pin Code Alignment"));
        let current = ws::text(ctx.props, k, "align");
        let at = MAIN6.iter().position(|(_, l)| *l == current).unwrap_or(3);
        let bar = egui::Rect::from_min_size(egui::pos2(lay.x, lay.y + 18.0), egui::vec2(lay.w, 30.0));
        let tips: Vec<String> = MAIN6.iter().map(|(_, l)| ff(l)).collect();
        let shown: Vec<(char, &str)> = MAIN6.iter().zip(&tips).map(|((g, _), t)| (*g, t.as_str())).collect();
        if let Some(i) = fine::icon_bar(ui, bar, egui::Id::new(("pin-align", ctx.id)), &shown, at) { ctx.props.spec.insert("align".into(), MAIN6[i].1.into()); }
        lay.next(58.0);
        choice(ui, lay, ctx, "Pin Field Shape", "shape", &["Box", "Circle", "Underline"]);
        let r = b::right(lay);
        number(ui, lay, ctx, lay.x, "Field Height", "field_h", true, false);
        number(ui, lay, ctx, r, "Field Width", "field_w", true, false);
        lay.next(ROW);
        number(ui, lay, ctx, lay.x, "Border Radius", "radius", true, false);
        number(ui, lay, ctx, r, "Border Width", "border_w", true, false);
        lay.next(ROW);
        color(ui, lay, ctx, lay.x, "Active Color", "active");
        color(ui, lay, ctx, r, "Inactive Color", "inactive");
        lay.next(ROW);
        color(ui, lay, ctx, lay.x, "Selected Color", "selected");
        color(ui, lay, ctx, r, "Background Color", "background");
        lay.next(ROW);
        number(ui, lay, ctx, lay.x, "Error Text Height", "error_h", false, false);
        number(ui, lay, ctx, r, "Error Border Width", "error_w", true, false);
        lay.next(ROW);
        color(ui, lay, ctx, lay.x, "Error Border Color", "error_color");
        lay.next(ROW);
        switch(ui, lay, ctx, "Read Only", "read_only", true);
        switch(ui, lay, ctx, "Haptic Feedback", "haptic", true);
        switch(ui, lay, ctx, "Enable Active Fill", "active_fill", true);
        if ws::on(ctx.props, k, "active_fill") {
            color(ui, lay, ctx, lay.x, "Active Fill Color", "active_fill_color");
            color(ui, lay, ctx, r, "Inactive Fill Color", "inactive_fill_color");
            lay.next(ROW);
            color(ui, lay, ctx, lay.x, "Selected Fill Color", "selected_fill_color");
            lay.next(ROW);
        }
        switch(ui, lay, ctx, "Show Cursor", "cursor", false);
        if ws::on(ctx.props, k, "cursor") {
            color(ui, lay, ctx, lay.x, "Cursor Color", "cursor_color");
            lay.next(ROW);
            lay.space(-2.0);
        } else {
            lay.space(10.0);
        }
    });
}
fn choice(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, label: &str, key: &str, options: &[&str]) {
    let current = crate::editor::property::widget_specs::text(ctx.props, Kind::PinCode, key);
    let at = options.iter().position(|o| *o == current).unwrap_or(0);
    let shown: Vec<String> = options.iter().map(|o| ff(o)).collect();
    let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
    if let Some(i) = super::form_b::list_row(ui, lay, ctx, &ff(label), None, &shown, at) { ctx.props.spec.insert(key.into(), options[i].into()); }
}
fn switch(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, label: &str, key: &'static str, var: bool) {
    let mut on = crate::editor::property::widget_specs::on(ctx.props, Kind::PinCode, key);
    if super::form_b::switch(ui, lay, ctx, &ff(label), var.then_some((key, VarType::Boolean)), &mut on) { ctx.props.spec.insert(key.into(), on.to_string()); }
}
fn number(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, x: f32, label: &str, key: &'static str, var: bool, whole: bool) {
    let value = crate::editor::property::widget_specs::opt(ctx.props, Kind::PinCode, key);
    let ty = if whole { VarType::Integer } else { VarType::Double };
    if let Some(v) = super::form_b::number(ui, lay, ctx, x, super::fine::HALF, &ff(label), var.then_some((key, ty)), value, whole) {
        ctx.props.spec.insert(key.into(), v.map(|v| if whole { (v as i64).to_string() } else { v.to_string() }).unwrap_or_default());
    }
}
fn color(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, x: f32, label: &str, key: &'static str) {
    let mut c = crate::editor::property::widget_specs::color(ctx.props, Kind::PinCode, key);
    if super::form_b::color(ui, lay, ctx, x, &ff(label), Some((key, VarType::Color)), &mut c) { ctx.props.spec.insert(key.into(), crate::editor::property::widget_specs::encode_color(&c)); }
}
fn text_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: true, color: "Primary Text" }));
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::forms::{self as f, Dart};
    use crate::render::layout::prim::Prim;
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let h = d.call("pinTheme").and_then(|t| t.num("fieldHeight")).unwrap_or(50.0);
    let space = d.num("errorTextSpace").unwrap_or(16.0);
    let leaf = crate::render::layout::compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(f::MaxOr { w: 0.0, h: h + space })), None, "PinCodeTextField");
    cx.special.insert(leaf, crate::render::layout::build::Special::Paint(std::rc::Rc::new(n.clone()), 0));
    crate::render::layout::compose::sized_box(&mut cx.tree, None, Some(h + space), Some(leaf))
}
pub fn paint(this: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use crate::core::model::ColorRef;
    use egui::{pos2, vec2, Align2, CornerRadius, FontId, Rect, Stroke, StrokeKind};
    let p = &n.props;
    let s = this.s;
    let painter = &this.painter;
        use crate::editor::property::widget_specs as ws;
        let k = Kind::PinCode;
        let typed = this.rt(n.id).map(|r| r.text.clone()).unwrap_or_default();
        let count = p.columns().max(1) as usize;
        let (fw, fh) = (ws::num(p, k, "field_w").max(8.0) * s, ws::num(p, k, "field_h").max(8.0) * s);
        let bw = ws::num(p, k, "border_w").max(0.0) * s;
        let radius = CornerRadius::same((ws::num(p, k, "radius") * s).clamp(0.0, 255.0) as u8);
        let shape = ws::text(p, k, "shape");
        let align = ws::text(p, k, "align");
        let total = count as f32 * fw;
        let free = (rect.width() - total).max(0.0);
        let (start, gap) = match align.as_str() {
            "Start" => (0.0, 10.0 * s),
            "End" => (free - 10.0 * s * (count as f32 - 1.0), 10.0 * s),
            "Center" => ((free - 10.0 * s * (count as f32 - 1.0)) / 2.0, 10.0 * s),
            "Space Between" => (0.0, if count > 1 { free / (count as f32 - 1.0) } else { 0.0 }),
            "Space Around" => (free / count as f32 / 2.0, free / count as f32),
            _ => (free / (count as f32 + 1.0), free / (count as f32 + 1.0)),
        };
        let background = ws::color(p, k, "background");
        let font_px = if p.font_size() > 0.0 { p.font_size() } else if p.style().is_empty() || p.style() == "Body Medium" { 14.0 } else { 16.0 } * s;
        let text_col = if *p.color() == ColorRef::None { this.tc("Primary Text") } else { this.color(p.color()) };
        for i in 0..count {
            let r = Rect::from_min_size(pos2(rect.left() + start.max(0.0) + i as f32 * (fw + gap), rect.top()), vec2(fw, fh));
            let ch = typed.chars().nth(i);
            let focused = i == typed.chars().count() && this.preview;
            let col = if focused { this.sc(p, k, "selected") } else if ch.is_some() { this.sc(p, k, "active") } else { this.sc(p, k, "inactive") };
            let fill = if background != ColorRef::None { Some(this.color(&background)) }
                else if ws::on(p, k, "active_fill") && ch.is_some() { Some(col.gamma_multiply(0.15)) } else { None };
            match shape.as_str() {
                "Circle" => {
                    let rr = fw.min(fh) / 2.0;
                    if let Some(f) = fill { painter.circle_filled(r.center(), rr, f); }
                    painter.circle_stroke(r.center(), rr - bw / 2.0, Stroke::new(bw, col));
                }
                "Underline" => {
                    if let Some(f) = fill { painter.rect_filled(r, CornerRadius::ZERO, f); }
                    painter.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(bw.max(1.0), col));
                }
                _ => {
                    if let Some(f) = fill { painter.rect_filled(r, radius, f); }
                    painter.rect_stroke(r, radius, Stroke::new(bw, col), StrokeKind::Inside);
                }
            }
            let shown = match ch {
                Some(_) if ws::on(p, k, "obscure") => Some(ws::text(p, k, "obscuring")),
                Some(c) => Some(c.to_string()),
                None if ws::on(p, k, "hint") => Some(ws::text(p, k, "hint_char")),
                None => None,
            };
            if let Some(t) = shown {
                let c = if ch.is_some() { text_col } else { super::content_c::PIN_CODE_HINT };
                if ch.is_none() && t == "●" { painter.circle_filled(r.center(), 6.0 * s, c); }
                else { painter.text(r.center(), Align2::CENTER_CENTER, t, crate::render::atlas_safe_font(painter.ctx(), FontId::proportional(font_px)), c); }
            }
            if this.preview && focused && ch.is_none() && ws::on(p, k, "cursor") && !ws::on(p, k, "read_only") {
                painter.ctx().request_repaint_after(std::time::Duration::from_millis(250));
                if (this.time * 2.0) as i64 % 2 == 0 {
                    let caret = match ws::color(p, k, "cursor_color") { ColorRef::None => this.sc(p, k, "selected"), c => this.color(&c) };
                    painter.line_segment([r.center() - vec2(0.0, font_px * 0.6), r.center() + vec2(0.0, font_px * 0.6)], Stroke::new(2.0 * s, caret));
                }
            }
        }
}
