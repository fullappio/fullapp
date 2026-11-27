use crate::core::diagnostics::Diagnostic;
use crate::core::model::{Node, Project};
use fullapp_store::History;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use std::time::{Duration, Instant};

const UNDO_STEPS: usize = 200;
const DISK_CHECK: Duration = Duration::from_secs(2);

pub struct Doc {
    project: Project,
    state: State,
}

struct State {
    base: Project,
    history: History<Project>,
    revision: Cell<u64>,
    open: Cell<bool>,
    unsaved: Cell<bool>,
    check: Cell<bool>,
    stale_base: Cell<bool>,
    in_frame: Cell<bool>,
    lent: Option<(bool, bool)>,
    diagnostics: RefCell<Option<(u64, u64, Instant, Rc<Vec<Diagnostic>>)>>,
}

impl State {
    fn changed(&self) {
        self.revision.set(self.revision.get() + 1);
        // Outside a frame of the editor a change is a setup (a harness, a test): the editor never recorded those.
        if self.in_frame.get() {
            self.open.set(true);
            self.unsaved.set(true);
        } else {
            self.stale_base.set(true);
        }
    }

    fn resolve(&self, project: &Project) {
        if self.stale_base.get() || !self.check.get() {
            return;
        }
        self.check.set(false);
        if *project != self.base {
            self.changed();
        }
    }
}

impl Deref for Doc {
    type Target = Project;
    fn deref(&self) -> &Project {
        &self.project
    }
}

impl PartialEq<Project> for Doc {
    fn eq(&self, other: &Project) -> bool {
        self.project == *other
    }
}

impl PartialEq<Doc> for Project {
    fn eq(&self, other: &Doc) -> bool {
        *self == other.project
    }
}

impl serde::Serialize for Doc {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.project.serialize(s)
    }
}

impl std::fmt::Debug for Doc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.project.fmt(f)
    }
}

impl Doc {
    pub fn new(project: Project) -> Self {
        let state = State {
            base: project.clone(),
            history: History::new(UNDO_STEPS),
            revision: Cell::new(0),
            open: Cell::new(false),
            unsaved: Cell::new(false),
            check: Cell::new(false),
            stale_base: Cell::new(false),
            in_frame: Cell::new(true),
            lent: None,
            diagnostics: RefCell::new(None),
        };
        Self { project, state }
    }

    pub fn get(&self) -> &Project {
        &self.project
    }

    pub fn revision(&self) -> u64 {
        self.state.resolve(&self.project);
        self.state.revision.get()
    }

    fn bump(&self) {
        self.state.revision.set(self.state.revision.get() + 1);
    }

    fn ready(&mut self) {
        self.state.resolve(&self.project);
        if self.state.stale_base.replace(false) {
            self.state.base = self.project.clone();
            self.state.check.set(false);
        }
    }

    pub fn frame(&mut self, inside: bool) {
        self.ready();
        self.state.in_frame.set(inside);
    }

    pub fn open(&mut self, project: Project) {
        self.state.base = project.clone();
        self.project = project;
        self.state.history.clear();
        self.state.stale_base.set(false);
        self.state.check.set(false);
        self.state.open.set(false);
        self.state.unsaved.set(false);
        self.bump();
    }

    pub fn setup(&mut self) -> &mut Project {
        self.settle();
        self.bump();
        self.state.stale_base.set(true);
        &mut self.project
    }

    pub fn edit<R>(&mut self, f: impl FnOnce(&mut Project) -> R) -> R {
        self.ready();
        let r = f(&mut self.project);
        self.state.changed();
        r
    }

    pub fn apply(&mut self, command: crate::core::commands::Command) -> Result<String, String> {
        self.ready();
        let result = crate::core::commands::apply(&mut self.project, command);
        if result.is_ok() {
            self.state.changed();
        }
        result
    }

    pub fn step<R>(&mut self, f: impl FnOnce(&mut Project) -> R) -> R {
        self.settle();
        let r = f(&mut self.project);
        if self.project != self.state.base {
            let before = std::mem::replace(&mut self.state.base, self.project.clone());
            self.state.history.record(before);
            self.bump();
            self.state.unsaved.set(true);
        }
        r
    }

