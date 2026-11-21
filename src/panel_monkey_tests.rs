//! The properties panel driven like a hurried user, for every widget of kitchen_sink: each text and number field
//! gets odd text (empty, negative, huge, `inf`, `NaN`, accents, braces…), each checkbox is clicked, each drop-down
//! opened and one of its items chosen. The controls are found with their kind and place;
//! buttons are left alone (they open file dialogs, run builds…). After each change the project must still save, open
//! again and generate its code, and no frame may panic. (The controls are those egui lists with their kind when its
//! debug option `show_interactive_widgets` is on, in debug builds: egui's accessibility output isn't built here.)
//!
//! `FULLAPP_MONKEY_STEPS=<n>`: more changes per widget (4 by default; 12 was run once: 1008 changes, no problem).

use crate::app::{Editing, FlowApp, RightTab};
use egui::{Context, Event, Key, Modifiers, Pos2, Rect, WidgetType as Role};
use std::panic::{catch_unwind, AssertUnwindSafe};

const SIZE: [f32; 2] = [1600.0, 1000.0];
const TEXTS: &[&str] = &["", "-1", "0", "1e40", "inf", "NaN", "-0.5", "99999999999", "é", "日本", "😀", "{{x}}", "}}{{", "#zz", "'", "\"", "\\", "a b", "%", "50%", "${x}"];

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) % n.max(1) as u64) as usize
    }
}

fn frame(ctx: &Context, app: &mut FlowApp, events: Vec<Event>) -> egui::FullOutput {
    // The app sets its own style: the option that keeps each widget's kind is set again before each frame.
    // egui keeps its debug options only in debug builds (`cargo test --release` compiles without them).
    #[cfg(debug_assertions)]
    ctx.all_styles_mut(|s| s.debug.show_interactive_widgets = true);
    ctx.run(egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(SIZE[0], SIZE[1]))), events, ..Default::default() }, |ctx| app.draw_ui(ctx))
}

/// The interactive widgets of the last frame, with their kind, place and label.
fn widgets(ctx: &Context) -> Vec<(Role, Rect, String)> {
    ctx.viewport(|vp| {
        let w = &vp.prev_pass.widgets;
        w.layers().flat_map(|(_, list)| list.iter()).filter(|r| r.enabled).filter_map(|r| {
            let info = w.info(r.id)?;
            Some((info.typ, r.interact_rect, info.label.clone().unwrap_or_default()))
        }).collect()
    })
}

/// The controls of the properties panel (right of `left`): the fields, checkboxes, drop-downs and sliders.
fn controls(ctx: &Context, left: f32) -> Vec<(Role, Rect, String)> {
    widgets(ctx).into_iter().filter(|(role, r, _)| matches!(role, Role::TextEdit | Role::DragValue | Role::Checkbox | Role::ComboBox | Role::Slider)
        && r.min.x >= left && r.max.y < SIZE[1] && r.min.y > 0.0 && r.width() > 2.0 && r.height() > 2.0).collect()
}

fn click(at: Pos2) -> Vec<Event> {
    vec![
        Event::PointerMoved(at),
        Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE },
        Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE },
    ]
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

/// The project still saves, opens again and generates its code.
fn check(app: &FlowApp) -> Result<(), String> {
    let text = crate::model::project_to_json(&app.project);
    let opened = crate::model::project_from_json(&text).map_err(|e| format!("the saved project doesn't open: {e}"))?;
    let _ = crate::codegen::all_files(&opened);
    let _ = crate::diagnostics::of_project(&opened);
    Ok(())
}

fn panic_text(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
}

