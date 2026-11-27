//! The corpus of golden/dsl_flutter (PLAN_CODE_PROPRE.md, phase 0): pages written as a language model spontaneously
//! writes Flutter, read against the project they assume. `cargo test flutter_corpus -- --nocapture` prints how many are
//! accepted as they are and each one's problems.

use super::*;

/// The project the corpus assumes (golden/dsl_flutter/README.md): its pages and routes, its app state, its custom
/// actions.
pub(crate) fn corpus_project() -> Project {
    let mut p = Project::blank("Corpus");
    let pages = [
        ("HomePage", "/home"), ("LoginPage", "/login"), ("SignupPage", "/signup"), ("ProductsPage", "/products"),
        ("ProductDetailPage", "/productDetail"), ("CartPage", "/cart"), ("ProfilePage", "/profile"),
        ("SettingsPage", "/settings"), ("OnboardingPage", "/onboarding"), ("DashboardPage", "/dashboard"),
    ];
    p.pages.clear();
    for (i, (name, route)) in pages.iter().enumerate() {
        let mut page = Page::new(name);
        page.id = 100 + i as u64;
        page.root.id = 1000 + i as u64;
        page.route = route.to_string();
        p.pages.push(page);
    }
    // its images, as the project keeps them (the files say them as the exported app does: assets/images/…)
    p.assets = vec!["corpus.media/logo.png".into(), "corpus.media/onboarding_shopping.png".into()];
    use crate::core::model::{VarType, Variable};
    p.app_state = vec![
        Variable::new("userName", VarType::String, ""),
        Variable::new("isLoggedIn", VarType::Boolean, "false"),
        Variable::new("darkMode", VarType::Boolean, "false"),
        Variable::new("cartCount", VarType::Integer, "0"),
        Variable::new("notificationsEnabled", VarType::Boolean, "true"),
        Variable { is_list: true, ..Variable::new("favorites", VarType::String, "") },
    ];
    p.custom_code = vec![
        crate::editor::data::sources::SourceFile { name: "logout".into(), source: "Future logout(BuildContext context) async {}\n".into(), ..Default::default() },
        crate::editor::data::sources::SourceFile {
            name: "trackEvent".into(),
            source: "Future trackEvent(BuildContext context, String name) async {}\n".into(),
            parameters: vec![crate::editor::code::custom::Parameter { name: "name".into(), ty: "String".into(), ..Default::default() }],
            ..Default::default()
        },
    ];
    p
}

/// Each file of the corpus, read as the page it names: (file, problems; empty when accepted as it is).
pub(crate) fn read_corpus() -> Vec<(String, Vec<String>)> {
    let p = corpus_project();
    let mut files: Vec<_> = std::fs::read_dir(crate::repo::root().join("golden/dsl_flutter")).unwrap().flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|x| x == "dart")).collect();
    files.sort();
    files.iter().map(|f| {
        let text = std::fs::read_to_string(f).unwrap();
        let current = peek(&text).and_then(|(_, _, name)| name).and_then(|n| p.pages.iter().find(|pg| pg.name == n).map(|pg| pg.id));
        let problems = match page_from_dart(&text, &p, current) {
            Ok(_) => vec![],
            Err(e) => e.iter().map(|e| e.to_string()).collect(),
        };
        (f.file_name().unwrap().to_string_lossy().into_owned(), problems)
    }).collect()
}

/// How much of the corpus is read as it is; the problems of the rest, printed.
#[test]
fn flutter_corpus() {
    let read = read_corpus();
    let accepted = read.iter().filter(|(_, e)| e.is_empty()).count();
    let errors: usize = read.iter().map(|(_, e)| e.len()).sum();
    for (file, problems) in &read {
        println!("{file}: {}", if problems.is_empty() { "accepted".to_string() } else { format!("{} problem(s)", problems.len()) });
        for e in problems {
            println!("    {e}");
        }
    }
    println!("corpus: {accepted} / {} accepted as written, {errors} problems in all", read.len());
    assert!(read.len() >= 30, "{} files", read.len());
    // 19 novembre 2026 : 0 au départ, 27 après la phase 0 (les 5 autres ont une forme que le modèle ne garde pas) ;
    // 37 avec les 10 pages écrites par un agent (33 à 42, toutes lues).
    assert!(read.len() >= 42, "{} files", read.len());
    assert!(accepted >= 37, "{accepted} accepted");
    // The forms the builder can't keep are refused, each with what to write instead.
    for (file, needle) in [("09_login_controller.dart", "remove controller"), ("14_settings_setstate.dart", "Update Page State"), ("18_products_map.dart", "generated children"), ("23_login_loading.dart", "showLoadingIndicator"), ("29_product_detail_wide.dart", "percentage")] {
        let problems = &read.iter().find(|(f, _)| f == file).unwrap().1;
        assert!(problems.iter().any(|e| e.contains(needle)), "{file}: {problems:?}");
    }
}

/// A page read from Flutter, written by FullApp and read again, is the same page, written the same.
#[test]
fn flutter_pages_go_back_and_forth() {
    let p = corpus_project();
    let mut n = 0;
    for f in std::fs::read_dir(crate::repo::root().join("golden/dsl_flutter")).unwrap().flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|x| x == "dart")) {
        let text = std::fs::read_to_string(&f).unwrap();
        let current = peek(&text).and_then(|(_, _, name)| name).and_then(|n| p.pages.iter().find(|pg| pg.name == n).map(|pg| pg.id));
        let Ok((page, _)) = page_from_dart(&text, &p, current) else { continue };
        let written = page_to_dart(&p, &page);
        let (back, warnings) = page_from_dart(&written, &p, current).unwrap_or_else(|e| panic!("{}:\n{}\n{written}", f.display(), e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        assert!(back == page, "{}: changed when written and read again\n{written}", f.display());
        assert!(warnings.is_empty(), "{}: {warnings:?}", f.display());
        assert_eq!(page_to_dart(&p, &back), written, "{}", f.display());
        // What FullApp writes is Flutter's forms: no '#RRGGBB' colour, no choice as a string.
        assert!(!written.contains("mainAxisAlignment: '") && !written.contains("color: '#"), "{}\n{written}", f.display());
        n += 1;
    }
    assert!(n >= 37, "{n}");
}


/// The corpus's project as a project file, for an agent to write pages against it (golden/dsl_flutter/README.md,
/// « Pages écrites par un agent »): `FULLAPP_CORPUS_PROJECT=<file.json> cargo test write_the_corpus_project --
/// --ignored`.
#[test]
#[ignore]
fn write_the_corpus_project() {
    let out = std::env::var("FULLAPP_CORPUS_PROJECT").expect("FULLAPP_CORPUS_PROJECT=<file.json>");
    std::fs::write(out, crate::core::model::project_to_json(&corpus_project())).unwrap();
}
