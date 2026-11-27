//! L'aperçu (mode Preview) comme l'app : les gestes vont au widget le plus profond qui les prend, les actions
//! s'exécutent, l'état suit.

use crate::studio::*;
use crate::gate::audit::ui_test::{click_at, frame};
use crate::gate::canvas_sweep::{app_with, placed, SIZE};
use crate::core::model::*;
use crate::editor::preview::PreviewState;

fn preview(ctx: &egui::Context, app: &mut FlowApp) {
    app.start_preview();
    for _ in 0..4 { frame(ctx, app, SIZE, vec![]); }
}

fn center_of(ctx: &egui::Context, id: u64) -> egui::Pos2 {
    placed(ctx).iter().filter(|p| p.id == id && p.rect.is_positive()).max_by_key(|p| p.depth).unwrap_or_else(|| panic!("{id} absent")).rect.center()
}

fn snack(preview: &PreviewState) -> Option<String> {
    preview.running.as_ref().and_then(|p| p.snack.as_ref()).map(|s| s.0.clone())
}

/// Un bouton dans une PageView, un Carousel, un Container cliquable : le tap est le sien (Flutter : le plus profond
/// gagne l'arène des gestes), pas celui du parent.
#[test]
fn a_tap_goes_to_the_deepest_widget_that_takes_it() {
    for parent_kind in [Kind::Container, Kind::PageView, Kind::Carousel, Kind::Expandable, Kind::FlippableCard] {
        let ctx = egui::Context::default();
        let mut button = Node::new(Kind::Button).on_tap(Action::ShowSnackBar { message: "inner".into(), millis: 4000 });
        *button.props.text_mut() = "Tap me".into();
        let id = button.id;
        let mut parent = Node::new(parent_kind);
        match parent_kind {
            Kind::Container => { parent.children = vec![button]; parent = parent.on_tap(Action::ShowSnackBar { message: "outer".into(), millis: 4000 }); }
            Kind::PageView | Kind::Carousel => { parent.children[0].children = vec![button]; }
            Kind::FlippableCard => { parent.children[0].children = vec![button]; }
            // In its Collapsed View, the one shown (the Expanded View is laid out unseen: it takes no tap).
            Kind::Expandable => { parent.children[1].children = vec![button]; }
            _ => { parent.children = vec![button]; }
        }
        let pid = parent.id;
        let mut app = app_with(&ctx, vec![parent]);
        preview(&ctx, &mut app);
        let at = center_of(&ctx, id);
        click_at(&ctx, &mut app, SIZE, at);
        for _ in 0..2 { frame(&ctx, &mut app, SIZE, vec![]); }
        assert_eq!(snack(&app.preview).as_deref(), Some("inner"), "{parent_kind:?} : le tap du bouton");
        let v = app.preview.running.as_ref().unwrap().rt.vals.get(&pid).cloned().unwrap_or_default();
        assert!(v.sel.unwrap_or(0) == 0 && v.on.is_none(), "{parent_kind:?} a pris le tap du bouton : {v:?}");
    }
}

/// Une page dont On Page Load navigue vers elle-même (golden/projects/tiny.json, Page2) : l'aperçu exécutait la file
/// d'actions dans une seule image, sans fin, jusqu'à ce que le système tue l'éditeur. Comme dans l'app, les actions
/// de la page chargée attendent l'image suivante : chaque image avance d'une navigation et rend la main.
#[test]
fn a_page_that_navigates_to_itself_on_load_does_not_freeze_the_preview() {
    let ctx = egui::Context::default();
    let mut app = app_with(&ctx, vec![]);
    let page = app.project.pages[0].id;
    app.project.setup().pages[0].on_load = vec![Action::NavigateTo { page }, Action::ShowSnackBar { message: "loaded".into(), millis: 4000 }];
    app.start_preview();
    for _ in 0..5 { frame(&ctx, &mut app, SIZE, vec![]); }
    let pv = app.preview.running.as_ref().unwrap();
    assert!(pv.stack.len() <= 8, "{} pages empilées en 5 images", pv.stack.len());
    assert!(pv.queue.len() <= 4, "{} actions en attente", pv.queue.len());
}

