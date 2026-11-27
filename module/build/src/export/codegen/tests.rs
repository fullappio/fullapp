//! Tests of the files' assembly; the widgets' exports are tested in crate::widget::export_tests.

use super::*;
use crate::core::project_setting as setting;

/// A data type's field named with a letter of several bytes, or not named yet, made the code generation panic
/// (`n[..1]` on « été » or ""), which closed the builder (the Code tab and the agent's tools generate the code of
/// projects with errors too).
#[test]
fn data_type_fields_of_any_name_generate() {
    let dt = DataType { name: "Saison".into(), fields: vec![Variable::new("été", VarType::String, ""), Variable::new("", VarType::Integer, "")], folder: String::new() };
    let text = struct_file(&Names::STANDARD, &dt).text;
    assert!(text.contains("hasÉté()"), "{text}");
}

/// google_fonts names a font after its one weight and style (`GoogleFonts.inter()` is the family `Inter_regular`,
/// only Inter Regular): `bodyLarge.override(fontWeight: FontWeight.w700)` copied that family and the app drew Regular
/// (seen in a macOS build: w500, w600, w700 and the Bold switch all Regular, Title Large w700 and w300 SemiBold).
/// Another weight, style or Google family goes back through google_fonts, which loads the matching font
/// (FlutterFlow passes `font: GoogleFonts.inter(fontWeight: …)` for the same thing).
#[test]
fn a_theme_style_override_loads_the_font_of_its_weight() {
    let theme = theme_file(&Project::blank("Weights")).text;
    let at = theme.find("extension TextStyleHelper on TextStyle {").expect("no override extension");
    let helper = &theme[at..];
    assert!(helper.contains("final style = copyWith(color: color, fontFamily: fontFamily, package: package, fontSize: fontSize, fontWeight: fontWeight, fontStyle: fontStyle, decoration: decoration, letterSpacing: letterSpacing, height: lineHeight, shadows: shadows);"), "{helper}");
    // Only a new weight, style or family is looked up again (a colour alone keeps the style as it is).
    assert!(helper.contains("if (!useGoogleFonts || (fontFamily == null && fontWeight == null && fontStyle == null)) return style;"), "{helper}");
    // The family: the one asked for, or the theme style's own without google_fonts' variant ('InterTight_600' → 'Inter Tight').
    assert!(theme.contains("final Map<String, String> _googleFontsFamilies = {for (final name in GoogleFonts.asMap().keys) name.replaceAll(' ', ''): name};"), "{theme}");
    assert!(helper.contains("final current = this.fontFamily ?? '';\n    final variant = current.lastIndexOf('_');\n    final family = fontFamily ?? (variant > 0 ? _googleFontsFamilies[current.substring(0, variant)] : null);"), "{helper}");
    assert!(helper.contains("return family != null && GoogleFonts.asMap().containsKey(family) ? GoogleFonts.getFont(family, textStyle: style) : style;"), "{helper}");
    assert!(balanced(helper) && helper.matches('{').count() == helper.matches('}').count(), "{helper}");
}