/// One widget's panel: `steps` changes, each said in the failures with the control and the text typed.
fn drive(project: &crate::model::Project, kind: crate::model::Kind, id: u64, page: u64, steps: usize, r: &mut Rng, done: &mut Vec<String>) -> Vec<String> {
    let mut failures = vec![];
    let ctx = Context::default();
    let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
    app.screenshot = None;
    app.open_project(project.clone(), None);
    app.editing = Editing::Page(page);
    app.selected = Some(id);
    app.right = RightTab::Properties;
    let left = SIZE[0] * 0.70;
    let mut out = None;
    for _ in 0..3 {
        match catch_unwind(AssertUnwindSafe(|| frame(&ctx, &mut app, vec![]))) {
            Ok(o) => out = Some(o),
            Err(e) => return vec![format!("{kind:?} #{id}: the panel panics when shown: {}", panic_text(e))],
        }
    }
    let _ = out;
    for step in 0..steps {
        let list = controls(&ctx, left);
        if list.is_empty() {
            break;
        }
        let (role, rect, label) = list[r.below(list.len())].clone();
        let mut did = format!("{role:?} « {label} »");
        done.push(format!("{kind:?}: {role:?}"));
        let mut events = click(rect.center());
        let typed = matches!(role, Role::TextEdit | Role::DragValue);
        let result = catch_unwind(AssertUnwindSafe(|| {
            let mut o = frame(&ctx, &mut app, events.drain(..).collect());
            if typed {
                let text = TEXTS[r.below(TEXTS.len())];
                did.push_str(&format!(" ← {text:?}"));
                o = frame(&ctx, &mut app, vec![key(Key::A, Modifiers::COMMAND), Event::Text(text.into())]);
                o = frame(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
            } else if role == Role::ComboBox {
                // An item of the list it opened: a control that wasn't there before.
                let before: Vec<Rect> = list.iter().map(|c| c.1).collect();
                let items: Vec<Rect> = widgets(&ctx).into_iter().filter(|(role, r, _)| matches!(role, Role::SelectableLabel | Role::Button | Role::RadioButton)
                    && r.max.y < SIZE[1] && r.min.y > 0.0 && !before.contains(r)).map(|(_, r, _)| r).collect();
                if !items.is_empty() {
                    did.push_str(" → an item");
                    o = frame(&ctx, &mut app, click(items[r.below(items.len())].center()));
                }
                o = frame(&ctx, &mut app, vec![key(Key::Escape, Modifiers::NONE)]);
            }
            for _ in 0..2 {
                o = frame(&ctx, &mut app, vec![]);
            }
            o
        }));
        match result {
            Ok(_) => {}
            Err(e) => {
                failures.push(format!("{kind:?} #{id}, step {step}: {did}: panics: {}", panic_text(e)));
                break;
            }
        }
        if let Err(e) = check(&app) {
            failures.push(format!("{kind:?} #{id}, step {step}: {did}: {e}"));
            break;
        }
    }
    failures
}

#[test]
fn the_properties_panel_survives_odd_input_on_every_widget() {
    let steps = std::env::var("FULLAPP_MONKEY_STEPS").ok().and_then(|n| n.parse().ok()).unwrap_or(4);
    let p = crate::codegen::kitchen_sink();
    let mut seen = std::collections::HashSet::new();
    let mut targets = vec![];
    for page in &p.pages {
        page.root.walk(&mut |n| if seen.insert(n.kind) { targets.push((n.kind, n.id, page.id)) });
    }
    let _quiet = crate::fuzz_tests::QuietPanics::here();
    let mut failures = vec![];
    let mut done = vec![];
    let count = targets.len();
    for (i, (kind, id, page)) in targets.into_iter().enumerate() {
        let mut r = Rng(0x9E37_79B9_7F4A_7C15 ^ (i as u64 + 1));
        failures.extend(drive(&p, kind, id, page, steps, &mut r, &mut done));
    }
    // The test reaches the panels: most widgets have fields to change.
    let kinds: std::collections::HashSet<&str> = done.iter().map(|d| d.split(':').next().unwrap_or("")).collect();
    if std::env::var_os("FULLAPP_MONKEY_SHOW").is_some() { println!("{} changes on {} of {count} widgets:\n{}", done.len(), kinds.len(), done.join("\n")); }
    assert!(kinds.len() * 2 > count, "only {} of {count} widgets' panels were reached", kinds.len());
    assert!(failures.is_empty(), "{} problems:\n{}", failures.len(), failures.join("\n"));
}


/// Every tab of the left rail (pages, components, data types, app values, API calls, media, theme, settings…) with
/// every section filled (`schema::fill_sample` on kitchen_sink), driven the same way anywhere in the window.
#[test]
fn every_left_tab_survives_odd_input() {
    use crate::app::LeftTab;
    let steps = std::env::var("FULLAPP_MONKEY_STEPS").ok().and_then(|n| n.parse().ok()).unwrap_or(4) * 2;
    let mut p = crate::codegen::kitchen_sink();
    crate::schema::fill_sample(&mut p);
    let tabs = [LeftTab::Palette, LeftTab::Pages, LeftTab::Search, LeftTab::Components, LeftTab::DataTypes, LeftTab::Firestore, LeftTab::CloudFunctions,
        LeftTab::CustomCode, LeftTab::AppState, LeftTab::Media, LeftTab::Theme, LeftTab::Settings, LeftTab::ApiCalls, LeftTab::AppEvents, LeftTab::AiAgents,
        LeftTab::TestPilot];
    let _quiet = crate::fuzz_tests::QuietPanics::here();
    let mut failures = vec![];
    let mut reached = 0;
    for (i, tab) in tabs.into_iter().enumerate() {
        let mut r = Rng(0xA076_1D64_78BD_642F ^ (i as u64 + 1));
        let ctx = Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.open_project(p.clone(), None);
        app.left = tab;
        let mut ok = true;
        for _ in 0..3 {
            if let Err(e) = catch_unwind(AssertUnwindSafe(|| frame(&ctx, &mut app, vec![]))) {
                failures.push(format!("tab {i}: panics when shown: {}", panic_text(e)));
                ok = false;
                break;
            }
        }
        if !ok { continue }
        let mut touched = false;
        for step in 0..steps {
            let list = controls(&ctx, 0.0);
            if list.is_empty() { break }
            touched = true;
            let (role, rect, label) = list[r.below(list.len())].clone();
            let mut did = format!("tab {i}: {role:?} « {label} »");
            let typed = matches!(role, Role::TextEdit | Role::DragValue);
            let result = catch_unwind(AssertUnwindSafe(|| {
                frame(&ctx, &mut app, click(rect.center()));
                if typed {
                    let text = TEXTS[r.below(TEXTS.len())];
                    did.push_str(&format!(" ← {text:?}"));
                    frame(&ctx, &mut app, vec![key(Key::A, Modifiers::COMMAND), Event::Text(text.into())]);
                    frame(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
                } else if role == Role::ComboBox {
                    let before: Vec<Rect> = list.iter().map(|c| c.1).collect();
                    let items: Vec<Rect> = widgets(&ctx).into_iter().filter(|(role, r, _)| matches!(role, Role::SelectableLabel | Role::RadioButton)
                        && r.max.y < SIZE[1] && r.min.y > 0.0 && !before.contains(r)).map(|(_, r, _)| r).collect();
                    if !items.is_empty() {
                        frame(&ctx, &mut app, click(items[r.below(items.len())].center()));
                    }
                    frame(&ctx, &mut app, vec![key(Key::Escape, Modifiers::NONE)]);
                }
                for _ in 0..2 { frame(&ctx, &mut app, vec![]); }
                // Stay on the tab under test (a click may have opened another).
                app.left = tab;
            }));
            if let Err(e) = result {
                failures.push(format!("{did}, step {step}: panics: {}", panic_text(e)));
                break;
            }
            if let Err(e) = check(&app) {
                failures.push(format!("{did}, step {step}: {e}"));
                break;
            }
        }
        if touched { reached += 1; }
    }
    assert!(reached * 2 > tabs.len(), "only {reached} tabs had controls");
    assert!(failures.is_empty(), "{} problems:\n{}", failures.len(), failures.join("\n"));
}
