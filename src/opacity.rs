//! Opacity controls recovered from the original generic widget wrappers.
//! Original capture 250 and evidence/page-visibility record the provenance.
use crate::{bindings::{Choice, Input}, model::{Project, VarType}, render::Runtime};
use egui::{Context, Id, Ui, Vec2};
use serde::{Deserialize, Serialize};

pub const DEFAULT_DURATION_MS: f64 = 300.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Opacity {
    pub value: Input,
    pub animation: Option<OpacityAnimation>,
}

impl Default for Opacity {
    fn default() -> Self {
        Self { value: Input::literal(VarType::Double, "1.0"), animation: None }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpacityAnimation {
    pub duration: Input,
    pub curve: String,
}

impl Default for OpacityAnimation {
    fn default() -> Self {
        Self { duration: Input::literal(VarType::Double, DEFAULT_DURATION_MS.to_string()), curve: "Ease In Out".into() }
    }
}

impl Opacity {
    // nodeHasOpacitySet 0x18d800: variables need a wrapper; literal 1 does not.
    pub fn is_set(&self) -> bool {
        self.value.variable.is_some() || self.value.value.parse::<f64>().unwrap_or(1.0) != 1.0
    }

    // AnimatedOpacityProperty enable callback 0x24b9ea4 creates a fresh
    // 300 ms / EASE_IN_OUT configuration. Disabling clears that message.
    pub fn set_animated(&mut self, enabled: bool) {
        self.animation = enabled.then(OpacityAnimation::default);
    }
}

pub fn ui(ui: &mut Ui, opacity: &mut Opacity, choices: &[Choice]) {
    if opacity.value.variable.is_some() {
        crate::inspector::input_ui(ui, "Opacity", &mut opacity.value, choices);
    } else {
        crate::settings_ui::row(ui, 16.0, |ui| {
            // A text-high row: the bind glyph mustn't make it button-high (right/live/*-0).
            ui.spacing_mut().interact_size.y = 16.0;
            ui.spacing_mut().item_spacing.x = 6.0;
            let label = ui.add(egui::Label::new(egui::RichText::new("Opacity").color(crate::app::MUTED).size(crate::right::ROW_LABEL)).sense(egui::Sense::click()));
            // The bind glyph (NewFFIcons e986) opens the variables, as "Set from Variable".
            let bind = egui::RichText::new('\u{e986}'.to_string()).font(egui::FontId::new(13.0, egui::FontFamily::Name("flutterflow-icons".into())))
                .color(egui::Color32::from_rgb(0xF0, 0x9A, 0x6A));
            let glyph = ui.add(egui::Button::new(bind).frame(false));
            // « Set from Variable » (Type: Double) beside the panel, from the label or the glyph (crate::page_panel).
            crate::page_panel::opacity_variable(ui, &label.union(glyph.clone()), glyph.rect.center(), opacity, choices);
        });
        let mut value = opacity.value.value.parse::<f64>().unwrap_or(1.0);
        // 6 under the label row: the rail from 10 in to 13 before the field, the field 96 × 32 ending 1 before the content's
        // edge, edged #2E333A, its text 11 in (03-column/01-panneau-haut: rail 1310–1468, field 1481–1576).
        ui.add_space(6.0 - ui.spacing().item_spacing.y);
        let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::hover());
        let field_rect = egui::Rect::from_min_max(egui::pos2(row.right() - 97.0, row.top()), egui::pos2(row.right() - 1.0, row.bottom()));
        let rail = egui::Rect::from_min_max(egui::pos2(row.left() + 2.0, row.center().y - 10.0), egui::pos2(field_rect.left() - 5.0, row.center().y + 10.0));
        let slider = ui.new_child(egui::UiBuilder::new().max_rect(rail)).scope(|ui| { ui.spacing_mut().slider_width = rail.width(); slider(ui, &mut value) }).inner;
        ui.painter().rect_stroke(field_rect, 8, egui::Stroke::new(1.0, crate::right::HEAD_FIELD_EDGE), egui::StrokeKind::Inside);
        // The text typed is kept while the field has the focus (« 0. » on the way to « 0.5 »), the value shown otherwise;
        // Enter keeps the focus (01-page/76-opacite-saisie).
        let draft_id = egui::Id::new(("opacity-field-draft", ui.id()));
        let focused = ui.memory(|m| m.focused()).is_some_and(|f| ui.data(|d| d.get_temp::<egui::Id>(draft_id.with("edit"))) == Some(f));
        let mut text = if focused { ui.data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| format!("{value:.1}")) } else { format!("{value:.1}") };
        let field = ui.new_child(egui::UiBuilder::new().max_rect(field_rect.shrink2(egui::vec2(11.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center))).scope(|ui| {
            ui.visuals_mut().override_text_color = Some(crate::app::TEXT);
            ui.add(egui::TextEdit::singleline(&mut text).id_salt("opacity-field").return_key(None).frame(false).margin(egui::Margin::ZERO).font(egui::FontId::proportional(13.0)).desired_width(field_rect.width() - 22.0))
        }).inner;
        ui.data_mut(|d| d.insert_temp(draft_id.with("edit"), field.id));
        if field.has_focus() { ui.data_mut(|d| d.insert_temp(draft_id, text.clone())); } else { ui.data_mut(|d| d.remove::<String>(draft_id)); }
        if field.changed() { if let Ok(v) = text.trim().parse::<f64>() { value = v.clamp(0.0, 1.0); } }
        if slider.changed() || field.changed() { opacity.value.value = value.to_string(); }
    }
    if let Some(animation) = opacity.animation.as_mut() {
        crate::inspector::input_ui(ui, "Duration (ms)", &mut animation.duration, choices);
        egui::ComboBox::from_id_salt("opacity-curve").selected_text(&animation.curve).show_ui(ui, |ui| {
            for curve in crate::inspector::ANIMATION_CURVES { ui.selectable_value(&mut animation.curve, (*curve).into(), *curve); }
        });
        if ui.small_button("Remove Animated Opacity").clicked() { opacity.set_animated(false); }
    } else {
        // Original tooltip at PP+0x1aa1c0 restricts this control to variables.
        let bound = opacity.value.variable.is_some();
        ui.add_space(8.0 - ui.spacing().item_spacing.y);
        let response = crate::settings_ui::add_animated(ui, "Add Animated Opacity", bound);
        if response.clicked() { opacity.set_animated(true); }
        if !bound { crate::right::panel_tip_wrapped(ui, response.id, response.rect, response.hovered(), "Only opacity values set from variables can be animated", 400.0, false); }
    }
}

/// The same rail for a value from 0 to `max` (Border Radius: 0…24, right/strips/listtile shows 8.0
/// a third along); larger typed values pin the knob at the end.
pub(crate) fn value_slider(ui: &mut egui::Ui, value: &mut f32, max: f32, name: &str) -> egui::Response {
    let mut share = (*value / max).clamp(0.0, 1.0) as f64;
    let before = share;
    let mut response = slider(ui, &mut share);
    if share != before { *value = ((share as f32) * max).round(); response.mark_changed(); }
    response.widget_info(|| egui::WidgetInfo::slider(true, *value as f64, name));
    response
}

/// The Opacity's rail for another 0…1 value (the uniform padding: crate::common_props).
pub(crate) fn rail(ui: &mut egui::Ui, value: &mut f64) -> egui::Response { slider(ui, value) }

/// The capture's slider: a 4-high rail, accent up to the value, a white 7-radius knob.
fn slider(ui: &mut egui::Ui, value: &mut f64) -> egui::Response {
    let width = ui.spacing().slider_width;
    let (rect, mut response) = ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::click_and_drag());
    let (left, right) = (rect.left() + 8.0, rect.right() - 8.0);
    if let Some(pos) = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked()) {
        let v = (((pos.x - left) / (right - left)) as f64).clamp(0.0, 1.0);
        let v = (v * 100.0).round() / 100.0;
        if v != *value { *value = v; response.mark_changed(); }
    }
    fullapp_kit::ui::paint_slider(ui, rect, value.clamp(0.0, 1.0) as f32);
    response.widget_info(|| egui::WidgetInfo::slider(true, *value, "Opacity"));
    response
}