/// A family google_fonts doesn't have (a template's own « SF Pro ») is the app's font asset, declared in pubspec.yaml
/// with its files: `GoogleFonts.sFPro` didn't compile (Test Live of Apartment Rental and Hotel UI/UX).
#[test]
fn a_theme_font_of_its_own_is_an_asset_font() {
    let mut p = Project::blank("Fonts");
    p.theme.body_font = "SF Pro".into();
    let dir = std::env::temp_dir().join(format!("fullapp-font-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (regular, bold) = (dir.join("SF-Pro-Regular.otf"), dir.join("SF-Pro-Bold.otf"));
    std::fs::write(&regular, b"otf").unwrap();
    std::fs::write(&bold, b"otf").unwrap();
    setting::theme::TEXT_FONTS.set(&mut p, serde_json::json!({"SF Pro": [regular.to_string_lossy(), bold.to_string_lossy()]}).to_string());
    let theme = theme_file(&p).text;
    assert!(theme.contains("TextStyle(fontFamily: 'SF Pro',") && !theme.contains("GoogleFonts.sF"), "{theme}");
    let pubspec = pubspec(&p).text;
    assert!(pubspec.contains("    - family: \"SF Pro\"\n      fonts:\n        - asset: ") && pubspec.contains("          weight: 700\n"), "{pubspec}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A callback's body, written on a generator of its own, gives its use of the app state (and its imports) to the
/// generator of the page: a Switch's On Toggled On updating the app state.
#[test]
fn a_callback_body_keeps_its_state_and_imports() {
    let mut p = Project::blank("Callbacks");
    p.app_state.push(crate::core::model::Variable::new("flag", VarType::Boolean, "false"));
    let mut switch = Node::new(Kind::Switch);
    switch.flows.push(ActionFlow { trigger: Trigger::OnToggledOn, actions: vec![Action::UpdateAppState { variable: "flag".into(), op: StateOp::Set, value: "true".into(), index: String::new() }] });
    let mut g = Gen::new(&p);
    g.node(&switch, 0);
    assert!(g.out.contains("AppState.instance.flag = true;"), "{}", g.out);
    assert!(g.uses_state.get());
}

#[test]
fn semantic_widget_warnings_follow_the_original() {
    let mut project = Project::blank("Semantics");
    let mut boxed = Node::new(Kind::Container).on_tap(Action::ShowSnackBar { message: "hi".into(), millis: 4000 });
    boxed.name = "Card".into();
    let button = Node::new(Kind::Button).on_tap(Action::ShowSnackBar { message: "hi".into(), millis: 4000 });
    assert!(crate::editor::property::inspector::missing_semantic_label_warning(&project, &boxed).is_none());
    setting::a11y::SEMANTIC_WARNINGS.set(&mut project, true);
    assert_eq!(crate::editor::property::inspector::missing_semantic_label_warning(&project, &boxed).as_deref(),
        Some("Card has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget."));
    assert!(crate::editor::property::inspector::missing_semantic_label_warning(&project, &button).is_none());
    boxed.inspector.semantic_label = "Open the card".into();
    assert!(crate::editor::property::inspector::missing_semantic_label_warning(&project, &boxed).is_none());
}

#[test]
fn focus_border_follows_the_original() {
    // allowFocusBorderConfig 0x13f6d94, wrapWithFocusIndicator 0x1fb460, generateFocusBorderProps
    // 0x1fb7e4, _misconfiguredFocusBorderErrors 0x13f5db4.
    let mut button = Node::new(Kind::Container);
    assert!(!crate::editor::property::inspector::allow_focus_border(&button));
    button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Hi".into(), millis: 4000 }] });
    assert!(crate::editor::property::inspector::allow_focus_border(&button));
    let mut drop = Node::new(Kind::DropDown);
    drop.flows = button.flows.clone();
    assert!(!crate::editor::property::inspector::allow_focus_border(&drop));
    button.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, ..Default::default() });
    assert_eq!(crate::editor::property::inspector::focus_border_errors(&button), ["Focus border width is not set", "Focus border color is not set"]);
    let mut dashed = button.clone();
    dashed.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0,
        style: crate::editor::property::inspector::FocusBorderStyle::Dashed, dash_length: Some(4.0), dash_gap: Some(4.0), padding: 2.0, border_text: false });
    assert!(crate::editor::property::inspector::focus_border_errors(&dashed).is_empty());
    let mut solid = button.clone();
    solid.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(1.5), color: ColorRef::theme("Primary"), ..Default::default() });
    let mut project = Project::blank("Focus");
    project.pages[0].root.children = vec![dashed, solid];
    let source = page_file(&project, &project.pages[0]).text;
    assert!(source.contains("FullFocusIndicator(\n") && source.contains("onTap: () async {"), "{source}");
    assert!(source.contains("border: FullStyledBorder(side: BorderSide(color: context.appColors.primary, width: 2.0), style: FullDashStyle.dashed, dashLength: 4.0, dashGap: 4.0),"));
    assert!(source.contains("border: Border.all(color: context.appColors.primary, width: 1.5),") && source.contains("borderRadius: BorderRadius.circular(8.0),") && source.contains("padding: EdgeInsets.all(2.0),"));
    assert!(source.contains("import '/core/widgets/full_focus_indicator.dart';"));
    assert!(balanced(&source));
    assert!(all_files(&project).iter().any(|f| f.path == "lib/core/widgets/full_styled_border.dart"));
    // ButtonCodeGen 0x41f93c: a button with a focus border sits in a FullFocusIndicator without callbacks.
    let mut focused_button = Node::new(Kind::Button);
    focused_button.flows = button.flows.clone();
    focused_button.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), ..Default::default() });
    assert!(crate::editor::property::inspector::allow_focus_border(&focused_button));
    project.pages[0].root.children = vec![focused_button];
    let source = page_file(&project, &project.pages[0]).text;
    let wrapper = &source[source.find("FullFocusIndicator(").unwrap()..];
    assert!(!wrapper[..wrapper.find("child:").unwrap()].contains("onTap"), "{source}");
    assert!(balanced(&source));
    // wrapInFocusTraversalWidget 0x1faad4 and wrapInDisabledState 0x18b50c.
    let mut ordered = button.clone();
    ordered.inspector.focus_border = None;
    ordered.inspector.focus_order = Some(2.0);
    ordered.inspector.focus_traversal_group = true;
    ordered.inspector.exclude_focus = true;
    let mut zero = button.clone();
    zero.inspector.focus_order = Some(0.0);
    project.pages[0].root.children = vec![ordered, zero];
    let source = page_file(&project, &project.pages[0]).text;
    assert!(source.contains("FocusTraversalOrder(order: NumericFocusOrder(2.0), child:") && source.matches("FocusTraversalOrder(").count() == 1, "{source}");
    assert!(source.contains("FocusTraversalGroup(policy: OrderedTraversalPolicy(), child:"));
    assert!(source.contains("ExcludeFocus(excluding: true, child: Semantics(enabled: !(true), child:"));
    assert!(balanced(&source));
    // textSpanCodeBuild 0x46e2b4: a tappable span with a focus border becomes a WidgetSpan.
    let mut rich = Node::new(Kind::RichText);
    let span = rich.children.iter_mut().find(|c| c.kind == Kind::RichTextSpan).unwrap();
    span.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Span".into(), millis: 4000 }] });
    span.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), ..Default::default() });
    project.pages[0].root.children = vec![rich];
    let source = page_file(&project, &project.pages[0]).text;
    assert!(source.contains("WidgetSpan(") && source.contains("alignment: PlaceholderAlignment.baseline,") && source.contains("child: FullFocusIndicator("), "{source}");
    assert!(balanced(&source));
}