/// Les actions qui suivent une navigation s'exécutent toujours, à l'image suivante.
#[test]
fn actions_after_a_navigation_still_run() {
    let ctx = egui::Context::default();
    let mut app = app_with(&ctx, vec![]);
    let mut second = Page::new("Second");
    second.on_load = vec![Action::ShowSnackBar { message: "second loaded".into(), millis: 4000 }];
    let second_id = second.id;
    app.project.setup().pages.push(second);
    app.project.setup().pages[0].on_load = vec![Action::NavigateTo { page: second_id }];
    app.start_preview();
    for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
    assert_eq!(app.preview.running.as_ref().unwrap().stack.last(), Some(&second_id));
    assert_eq!(snack(&app.preview).as_deref(), Some("second loaded"));
}

/// Une navigation montre la page quittée sous la nouvelle pendant la transition, comme Flutter garde la route
/// précédente peinte sous un fondu : l'aperçu partait d'un écran noir, et une page qui navigue vers elle-même au
/// chargement (tiny.json › Page2) restait noire, sa transition recommençant à chaque image.
#[test]
fn the_page_left_stays_under_the_transition() {
    fn fills(out: &egui::FullOutput, color: egui::Color32) -> usize {
        fn walk(s: &egui::Shape, color: egui::Color32, n: &mut usize) {
            match s {
                // Une page entière : le cadre de l'appareil, réduit par l'en-tête Preview (110 px) et les bascules
                // du bas, fait ~291 px de large à SIZE. 200 garde une page et exclut un simple trait.
                egui::Shape::Rect(r) if r.fill == color && r.rect.width() > 200.0 => *n += 1,
                egui::Shape::Vec(v) => for s in v { walk(s, color, n) },
                _ => {}
            }
        }
        let mut n = 0;
        for s in &out.shapes { walk(&s.shape, color, &mut n); }
        n
    }
    let ctx = egui::Context::default();
    let mut app = app_with(&ctx, vec![]);
    let red = egui::Color32::from_rgb(200, 30, 30);
    let mut second = Page::new("Second");
    second.background = ColorRef::Custom([30, 30, 200, 255]);
    let second_id = second.id;
    app.project.setup().pages.push(second);
    app.project.setup().pages[0].background = ColorRef::Custom([200, 30, 30, 255]);
    app.project.setup().pages[0].on_load = vec![Action::NavigateTo { page: second_id }];
    app.start_preview();
    frame(&ctx, &mut app, SIZE, vec![]);
    let out = frame(&ctx, &mut app, SIZE, vec![]);
    assert_eq!(app.preview.running.as_ref().unwrap().stack.last(), Some(&second_id));
    assert!(fills(&out, red) > 0, "la page quittée n'est pas sous la transition");
    // La transition finie, seule la nouvelle page reste.
    for _ in 0..40 { frame(&ctx, &mut app, SIZE, vec![]); }
    let out = frame(&ctx, &mut app, SIZE, vec![]);
    assert_eq!(fills(&out, red), 0);
}

/// Set App Language dans l'aperçu (la page de langues de VocoStar) : les textes traduits passent dans la langue choisie,
/// comme dans l'app ; ils restaient dans la langue d'affichage. L'éditeur, lui, garde sa langue d'affichage.
#[test]
fn set_app_language_switches_the_preview_s_texts() {
    let ctx = egui::Context::default();
    let mut text = Node::new(Kind::Text);
    *text.props.text_mut() = "Hello".into();
    let mut call = crate::action::new_call(crate::action::def("set_app_language").unwrap());
    call.params.insert("language".into(), "fr".into());
    let mut button = Node::new(Kind::Button).on_tap(Action::Do(call));
    *button.props.text_mut() = "Français".into();
    let id = button.id;
    let mut app = app_with(&ctx, vec![text, button]);
    crate::core::project_setting::lang::LIST.set_rows(app.project.setup(), &[vec!["en".into()], vec!["fr".into()]]);
    crate::core::project_setting::lang::TRANSLATIONS.set_rows(app.project.setup(), &[vec![crate::localization::key("Hello"), "fr".into(), "Bonjour".into()]]);
    let shown = |ctx: &egui::Context| crate::render::layout::paint::painted_texts(ctx).into_iter().map(|(t, _)| t).collect::<Vec<_>>();
    preview(&ctx, &mut app);
    assert!(shown(&ctx).iter().any(|t| t == "Hello"), "{:?}", shown(&ctx));
    let at = center_of(&ctx, id);
    click_at(&ctx, &mut app, SIZE, at);
    for _ in 0..3 { frame(&ctx, &mut app, SIZE, vec![]); }
    assert_eq!(app.preview.running.as_ref().unwrap().language.as_deref(), Some("fr"));
    assert!(shown(&ctx).iter().any(|t| t == "Bonjour") && !shown(&ctx).iter().any(|t| t == "Hello"), "{:?}", shown(&ctx));
    app.preview.running = None;
    for _ in 0..3 { frame(&ctx, &mut app, SIZE, vec![]); }
    assert!(shown(&ctx).iter().any(|t| t == "Hello"), "l'éditeur revient à la langue d'affichage : {:?}", shown(&ctx));
}