pub fn dart_open(opacity: &Opacity, project: &Project) -> Option<String> {
    if !opacity.is_set() { return None; }
    let value = dart_number(&opacity.value, project, 1.0);
    Some(if let Some(animation) = &opacity.animation {
        let duration = dart_number(&animation.duration, project, DEFAULT_DURATION_MS);
        // Equivalent to the original num.ms extension, including fractional ms.
        let curve = match animation.curve.as_str() {
            "Ease In" => "easeIn", "Ease Out" => "easeOut", "Bounce" => "bounceOut",
            "Elastic" => "elasticOut", "Linear" => "linear", "Ease In Out Quint" => "easeInOutQuint", _ => "easeInOut",
        };
        format!("AnimatedOpacity(opacity: {value}, duration: Duration(microseconds: (({duration}) * 1000).round()), curve: Curves.{curve}, child:")
    } else {
        format!("Opacity(opacity: {value}, child:")
    })
}

fn dart_number(input: &Input, project: &Project, fallback: f64) -> String {
    input.variable.as_ref().map(|v| format!("({}).toDouble()", crate::variable_sources::dart(v, project)))
        .unwrap_or_else(|| format!("{:?}", input.value.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(fallback)))
}

fn number(input: &Input, project: &Project, rt: &Runtime, viewport: Vec2, dark: bool, fallback: f64) -> f64 {
    input.variable.as_ref().and_then(|v| crate::variable_sources::evaluate(v, Some(project), rt, viewport, dark))
        .unwrap_or_else(|| input.value.clone()).parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(fallback)
}