#[test]
fn scaffold_options_persist_and_reach_both_flutter_scaffolds() {
    let mut project = project_from_template("Travel App", "Scaffold Options");
    let id = project.pages[0].id;
    let mut saved = serde_json::to_value(&project).unwrap();
    for key in ["exclude_background_dismiss_from_accessibility", "disable_android_back_button", "disable_resize_to_avoid_bottom_inset"] {
        saved["pages"][0][key] = true.into();
    }
    project = serde_json::from_value(saved).unwrap();
    let roundtrip = serde_json::to_value(&project).unwrap();
    for key in ["exclude_background_dismiss_from_accessibility", "disable_android_back_button", "disable_resize_to_avoid_bottom_inset"] {
        assert_eq!(roundtrip["pages"][0][key], true, "Lost saved option {key}");
    }
    let source = page_file(&project, project.page(id).unwrap()).text;
    assert!(source.contains("excludeFromSemantics: true,"));
    assert!(source.contains("PopScope(\n        canPop: false,"));
    assert!(source.contains("resizeToAvoidBottomInset: false,"));
    assert!(balanced(&source));
    let main = main_file(&project).text;
    assert!(main.contains("NavBarPage(initialPage: 'HomePage', disableResizeToAvoidBottomInset: true)"));
    assert!(main.contains("resizeToAvoidBottomInset: !widget.disableResizeToAvoidBottomInset,"));
    assert!(balanced(&main));
}

#[test]
fn keyboard_dismiss_and_old_page_settings_keep_their_meaning() {
    let mut project = Project::blank("Keyboard");
    project.pages[0].hide_keyboard_on_tap = false;
    let source = page_file(&project, &project.pages[0]).text;
    assert!(!source.contains("onTap:"), "Disabled dismissal still adds a tap action");
    let mut old = serde_json::to_value(&project).unwrap();
    for page in old["pages"].as_array_mut().unwrap() {
        for key in ["exclude_background_dismiss_from_accessibility", "disable_android_back_button", "disable_resize_to_avoid_bottom_inset"] {
            page.as_object_mut().unwrap().remove(key);
        }
    }
    let restored: Project = serde_json::from_value(old).unwrap();
    let source = page_file(&restored, &restored.pages[0]).text;
    assert!(!source.contains("PopScope("));
    assert!(!source.contains("excludeFromSemantics: true"));
    assert!(!source.contains("resizeToAvoidBottomInset: false"));
    project.pages[0].hide_keyboard_on_tap = true;
    let source = page_file(&project, &project.pages[0]).text;
    assert!(source.contains("FocusScope.of(context).unfocus();"));
    assert!(source.contains("FocusManager.instance.primaryFocus?.unfocus();"));
}

#[test]
fn scaffold_browser_fixture_exports_the_actual_page_generator() {
    let project = crate::gate::audit::scaffold_fixture();
    let dir = crate::repo::root().join("target/scaffold-options-export");
    export(&project, &dir).unwrap();
    std::fs::write(dir.join("project.json"), serde_json::to_string_pretty(&project).unwrap()).unwrap();
    for file in all_files(&project).into_iter().filter(|f| f.path.ends_with(".dart")) {
        assert!(balanced(&file.text), "Unbalanced {}", file.path);
    }
}

#[test]
fn scaffold_edge_masks_export_without_losing_independent_mode_or_old_projects() {
    let mut project = Project::blank("Edge Masks");
    let mut old = serde_json::to_value(&project).unwrap();
    old["pages"][0].as_object_mut().unwrap().remove("safe_area_edges");
    let restored: Project = serde_json::from_value(old).unwrap();
    assert_eq!(restored.pages[0].safe_area_edges, None);
    for mask in 0..16 {
        let edges = SafeAreaEdges { left: mask & 1 != 0, top: mask & 2 != 0, right: mask & 4 != 0, bottom: mask & 8 != 0 };
        project.pages[0].safe_area = false;
        project.pages[0].safe_area_edges = Some(edges);
        let source = page_file(&project, &project.pages[0]).text;
        for (label, value) in [("left", edges.left), ("top", edges.top), ("right", edges.right), ("bottom", edges.bottom)] {
            assert!(source.contains(&format!("          {label}: {value},")));
        }
        assert!(source.contains("body: SafeArea("));
        assert!(balanced(&source));
    }
    project.pages[0].select_safe_area_mode(true);
    let edges = project.pages[0].safe_area_edges;
    project.pages[0].select_safe_area_mode(true);
    assert_eq!(project.pages[0].safe_area_edges, edges);
    project.pages[0].safe_area_edges = Some(SafeAreaEdges::all(false));
    project.pages[0].select_safe_area_mode(true);
    assert_eq!(project.pages[0].safe_area_edges, Some(SafeAreaEdges::all(true)));
}

#[test]
fn edited_files_are_kept() {
    let dir = crate::repo::root().join("target/test-scratch/keep");
    std::fs::create_dir_all(&dir).unwrap();
    let _ = std::fs::write(dir.join(".fullapp-reset"), "");
    std::fs::create_dir_all(dir.join(".fullapp")).unwrap();
    std::fs::write(dir.join(".fullapp/generated.json"), "{}").unwrap();
    let v1 = vec![CodeFile { path: "lib/a.dart".into(), text: "one".into() }];
    assert_eq!(write_generated(&dir, &v1).unwrap(), (1, vec![]));
    assert!(lock_file(&kitchen_sink(), &dir, "lib/nope.dart").is_err());
    // FullApp's own update goes through
    let v2 = vec![CodeFile { path: "lib/a.dart".into(), text: "two".into() }];
    assert_eq!(write_generated(&dir, &v2).unwrap(), (1, vec![]));
    // someone edits the file: the next export keeps it
    std::fs::write(dir.join("lib/a.dart"), "edited by an agent").unwrap();
    let v3 = vec![CodeFile { path: "lib/a.dart".into(), text: "three".into() }];
    assert_eq!(write_generated(&dir, &v3).unwrap(), (0, vec!["lib/a.dart".to_string()]));
    assert_eq!(std::fs::read_to_string(dir.join("lib/a.dart")).unwrap(), "edited by an agent");
}

