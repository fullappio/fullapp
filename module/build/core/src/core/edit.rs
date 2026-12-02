use crate::core::diagnostics::Diagnostic;
use crate::core::model::{Node, Project};
use fullapp_store::History;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use std::time::{Duration, Instant};

pub const UNDO_STEPS: usize = 200;
pub const DISK_CHECK: Duration = Duration::from_secs(2);

pub struct Doc {
    pub project: Project,
    pub state: State,
}

pub struct State {
    pub base: Project,
    pub history: History<Project>,
    pub revision: Cell<u64>,
    pub open: Cell<bool>,
    pub unsaved: Cell<bool>,
    pub check: Cell<bool>,
    pub stale_base: Cell<bool>,
    pub in_frame: Cell<bool>,
    pub lent: Option<(bool, bool)>,
    pub diagnostics: RefCell<Option<(u64, u64, Instant, Rc<Vec<Diagnostic>>)>>,
}

impl State {
    pub fn changed(&self) {
        self.revision.set(self.revision.get() + 1);
        if self.in_frame.get() {
            self.open.set(true);
            self.unsaved.set(true);
        } else {
            self.stale_base.set(true);
        }
    }

    pub fn resolve(&self, project: &Project) {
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

    pub fn bump(&self) {
        self.state.revision.set(self.state.revision.get() + 1);
    }

    pub fn ready(&mut self) {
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

    /// Modifie le projet sans entrée d'historique ni changement visible :
    /// pour les métadonnées internes enregistrées avec le projet.
    pub fn silent<R>(&mut self, f: impl FnOnce(&mut Project) -> R) -> R {
        self.ready();
        let r = f(&mut self.project);
        self.state.base = self.project.clone();
        self.state.check.set(false);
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

    pub fn restored(&mut self) {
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

    #[cfg(any(test, feature = "test-support"))]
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

}

pub struct Part<'a, T: PartialEq> {
    pub value: &'a mut T,
    pub before: T,
    pub state: &'a State,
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