/// Un texte passé à un composant (les en-têtes et cartes de VocoStar, traduits dans l'original) : le canevas le montre
/// dans la langue d'affichage, comme l'app (`getText` à l'export).
#[test]
fn a_text_passed_to_a_component_shows_in_the_display_language() {
    let ctx = egui::Context::default();
    let mut root = Node::new(Kind::Text);
    root.inspector.component_parameters = vec![Variable::new("title", VarType::String, "")];
    let mut b = crate::core::bindings::Binding::new(crate::core::bindings::Source::ComponentParameter, "title");
    b.page = Some(77);
    root.props.bindings.insert("text".into(), b);
    let mut instance = Node::new(Kind::ComponentRef);
    *instance.props.component_mut() = 77;
    instance.inspector.component_arguments.insert("title".into(), crate::core::bindings::Input::literal(VarType::String, "Hello"));
    let mut app = app_with(&ctx, vec![instance]);
    app.project.setup().components.push(Component { id: 77, name: "Card".into(), root });
    crate::core::project_setting::lang::LIST.set_rows(app.project.setup(), &[vec!["en".into()], vec!["fr".into()]]);
    crate::core::project_setting::lang::TRANSLATIONS.set_rows(app.project.setup(), &[vec![crate::localization::key("Hello"), "fr".into(), "Bonjour".into()]]);
    crate::core::project_setting::lang::PREVIEW.set(app.project.setup(), "fr");
    for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
    let shown: Vec<String> = crate::render::layout::paint::painted_texts(&ctx).into_iter().map(|(t, _)| t).collect();
    assert!(shown.iter().any(|t| t == "Bonjour"), "{shown:?}");
    let code = crate::export::codegen::page_file(&app.project, &app.project.pages[0]).text;
    assert!(code.contains("CardWidget(title: AppLocalizations.of(context)!."), "{code}");
}

/// Un projet traduit (VocoStar) : les widgets que le canevas lit dans leur code (DropDown, RadioButton…) recevaient
/// `getText('txt_…', fallback: …)` et montraient la clé ou rien ; ils montrent le texte dans la langue d'affichage, et
/// un menu à libellés montre le libellé de son choix, pas sa valeur.
#[test]
fn translated_options_hints_and_labels_show_in_the_display_language() {
    let ctx = egui::Context::default();
    let mut menu = Node::new(Kind::DropDown);
    *menu.props.options_mut() = vec!["en".into(), "fr".into()];
    *menu.props.hint_mut() = "Pick a language".into();
    menu.props.spec.insert("option_labels".into(), "true".into());
    menu.props.spec.insert("option_label_list".into(), "English\nFrench".into());
    let mut picked = menu.clone();
    picked.id = crate::core::model::new_id();
    *picked.props.hint_mut() = String::new();
    picked.props.form_mut().initial_option = "fr".into();
    let mut radio = Node::new(Kind::RadioButton);
    *radio.props.options_mut() = vec!["Yes".into(), "No".into()];
    let mut app = app_with(&ctx, vec![menu, picked, radio]);
    crate::core::project_setting::lang::LIST.set_rows(app.project.setup(), &[vec!["en".into()], vec!["fr".into()]]);
    let row = |text: &str, fr: &str| vec![crate::localization::key(text), "fr".into(), fr.into()];
    crate::core::project_setting::lang::TRANSLATIONS.set_rows(app.project.setup(), &[row("Pick a language", "Choisir une langue"), row("French", "Français"), row("Yes", "Oui"), row("No", "Non")]);
    crate::core::project_setting::lang::PREVIEW.set(app.project.setup(), "fr");
    for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
    let shown: Vec<String> = crate::render::layout::paint::painted_texts(&ctx).into_iter().map(|(t, _)| t).collect();
    for text in ["Choisir une langue", "Français", "Oui", "Non"] { assert!(shown.iter().any(|t| t == text), "{text} : {shown:?}"); }
    assert!(!shown.iter().any(|t| t.starts_with("txt_")), "{shown:?}");
}