/// Local Run formats the exported code (`dart format lib`) once it is written. The next export took every formatted
/// file for a hand edit (108 errors on VocoStar, and the files kept no longer followed the builder) and an export
/// wrote every file again, unchanged or not, so Flutter compiled them all again. Now a file holding what would be
/// written, or its formatted version, is left as it is (its date too); a hand edit after formatting is still kept.
#[test]
fn formatted_and_unchanged_files_are_neither_rewritten_nor_taken_for_hand_edits() {
    let dir = crate::repo::root().join("target/test-scratch/formatted");
    let _ = std::fs::remove_dir_all(&dir);
    let file = |text: &str| vec![CodeFile { path: "lib/a.dart".into(), text: text.into() }];
    let read = || std::fs::read_to_string(dir.join("lib/a.dart")).unwrap();
    let modified = || std::fs::metadata(dir.join("lib/a.dart")).unwrap().modified().unwrap();
    let format = |text: &str| {
        let before = unchanged_since_written(&dir);
        std::fs::write(dir.join("lib/a.dart"), text).unwrap();
        record_formatted(&dir, &before).unwrap();
    };
    assert_eq!(write_generated(&dir, &file("a  =  1;")).unwrap(), (1, vec![]));
    // The same text again: not written.
    let date = modified();
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert_eq!(write_generated(&dir, &file("a  =  1;")).unwrap(), (0, vec![]));
    assert_eq!(modified(), date);
    // Formatted, then the same generated text: the formatted file stays, with its date.
    format("a = 1;\n");
    let date = modified();
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert_eq!(write_generated(&dir, &file("a  =  1;")).unwrap(), (0, vec![]));
    assert_eq!((read(), modified()), ("a = 1;\n".to_string(), date));
    // A new generated text replaces it.
    assert_eq!(write_generated(&dir, &file("a  =  2;")).unwrap(), (1, vec![]));
    assert_eq!(read(), "a  =  2;");
    // Formatted again, then edited by hand: kept, and formatting doesn't make it the builder's.
    format("a = 2;\n");
    std::fs::write(dir.join("lib/a.dart"), "a = 2; // mine\n").unwrap();
    format("a = 2; // mine\n");
    assert_eq!(write_generated(&dir, &file("a  =  2;")).unwrap(), (0, vec!["lib/a.dart".to_string()]));
    assert_eq!(read(), "a = 2; // mine\n");
}

/// A generated Dart file or pubspec.yaml changed by hand is an error saying where custom code goes; a changed
/// platform file or image isn't (native edits have their own editor).
#[test]
fn hand_edits_of_generated_code_are_errors() {
    let kept = ["lib/pages/home/home.dart", "pubspec.yaml", "android/app/src/main/AndroidManifest.xml", "assets/images/a.png"].map(String::from);
    let errors = hand_edit_errors(&kept);
    assert_eq!(errors.len(), 2);
    assert!(errors[0].starts_with("lib/pages/home/home.dart was changed outside FullApp"));
    assert!(errors.iter().all(|e| e.contains("lib/custom_code/") && e.contains("Lock")));
    assert!(hand_edit_errors(&[]).is_empty());
}

/// Brackets outside string literals must balance in every generated file.
pub(crate) fn balanced(text: &str) -> bool {
    let mut stack = vec![];
    let mut quote: Option<char> = None;
    let mut prev = ' ';
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        // skip // comments (they may hold apostrophes)
        if quote.is_none() && c == '/' && chars.peek() == Some(&'/') {
            for n in chars.by_ref() {
                if n == '\n' {
                    break;
                }
            }
            prev = '\n';
            continue;
        }
        if let Some(q) = quote {
            if c == q && prev != '\\' {
                quote = None;
            }
        } else if c == '\'' || c == '"' {
            quote = Some(c);
        } else if "([{".contains(c) {
            stack.push(c);
        } else if ")]}".contains(c) {
            let open = stack.pop();
            let want = match c {
                ')' => '(',
                ']' => '[',
                _ => '{',
            };
            if open != Some(want) {
                return false;
            }
        }
        prev = if prev == '\\' && c == '\\' { ' ' } else { c };
    }
    stack.is_empty()
}

#[test]
fn palette_has_every_widget() {
    let mut seen = std::collections::HashSet::new();
    for cat in PALETTE {
        seen.extend(cat.kinds.iter().copied());
    }
    assert_eq!(seen.len(), palette_widget_count(""));
}

#[test]
fn every_template_exports_balanced_dart() {
    for t in PROJECT_TEMPLATES {
        let p = project_from_template(t, "Test App");
        for f in all_files(&p) {
            if f.path.ends_with(".dart") {
                assert!(balanced(&f.text), "{} from {t} is unbalanced:\n{}", f.path, f.text);
            }
        }
    }
}

