pub(crate) use crate::widget::audio_player::*;
use crate::core::model::{Kind, Node, VarType};
use super::panel::{Editor, Row};
use crate::editor::tone::ff;
use fullapp_theme::{color, Role};
use fullapp_i18n::t;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::AudioPlayer, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(audio_panel))];
fn audio_panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    use super::text_rows::{self as tr, Rows};
    use crate::editor::property::widget_specs as ws;
    let id = ctx.id;
    let k = Kind::AudioPlayer;
    ui.add_space(-6.0);
    let mut f = Form::begin(ui);
    f.end = f.end - 10.0 + 5.0 - 2.0;
    let open = fr::head(ui, &mut f, id, &ff("Audio Options"));
    let reset = egui::pos2(f.x + f.w - 30.0, f.end - 1.0 - 6.0 - 12.0 + 1.0 + 5.0);
    let rr = ui.interact(egui::Rect::from_center_size(reset, egui::vec2(20.0, 20.0)), egui::Id::new(("audio-reset", id)), egui::Sense::click()).on_hover_text(t!("build-panel-ff-rows-reset"));
    ui.painter().text(reset, egui::Align2::CENTER_CENTER, '\u{e148}'.to_string(), fr::lucide(14.0), color(ui, if rr.hovered() { Role::FormText } else { Role::FormTextMuted }));
    if rr.clicked() { for key in ["title", "source", "path", "pause_nav", "background"] { ctx.props.spec.remove(key); } }
    if open {
        let row = |key: &str| ws::rows(k).iter().find(|r| r.key == key).cloned();
        let rows: Vec<crate::editor::property::widget_specs::R> = ["title", "source", "path", "pause_nav", "background"].iter().filter_map(|key| row(key)).collect();
        fr::rows_in(ui, ctx, &mut f, &rows);
    }
    f.end -= 1.0;
    if fr::head(ui, &mut f, id, &ff("Audio Player Properties")) {
        for (label, key) in [("Fill Color", "fill"), ("Playback Button Color", "button"), ("Active Track Color", "active"), ("Inactive Track Color", "inactive")] {
            let cap = f.line();
            fr::label_var(ui, f.x, cap, &ff(label), Some((key, VarType::Color)), id, ctx.bindings, ctx.choices);
            let cell = f.left(cap + 19.0);
            if fr::bound_chip(ui, cell, key, VarType::Color, ctx.bindings) { continue; }
            let mut c = ws::color(ctx.props, k, key);
            if super::fine::color(ui, cell, egui::Id::new(("audio-color", id, key)), &mut c, ctx.theme, crate::core::model::ColorRef::None, true) {
                ctx.props.spec.insert(key.into(), ws::encode_color(&c));
            }
        }
        let cap = f.line();
        fr::label_var(ui, f.x, cap, &ff("Elevation"), Some(("elevation", VarType::Double)), id, ctx.bindings, ctx.choices);
        let cell = f.left(cap + 19.0);
        if !fr::bound_chip(ui, cell, "elevation", VarType::Double, ctx.bindings) {
            if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("audio-elevation", id)), &fr::decimal(ws::num(ctx.props, k, "elevation") as f64), 0.0) {
                ctx.props.spec.insert("elevation".into(), t);
            }
        }
    }
    let rows = |color: &'static str, keys: [Option<&'static str>; 5]| Rows { styling: false, align: true, max_lines: false, shadows: true, overflow: true, color, keys };
    f.end -= 1.0;
    if fr::head(ui, &mut f, id, &ff("Title Text Style")) {
        let t = f.end + 12.0 + 19.0;
        let mut q = ctx.props.clone();
        if q.style().is_empty() { *q.style_mut() = "Title Large".into(); }
        let bottom = tr::draw(ui, f.x, f.w, t, id, 1, &mut q, ctx.theme, ctx.bindings, ctx.choices, rows("Primary Text", tr::Rows::TEXT_KEYS));
        if ctx.props.style().is_empty() && q.style() == "Title Large" { q.style_mut().clear(); }
        if q != *ctx.props { *ctx.props = q; }
        f.end = bottom;
    }
    f.end -= 1.0;
    if fr::head(ui, &mut f, id, &ff("Playback Duration Text Style")) {
        let t = f.end + 12.0 + 19.0;
        let before = crate::editor::property::widget_specs::spec_style(ctx.props, k, "duration");
        let mut q = before.clone();
        use crate::core::model::TextAlignment as A;
        const ALIGNS: [(A, &str); 4] = [(A::Start, "start"), (A::Center, "center"), (A::End, "end"), (A::Justify, "justify")];
        if let Some(a) = ctx.props.spec.get("duration.align").and_then(|v| ALIGNS.iter().find(|(_, n)| *n == v.as_str())).map(|(a, _)| *a) { *q.text_align_mut() = a; q.spec.insert("text_align_set".into(), "true".into()); }
        let before_align = (q.text_align(), q.spec.contains_key("text_align_set"));
        let keys = [Some("duration.size"), Some("duration.color"), Some("duration.line_height"), Some("duration.letter_spacing"), None];
        let bottom = tr::draw(ui, f.x, f.w, t, id, 2, &mut q, ctx.theme, ctx.bindings, ctx.choices, rows("Secondary Text", keys));
        if (q.text_align(), q.spec.contains_key("text_align_set")) != before_align {
            let name = ALIGNS.iter().find(|(a, _)| *a == q.text_align()).map_or("start", |(_, n)| *n);
            ctx.props.spec.insert("duration.align".into(), name.into());
        }
        let mut b2 = before.clone();
        *b2.text_align_mut() = q.text_align();
        b2.spec = q.spec.clone();
        crate::editor::property::form_kit::store_spec_style(ctx.props, "duration", &b2, &q);
        f.end = bottom;
    }
    let _ = FIELD;
    f.finish(ui);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, MaterialSpec};
    use crate::render::layout::geom::{Axis, Edges};
    use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize};
    use crate::render::layout::{reserved, style};
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let g = crate::export::codegen::Gen::new(cx.project);
    let call = crate::render::layout::forms::Dart::parse(&code(&g, n).flat()).unwrap_or_default();
    let mut kids = Vec::new();
    let title = cx.rt.resolve(&ws::text(p, k, "title"));
    if !title.is_empty() {
        let mut props = p.clone();
        *props.italic_mut() = false;
        *props.underline_mut() = false;
        props.button_mut().strikethrough = false;
        if props.style().is_empty() {
            *props.style_mut() = "Title Large".into();
        }
        kids.push(reserved::text(cx, &props, title));
    }
    let color = |key: &str| match ws::color(p, k, key) {
        crate::core::model::ColorRef::None => None,
        c => Some(c),
    };
    let button_color = color("button").map_or(crate::render::layout::forms::ON_SURFACE_VARIANT, |c| cx.color(&c));
    let playing = cx.preview() && crate::render::layout::forms::rt_val(cx, n).and_then(|v| v.on).unwrap_or(false);
    let span = style::dart_span(cx, call.get("durationTextStyle").unwrap_or(""), "00:00/00:00".into(), style::BODY_MEDIUM);
    kids.push(reserved::span_text(cx, span, crate::render::layout::text::TextAlign::Start, None));
    let texts = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Start, ..FlexSpec::default() }, &kids);
    let texts = compose::expanded(&mut cx.tree, 1, texts);
    let icon = super::icon::icon_box(cx, if playing { "pause_circle_filled" } else { "play_circle_fill" }, 34.0, button_color);
    let row = compose::flex(&mut cx.tree, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &[texts, icon]);
    let gap = compose::sized_box(&mut cx.tree, None, Some(8.0), None);
    let inactive = color("inactive").map_or(0xFFE0_E3E7, |c| cx.color(&c));
    let track = compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(4.0), decoration: Some(crate::render::layout::tree::Decoration { color: Some(inactive), border_radius: Some([2.0; 4]), ..Default::default() }), ..Default::default() });
    let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &[row, gap, track]);
    let padded = compose::padding(&mut cx.tree, Edges::ltrb(12.0, 10.0, 12.0, 8.0), Some(column));
    let fill = color("fill").map_or(0, |c| cx.color(&c));
    compose::material(&mut cx.tree, MaterialSpec { color: fill, elevation: ws::num(p, k, "elevation") as f64, radius: Some([8.0; 4]), ..MaterialSpec::default() }, Some(padded))
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_preview_plays_and_pauses() {
        let mut p = Project::blank("Audio");
        let player = Node::new(Kind::AudioPlayer);
        let id = player.id;
        p.pages[0].root.children.push(player);
        let mut rt = crate::editor::canvas::editor_runtime(&p);
        let icons = |rt: &crate::render::Runtime| crate::render::layout::built_texts_and_icons(&p, rt, crate::render::layout::Mode::Exact).1;
        assert!(icons(&rt).iter().any(|i| i == "play_circle_fill"), "{:?}", icons(&rt));
        rt.vals.entry(id).or_default().on = Some(true);
        assert!(icons(&rt).iter().any(|i| i == "pause_circle_filled"), "{:?}", icons(&rt));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::AudioPlayer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::audio_player::SPEC.props.len());
        assert_eq!((&props["isAsset"]["label"], &props["url"]["bindable"]), (&json!("Audio Type"), &json!("path")));
        assert_eq!(props["playInBackground"]["choices"].as_array().unwrap().len(), 3);
        assert_eq!((&props["themeStyle"]["default"], &props["durationColor"]["type"]), (&json!("Title Large"), &json!("color")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Audio");
        let audio = Node::new(Kind::AudioPlayer);
        let id = audio.id;
        p.pages[0].root.children.push(audio);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "title": "Hi", "isAsset": true, "url": "assets/audios/a.mp3", "fillColor": "#112233", "playbackButtonColor": "Secondary", "activeTrackColor": "",
            "inactiveTrackColor": null, "playerElevation": 3, "themeStyle": "Body Large", "color": null, "durationThemeStyle": "Body Small", "durationFontSize": 12,
            "durationColor": "Primary", "playInBackground": "enabled" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullAudioPlayer(url: 'assets/audios/a.mp3', isAsset: true, title: 'Hi', titleStyle: context.appTextStyles.bodyLarge, elevation: 3.0, \
            durationTextStyle: context.appTextStyles.bodySmall.override(fontSize: 12.0, color: context.appColors.primary), fillColor: Color(0xFF112233), \
            playbackButtonColor: context.appColors.secondary, inactiveTrackColor: context.appColors.alternate, playInBackground: 'enabled'),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("background").map(String::as_str), stored.spec.get("duration.size").map(String::as_str)), (Some("Enabled"), Some("12")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["activeTrackColor"], &view["props"]["playerElevation"], &view["props"]["durationColor"]), (&json!(""), &json!(3), &json!("Primary")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        let e = set(&mut p, json!({ "playInBackground": "always" })).unwrap_err();
        assert!(e.contains("\"playInBackground\" is one of"), "{e}");
    }

    #[test]
    fn the_player_takes_its_shown_settings_only() {
        let mut p = Project::blank("Audio");
        p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
        let mut audio = Node::new(Kind::AudioPlayer);
        audio.props.spec.insert("background".into(), "Enabled".into());
        *audio.props.text_align_mut() = crate::core::model::TextAlignment::Center;
        *audio.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Clip);
        *audio.props.italic_mut() = true;
        *audio.props.underline_mut() = true;
        audio.props.bindings.insert("pause_nav".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.push(audio);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("titleAlign: TextAlign.center, titleOverflow: TextOverflow.clip, pauseOnNavigate: flag, playInBackground: 'enabled'),"), "{code}");
        assert!(!code.contains("FontStyle.italic") && !code.contains("TextDecoration"), "{code}");
        assert!(crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::AudioPlayer).unwrap()["props"].get("italic").is_none());
    }
}