    pub fn replace(&mut self, project: Project) {
        self.step(|p| *p = project);
    }

    pub fn widget(&mut self, find: impl FnOnce(&mut Project) -> Option<&mut Node>) -> Option<Part<'_, Node>> {
        self.part_opt(find)
    }

    pub fn part<T: Clone + PartialEq>(&mut self, find: impl FnOnce(&mut Project) -> &mut T) -> Part<'_, T> {
        self.ready();
        let Doc { project, state } = self;
        let value = find(project);
        Part { before: value.clone(), value, state }
    }

    pub fn part_opt<T: Clone + PartialEq>(&mut self, find: impl FnOnce(&mut Project) -> Option<&mut T>) -> Option<Part<'_, T>> {
        self.ready();
        let Doc { project, state } = self;
        let value = find(project)?;
        Some(Part { before: value.clone(), value, state })
    }

    pub fn scope(&mut self) -> &mut Project {
        self.ready();
        self.state.check.set(true);
        &mut self.project
    }

    pub fn settle(&mut self) {
        self.ready();
        if !self.state.open.replace(false) {
            return;
        }
        if self.project != self.state.base {
            let before = std::mem::replace(&mut self.state.base, self.project.clone());
            self.state.history.record(before);
        }
    }

    pub fn undo(&mut self) -> bool {
        self.settle();
        if !self.state.history.undo(&mut self.project) {
            return false;
        }
        self.restored();
        true
    }

    pub fn redo(&mut self) -> bool {
        self.settle();
        if !self.state.history.redo(&mut self.project) {
            return false;
        }
        self.restored();
        true
    }

    fn restored(&mut self) {
        self.state.base = self.project.clone();
        self.bump();
        self.state.unsaved.set(true);
    }

    pub fn can_undo(&self) -> bool {
        self.state.resolve(&self.project);
        self.state.open.get() || self.state.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.state.history.can_redo()
    }

    pub fn undo_steps(&self) -> impl ExactSizeIterator<Item = &Project> + DoubleEndedIterator {
        self.state.history.steps()
    }

    pub fn redo_steps(&self) -> impl ExactSizeIterator<Item = &Project> + DoubleEndedIterator {
        self.state.history.redo_steps()
    }

    #[cfg(test)]
    pub fn set_undo_steps(&mut self, steps: Vec<Project>) {
        self.settle();
        self.state.history.set_steps(steps);
    }

    pub fn record_before(&mut self, before: Project) {
        self.settle();
        self.state.history.record(before);
    }

    pub fn swap_settings(&mut self, settings: &mut BTreeMap<String, String>) {
        self.ready();
        std::mem::swap(&mut self.project.settings, settings);
        self.state.base.settings = self.project.settings.clone();
        match self.state.lent.take() {
            None => self.state.lent = Some((self.state.open.get(), self.state.unsaved.get())),
            Some((open, unsaved)) => {
                self.state.open.set(open);
                self.state.unsaved.set(unsaved);
            }
        }
    }

    pub fn set_updated(&mut self, updated: u64) {
        self.ready();
        self.project.updated = updated;
        self.state.base.updated = updated;
    }

    pub fn take_changed(&mut self) -> bool {
        self.ready();
        self.state.unsaved.replace(false)
    }

    pub fn diagnostics(&self) -> Rc<Vec<Diagnostic>> {
        let key = (self.revision(), crate::editor::code::check::generation());
        if let Some((revision, checked, at, v)) = &*self.state.diagnostics.borrow() {
            if (*revision, *checked) == key && at.elapsed() < DISK_CHECK {
                return v.clone();
            }
        }
        let v = Rc::new(crate::core::diagnostics::of_project(&self.project));
        *self.state.diagnostics.borrow_mut() = Some((key.0, key.1, Instant::now(), v.clone()));
        v
    }
}

pub struct Part<'a, T: PartialEq> {
    value: &'a mut T,
    before: T,
    state: &'a State,
}

impl<T: PartialEq> Deref for Part<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value
    }
}

impl<T: PartialEq> DerefMut for Part<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.value
    }
}

