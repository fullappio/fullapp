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
    use crate::model::{VarType, Variable};
    p.app_state = vec![
        Variable::new("userName", VarType::String, ""),
        Variable::new("isLoggedIn", VarType::Boolean, "false"),
        Variable::new("darkMode", VarType::Boolean, "false"),
        Variable::new("cartCount", VarType::Integer, "0"),
        Variable::new("notificationsEnabled", VarType::Boolean, "true"),
        Variable { is_list: true, ..Variable::new("favorites", VarType::String, "") },
    ];
    p.custom_code = vec![
        crate::sources::SourceFile { name: "logout".into(), source: "Future logout(BuildContext context) async {}\n".into(), ..Default::default() },
        crate::sources::SourceFile {
            name: "trackEvent".into(),
            source: "Future trackEvent(BuildContext context, String name) async {}\n".into(),
            parameters: vec![crate::custom::Parameter { name: "name".into(), ty: "String".into(), ..Default::default() }],
            ..Default::default()
        },
    ];
    p
}

/// Each file of the corpus, read as the page it names: (file, problems; empty when accepted as it is).
pub(crate) fn read_corpus() -> Vec<(String, Vec<String>)> {
    let p = corpus_project();
    let mut files: Vec<_> = std::fs::read_dir("golden/dsl_flutter").unwrap().flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|x| x == "dart")).collect();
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
}