#[test]
fn every_widget_exports_balanced_dart() {
    let mut p = Project::blank("All");
    let mut seen = std::collections::HashSet::new();
    for cat in PALETTE {
        for k in cat.kinds {
            if seen.insert(*k) {
                let mut n = Node::new(*k);
                n.props.flex = 1;
                n.props.padding = [4.0; 4];
                n.props.visible_if = "flag".into();
                n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: Action::templates() });
                p.pages[0].root.children.push(n);
            }
        }
    }
    p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
    let mut calls: Vec<Action> = crate::action::CATALOG.iter().map(|d| Action::Do(crate::action::new_call(d))).collect();
    calls.push(Action::Conditional { condition: Condition { left: "flag".into(), op: CondOp::IsTrue, right: String::new(), ..Default::default() }, then: Action::templates(), else_ifs: vec![], otherwise: vec![Action::Terminate] });
    calls.push(Action::Conditional {
        condition: Condition { left: "flag".into(), op: CondOp::IsTrue, right: String::new(), extra: vec![Condition { left: "count".into(), op: CondOp::Greater, right: "1".into(), ..Default::default() }], any: true },
        then: vec![],
        else_ifs: vec![ElseIf { condition: Condition { left: "count".into(), op: CondOp::Equal, right: "0".into(), ..Default::default() }, actions: Action::templates() }],
        otherwise: vec![Action::LoopBreak],
    });
    calls.push(Action::Loop { condition: Condition { left: "flag".into(), op: CondOp::Equal, right: "x".into(), ..Default::default() }, body: vec![Action::LoopBreak] });
    calls.push(Action::Parallel { branches: vec![Action::templates(), vec![]] });
    calls.push(Action::TryCatch { body: Action::templates(), catch: vec![] });
    p.pages[0].state.push(Variable::new("count", VarType::Integer, "0"));
    p.pages[0].on_load = calls;
    for f in all_files(&p) {
        if f.path.ends_with(".dart") {
            assert!(balanced(&f.text), "{} is unbalanced:\n{}", f.path, f.text);
        }
    }
}

/// The projects whose export is compiled with Flutter (pub get, analyze, build web) besides golden/project/: each
/// project template, every page template, and every widget as a new one (`widgets::template`, golden/template/), one
/// page each. `FULLAPP_FLUTTER_OUT=<folder> cargo test flutter_check_projects -- --ignored` writes them as JSON.
#[test]
#[ignore = "writes projects for flutter analyze and build (FULLAPP_FLUTTER_OUT)"]
fn flutter_check_projects() {
    let out = std::path::PathBuf::from(std::env::var("FULLAPP_FLUTTER_OUT").expect("FULLAPP_FLUTTER_OUT=<folder>"));
    std::fs::create_dir_all(&out).unwrap();
    let write = |name: &str, p: &Project| std::fs::write(out.join(format!("{name}.json")), crate::core::model::project_to_json(p)).unwrap();
    for t in PROJECT_TEMPLATES {
        write(&format!("template_{}", t.to_lowercase().replace(' ', "_")), &project_from_template(t, "Test App"));
    }
    let mut pages = Project::blank("Page Templates");
    pages.pages.clear();
    for t in crate::core::model::PAGE_TEMPLATES {
        pages.pages.push(crate::core::model::page_from_template(t, &format!("{}Page", t.replace(' ', ""))));
    }
    pages.initial_page = pages.pages[0].id;
    write("page_templates", &pages);
    let mut widgets = Project::blank("Widget Templates");
    widgets.pages.clear();
    // Those a new one of which is an error of the project, rightly (no custom widget, component or AdMob key chosen, a
    // span outside a RichText, a paginated table without generated rows): kitchen_sink has them set up.
    let needs_setup = [Kind::CustomWidget, Kind::ComponentRef, Kind::AdBanner, Kind::RichTextSpan, Kind::PaginatedDataTable];
    for spec in crate::widget::ALL.iter().filter(|s| !needs_setup.contains(&s.kind)) {
        let mut page = crate::core::model::Page::new(&format!("{:?}Page", spec.kind));
        page.root.children.push(crate::widget::template(spec.kind));
        widgets.pages.push(page);
    }
    widgets.initial_page = widgets.pages[0].id;
    write("widget_templates", &widgets);
}

/// An action's output that nothing reads was an unused_local_variable warning in the app (golden/project/
/// online_actions.json: 28 of them): it is declared with an ignore comment; an output read later, or a variable only
/// assigned, is told apart from a read one.
#[test]
fn unread_action_outputs_are_not_analyzer_warnings() {
    let flow = "final rows = await NotesTable().queryRows();\nfinal used = await load();\nprint(used);\n  String? audio;\n  audio = await record();\nbool ok = false;\nif (ok == true) {}\nreturn done;\n";
    assert_eq!(
        action_code::unread_outputs_allowed(flow),
        "// ignore: unused_local_variable\nfinal rows = await NotesTable().queryRows();\nfinal used = await load();\nprint(used);\n  // ignore: unused_local_variable\n  String? audio;\n  audio = await record();\nbool ok = false;\nif (ok == true) {}\nreturn done;\n"
    );
    assert_eq!(action_code::unread_outputs_allowed("context.safePop();\n"), "context.safePop();\n");
    // A lambda's parameter of the same name before it, a member of the same name after it: not reads.
    assert_eq!(
        action_code::unread_outputs_allowed("await t.delete(matchingRows: (rows) => rows.eq('id', 2));\nfinal rows = await t.query();\nString paymentId = '';\nif (response.paymentId == null) {}\npaymentId = response.paymentId ?? '';\n"),
        "await t.delete(matchingRows: (rows) => rows.eq('id', 2));\n// ignore: unused_local_variable\nfinal rows = await t.query();\n// ignore: unused_local_variable\nString paymentId = '';\nif (response.paymentId == null) {}\npaymentId = response.paymentId ?? '';\n"
    );
    // A lambda's parameter of the same name after it (Razorpay's `(paymentId) => …`): not a read either.
    assert!(action_code::unread_outputs_allowed("String paymentId = '';\nawait pay(onReceivedResponse: (paymentId) => other = paymentId,);\n").starts_with("// ignore: unused_local_variable\n"));
}

