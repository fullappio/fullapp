pub(crate) use crate::widget::language_selector::*;
use crate::core::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::LanguageSelector, panel: &PANEL, sections: &[super::panel::Section::Titled("Text Style", "text style font", &[Row::Editor(Editor::Custom(text_style))])], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| super::fine::spec(ui, ctx, ROWS)))];
fn text_style(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: false, color: "Primary Text" }));
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::{Alignment, Axis, Constraints, Edges};
    use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize, StackSpec};
    use crate::render::layout::text::TextAlign;
    use crate::render::layout::tree::{Border, Decoration};
    use crate::render::layout::{compose, reserved, style};
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let (width, height) = reserved::dims(cx, p);
    let codes = crate::localization::codes(cx.project);
    let default = crate::core::project_setting::lang::DEFAULT.str(cx.project).replace('-', "_");
    let preview = crate::localization::shown_language(cx.project).replace('-', "_");
    let picked = crate::render::layout::forms::rt_val(cx, n).and_then(|v| v.sel).filter(|_| cx.preview()).and_then(|i| codes.get(i).cloned());
    let code = picked.or_else(|| [preview, default].into_iter().find(|c| codes.contains(c))).unwrap_or_else(|| codes[0].clone());
    let g = crate::export::codegen::Gen::new(cx.project);
    let text_style = g.text_style_code(p, if p.style().is_empty() { "Body Medium" } else { p.style() });
    let mut span = style::dart_span(cx, &text_style, language_name(&code), style::NOTHING);
    if span.color.is_none() {
        span.color = Some(style::M3_ON_SURFACE);
    }
    let align = match p.text_align() {
        crate::core::model::TextAlignment::Center => TextAlign::Center,
        crate::core::model::TextAlignment::End => TextAlign::End,
        crate::core::model::TextAlignment::Justify => TextAlign::Justify,
        crate::core::model::TextAlignment::Start => TextAlign::Start,
    };
    let language = reserved::span_text(cx, span.clone(), align, None);
    let flag = if ws::on(p, k, "hide_flags") { None } else { language_flag(&code) };
    let item = if let Some(flag) = flag {
        let size = ws::num(p, k, "flag") as f64;
        let flag = match flag {
            LanguageFlag::Country(country) => {
                let mut flag_span = span.clone();
                flag_span.text = flag_emoji(&country);
                flag_span.font_size = size;
                reserved::span_text(cx, flag_span, TextAlign::Start, None)
            }
            LanguageFlag::Picture(url) => reserved::image(cx, &url, Some(size), Some(size * 20.0 / 24.0), crate::core::model::ImageFit::ScaleDown, 0.0),
        };
        let gap = compose::sized_box(&mut cx.tree, Some(ws::opt(p, k, "gap").unwrap_or(8.0) as f64), None, None);
        let row = FlexSpec { direction: Axis::Horizontal, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, row, &[flag, gap, language])
    } else {
        language
    };
    let item = compose::align(&mut cx.tree, Alignment::CENTER_LEFT, Some(item));
    let item = compose::constrained_box(&mut cx.tree, Constraints { min_w: 0.0, max_w: f64::INFINITY, min_h: 48.0, max_h: f64::INFINITY }, Some(item));
    let item = compose::sized_box(&mut cx.tree, None, Some(48.0), Some(item));
    let stack = compose::stack(&mut cx.tree, StackSpec { alignment: Alignment::CENTER_LEFT, ..StackSpec::default() }, &[item]);
    cx.tree.node_mut(stack).origin.flutter = "IndexedStack";
    let expanded = compose::expanded(&mut cx.tree, 1, stack);
    let icon_color = match ws::color(p, k, "icon") {
        crate::core::model::ColorRef::None => 0xFF61_6161,
        c => cx.color(&c),
    };
    let icon = super::icon::icon_box(cx, "keyboard_arrow_down_rounded", 24.0, icon_color);
    let row = FlexSpec {
        direction: Axis::Horizontal,
        main_axis_size: MainAxisSize::Min,
        main_axis_alignment: MainAxisAlignment::SpaceBetween,
        cross_axis_alignment: CrossAxisAlignment::Center,
        ..FlexSpec::default()
    };
    let dropdown = compose::flex(&mut cx.tree, row, &[expanded, icon]);
    cx.tree.node_mut(dropdown).origin.flutter = "DropdownButton";
    let border = match ws::color(p, k, "border") {
        crate::core::model::ColorRef::None => 0,
        c => cx.color(&c),
    };
    let background = match ws::color(p, k, "background") {
        crate::core::model::ColorRef::None => None,
        c => Some(cx.color(&c)),
    };
    let radius = ws::num(p, k, "radius") as f64;
    let decoration = Decoration { color: background, border: Some(Border::all(1.0, border)), border_radius: Some([radius; 4]), ..Decoration::default() };
    let spec = compose::ContainerSpec { width, height, padding: Some(Edges::symmetric(12.0, 0.0)), decoration: Some(decoration), child: Some(dropdown), ..Default::default() };
    compose::container(&mut cx.tree, spec)
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_language_picked_in_the_preview_is_shown() {
        let mut p = Project::blank("Languages");
        crate::core::project_setting::lang::LIST.set_rows(&mut p, &[vec!["en".into(), "English".into()], vec!["fr".into(), "French".into()]]);
        let selector = Node::new(Kind::LanguageSelector);
        let id = selector.id;
        p.pages[0].root.children.push(selector);
        let codes = crate::localization::codes(&p);
        assert_eq!(codes, ["en", "fr"]);
        let mut rt = crate::editor::canvas::editor_runtime(&p);
        let shown = |rt: &crate::render::Runtime| crate::render::layout::built_texts_and_icons(&p, rt, crate::render::layout::Mode::Exact).0;
        let (en, fr) = (super::language_name("en"), super::language_name("fr"));
        assert!(shown(&rt).contains(&en), "{:?}", shown(&rt));
        rt.vals.entry(id).or_default().sel = Some(1);
        assert!(shown(&rt).contains(&fr) && !shown(&rt).contains(&en), "{:?}", shown(&rt));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::LanguageSelector).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::language_selector::SPEC.props.len());
        assert_eq!((&props["hideFlags"]["default"], &props["flagSize"]["bindable"]), (&json!(null), &json!("flag")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Languages");
        let selector = Node::new(Kind::LanguageSelector);
        let id = selector.id;
        p.pages[0].root.children.push(selector);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "backgroundColor": "#123456", "borderRadius": 12, "borderColor": "Primary", "dropdownColor": "Secondary Background", "iconEnabledColor": "Tertiary",
            "flagSize": 28, "flagTextGap": 6, "hideFlags": false, "themeStyle": "Body Small", "fontSize": 13 })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: Color(0xFF123456), \
            borderRadius: BorderRadius.circular(12.0), border: Border.all(color: context.appColors.primary)), child: DropdownButtonHideUnderline(child: \
            DropdownButton<String>(isExpanded: true, dropdownColor: context.appColors.secondaryBackground, icon: Icon(Icons.keyboard_arrow_down_rounded, \
            color: context.appColors.tertiary), style: context.appTextStyles.bodySmall.override(fontSize: 13.0), value:"), "{code}");
        assert!(code.contains("final flag = languageFlag(locale, 28.0);") && code.contains("[if (flag != null) ...[flag, const SizedBox(width: 6.0)], "), "{code}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("const Map<String, Object> languageFlags = {") && widgets.contains("  \"fr\": \"fr\",\n") && widgets.contains("Widget? languageFlag(Locale locale, double size) {"), "{widgets}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["hideFlags"], &view["props"]["backgroundColor"]), (&json!(false), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "backgroundColor": null, "borderRadius": null, "borderColor": null, "dropdownColor": null, "iconEnabledColor": null, "flagSize": null,
            "flagTextGap": null, "hideFlags": null })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: \
            Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: \
            Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style:"), "{code}");
        assert!(code.contains("child: Text(languageName(locale)))).toList()))),"), "{code}");
        let e = set(&mut p, json!({ "hideFlags": "maybe" })).unwrap_err();
        assert!(e.contains("\"hideFlags\" can't be \"maybe\""), "{e}");
    }

    #[test]
    fn variables_align_and_overflow_are_exported() {
        use crate::core::model::{TextAlignment, TextOverflowMode, VarType, Variable};
        let mut p = Project::blank("Languages");
        p.app_state.push(Variable::new("value", VarType::Double, "4"));
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        let mut selector = Node::new(Kind::LanguageSelector);
        for (key, name) in [("flag", "value"), ("gap", "value"), ("hide_flags", "flag")] {
            selector.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name })).unwrap());
        }
        *selector.props.text_align_mut() = TextAlignment::End;
        *selector.props.text_overflow_mut() = Some(TextOverflowMode::Fade);
        p.pages[0].root.children.push(selector);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("final flag = languageFlag(locale, (appValue).toDouble());") && code.contains("children: [if (!(appFlag) && flag != null) ...[flag, \
            SizedBox(width: (appValue).toDouble())], Text(languageName(locale), textAlign: TextAlign.end, overflow: TextOverflow.fade)]));"), "{code}");
    }

    #[test]
    fn languages_are_named_and_flagged_as_the_original() {
        assert_eq!((super::language_name("fr"), super::language_name("en"), super::language_name("xx")), ("français".to_string(), "English".to_string(), "xx".to_string()));
        use super::LanguageFlag::{Country, Picture};
        assert_eq!(super::language_flag("fr"), Some(Country("fr".into())));
        assert_eq!(super::language_flag("en"), Some(Country("gb".into())));
        assert!(matches!(super::language_flag("ar"), Some(Picture(url)) if url.ends_with("Flag_of_the_Arab_League.svg.png")), "{:?}", super::language_flag("ar"));
        assert_eq!(super::language_flag("xx_CA"), Some(Country("ca".into())));
        assert_eq!(super::language_flag("xx"), None);
        assert_eq!(super::language_flag("xx_419"), None);
        assert_eq!((super::flag_emoji("fr"), super::flag_emoji("gb")), ("\u{1F1EB}\u{1F1F7}".to_string(), "\u{1F1EC}\u{1F1E7}".to_string()));
        let widgets = crate::export::codegen::widgets_file(&{ let mut p = Project::blank("L"); p.pages[0].root.children.push(Node::new(Kind::LanguageSelector)); p }).text;
        assert!(widgets.contains("  \"fr\": \"français\",\n") && widgets.contains("String languageName(Locale locale) =>"), "{widgets}");
    }
}