#[derive(Clone, Copy)]
struct Motion { from: f32, target: f32, start: f64 }
impl Motion {
    fn sample(self, time: f64, seconds: f64, curve: &str) -> f32 {
        let progress = if seconds > 0.0 { ((time - self.start) / seconds).clamp(0.0, 1.0) as f32 } else { 1.0 };
        self.from + (self.target - self.from) * crate::inspector::curve(curve, progress)
    }
}

/// egui's paint adapter uses per-shape alpha; Flutter export uses real composited opacity.
pub fn native(opacity: &Opacity, ctx: &Context, id: Id, project: &Project, rt: &Runtime, viewport: Vec2, dark: bool, preview: bool, time: f64) -> f32 {
    let target = number(&opacity.value, project, rt, viewport, dark, 1.0) as f32;
    let Some(animation) = opacity.animation.as_ref().filter(|_| preview && opacity.is_set()) else {
        ctx.data_mut(|d| d.remove::<Motion>(id));
        return target.clamp(0.0, 1.0);
    };
    let seconds = number(&animation.duration, project, rt, viewport, dark, DEFAULT_DURATION_MS) / 1000.0;
    let mut motion = ctx.data_mut(|d| d.get_temp::<Motion>(id)).unwrap_or(Motion { from: target, target, start: time });
    if motion.target != target {
        motion = Motion { from: motion.sample(time, seconds, &animation.curve), target, start: time };
    }
    let value = motion.sample(time, seconds, &animation.curve).clamp(0.0, 1.0);
    if time < motion.start + seconds { ctx.request_repaint(); }
    ctx.data_mut(|d| d.insert_temp(id, motion));
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::FlowApp, audit::ui_test::click, bindings::{Binding, Source}, model::*};

    #[test]
    fn opacity_projects_roundtrip_and_previous_files_remain_opaque() {
        let project = crate::audit::opacity_fixture();
        let mut json = serde_json::to_value(&project).unwrap();
        let restored: Project = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(restored.pages, project.pages);
        for page in json["pages"].as_array_mut().unwrap() {
            page.as_object_mut().unwrap().remove("opacity");
            fn clear(node: &mut serde_json::Value) {
                node["props"].as_object_mut().unwrap().remove("opacity");
                for child in node["children"].as_array_mut().unwrap() { clear(child); }
            }
            clear(&mut page["root"]);
        }
        let old: Project = serde_json::from_value(json).unwrap();
        assert!(old.pages.iter().all(|p| p.opacity == Opacity::default() && p.root.props.opacity == Opacity::default()));
    }

    #[test]
    fn native_variable_changes_animate_from_current_value_without_fading_on_mount() {
        let mut project = Project::blank("Opacity");
        project.app_state.push(Variable::new("alpha", VarType::Double, "0.8"));
        let mut rt = Runtime::from_project(&project);
        let mut opacity = Opacity::default();
        opacity.value.variable = Some(Box::new(Binding::new(Source::AppState, "alpha")));
        opacity.set_animated(true);
        opacity.animation.as_mut().unwrap().curve = "Linear".into();
        let ctx = Context::default();
        let id = Id::new("opacity-test");
        let sample = |rt: &Runtime, time| native(&opacity, &ctx, id, &project, rt, Vec2::ZERO, false, true, time);
        assert!((sample(&rt, 0.0) - 0.8).abs() < 0.0001);
        rt.app_state.insert("alpha".into(), "0.2".into());
        assert!((sample(&rt, 1.0) - 0.8).abs() < 0.0001);
        assert!((sample(&rt, 1.15) - 0.5).abs() < 0.0001);
        rt.app_state.insert("alpha".into(), "1.0".into());
        assert!((sample(&rt, 1.15) - 0.5).abs() < 0.0001);
        assert!((sample(&rt, 1.45) - 1.0).abs() < 0.0001);
    }

    #[test]
    fn page_and_widget_controls_require_variable_and_reset_original_animation_defaults() {
        fn press(ctx: &Context, app: &mut FlowApp, size: [f32;2], label: &str) {
            for _ in 0..4 { crate::audit::ui_test::frame(ctx, app, size, vec![]); }
            let output = crate::audit::ui_test::frame(ctx, app, size, vec![]);
            fn positions(shape: &egui::Shape, label: &str, result: &mut Vec<egui::Pos2>) {
                match shape {
                    egui::Shape::Text(text) if text.galley.job.text == label => result.push(text.pos + text.galley.size()/2.0),
                    egui::Shape::Vec(shapes) => for shape in shapes { positions(shape, label, result); },
                    _ => {}
                }
            }
            let mut found = vec![];
            for shape in output.shapes { positions(&shape.shape, label, &mut found); }
            let pos = *found.last().unwrap_or_else(|| panic!("{label} missing"));
            assert!(pos.y < size[1] && pos.x < size[0]);
            crate::audit::ui_test::click_at(ctx, app, size, pos);
        }
        for (size, page_scope) in [[1100.0,700.0],[1600.0,1000.0]].into_iter().flat_map(|s| [(s,true),(s,false)]) {
            let ctx = Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            app.project.open(crate::audit::opacity_fixture());
            app.editing = crate::app::Editing::Page(app.project.pages[usize::from(page_scope)].id);
            app.selected = (!page_scope).then_some(app.project.pages[0].root.children[1].id);
            app.prop_query = "opacity".into();
            fn current(app: &mut FlowApp, page: bool) -> &mut Opacity {
                let (editing, selected) = (app.editing, app.selected);
                let p = app.project.setup();
                let crate::app::Editing::Page(id) = editing else { unreachable!() };
                let page_of = p.pages.iter_mut().find(|p| p.id == id).unwrap();
                if page { &mut page_of.opacity } else { &mut page_of.root.find_mut(selected.unwrap()).unwrap().props.opacity }
            }
            *current(&mut app,page_scope) = Opacity::default();
            press(&ctx, &mut app, size, "Add Animated Opacity");
            assert!(current(&mut app,page_scope).animation.is_none(), "Literal opacity must not enable animation");
            current(&mut app,page_scope).value.variable = Some(Box::new(Binding::new(Source::AppState, "alpha")));
            press(&ctx, &mut app, size, "Add Animated Opacity");
            assert_eq!(current(&mut app,page_scope).animation, Some(OpacityAnimation::default()));
            current(&mut app,page_scope).animation.as_mut().unwrap().duration.value = "700".into();
            press(&ctx, &mut app, size, "Remove Animated Opacity");
            assert!(current(&mut app,page_scope).animation.is_none());
            press(&ctx, &mut app, size, "Add Animated Opacity");
            assert_eq!(current(&mut app,page_scope).animation, Some(OpacityAnimation::default()));
            let restored: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
            assert_eq!(restored.pages, app.project.pages);
        }
    }

    #[test]
    fn real_export_preserves_fractional_opacity_and_animated_page_and_widget_scopes() {
        let project = crate::audit::opacity_fixture();
        let plain = crate::codegen::page_file(&project, &project.pages[0]).text;
        assert!(plain.contains("AnimatedOpacity(opacity: (alpha).toDouble()"));
        assert!(plain.contains("Opacity(opacity: 0.25,"));
        let page = crate::codegen::page_file(&project, &project.pages[1]).text;
        assert!(page.contains("return AnimatedOpacity(opacity: (alpha).toDouble()"));
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/opacity-export");
        crate::codegen::export(&project, &dir).unwrap();
        std::fs::write(dir.join("project.json"), serde_json::to_string_pretty(&project).unwrap()).unwrap();
    }
}
