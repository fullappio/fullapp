use crate::core::model::{ColorRef, Kind, Node, VarType};
use super::panel::{Editor, PanelCtx, Row, Section};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::PlacePicker, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 2] = [
    Section::Titled("Button Text", "text style font max lines", &[Row::Editor(Editor::Custom(button_text))]),
    Section::Titled("Icon", "icon size color padding", &[Row::TitleBinding("Icon", "icon", VarType::String), Row::Editor(Editor::Custom(icon_section))]),
];
fn panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    use crate::editor::property::widget_specs as ws;
    let k = Kind::PlacePicker;
    fine::body(ui, |ui, lay| {
        let r = b::right(lay);
        for (x, label, key) in [(lay.x, "Width", "w"), (r, "Height", "h")] {
            let raw = ws::raw(ctx.props, k, key);
            let mut value = if raw.trim() == "inf" { Some(f32::INFINITY) } else { raw.trim().trim_end_matches('%').parse::<f32>().ok() };
            let unit_key = format!("{key}_unit");
            let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
            if fine::size_cell(ui, ctx, x, HALF, lay.y, &ff(label), Some((key, VarType::Double)), &mut value, &mut percent, true) {
                ctx.props.spec.insert(key.into(), match value { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
                if percent { ctx.props.spec.insert(unit_key, "%".into()); } else { ctx.props.spec.remove(&unit_key); }
            }
        }
        lay.next(ROW);
        color_cell(ui, lay, ctx, lay.x, "Fill Color", "fill");
        number_cell(ui, lay, ctx, r, "Elevation", "elevation");
        lay.next(ROW);
        color_cell(ui, lay, ctx, lay.x, "Border Color", "border");
        number_cell(ui, lay, ctx, r, "Border Width", "border_w");
        lay.next(ROW);
        lay.space(-1.0);
        let v = ws::opt(ctx.props, k, "radius");
        let right = lay.x + lay.w - 12.0;
        if let Some(v) = fine::radius_row(ui, lay, ctx, "radius", v, right) { ctx.props.spec.insert("radius".into(), v.map(|v| v.to_string()).unwrap_or_default()); }
        lay.space(9.0);
    });
}
fn button_text(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW, UNDER};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Text"));
        let r = b::field(lay, lay.x, lay.w);
        if !crate::editor::property::text_panel::bound_chip(ui, r, (ctx.id, "text"), ctx.bindings, "text") {
            let current = ctx.props.text().clone();
            if let Some(t) = fine::text_field(ui, r, egui::Id::new(("place-picker-text", ctx.id)), &current, "") { *ctx.props.text_mut() = t; }
        }
        lay.next(ROW);
        let top = lay.y;
        fine::text_block(ui, lay, ctx, fine::TextBlock { styling: false, color: "Info" });
        let mut at = fine::Lay::new(ui);
        at.x = lay.x;
        at.w = lay.w;
        at.y = top + UNDER + 321.0 - UNDER;
        let v = crate::editor::property::widget_specs::opt(ctx.props, Kind::PlacePicker, "max_lines");
        let x = b::right(&at);
        if let Some(v) = b::number(ui, &at, ctx, x, HALF, "Max Lines", Some(("max_lines", VarType::Integer)), v, true) {
            ctx.props.spec.insert("max_lines".into(), v.map(|v| (v as i64).to_string()).unwrap_or_default());
        }
    });
}
fn icon_section(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    use crate::editor::property::widget_specs as ws;
    let k = Kind::PlacePicker;
    fine::body(ui, |ui, lay| {
        lay.y -= 27.0;
        let mut glyph = ws::text(ctx.props, k, "icon");
        if b::icon(ui, b::field(lay, lay.x, HALF), ("place-picker-icon", ctx.id), &mut glyph, ctx.custom_icons, true) { ctx.props.spec.insert("icon".into(), glyph); }
        lay.next(ROW + 3.0);
        let r = b::right(lay);
        number_cell(ui, lay, ctx, lay.x, "Icon Size", "icon_size");
        color_cell(ui, lay, ctx, r, "Icon Color", "icon_color");
        lay.next(ROW);
        lay.space(2.0);
        let mut pad = ws::pad(ctx.props, k, "btn_pad");
        if b::padding(ui, lay, ctx, &[ff("Icon").as_str(), ff("Padding").as_str()], "place-picker-icon-padding", &mut pad) {
            ctx.props.spec.insert("btn_pad".into(), pad.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","));
        }
    });
}
fn color_cell(ui: &mut egui::Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, x: f32, label: &str, key: &'static str) {
    let mut c = crate::editor::property::widget_specs::color(ctx.props, Kind::PlacePicker, key);
    if super::form_b::color(ui, lay, ctx, x, &ff(label), Some((key, VarType::Color)), &mut c) { ctx.props.spec.insert(key.into(), crate::editor::property::widget_specs::encode_color(&c)); }
}
fn number_cell(ui: &mut egui::Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, x: f32, label: &str, key: &'static str) {
    let value = crate::editor::property::widget_specs::opt(ctx.props, Kind::PlacePicker, key);
    if let Some(v) = super::form_b::number(ui, lay, ctx, x, super::fine::HALF, &ff(label), Some((key, VarType::Double)), value, false) {
        ctx.props.spec.insert(key.into(), v.map(|v| v.to_string()).unwrap_or_default());
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::reserved;
    use crate::core::model::SizeMode;
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let (w, h) = (reserved::sheet_dim_or_default(cx, p, k, "w"), reserved::sheet_dim_or_default(cx, p, k, "h"));
    let mut b = Node::new(Kind::Button);
    b.id = n.id;
    b.children.clear();
    let bp = &mut b.props;
    *bp = p.clone();
    *bp.italic_mut() = false;
    *bp.underline_mut() = false;
    bp.button_mut().strikethrough = false;
    if let Some(name) = crate::render::layout::forms::rt_val(cx, n).map(|v| v.text.clone()).filter(|t| cx.preview() && !t.is_empty()) {
        *bp.text_mut() = name;
        bp.bindings.remove("text");
    }
    if bp.style().is_empty() {
        *bp.style_mut() = "Title Small".into();
    }
    (bp.width_mode, bp.width) = if w.is_infinite() { (SizeMode::Fill, 0.0) } else { (SizeMode::Fixed, w as f32) };
    bp.height = h as f32;
    *bp.fill_mut() = ws::color(p, k, "fill");
    *bp.border_color_mut() = ws::color(p, k, "border");
    *bp.border_width_mut() = ws::num(p, k, "border_w");
    *bp.radius_mut() = ws::num(p, k, "radius");
    bp.spec.remove("radii");
    *bp.elevation_mut() = ws::num(p, k, "elevation");
    let icon = ws::text(p, k, "icon");
    let from_string = p.bindings.get("icon").is_some_and(|b| b.ty == Some(VarType::String));
    *bp.icon_mut() = if from_string { String::new() } else { icon };
    *bp.icon_size_mut() = ws::num(p, k, "icon_size");
    bp.button_mut().icon_color = match ws::color(p, k, "icon_color") {
        ColorRef::None => ColorRef::theme("Info"),
        c => c,
    };
    bp.button_mut().icon_padding = ws::pad(p, k, "btn_pad");
    bp.button_mut().icon_trailing = false;
    bp.button_mut().disable_options = false;
    bp.button_mut().disable_preview = false;
    bp.padding = if bp.icon().is_empty() { [24.0, 0.0, 24.0, 0.0] } else { [16.0, 0.0, 24.0, 0.0] };
    super::button::build(cx, &b)
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn a_place_picked_in_the_preview_names_the_button() {
        let mut p = Project::blank("Places");
        let picker = Node::new(Kind::PlacePicker);
        let (id, stored) = (picker.id, picker.props.text().clone());
        p.pages[0].root.children.push(picker);
        let mut rt = crate::editor::canvas::editor_runtime(&p);
        rt.vals.entry(id).or_default().text = "Location picked".into();
        let texts = |mode| crate::render::layout::built_texts_and_icons(&p, &rt, mode).0;
        assert!(texts(crate::render::layout::Mode::Exact).iter().any(|t| t == "Location picked"));
        assert!(texts(crate::render::layout::Mode::Builder).contains(&stored), "{stored}");
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::PlacePicker).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::place_picker::SPEC.props.len());
        assert_eq!((&props["buttonWidth"]["bindable"], &props["text"]["default"], &props["maxLines"]["type"]), (&json!("w"), &json!("Select Location"), &json!("integer")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Picker");
        let picker = Node::new(Kind::PlacePicker);
        let id = picker.id;
        p.pages[0].root.children.push(picker);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "buttonWidth": "50%", "buttonHeight": 44, "fillColor": "Secondary", "buttonElevation": 2, "borderColor": "#FF5722", "borderWidth": 2,
            "borderRadius": 12, "text": "Where?", "themeStyle": "Body Medium", "maxLines": 1, "buttonIcon": "map", "iconSize": 20, "iconColor": "Primary",
            "iconPadding": [4, 0, 8, 0] })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async {{ \
            safeSetState(() => _values['{id}'] = place); }}, defaultText: 'Where?', icon: Icon(Icons.map, color: context.appColors.primary, size: 20.0), \
            buttonOptions: FullButtonOptions(width: MediaQuery.sizeOf(context).width * 0.50, height: 44.0, color: context.appColors.secondary, \
            textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.info), elevation: 2.0, borderSide: BorderSide(color: Color(0xFFFF5722), \
            width: 2.0), borderRadius: BorderRadius.circular(12.0), iconPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 8.0, 0.0), maxLines: 1)),")), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["buttonWidth"], &view["props"]["buttonIcon"]), (&json!("50%"), &json!("map")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "buttonIcon": "" })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("defaultText: 'Where?', icon: null, buttonOptions:"));
        set(&mut p, json!({ "buttonWidth": null, "buttonHeight": null, "fillColor": null, "buttonElevation": null, "borderColor": null, "borderWidth": null, "borderRadius": null,
            "maxLines": null, "buttonIcon": null, "iconSize": null, "iconColor": null, "iconPadding": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: \
            FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, textStyle: context.appTextStyles.bodyMedium.override(color: \
            context.appColors.info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), \
            iconPadding: EdgeInsets.all(0.0))),"));
        let e = set(&mut p, json!({ "iconPadding": "wide" })).unwrap_err();
        assert!(e.contains("\"iconPadding\" can't be \"wide\""), "{e}");
    }

    #[test]
    fn the_button_picks_a_place_with_the_projects_keys() {
        use crate::core::bindings::{Binding, Source};
        let mut p = Project::blank("Picker");
        let picker = Node::new(Kind::PlacePicker);
        let id = picker.id;
        let mut text = Node::new(Kind::Text);
        let mut value = Binding::new(Source::WidgetState, id.to_string());
        value.page = Some(id);
        text.props.bindings.insert("text".into(), value);
        p.pages[0].root.children = vec![picker, text];
        let rules = |p: &Project| crate::widget::place_picker::rules(p, &p.pages[0].root.children[0]);
        assert!(rules(&p).is_empty());
        for (key, value) in [(crate::core::project_setting::maps::IOS, "ios-key"), (crate::core::project_setting::maps::ANDROID, " android-key "), (crate::core::project_setting::maps::WEB, "web-'key")] { key.set(&mut p, value); }
        assert!(rules(&p).is_empty());
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FullPlacePicker(iOSGoogleMapsApiKey: 'ios-key', androidGoogleMapsApiKey: 'android-key', webGoogleMapsApiKey: 'web-\\'key', \
            onSelect: (place) async {{ safeSetState(() => _values['{id}'] = place); }}, defaultText: 'Select Location', icon: Icon(Icons.place, color: \
            context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, ")), "{code}");
        assert!(!code.contains("onPressed: () async {}"), "{code}");
        assert_eq!(crate::editor::data::variable_sources::value_type(Kind::PlacePicker), Some(crate::core::model::VarType::GooglePlace));
        assert!(code.contains(&format!("(_values['{id}'] ?? null)")), "{code}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("class FullPlacePicker extends StatefulWidget") && widgets.contains("class Place {"), "{widgets}");
        assert!(widgets.contains("Uri.https('places.googleapis.com', '/v1/places:autocomplete')") && widgets.contains("'X-Goog-Api-Key': widget.apiKey"));
        assert!(widgets.contains("text: _selected ?? widget.defaultText, icon: widget.icon, options: widget.buttonOptions"));
        assert!(widgets.contains("import 'package:http/http.dart' as http;\n") && widgets.contains("import '/core/lat_lng.dart';\n"), "{widgets}");
        assert!(!widgets.contains("class ApiClient "), "{widgets}");
        assert!(crate::export::codegen::pubspec(&p).text.contains("  http: ^1.2.2\n"));
    }

    #[test]
    fn size_variables_align_and_overflow_are_exported() {
        let mut p = Project::blank("Picker");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Integer, "4"));
        let mut picker = Node::new(Kind::PlacePicker);
        picker.props.bindings.insert("h".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value" })).unwrap());
        picker.props.spec.insert("w".into(), String::new());
        *picker.props.text_align_mut() = crate::core::model::TextAlignment::Center;
        *picker.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);
        p.pages[0].root.children.push(picker);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("buttonOptions: FullButtonOptions(width: 200.0, height: (value).toDouble(), color:"), "{code}");
        assert!(code.contains("iconPadding: EdgeInsets.all(0.0), textAlign: TextAlign.center, textOverflow: TextOverflow.ellipsis)),"), "{code}");
    }

    #[test]
    fn italic_underline_and_strikethrough_are_neither_exported_nor_props() {
        let mut p = Project::blank("Picker");
        let mut picker = Node::new(Kind::PlacePicker);
        let id = picker.id;
        *picker.props.italic_mut() = true;
        *picker.props.underline_mut() = true;
        picker.props.button_mut().strikethrough = true;
        p.pages[0].root.children.push(picker);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation:"), "{code}");
        assert!(!code.contains("FontStyle.italic") && !code.contains("TextDecoration"), "{code}");
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::PlacePicker).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert!(["italic", "underline", "lineThrough"].iter().all(|k| !props.contains_key(*k)), "{props:?}");
        let names = crate::widget::agent_names(Kind::PlacePicker);
        assert!(["italic", "underline", "lineThrough"].iter().all(|k| !names.iter().any(|n| n == k)), "{names:?}");
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "text": "Where?" })).unwrap();
        let kept = &p.pages[0].root.find(id).unwrap().props;
        assert!(kept.italic() && kept.underline() && kept.button().strikethrough);
    }
}