/// A component parameter of a data type (Dart `dynamic`) was declared `final dynamic? output;`, an
/// unnecessary_question_mark warning (golden/project/vocostar.json, CardMediaList).
#[test]
fn a_dynamic_parameter_is_not_declared_nullable_twice() {
    assert_eq!(page::nullable("dynamic"), "dynamic");
    assert_eq!(page::nullable("String"), "String?");
    let mut p = Project::blank("Params");
    let mut root = Node::new(Kind::Column);
    root.inspector.component_parameters.push(Variable::new("output", VarType::DataType, ""));
    root.inspector.component_parameters.push(Variable::new("name", VarType::String, ""));
    p.components.push(Component { id: new_id(), name: "Card".into(), root });
    let file = all_files(&p).into_iter().find(|f| f.path == "lib/components/card_widget.dart").expect("the component's file");
    assert!(file.text.contains("  final dynamic output;\n") && file.text.contains("  final String? name;\n"), "{}", file.text);
}

/// An older file's Navigate To (Action::NavigateTo) whose page was deleted went to `HomePage`, which doesn't
/// compile in a project without a HomePage; it is the catalogue's comment for a Navigate To without a page.
#[test]
fn a_navigate_to_a_deleted_page_compiles() {
    let mut p = Project::blank("Gone");
    p.pages[0].name = "Start".into();
    p.pages[0].on_load = vec![Action::NavigateTo { page: 987_654 }];
    let page = page_file(&p, &p.pages[0]).text;
    assert!(page.contains("// Navigate To: no page selected") && !page.contains("HomePage"), "{page}");
}

/// An app that keeps push tokens started blank when Firebase had no configuration yet (the Dart Preview of
/// golden/project/online_actions.json: FirebaseAuth.instance threw before runApp). Without a Firebase app the
/// token isn't kept, and the app starts.
#[test]
fn push_tokens_wait_for_a_firebase_app() {
    let p = crate::action::online::sample_project();
    let util = all_files(&p).into_iter().find(|f| f.path == "lib/backend/push_notifications/push_notifications_util.dart").expect("the push util");
    let body = util.text.split("void registerPushNotificationToken(String usersCollection) {").nth(1).unwrap_or_default();
    assert!(body.trim_start().starts_with("if (Firebase.apps.isEmpty) return;") && util.text.contains("import 'package:firebase_core/firebase_core.dart';"), "{}", util.text);
}

/// The exported code follows the official rules, as a new `flutter create` project does (PLAN_CODE_PROPRE.md,
/// phase 1): flutter_lints in the dev dependencies and its `include:`, no more `unused_import: ignore`. A version
/// the project sets itself (Settings › dev dependencies) wins.
#[test]
fn exported_code_uses_the_official_lints() {
    let mut project = crate::core::model::project_from_template("Travel App", "Lints");
    let files = all_files(&project);
    let options = files.iter().find(|f| f.path == "analysis_options.yaml").unwrap();
    assert_eq!(options.text, "include: package:flutter_lints/flutter.yaml\n");
    let spec = pubspec(&project).text;
    assert!(spec.contains("\ndev_dependencies:\n  flutter_lints: ^6.0.0\n\nflutter:\n"), "{spec}");
    setting::deps::DEV.set_rows(&mut project, &[vec!["flutter_lints".into(), "^5.0.0".into()]]);
    let spec = pubspec(&project).text;
    assert!(spec.contains("\ndev_dependencies:\n  flutter_lints: ^5.0.0\n\n") && !spec.contains("^6.0.0"), "{spec}");
}