impl<T: PartialEq> Drop for Part<'_, T> {
    fn drop(&mut self) {
        if *self.value != self.before {
            self.state.changed();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> Doc {
        Doc::new(Project::blank("Edit"))
    }

    #[test]
    fn a_change_is_one_step_once_settled_and_undo_redo_give_back_its_ends() {
        let mut d = doc();
        let r0 = d.revision();
        d.edit(|p| p.name = "A".into());
        d.edit(|p| p.name = "AB".into());
        assert!(d.revision() > r0 && d.can_undo() && d.take_changed());
        d.settle();
        assert_eq!(d.undo_steps().count(), 1);
        assert!(d.undo());
        assert_eq!(d.name, "Edit");
        assert!(d.redo());
        assert_eq!(d.name, "AB");
        assert!(!d.redo());
    }

    #[test]
    fn a_part_or_scope_unchanged_records_nothing() {
        let mut d = doc();
        let r0 = d.revision();
        {
            let mut theme = d.part(|p| &mut p.theme);
            let same = theme.clone();
            *theme = same;
        }
        let p = d.scope();
        p.name = "Edit".into();
        d.settle();
        assert_eq!((d.revision(), d.can_undo(), d.take_changed()), (r0, false, false));
        d.scope().name = "Scoped".into();
        assert!(d.revision() > r0);
        d.settle();
        assert_eq!(d.undo_steps().count(), 1);
        let id = d.pages[0].root.id;
        if let Some(mut root) = d.widget(|p| p.pages[0].root.find_mut(id)) {
            root.props = Node::new(crate::core::model::Kind::Row).props;
        }
        d.settle();
        assert_eq!(d.undo_steps().count(), 2);
    }

    #[test]
    fn a_change_undone_back_to_the_start_is_no_step() {
        let mut d = doc();
        d.edit(|p| p.name = "A".into());
        d.edit(|p| p.name = "Edit".into());
        d.settle();
        assert!(!d.can_undo());
    }

    #[test]
    fn a_change_outside_a_frame_is_no_step_and_nothing_unsaved() {
        let mut d = doc();
        let r0 = d.revision();
        d.setup().name = "Fixture".into();
        d.frame(false);
        d.edit(|p| p.name = "Between frames".into());
        d.scope().name = "Still between frames".into();
        d.frame(true);
        d.settle();
        assert!(d.revision() > r0 && !d.can_undo() && !d.take_changed());
        d.edit(|p| p.name = "Changed".into());
        d.settle();
        assert!(d.undo() && d.name == "Still between frames");
    }

    #[test]
    fn a_step_is_recorded_even_outside_a_frame_and_closes_the_gesture() {
        let mut d = doc();
        d.edit(|p| p.name = "Typing".into());
        d.frame(false);
        d.step(|p| p.pages[0].name = "Imported".into());
        assert_eq!(d.undo_steps().count(), 2);
        assert!(d.undo() && d.name == "Typing" && d.pages[0].name != "Imported");
        assert!(d.undo() && d.name == "Edit");
    }

    #[test]
    fn a_refused_command_changes_nothing_and_opening_forgets_the_history() {
        let mut d = doc();
        let r0 = d.revision();
        assert!(d.apply(crate::core::commands::Command::DeletePage { page: "Nope".into() }).is_err());
        assert_eq!(d.revision(), r0);
        d.apply(crate::core::commands::Command::AddPage { name: "Second".into(), route: None, root: None, set_initial: false }).unwrap();
        d.settle();
        assert!(d.can_undo());
        d.open(Project::blank("Other"));
        assert!(!d.can_undo() && !d.can_redo() && !d.take_changed());
    }

    #[test]
    fn lent_settings_are_no_change() {
        let mut d = doc();
        let mut home = BTreeMap::from([(crate::core::project_setting::ai::MODE.name().to_string(), "full".to_string())]);
        d.swap_settings(&mut home);
        crate::core::project_setting::ai::CHIME.set(d.scope(), true);
        d.swap_settings(&mut home);
        d.settle();
        assert!(!d.can_undo() && !d.take_changed() && home.contains_key(crate::core::project_setting::ai::CHIME.name()) && !crate::core::project_setting::ai::CHIME.is_set(&d));
    }
}

#[cfg(test)]
mod app_tests {
    use crate::studio::{FlowApp, LeftTab, RightTab};
    use crate::core::model::{Kind, Node, Project};
    use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, Rect, WidgetType};

    const SIZE: [f32; 2] = [1600.0, 1000.0];

    fn frame(ctx: &Context, app: &mut FlowApp, events: Vec<Event>) {
        #[cfg(debug_assertions)]
        ctx.all_styles_mut(|s| s.debug.show_interactive_widgets = true);
        let _ = ctx.run(egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(SIZE[0], SIZE[1]))), events, ..Default::default() }, |ctx| app.draw_ui(ctx));
    }

    fn idle(ctx: &Context, app: &mut FlowApp) {
        for _ in 0..3 {
            frame(ctx, app, vec![]);
        }
    }

    fn controls(ctx: &Context, roles: &[WidgetType]) -> Vec<Rect> {
        ctx.viewport(|vp| {
            let w = &vp.prev_pass.widgets;
            w.layers().flat_map(|(_, list)| list.iter()).filter(|r| r.enabled).filter_map(|r| {
                let info = w.info(r.id)?;
                (roles.contains(&info.typ) && r.interact_rect.min.x >= SIZE[0] * 0.7 && r.interact_rect.max.y < SIZE[1] && r.interact_rect.min.y > 0.0
                    && r.interact_rect.width() > 2.0).then_some(r.interact_rect)
            }).collect()
        })
    }

    fn button(at: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    fn key(key: Key) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
    }

    fn app_with(kind: Kind) -> (Context, FlowApp, u64) {
        let ctx = Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut p = Project::blank("Undo");
        let mut node = Node::new(kind);
        if kind == Kind::Text {
            *node.props.text_mut() = "Hello".into();
        }
        let id = node.id;
        p.pages[0].root.children.push(node);
        app.open_project(p, None);
        app.selected = Some(id);
        app.right = RightTab::Properties;
        idle(&ctx, &mut app);
        (ctx, app, id)
    }

    fn type_in_a_field(ctx: &Context, app: &mut FlowApp, start: &Project) -> bool {
        for field in controls(ctx, &[WidgetType::TextEdit]) {
            frame(ctx, app, vec![Event::PointerMoved(field.center()), button(field.center(), true), button(field.center(), false)]);
            for typed in ["x", "y", "z"] {
                frame(ctx, app, vec![Event::Text(typed.into())]);
                assert!(app.project.undo_steps().len() == 0, "a step was recorded while typing");
            }
            if app.project != *start {
                return true;
            }
            frame(ctx, app, vec![key(Key::Escape)]);
            app.prop_query.clear();
            idle(ctx, app);
            if app.project != *start {
                return true;
            }
        }
        false
    }

    fn assert_one_step(app: &mut FlowApp, start: &Project) {
        assert_eq!(app.project.undo_steps().len(), 1);
        let after = app.project.get().clone();
        app.do_undo();
        assert!(app.project == *start, "undo doesn't give back the project before");
        app.do_redo();
        assert!(app.project == after, "redo doesn't give back the project after");
    }

    #[test]
    fn typing_in_a_field_is_one_undo_step() {
        let (ctx, mut app, _) = app_with(Kind::Text);
        let start = app.project.get().clone();
        assert!(type_in_a_field(&ctx, &mut app, &start), "no field of the Text's panel changed the project");
        frame(&ctx, &mut app, vec![key(Key::Enter)]);
        frame(&ctx, &mut app, vec![key(Key::Escape)]);
        idle(&ctx, &mut app);
        assert_one_step(&mut app, &start);
    }

    #[test]
    fn dragging_a_value_is_one_undo_step() {
        for kind in [Kind::Container, Kind::Text, Kind::Image, Kind::Button, Kind::Slider] {
            let (ctx, mut app, _) = app_with(kind);
            let start = app.project.get().clone();
            for handle in controls(&ctx, &[WidgetType::DragValue, WidgetType::Slider]) {
                let at = handle.center();
                frame(&ctx, &mut app, vec![Event::PointerMoved(at), button(at, true)]);
                for i in 1..=6 {
                    frame(&ctx, &mut app, vec![Event::PointerMoved(at + egui::vec2(8.0 * i as f32, 0.0))]);
                    assert!(app.project.undo_steps().len() == 0, "a step was recorded during the drag");
                }
                frame(&ctx, &mut app, vec![button(at + egui::vec2(48.0, 0.0), false)]);
                idle(&ctx, &mut app);
                if app.project != start {
                    assert_one_step(&mut app, &start);
                    return;
                }
            }
        }
        panic!("no value of the panels could be dragged");
    }

    #[test]
    fn a_page_setting_is_one_undo_step() {
        let (ctx, mut app, _) = app_with(Kind::Text);
        app.selected = None;
        idle(&ctx, &mut app);
        let start = app.project.get().clone();
        for switch in controls(&ctx, &[WidgetType::Checkbox]) {
            frame(&ctx, &mut app, vec![Event::PointerMoved(switch.center()), button(switch.center(), true), button(switch.center(), false)]);
            idle(&ctx, &mut app);
            if app.project != start {
                assert_one_step(&mut app, &start);
                return;
            }
        }
        panic!("no switch of the page's panel changed the project");
    }

    #[test]
    fn undo_after_the_agent_s_work_gives_back_the_project_before_it() {
        let (ctx, mut app, id) = app_with(Kind::Text);
        let dir = std::env::temp_dir().join(format!("fullapp-edit-agent-{}", std::process::id()));
        app.local.export_dir = dir.display().to_string();
        let start = app.project.get().clone();
        let mut incoming = start.clone();
        *incoming.pages[0].root.find_mut(id).unwrap().props.text_mut() = "From the agent".into();
        *app.ai.pending_project.lock().unwrap() = Some(crate::core::model::project_to_json(&incoming));
        idle(&ctx, &mut app);
        assert_eq!(app.project.pages[0].root.find(id).unwrap().props.text(), "From the agent");
        assert_one_step(&mut app, &start);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_design_import_during_typing_is_a_step_of_its_own() {
        let (ctx, mut app, _) = app_with(Kind::Text);
        let start = app.project.get().clone();
        assert!(type_in_a_field(&ctx, &mut app, &start));
        let typed = app.project.get().clone();
        let document = include_str!("../../../design/data/mediconnect_design.json");
        let design: fullapp_module::design::model::Design = serde_json::from_str(document).unwrap();
        let mut shell = fullapp_module::Shell::default();
        shell.request(fullapp_module::Request::Send {
            to: fullapp_module::ModuleId::Build,
            message: fullapp_module::ModuleMessage::ImportDesign(fullapp_module::design::DesignFrame { document: document.to_owned(), frame: design.frames[0].id, sizes: Vec::new() }),
        });
        app.dispatch_shell(&ctx, &mut shell);
        assert_eq!(app.project.pages.len(), start.pages.len() + 1);
        app.do_undo();
        assert!(app.project == typed, "undo after the import doesn't give back the typed text");
        app.do_undo();
        assert!(app.project == start);
    }

    #[test]
    fn idle_frames_change_nothing_on_a_large_project() {
        let ctx = Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let text = std::fs::read_to_string(&*crate::repo::root().join("golden/projects/travel_app.json").to_string_lossy().into_owned()).unwrap();
        app.open_project(crate::core::model::project_from_json(&text).unwrap(), None);
        let first = app.project.pages[0].root.children.first().map(|n| n.id);
        for (left, selected) in [(LeftTab::Pages, None), (LeftTab::Pages, first), (LeftTab::Theme, None), (LeftTab::Settings, None), (LeftTab::AppState, None)] {
            app.left = left;
            app.selected = selected;
            idle(&ctx, &mut app);
            let revision = app.project.revision();
            idle(&ctx, &mut app);
            assert_eq!(app.project.revision(), revision, "{left:?}: an idle frame changed the project");
            assert!(!app.project.can_undo(), "{left:?}: an idle frame recorded a step");
        }
    }
}