/// Une option, une indication ou un choix initial qui montre une variable de l'état : le canevas montre sa valeur,
/// comme un Text lié, dans un projet traduit (le code dit `AppLocalizations.of(context)!.hello(userName.toString())`,
/// le canevas montrait le texte avec `${AppState.instance.userName}`) comme dans un projet à une langue (le code dit
/// `'Hey ${AppState.instance.userName}'`, montré tel quel).
#[test]
fn options_and_hints_show_the_values_of_their_variables() {
    let ctx = egui::Context::default();
    let mut radio = Node::new(Kind::RadioButton);
    *radio.props.options_mut() = vec!["Hello {{userName}}".into(), "No".into()];
    let mut menu = Node::new(Kind::DropDown);
    *menu.props.options_mut() = vec!["a".into(), "b".into()];
    *menu.props.hint_mut() = "Hi {{userName}}".into();
    let mut app = app_with(&ctx, vec![radio.clone(), menu.clone()]);
    app.project.setup().app_state.push(crate::core::model::Variable::new("userName", crate::core::model::VarType::String, "Ann"));
    crate::core::project_setting::lang::LIST.set_rows(app.project.setup(), &[vec!["en".into()], vec!["fr".into()]]);
    let row = |text: &str, fr: &str| vec![crate::localization::key(text), "fr".into(), fr.into()];
    crate::core::project_setting::lang::TRANSLATIONS.set_rows(app.project.setup(), &[row("Hi {{userName}}", "Salut {{userName}}")]);
    crate::core::project_setting::lang::PREVIEW.set(app.project.setup(), "fr");
    let code = crate::export::codegen::page_file(&app.project, &app.project.pages[0]).text;
    assert!(code.contains("AppLocalizations.of(context)!.hello(userName.toString())") && code.contains("AppLocalizations.of(context)!.hiUserName("), "{code}");
    for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
    let shown: Vec<String> = crate::render::layout::paint::painted_texts(&ctx).into_iter().map(|(t, _)| t).collect();
    for text in ["Hello Ann", "Salut Ann"] { assert!(shown.iter().any(|t| t == text), "{text} : {shown:?}"); }
    assert!(!shown.iter().any(|t| t.contains("AppState") || t.contains("userName")), "{shown:?}");
    // One language: the options are literals.
    let ctx = egui::Context::default();
    *radio.props.options_mut() = vec!["Hey {{userName}}, it's $5".into(), "No".into()];
    let mut app = app_with(&ctx, vec![radio, menu]);
    app.project.setup().app_state.push(crate::core::model::Variable::new("userName", crate::core::model::VarType::String, "Ann"));
    // What the canvas reads: the widget's code on its own (the page's selects the value in its build).
    let code = crate::export::codegen::widget_code(&app.project, &app.project.pages[0].root.children[0]);
    assert!(code.contains("'Hey ${AppState.instance.userName}, it\\'s \\$5'"), "{code}");
    for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
    let shown: Vec<String> = crate::render::layout::paint::painted_texts(&ctx).into_iter().map(|(t, _)| t).collect();
    for text in ["Hey Ann, it's $5", "Hi Ann"] { assert!(shown.iter().any(|t| t == text), "{text} : {shown:?}"); }
    assert!(!shown.iter().any(|t| t.contains("AppState") || t.contains("userName")), "{shown:?}");
}