/// The final search of PLAN_CODE_PROPRE.md phase 6: the code exported for the 11 test projects (golden/project and
/// the three built-in ones: every file of `all_files`, paths included) names no `FF…`, `ff…`, `FlutterFlow…`,
/// `flutter_flow…` nor the product's earlier name (crate::brand), but in the justified exceptions below (written in the plan, « Ce qui
/// garde le nom FlutterFlow, volontairement »).
#[test]
fn the_exported_code_has_no_earlier_name() {
    // An earlier name: a class or helper of FlutterFlow's (`FFAppState`, `FlutterFlowTheme`), a helper, field or key
    // with `ff` (`ffLatLngOf`, `_ffValues`, `'ff_counts'`), a file or folder (`flutter_flow/`), the earlier product.
    let earlier = regex::Regex::new(r"\bFF[A-Z][a-z]|\b_?ff[A-Z_]|(?i)flutter_?flow|(?i)flow_?craft").unwrap();
    // (what the line holds, why the name stays).
    const EXCEPTIONS: &[(&str, &str)] = &[
        (r"flutterflow_colorpicker|showFFColorPicker", "a package of pub.dev and its function (an outside package)"),
        (r"github\.com/FlutterFlow/", "the git repositories of packages FlutterFlow forked (outside repositories)"),
        (r"flutterflowcors\.cloudfunctions\.net", "the CORS proxies of the PDF viewer (an outside service)"),
        (r"FlutterFlow \| Partner Integration", "the header OneSignal asks of FlutterFlow's integration (an outside service)"),
        (r"modified by FlutterFlow, Inc\.", "a licence notice, which stays"),
        (r"prefs\.get\('ff_|_secureStorage\.read\(key: 'ff_|getString\('ff_language'\)|older key \(?`ff_", "the keys an app installed from an earlier export saved its values under (the users' data)"),
        (r"ff_push_notifications", "the Firestore collection of the push notifications (the backend's data)"),
        (r"assets/\S*ff_", "a media file of the project, named after the person's file (the person's data)"),
        (r"data: 'https://flutterflow\.io/'", "the value of an older project's Barcode (the person's data, format 7)"),
    ];
    let exceptions: Vec<regex::Regex> = EXCEPTIONS.iter().map(|(re, _)| regex::Regex::new(re).unwrap()).collect();
    let mut projects: Vec<(String, Project)> = std::fs::read_dir(crate::repo::root().join("golden/project")).unwrap().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|p| (p.file_stem().unwrap().to_string_lossy().to_string(), crate::core::model::project_from_json(&std::fs::read_to_string(&p).unwrap()).unwrap()))
        .collect();
    projects.push(("sample".into(), crate::core::model::project_from_template("Travel App", "My App")));
    projects.push(("custom_sample".into(), crate::editor::code::custom::sample_project()));
    projects.push(("kitchen_sink".into(), kitchen_sink()));
    assert_eq!(projects.len(), 11);
    let mut found = vec![];
    for (name, project) in &projects {
        for file in all_files(project) {
            if earlier.is_match(&file.path) && !exceptions.iter().any(|e| e.is_match(&file.path)) { found.push(format!("{name}/{}", file.path)); }
            for (i, line) in file.text.lines().enumerate() {
                if !earlier.is_match(line) || exceptions.iter().any(|e| e.is_match(line)) { continue; }
                // A comment of the person's custom code is the person's text.
                if file.path.starts_with("lib/custom_code/") && line.trim_start().starts_with("//") { continue; }
                found.push(format!("{name}/{}:{}: {}", file.path, i + 1, line.trim()));
            }
        }
    }
    assert!(found.is_empty(), "earlier names in the exported code:\n{}", found.join("\n"));
}

/// The time of a whole generation of the 11 projects of T5, without the cache (crate::export::gen_cache), and the share of
/// `standard::finish` (PLAN_CODE_PROPRE.md, phase 6c): `cargo test generation_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timing measurement (--nocapture)"]
fn generation_timing() {
    use std::time::{Duration, Instant};
    let projects = t5_projects();
    const RUNS: u32 = 5;
    let (mut all, mut finish) = (Duration::ZERO, Duration::ZERO);
    println!("| projet | all_files sans cache | dont standard::finish |\n|---|---:|---:|");
    for (name, project) in &projects {
        let t = Instant::now();
        let mut files = vec![];
        for _ in 0..RUNS { files = crate::export::gen_cache::without(|| all_files(project)); }
        let whole = t.elapsed() / RUNS;
        // `finish` alone, on the files as they were before it: the step is measured on a copy of what it read.
        let before = crate::export::gen_cache::without(|| unfinished_files(project));
        let t = Instant::now();
        for _ in 0..RUNS { let mut copy = before.clone(); standard::finish(project, &mut copy); std::hint::black_box(copy); }
        let step = t.elapsed() / RUNS;
        std::hint::black_box(files);
        all += whole;
        finish += step;
        println!("| {name} | {whole:.1?} | {step:.1?} |");
    }
    println!("| **11 projets** | **{all:.1?}** | **{finish:.1?}** |");
}

/// The 11 projects of T5 and kitchen_sink.
fn t5_projects() -> Vec<(String, Project)> {
    let mut projects: Vec<(String, Project)> = std::fs::read_dir(crate::repo::root().join("golden/project")).unwrap().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|p| (p.file_stem().unwrap().to_string_lossy().to_string(), crate::core::model::project_from_json(&std::fs::read_to_string(&p).unwrap()).unwrap()))
        .collect();
    projects.sort_by(|a, b| a.0.cmp(&b.0));
    projects.push(("sample".into(), crate::core::model::project_from_template("Travel App", "My App")));
    projects.push(("custom_sample".into(), crate::editor::code::custom::sample_project()));
    projects.push(("kitchen_sink".into(), kitchen_sink()));
    projects
}

/// The generator writes the code as it is exported (PLAN_CODE_PROPRE.md, phase 6c): before the passes over the whole
/// export (`standard::finish`), no file it writes (the person's custom code aside) says FlutterFlow's forms that a
/// pass used to turn into Flutter's: the theme by `AppTheme.of(context)`, the app state by `AppState()`, the texts by
/// `getText(…)`, the language by `AppLocalizations`. And no mark of a value a build reads (`/*@state x*/`,
/// crate::export::codegen::state_access) is left in the export.
#[test]
fn the_generator_writes_the_exported_forms() {
    let mut found = vec![];
    for (name, project) in t5_projects() {
        for file in crate::export::gen_cache::without(|| unfinished_files(&project)) {
            if !file.path.ends_with(".dart") || file.path.starts_with("lib/custom_code/") { continue; }
            for (range, part) in standard::parts(&file.text) {
                if !matches!(part, standard::Part::Code | standard::Part::Interpolation) { continue; }
                let code = &file.text[range];
                for form in ["AppTheme.of(", "AppState()", "AppLocalizations.of(context).", "AppLocalizations.localeNotifier", "AppLocalizations.supportedLocales", "AppLocalizations.initialize", "AppLocalizations.resolveCode", "AppLocalizations.parseLocale", "AppLocalizations.storeLocale", "AppLocalizations.getStoredLocale", "AppLocalizations.defaultCode"] {
                    if code.contains(form) { found.push(format!("{name}/{}: {form}", file.path)); }
                }
            }
        }
        for file in all_files(&project) {
            if file.text.contains("/*@state ") { found.push(format!("{name}/{}: a mark left", file.path)); }
        }
    }
    found.dedup();
    assert!(found.is_empty(), "earlier forms written by the generator:\n{}", found.join("\n"));
}

