pub(crate) use crate::widget::shader::*;
use crate::core::model::{ColorRef, Kind, Node};
use crate::render::shaders::{AnimationMode, Preset, preset, presets_for};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub(crate) static WRAPPER: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ShaderWrapper, panel: &PANEL, sections: &[], build: Some(build) };
pub(crate) static FILL: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ShaderFill, panel: &FILL_PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static FILL_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as fr;
    use crate::core::model::VarType;
    use egui::Id;
    let (k, id, theme) = (ctx.kind, ctx.id, ctx.theme);
    let fill = k == Kind::ShaderFill;
    let mut f = fr::Form::begin(ui);
    if fill {
        for (c, (label, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
            let cap = f.line_of(20.0, fr::FIELD);
            let bind = crate::core::bindings::field(k, label);
            fr::label_var(ui, f.x, cap, &ff(label), None, id, ctx.bindings, ctx.choices);
            let unit_key = format!("{key}_unit");
            let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
            if fr::units(ui, Id::new(("shader-units", id, key)), f.x + f.w, cap, &mut percent) {
                if percent { ctx.props.spec.insert(unit_key.clone(), "%".into()); } else { ctx.props.spec.remove(&unit_key); }
            }
            let cell = egui::Rect::from_min_size(egui::pos2(f.x, cap + 20.0), egui::vec2(f.w, fr::FIELD));
            if let Some((bkey, ty)) = bind { if fr::bound_chip(ui, cell, bkey, ty, ctx.bindings) { continue; } }
            use crate::core::model::SizeMode;
            let p = &mut *ctx.props;
            let (mode, v) = if c == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
            let value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
            let tip = if c == 0 { t!("build-panel-ff-rows-infinity-width") } else { t!("build-panel-ff-rows-infinity-height") };
            if let Some(new) = fr::size_field(ui, cell, Id::new(("shader-size", id, key)), value, true, &tip) {
                let (m, val) = match new { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
                if c == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
            }
        }
    }
    let cap = f.line();
    fr::label(ui, f.x, cap, &ff("Shader Mode"), color(ui, Role::FormTextMuted));
    let modes = ["Custom", "Preset"];
    let custom = ctx.props.shader().custom;
    if let Some(i) = fr::dropdown_named(ui, Id::new(("shader-mode", id)), f.full(cap + 19.0), &modes, if custom { 0 } else { 1 }) { ctx.props.shader_mut().custom = i == 0; }
    if ctx.props.shader().custom {
        let cap = f.line();
        fr::label(ui, f.x, cap, &ff("Shader Asset"), color(ui, Role::FormTextMuted));
        let cell = f.full(cap + 19.0);
        let s = ctx.props.shader_mut();
        let name = std::path::Path::new(&s.asset).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| ff("Unset"));
        let response = ui.interact(cell, Id::new(("shader-asset", id)), egui::Sense::click());
        fr::frame(ui, cell, color(ui, Role::BuildPanelListFill), false);
        ui.painter().text(egui::pos2(cell.left() + 10.0, cell.center().y), egui::Align2::LEFT_CENTER, &name, fr::font(13.0), color(ui, if s.asset.is_empty() { Role::FormTextMuted } else { Role::FormText }));
        if response.on_hover_text(&s.asset).clicked() {
            if let Some(file) = crate::studio::file_dialog::FileDialog::new().add_filter(&t!("build-panel-shader-fragment-shader"), &["frag"]).pick_file() { s.asset = file.to_string_lossy().to_string(); }
        }
        let count = s.uniforms.len();
        for i in 0..count {
            let v = ctx.props.shader().uniforms[i] as f64;
            if let Some(v) = fr::slider_row(ui, &mut f, id, &format!("uniform{i}"), &t!("build-panel-shader-uniform", number = (i + 1).to_string()), None, Some(v), 0.0..=10.0, ctx.bindings, ctx.choices) {
                ctx.props.shader_mut().uniforms[i] = v.unwrap_or(0.0) as f32;
            }
        }
        let top = f.custom(12.0, fr::FIELD, 10.0);
        let add = egui::Rect::from_min_size(egui::pos2(f.x, top), egui::vec2(120.0, fr::FIELD));
        let response = ui.interact(add, Id::new(("shader-add-uniform", id)), egui::Sense::click());
        fr::frame(ui, add, egui::Color32::TRANSPARENT, false);
        ui.painter().text(add.center(), egui::Align2::CENTER_CENTER, t!("build-panel-shader-add-uniform"), fr::font(13.0), color(ui, Role::FormText));
        if response.clicked() { ctx.props.shader_mut().uniforms.push(0.0); }
    } else {
        let cap = f.line();
        fr::label(ui, f.x, cap, &ff("Preset"), color(ui, Role::FormTextMuted));
        let options: Vec<&Preset> = presets_for(fill).collect();
        let labels: Vec<String> = options.iter().map(|p| ff(p.label)).collect();
        let names: Vec<&str> = labels.iter().map(String::as_str).collect();
        let current = options.iter().position(|o| o.id == ctx.props.shader().preset);
        let unset = ff("Unset");
        let shown = if current.is_none() { Some(unset.as_str()) } else { None };
        if let Some(i) = fr::dropdown_shown(ui, Id::new(("shader-preset", id)), f.full(cap + 19.0), &names, current.unwrap_or(0), shown) {
            crate::render::shaders::set_preset(ctx.props.shader_mut(), options[i].id);
        }
        if let Some(defs) = crate::render::shaders::params(&ctx.props.shader().preset) {
            for (is_color, i) in param_order(ctx.props.shader()) {
                if is_color {
                    let key = defs.colors.get(i).map(|(k, _)| k.as_str()).unwrap_or("");
                    let cap = f.line();
                    let bind: Option<(&'static str, VarType)> = (!key.is_empty()).then_some((key, VarType::Color));
                    fr::label_var(ui, f.x, cap, key, bind, id, ctx.bindings, ctx.choices);
                    let cell = f.left(cap + 19.0);
                    if !key.is_empty() && fr::bound_chip(ui, cell, key, VarType::Color, ctx.bindings) { continue; }
                    let c = ctx.props.shader().colors[i].1.clone();
                    let default = crate::render::shaders::default_params(&ctx.props.shader().preset).1.get(i).map(|(_, c)| c.clone()).unwrap_or(ColorRef::None);
                    if let Some(c) = fr::color_cell(ui, cell, ("shader-color", id, i), &c, theme, default, true) { ctx.props.shader_mut().colors[i].1 = c; }
                } else {
                    let key = defs.values.get(i).map(|(k, _)| k.as_str()).unwrap_or("");
                    let value = ctx.props.shader().values[i].1;
                    let (label, range) = match defs.ranges.get(key) { Some((label, min, max)) => (ff(label), *min..=*max), None => (key.to_string(), value.min(0.0)..=value.max(1.0)) };
                    let bind: Option<(&'static str, VarType)> = (!key.is_empty()).then_some((key, VarType::Double));
                    if let Some(v) = fr::slider_row(ui, &mut f, id, key, &label, bind, Some(value), range, ctx.bindings, ctx.choices) {
                        ctx.props.shader_mut().values[i].1 = v.unwrap_or(0.0);
                    }
                }
            }
        }
    }
    let on = ctx.props.spec.get("implicit").is_some_and(|v| v == "true");
    let cap_before = f.end;
    if let Some(v) = fr::bold_switch(ui, &mut f, Id::new(("shader-implicit", id)), &ff("Implicit Animated"), on, true) { ctx.props.spec.insert("implicit".into(), v.to_string()); }
    let _ = cap_before;
    if on {
        f.end -= 4.0;
        let cap = f.line();
        fr::label(ui, f.x, cap, &ff("Curve"), color(ui, Role::FormTextMuted));
        let curves = ["Linear", "Ease", "Ease In", "Ease Out", "Ease In Out", "Fast Out Slow In", "Bounce In", "Bounce Out", "Elastic In", "Elastic Out"];
        let current = ctx.props.spec.get("implicit_curve").cloned().unwrap_or_else(|| "Linear".into());
        let at = curves.iter().position(|c| *c == current).unwrap_or(0);
        if let Some(i) = fr::dropdown_named(ui, Id::new(("shader-implicit-curve", id)), f.full(cap + 19.0), &curves, at) { ctx.props.spec.insert("implicit_curve".into(), curves[i].into()); }
        let ms = ctx.props.spec.get("implicit_ms").and_then(|v| v.parse::<f64>().ok()).unwrap_or(500.0);
        if let Some(v) = fr::slider_row(ui, &mut f, id, "implicit_ms", &ff("Duration (ms)"), Some(("implicit_ms", VarType::Double)), Some(ms), 0.0..=5000.0, ctx.bindings, ctx.choices) {
            ctx.props.spec.insert("implicit_ms".into(), v.map(fr::decimal).unwrap_or_default());
        }
    }
    let s = ctx.props.shader_mut();
    let taps = !s.custom && preset(&s.preset).is_some_and(|p| p.taps);
    if taps {
        let cap = f.switch();
        fr::label(ui, f.x, cap, &ff("Interactive"), color(ui, Role::FormTextMuted));
        let mut v = s.interactive.unwrap_or(true);
        if fr::switch(ui, Id::new(("shader-interactive", id)), f.x + f.w, cap + 4.5, &mut v).changed() { s.interactive = Some(v); }
    }
    let cap = f.line();
    fr::label(ui, f.x, cap, &ff("Time Animation Behavior"), color(ui, Role::FormTextMuted));
    let labels: Vec<&str> = AnimationMode::ALL.iter().map(|m| m.label()).collect();
    let at = AnimationMode::ALL.iter().position(|m| *m == s.animation_mode).unwrap_or(1);
    if let Some(i) = fr::dropdown_named(ui, Id::new(("shader-anim", id)), f.full(cap + 19.0), &labels, at) { s.animation_mode = AnimationMode::ALL[i]; }
    match s.animation_mode {
        AnimationMode::Implicit => {
            let t = s.time as f64;
            if let Some(v) = fr::slider_row(ui, &mut f, id, "time", &ff("Time"), None, Some(t), 0.0..=10.0, ctx.bindings, ctx.choices) { ctx.props.shader_mut().time = v.unwrap_or(0.0) as f32; }
        }
        AnimationMode::Explicit => {
            let cap = f.line();
            fr::label(ui, f.x, cap, &ff("Animation Curve"), color(ui, Role::FormTextMuted));
            let curves = crate::action::CURVE_CHOICES;
            let current = s.curve.clone().unwrap_or_else(|| "Unset".into());
            let at = curves.iter().position(|c| *c == current).unwrap_or(0);
            if let Some(i) = fr::dropdown_named(ui, Id::new(("shader-curve", id)), f.full(cap + 19.0), curves, at) { s.curve = (curves[i] != "Unset").then(|| curves[i].to_string()); }
            for (key, label, default, max) in [("duration", "Duration (ms)", 2000.0, 10000.0), ("delay", "Delay (ms)", 0.0, 5000.0)] {
                let v = if key == "duration" { ctx.props.shader().duration_ms } else { ctx.props.shader().delay_ms }.unwrap_or(default) as f64;
                if let Some(v) = fr::slider_row(ui, &mut f, id, key, &ff(label), None, Some(v), 0.0..=max, ctx.bindings, ctx.choices) {
                    let s = ctx.props.shader_mut();
                    if key == "duration" { s.duration_ms = v.map(|v| v as f32); } else { s.delay_ms = v.map(|v| v as f32); }
                }
            }
            for (i, label) in ["Loop", "Reverse", "Invert"].into_iter().enumerate() {
                let cap = f.switch();
                fr::label(ui, f.x, cap, &ff(label), color(ui, Role::FormTextMuted));
                let s = ctx.props.shader_mut();
                let value = [&mut s.looping, &mut s.reverse, &mut s.invert];
                let v = value.into_iter().nth(i).unwrap();
                fr::switch(ui, Id::new(("shader-explicit", id, i)), f.x + f.w, cap + 4.5, v);
            }
            for (key, label, default) in [("range_start", "Range Start", 0.0), ("range_end", "Range End", 1.0)] {
                let v = if key == "range_start" { ctx.props.shader().range_start } else { ctx.props.shader().range_end }.unwrap_or(default) as f64;
                if let Some(v) = fr::slider_row(ui, &mut f, id, key, &ff(label), None, Some(v), 0.0..=1.0, ctx.bindings, ctx.choices) {
                    let s = ctx.props.shader_mut();
                    if key == "range_start" { s.range_start = v.map(|v| v as f32); } else { s.range_end = v.map(|v| v as f32); }
                }
            }
        }
        AnimationMode::Continuous => {}
    }
    if taps {
        let cap = f.switch();
        fr::label(ui, f.x, cap, &ff("Persist Taps"), color(ui, Role::FormTextMuted));
        let s = ctx.props.shader_mut();
        let mut v = s.persist_taps.unwrap_or(false);
        if fr::switch(ui, Id::new(("shader-persist", id)), f.x + f.w, cap + 4.5, &mut v).changed() { s.persist_taps = Some(v); }
        let (_, _) = fr::sub_title(ui, &mut f, id, &ff("Tap Animation"), 19.0, false);
        let cap = f.line();
        fr::label(ui, f.x, cap, &ff("Curve"), color(ui, Role::FormTextMuted));
        let curves = crate::action::CURVE_CHOICES;
        let tap = &mut ctx.props.shader_mut().tap;
        let current = tap.curve.clone().unwrap_or_else(|| "Unset".into());
        let at = curves.iter().position(|c| *c == current).unwrap_or(0);
        if let Some(i) = fr::dropdown_named(ui, Id::new(("shader-tap-curve", id)), f.full(cap + 19.0), curves, at) { tap.curve = (curves[i] != "Unset").then(|| curves[i].to_string()); }
        for (key, label, max) in [("tap_duration", "Duration (ms)", 10000.0), ("tap_delay", "Delay (ms)", 5000.0)] {
            let t = &ctx.props.shader().tap;
            let v = if key == "tap_duration" { t.duration_ms } else { t.delay_ms }.map(|v| v as f64);
            if let Some(v) = fr::slider_row(ui, &mut f, id, key, &ff(label), None, v, 0.0..=max, ctx.bindings, ctx.choices) {
                let t = &mut ctx.props.shader_mut().tap;
                if key == "tap_duration" { t.duration_ms = v.map(|v| v as f32); } else { t.delay_ms = v.map(|v| v as f32); }
            }
        }
        for (i, label) in ["Reverse", "Invert"].into_iter().enumerate() {
            let cap = f.switch();
            fr::label(ui, f.x, cap, &ff(label), color(ui, Role::FormTextMuted));
            let t = &mut ctx.props.shader_mut().tap;
            let mut v = if i == 0 { t.reverse } else { t.invert }.unwrap_or(false);
            if fr::switch(ui, Id::new(("shader-tap-switch", id, i)), f.x + f.w, cap + 4.5, &mut v).changed() { if i == 0 { t.reverse = Some(v); } else { t.invert = Some(v); } }
        }
        for (key, label, default) in [("tap_range_start", "Range Start", 0.0), ("tap_range_end", "Range End", 1.0)] {
            let t = &ctx.props.shader().tap;
            let v = if key == "tap_range_start" { t.range_start } else { t.range_end }.unwrap_or(default) as f64;
            if let Some(v) = fr::slider_row(ui, &mut f, id, key, &ff(label), None, Some(v), 0.0..=1.0, ctx.bindings, ctx.choices) {
                let t = &mut ctx.props.shader_mut().tap;
                if key == "tap_range_start" { t.range_start = v.map(|v| v as f32); } else { t.range_end = v.map(|v| v as f32); }
            }
        }
    }
    let cap = f.switch();
    fr::label(ui, f.x, cap, &ff("Cache"), color(ui, Role::FormTextMuted));
    let s = ctx.props.shader_mut();
    let mut v = s.cache.unwrap_or(false);
    if fr::switch(ui, Id::new(("shader-cache", id)), f.x + f.w, cap + 4.5, &mut v).on_hover_text(t!("build-panel-shader-cache-tip")).changed() { s.cache = Some(v); }
    f.finish(ui);
}
impl crate::render::layout::prim::CustomBox for ShaderFillBox {
    fn name(&self) -> &'static str {
        "RenderCustomPaint"
    }
    fn dry_layout(&self, c: crate::render::layout::Constraints) -> crate::render::layout::Size {
        let w = self.w.unwrap_or(if c.max_w.is_finite() { c.max_w } else { 200.0 });
        let h = self.h.unwrap_or(if c.max_h.is_finite() { c.max_h } else { 200.0 });
        c.constrain(crate::render::layout::Size::new(w, h))
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::{compose, prim::Prim, reserved, tree::Paint};
    let p = &n.props;
    if n.kind == Kind::ShaderWrapper {
        let child = reserved::one_or(cx, n.children.first(), |cx| compose::container(&mut cx.tree, Default::default()));
        return compose::proxy(&mut cx.tree, Paint::None, Some(child), "ShaderWrap");
    }
    let dim = |key: &str, mode, value| cx.dimension(p, key, mode, value).filter(|d| d.is_finite());
    let (w, h) = (dim("width", p.width_mode, p.width), dim("height", p.height_mode, p.height));
    let fill = compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(ShaderFillBox { w, h })), None, "RenderCustomPaint");
    let fill = reserved::painted(cx, n, fill, 0);
    compose::proxy(&mut cx.tree, Paint::None, Some(fill), "LayoutBuilder")
}