/// A translated page whose texts read state values named like words of the code (`fallback`, `variables`: the
/// arguments of the earlier `getText`) or like the local another one takes (`node` is the loop variable of the page's
/// `initState`, so it is read as `appNode`; a value `appNode` is then `appAppNode`): each value one local, each local
/// declared once (two `final appNode` didn't compile). The export of this project passes `flutter analyze` with no issue.
#[test]
fn a_translated_page_reads_its_state_values_under_free_names() {
    let mut p = Project::blank("Names");
    setting::lang::LIST.set_rows(&mut p, &[vec!["en".into()], vec!["fr".into()]]);
    for name in ["fallback", "variables", "node", "appNode"] {
        p.app_state.push(Variable::new(name, VarType::String, "x"));
    }
    let mut text = Node::new(Kind::Text);
    *text.props.text_mut() = "Hi {{fallback}} and {{variables}}".into();
    let mut other = Node::new(Kind::Text);
    *other.props.text_mut() = "{{node}} then {{appNode}}".into();
    let field = Node::new(Kind::TextField);
    p.pages[0].root.children = vec![text, other, field];
    let page = page_file(&p, &p.pages[0]).text;
    for line in [
        "    final fallback = context.select<AppState, String>((s) => s.fallback);\n    final variables = context.select<AppState, String>((s) => s.variables);\n    final appNode = context.select<AppState, String>((s) => s.node);\n    final appAppNode = context.select<AppState, String>((s) => s.appNode);\n",
        "Text(AppLocalizations.of(context)!.hiAnd(fallback.toString(), variables.toString()),",
        "Text(AppLocalizations.of(context)!.then(appAppNode.toString(), appNode.toString()),",
        "for (final node in _focus.values)",
    ] {
        assert!(page.contains(line), "{line}\n{page}");
    }
}

/// An output declared in a parallel branch and read after it: one variable of the flow (Splash pages'
/// `currencyAdd`, `packageName`), set by the branch.
#[test]
fn an_output_of_a_branch_is_the_flows() {
    let flow = "    await Future.wait([\n      Future(() async {\n        final currencyAdd = await actions.getCurrencySymbol('USD');\n      }),\n    ]);\n    appState.currencyType = currencyAdd;\n";
    let out = super::action_code::hoist_outputs(flow, 2);
    assert!(out.starts_with("    dynamic currencyAdd;\n"), "{out}");
    assert!(out.contains("        currencyAdd = await actions.getCurrencySymbol('USD');\n") && !out.contains("final currencyAdd"), "{out}");
    // Two actions giving the same name: one variable.
    let twice = "  final lastSlideAction = 1;\n  final lastSlideAction = 2;\n";
    let out = super::action_code::hoist_outputs(twice, 1);
    assert_eq!(out, "  dynamic lastSlideAction;\n  lastSlideAction = 1;\n  lastSlideAction = 2;\n");
    // Read only in its own branch: as it was.
    let own = "  if (a) {\n    final x = 1;\n    print(x);\n  }\n";
    assert_eq!(super::action_code::hoist_outputs(own, 1), own);
}

/// A carriage return in a text (a template's app state list) is written escaped: raw, it ended the line of the
/// literal (`Unterminated string literal`).
#[test]
fn a_carriage_return_is_escaped() {
    assert_eq!(dart_str("a\r\nb"), "'a\\r\\nb'");
}

/// The gesture's values a flow reads (FlutterFlow's action inputs) are declared from its details.
#[test]
fn the_gesture_inputs_are_declared() {
    let lines = super::tree::gesture_inputs("onHorizontalDragUpdate", "x = onGestureDetectorDeltaX + onGestureDetectorLocalPositionX;");
    assert_eq!(lines, ["final onGestureDetectorLocalPositionX = details.localPosition.dx;", "final onGestureDetectorDeltaX = details.delta.dx;"]);
    assert!(super::tree::gesture_inputs("onTapDown", "y = 1;").is_empty());
}

/// The template's own dependencies at any version for a second resolution; the generated app's pins kept.
#[test]
fn the_project_dependencies_are_relaxed() {
    let mut p = Project::blank("Relax");
    setting::deps::CUSTOM.set_rows(&mut p, &[vec!["syncfusion_flutter_charts".into(), "^24.1.41".into()]]);
    let text = "name: relax\n\ndependencies:\n  flutter:\n    sdk: flutter\n  google_fonts: 6.3.3\n  syncfusion_flutter_charts: ^24.1.41\n\ndev_dependencies:\n  flutter_lints: ^6.0.0\n";
    let out = relaxed_pubspec(text, &p).unwrap();
    assert!(out.contains("  syncfusion_flutter_charts: any\n") && out.contains("  google_fonts: 6.3.3\n"), "{out}");
    assert!(relaxed_pubspec(&out, &p).is_none());
}
