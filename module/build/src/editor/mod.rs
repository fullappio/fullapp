use crate::studio::{now_secs_pub, projects_dir, save_project, Editing, LeftTab, NewPageDialog, RightTab, TOAST_ERROR};
use crate::core::model::*;
use crate::core::diagnostics::DocDiagnostics;
use crate::editor::property::inspector::Fresh;
use fullapp_module::ModuleResult;
use fullapp_i18n::t;
use std::collections::HashSet;
use std::path::PathBuf;

pub struct Editor {
    pub project: crate::core::edit::Doc,
    pub path: Option<PathBuf>,
    pub editing: Editing,
    pub selected: Option<u64>,
    pub hovered_tree: Option<u64>,
    pub collapsed: HashSet<u64>,
    pub clipboard: Option<Node>,
    pub left: LeftTab,
    pub right: RightTab,
    pub prop_query: String,
    pub flow_editor: Option<crate::action::FlowEditor>,
    pub new_page: Option<NewPageDialog>,
    pub file_editor: crate::editor::code::file_editor::EditorState,
    pub toasts: Vec<(String, f64)>,
    pub time: f64,
    pub dirty_at: Option<f64>,
    pub sync_status: crate::render::status_rules::SyncStatus,
    pub no_save: bool,
    pub pages_added: u32,
    code_cache: CodeCache,
}

#[derive(Default)]
struct CodeCache {
    files: Option<(u64, std::rc::Rc<Vec<crate::export::codegen::CodeFile>>)>,
    screen: Option<(u64, Editing, std::rc::Rc<String>)>,
}

impl Editor {
    pub fn new(project: Project) -> Self {
        Editor {
            project: crate::core::edit::Doc::new(project),
            path: None,
            editing: Editing::Page(0),
            selected: None,
            hovered_tree: None,
            collapsed: HashSet::new(),
            clipboard: None,
            left: LeftTab::Palette,
            right: RightTab::Properties,
            prop_query: String::new(),
            flow_editor: None,
            new_page: None,
            file_editor: Default::default(),
            toasts: vec![],
            time: 0.0,
            dirty_at: None,
            sync_status: Default::default(),
            no_save: false,
            pages_added: 0,
            code_cache: Default::default(),
        }
    }

    pub fn generated_files(&mut self) -> std::rc::Rc<Vec<crate::export::codegen::CodeFile>> {
        match &self.code_cache.files {
            Some((revision, files)) if *revision == self.project.revision() => files.clone(),
            _ => {
                let files = std::rc::Rc::new(crate::export::codegen::all_files(&self.project));
                self.code_cache.files = Some((self.project.revision(), files.clone()));
                files
            }
        }
    }

    pub fn generated_screen(&mut self) -> std::rc::Rc<String> {
        match &self.code_cache.screen {
            Some((revision, editing, text)) if *revision == self.project.revision() && *editing == self.editing => text.clone(),
            _ => {
                let text = match self.editing {
                    Editing::Page(id) => self.project.page(id).map(|p| crate::export::codegen::page_file(&self.project, p).text),
                    Editing::Component(id) => self.project.component(id).map(|c| crate::export::codegen::component_file(&self.project, c).text),
                }
                .unwrap_or_default();
                let text = std::rc::Rc::new(text);
                self.code_cache.screen = Some((self.project.revision(), self.editing, text.clone()));
                text
            }
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toasts.push((msg.into(), self.time + 3.0));
    }

    pub fn toast_error(&mut self, msg: impl Into<String>) {
        self.toasts.push((format!("{TOAST_ERROR}{}", msg.into()), self.time + 3.0));
    }

    pub fn root(&self) -> Option<&Node> {
        match self.editing {
            Editing::Page(id) => self.project.page(id).map(|p| &p.root),
            Editing::Component(id) => self.project.component(id).map(|c| &c.root),
        }
    }

    pub fn root_mut(&mut self) -> Option<&mut Node> {
        match self.editing {
            Editing::Page(id) => self.project.scope().pages.iter_mut().find(|p| p.id == id).map(|p| &mut p.root),
            Editing::Component(id) => self.project.scope().components.iter_mut().find(|c| c.id == id).map(|c| &mut c.root),
        }
    }

    pub fn page(&self) -> Option<&Page> {
        match self.editing {
            Editing::Page(id) => self.project.page(id),
            _ => None,
        }
    }

    pub fn page_mut(&mut self) -> Option<&mut Page> {
        match self.editing {
            Editing::Page(id) => self.project.scope().pages.iter_mut().find(|p| p.id == id),
            _ => None,
        }
    }

    pub fn selected_node(&self) -> Option<&Node> {
        let id = self.selected?;
        self.find_widget(id)
    }

    pub fn selected_node_mut(&mut self) -> Option<crate::core::edit::Part<'_, Node>> {
        let id = self.selected?;
        self.find_widget_mut(id)
    }

    pub fn root_part(&mut self) -> Option<crate::core::edit::Part<'_, Node>> {
        let editing = self.editing;
        self.project.widget(|p| root_of(p, editing))
    }

    pub fn find_widget(&self, id: u64) -> Option<&Node> {
        self.root()?.find(id).or_else(|| self.page().and_then(|p| p.find_in_slots(id)).map(|(_, n)| n))
    }

    pub fn find_widget_mut(&mut self, id: u64) -> Option<crate::core::edit::Part<'_, Node>> {
        let editing = self.editing;
        self.project.widget(|p| widget_of(p, editing, id))
    }

    pub fn title_selected(&self) -> bool {
        self.selected.is_some_and(|id| self.page().is_some_and(|p| crate::editor::property::app_bar_title::find(p, id).is_some_and(|n| n.kind == crate::core::model::Kind::Text)))
    }

    pub fn select_canvas_widget(&mut self, ctx: &egui::Context, id: u64) {
        self.selected = Some(id);
        self.left = LeftTab::Pages;
        ctx.data_mut(|data| {
            data.insert_temp(egui::Id::new("widget_tree_only"), true);
            data.insert_temp(egui::Id::new("widget_tree_query"), String::new());
            if !data.get_persisted::<bool>(egui::Id::new("lock_widget_tree_scroll_position")).unwrap_or(false) {
                data.insert_temp(egui::Id::new("reveal_widget"), id);
            } else {
                data.remove::<u64>(egui::Id::new("reveal_widget"));
            }
        });
        let mut ancestor = id;
        while let Some((parent, _)) = self.root().and_then(|root| root.parent_of(ancestor)) {
            self.collapsed.remove(&parent);
            ancestor = parent;
        }
        ctx.request_repaint();
    }

    pub fn editing_name(&self) -> String {
        match self.editing {
            Editing::Page(id) => self.project.page(id).map(|p| p.name.clone()).unwrap_or_default(),
            Editing::Component(id) => self.project.component(id).map(|c| c.name.clone()).unwrap_or_default(),
        }
    }

    pub fn insert_target(&self) -> Option<(u64, usize)> {
        let root = self.root()?;
        if let Some(sel) = self.selected.and_then(|id| root.find(id)) {
            if sel.can_take_child() {
                return Some((sel.id, sel.children.len()));
            }
            if let Some((parent, i)) = root.parent_of(sel.id) {
                return Some((parent, i + 1));
            }
        }
        if root.can_take_child() {
            Some((root.id, root.children.len()))
        } else {
            None
        }
    }

    pub fn insert_node(&mut self, node: Node, target: Option<(u64, usize)>) {
        let target = target.or_else(|| self.insert_target());
        let Some((parent, idx)) = target else {
            self.toast(t!("build-editor-select-container-first"));
            return;
        };
        let id = node.id;
        let mut refused = None;
        if self.root().is_some_and(|root| crate::core::model::nests_tab_bar(root, parent, &node)) {
            refused = Some(t!("build-editor-tab-bar-in-tab-bar"));
        }
        if let Editing::Component(editing) = self.editing {
            if crate::core::model::reaches_component(&self.project, &node, editing) {
                refused = Some(t!("build-editor-component-contains-itself"));
            }
        }
        if let Some(root) = self.root_mut().filter(|_| refused.is_none()) {
            if let Some(p) = root.find_mut(parent) {
                if let Some(why) = p.refusal(node.kind) {
                    refused = Some(why);
                } else {
                    let idx = idx.min(p.children.len());
                    p.children.insert(idx, node);
                }
            }
        }
        if let Some(why) = refused {
            self.toast_error(why);
            self.selected = None;
            return;
        }
        self.selected = Some(id);
    }

    pub fn add_kind(&mut self, kind: Kind, target: Option<(u64, usize)>) {
        let mut node = Node::new(kind);
        crate::widget::palette_defaults(&mut node);
        crate::editor::theme::apply_widget_defaults(&self.project, &mut node);
        self.insert_node(node, target);
    }

    pub fn add_component(&mut self, comp: u64, target: Option<(u64, usize)>) {
        if self.editing == Editing::Component(comp) {
            self.toast(t!("build-editor-component-contains-itself"));
            return;
        }
        let mut n = Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = comp);
        if let Some(component) = self.project.component(comp) {
            for name in crate::widget::child_slot::child_slot_names(component) {
                let mut slot = Node::new(Kind::PlaceholderWidget);
                slot.name = name;
                n.children.push(slot);
            }
        }
        self.insert_node(n, target);
    }

    pub fn leaving_refusal(&self, id: u64) -> Option<String> {
        let root = self.root()?;
        let (parent, _) = root.parent_of(id)?;
        let p = root.find(parent)?;
        match p.kind {
            Kind::PageView | Kind::Carousel if p.children.len() == 1 => Some(t!("build-editor-delete-only-page")),
            Kind::ComponentRef => Some(t!("build-editor-delete-inside-component")),
            Kind::SlidableListTile if p.children.len() <= 1 => Some(t!("build-editor-delete-only-slidable-action")),
            Kind::PaginatedDataTable => Some(t!("build-editor-delete-table-cells")),
            Kind::TabBar => Some(t!("build-editor-add-tab-first")),
            _ => None,
        }
    }

    pub fn delete_selected(&mut self) {
        let Some(id) = self.selected else { return };
        let is_root = self.root().map(|r| r.id == id).unwrap_or(false);
        if is_root {
            self.toast(t!("build-editor-delete-top-widget"));
            return;
        }
        if self.root().is_some_and(|r| r.find(id).is_none()) {
            if let Some(page) = self.page_mut() { page.remove_from_slots(id); }
            self.selected = None;
            return;
        }
        let parent = self.root().and_then(|r| r.parent_of(id));
        if parent.is_some_and(|(p, _)| self.root().and_then(|r| r.find(p)).is_some_and(|n| matches!(n.kind, Kind::PageView | Kind::Carousel) && n.children.len() == 1)) {
            self.toast(t!("build-editor-delete-only-page"));
            return;
        }
        if parent.is_some_and(|(p, _)| self.root().and_then(|r| r.find(p)).is_some_and(|n| n.kind == Kind::ComponentRef)) {
            self.toast(t!("build-editor-delete-inside-component"));
            return;
        }
        if parent.is_some_and(|(p, _)| self.root().and_then(|r| r.find(p)).is_some_and(|n| n.kind == Kind::SlidableListTile && n.children.len() <= 1)) {
            self.toast(t!("build-editor-delete-only-slidable-action"));
            return;
        }
        if parent.is_some_and(|(p, _)| self.root().and_then(|r| r.find(p)).is_some_and(|n| n.kind == Kind::PaginatedDataTable)) {
            self.toast(t!("build-editor-delete-table-cells"));
            return;
        }
        if let Some((bar, index)) = parent.filter(|(p, _)| self.root().and_then(|r| r.find(*p)).is_some_and(|n| n.kind == Kind::TabBar)) {
            let count = self.root().and_then(|r| r.find(bar)).map(|n| n.children.len()).unwrap_or(0);
            if count <= 2 {
                self.toast(t!("build-editor-delete-only-tab"));
                return;
            }
            if index % 2 == 1 {
                self.toast(t!("build-editor-delete-tab-view"));
                return;
            }
            if let Some(n) = self.root_mut().and_then(|r| r.find_mut(bar)) {
                let end = (index + 2).min(n.children.len());
                n.children.drain(index..end);
                let tabs = crate::core::model::tab_bar_parts(n).0.len();
                n.props.tab_bar_mut().active = n.props.tab_bar().active.min(tabs.saturating_sub(1));
            }
            self.selected = Some(bar);
            return;
        }
        if let Some(root) = self.root_mut() {
            root.remove(id);
        }
        self.selected = parent.map(|(p, _)| p);
    }

    pub fn duplicate_selected(&mut self) {
        let Some(id) = self.selected else { return };
        let Some(node) = self.root().and_then(|r| r.find(id)).cloned() else { return };
        let Some((parent, i)) = self.root().and_then(|r| r.parent_of(id)) else { return };
        let copy = node.cloned_fresh();
        let cid = copy.id;
        if let Some(p) = self.root_mut().and_then(|r| r.find_mut(parent)) {
            if p.kind.is_single_child() || !p.can_take(copy.kind) {
                return;
            }
            p.children.insert(i + 1, copy);
        }
        self.selected = Some(cid);
    }

    pub fn move_selected(&mut self, delta: i32) {
        let Some(id) = self.selected else { return };
        let Some((parent, i)) = self.root().and_then(|r| r.parent_of(id)) else { return };
        if self.root().and_then(|r| r.find(parent)).is_some_and(|p| matches!(p.kind, Kind::TabBar | Kind::PaginatedDataTable)) { return; }
        if let Some(p) = self.root_mut().and_then(|r| r.find_mut(parent)) {
            let j = i as i32 + delta;
            if j >= 0 && (j as usize) < p.children.len() {
                p.children.swap(i, j as usize);
            }
        }
    }

    pub fn move_node(&mut self, id: u64, parent: u64, idx: usize) {
        let Some(root) = self.root() else { return };
        if root.id == id {
            return;
        }
        if root.find(id).and_then(|n| n.find(parent)).is_some() {
            return;
        }
        if root.find(id).is_some_and(|n| crate::core::model::nests_tab_bar(root, parent, n)) {
            return;
        }
        let old = root.parent_of(id);
        if old.is_some_and(|(op, _)| op != parent) {
            if let Some(why) = self.leaving_refusal(id) {
                self.toast(why);
                return;
            }
        }
        let Some(root) = self.root_mut() else { return };
        let Some(node) = root.remove(id) else { return };
        let mut idx = idx;
        if let Some((op, oi)) = old {
            if op == parent && oi < idx {
                idx -= 1;
            }
        }
        if let Some(p) = root.find_mut(parent) {
            if p.can_take(node.kind) {
                let idx = idx.min(p.children.len());
                p.children.insert(idx, node);
                self.selected = Some(id);
                return;
            }
        }
        if let Some((op, oi)) = old {
            if let Some(p) = root.find_mut(op) {
                p.children.insert(oi.min(p.children.len()), node);
            }
        }
    }

    pub fn wrap_selected(&mut self, kind: Kind) {
        let Some(id) = self.selected else { return };
        let Some((parent, i)) = self.root().and_then(|r| r.parent_of(id)) else { return };
        let refusal = self.root().and_then(|root| {
            let node = root.find(id)?;
            let mut p = root.find(parent)?.clone();
            p.children.retain(|c| c.id != id);
            p.refusal(kind).or_else(|| Node::new(kind).refusal(node.kind)).or_else(|| crate::core::model::nests_tab_bar(root, parent, &Node::new(kind).kids(vec![node.clone()])).then(|| t!("build-editor-tab-bar-in-tab-bar")))
        });
        if let Some(why) = refusal {
            self.toast(why);
            return;
        }
        let Some(root) = self.root_mut() else { return };
        let Some(node) = root.remove(id) else { return };
        let mut w = Node::new(kind);
        if kind == Kind::Container {
            w.props.width_mode = SizeMode::Auto;
            w.props.height_mode = SizeMode::Auto;
            *w.props.fill_mut() = ColorRef::None;
        }
        let wid = w.id;
        w.children.push(node);
        if let Some(p) = root.find_mut(parent) {
            p.children.insert(i, w);
        }
        self.selected = Some(wid);
    }

    pub fn convert_to_component(&mut self) {
        let Some(id) = self.selected else { return };
        let Some(node) = self.selected_node().cloned() else { return };
        if self.root().map(|r| r.id == id).unwrap_or(true) {
            return;
        }
        let name = crate::core::document_names::unique(&self.project, &format!("{}Component", node.kind.label()), "Component", false);
        let comp = Component { id: new_id(), name, root: node.cloned_fresh() };
        let cid = comp.id;
        if let Err(error) = self.project.apply(crate::core::commands::Command::PutComponent { replaces: None, component: comp }) {
            self.toast_error(error);
            return;
        }
        let Some((parent, i)) = self.root().and_then(|r| r.parent_of(id)) else { return };
        if let Some(root) = self.root_mut() {
            root.remove(id);
            if let Some(p) = root.find_mut(parent) {
                let inst = Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = cid);
                let iid = inst.id;
                p.children.insert(i, inst);
                self.selected = Some(iid);
            }
        }
        self.toast(t!("build-editor-converted-to-component"));
    }

    pub fn copy_selected(&mut self) {
        if let Some(n) = self.selected_node().cloned() {
            self.clipboard = Some(n);
            self.toast(t!("build-editor-widget-copied"));
        }
    }

    pub fn save_selected_as_theme_widget(&mut self) {
        let Some(node) = self.selected_node().cloned() else { return };
        let style = crate::editor::theme::widgets::from_node(&self.project, &node);
        let (id, name) = (style.id, style.name.clone());
        self.project.edit(|p| p.theme.widgets.push(style));
        if let Some(n) = self.selected_node_mut().as_deref_mut() { n.props.widget_theme = id; }
        self.toast(t!("build-editor-saved-theme-widget", name = name));
    }

    pub fn paste(&mut self) {
        if let Some(n) = self.clipboard.clone() {
            self.insert_node(n.cloned_fresh(), None);
        }
    }

    pub fn add_page(&mut self, name: &str, template: &str) {
        let name = crate::core::document_names::unique(&self.project, name, &format!("Page{}", self.project.pages.len() + 1), true);
        let mut page = page_from_template(template, &name);
        crate::setting::visual::apply_app_bar_default(&self.project, &mut page);
        let id = page.id;
        if let Err(error) = self.project.apply(crate::core::commands::Command::PutPage { replaces: None, page }) {
            self.toast_error(error);
            return;
        }
        self.editing = Editing::Page(id);
        self.selected = None;
        self.pages_added += 1;
    }

    pub fn duplicate_page(&mut self, id: u64) {
        let Some(mut page) = self.project.page(id).cloned() else { return };
        page.id = new_id();
        page.root = page.root.cloned_fresh();
        page.name = crate::core::document_names::unique(&self.project, &format!("{}Copy", page.name), "Page", true);
        page.route = route_for(&page.name);
        let copy_id = page.id;
        if let Err(error) = self.project.apply(crate::core::commands::Command::PutPage { replaces: None, page }) {
            self.toast_error(error);
            return;
        }
        let mut folders = crate::editor::code::file_editor::configuration(&self.project);
        for folder in &mut folders.folders {
            if folder.pages.contains(&id) { folder.pages.push(copy_id); }
        }
        if folders.folders.iter().any(|folder| folder.pages.contains(&copy_id)) {
            crate::editor::code::file_editor::store(self.project.scope(), &folders);
        }
        self.editing = Editing::Page(copy_id);
        self.selected = None;
        self.pages_added += 1;
    }

    pub fn delete_page(&mut self, id: u64) {
        if self.project.pages.len() <= 1 {
            self.toast(t!("build-editor-project-needs-page"));
            return;
        }
        if let Err(error) = self.project.apply(crate::core::commands::Command::DeletePage { page: id.to_string() }) {
            self.toast_error(error);
            return;
        }
        if self.editing == Editing::Page(id) {
            self.editing = Editing::Page(self.project.pages[0].id);
            self.selected = None;
        }
    }

    pub fn do_undo(&mut self) {
        let cloud_id = crate::core::project_setting::cloud_backup::get(&self.project);
        if self.project.undo() {
            if !cloud_id.is_empty() {
                crate::core::project_setting::cloud_backup::ID.set(&mut self.project.project, cloud_id);
            }
            self.undone(false);
        }
    }

    pub fn do_redo(&mut self) {
        let cloud_id = crate::core::project_setting::cloud_backup::get(&self.project);
        if self.project.redo() {
            if !cloud_id.is_empty() {
                crate::core::project_setting::cloud_backup::ID.set(&mut self.project.project, cloud_id);
            }
            self.undone(true);
        }
    }

    fn undone(&mut self, redone: bool) {
        let left = if redone { self.project.undo_steps().last() } else { self.project.redo_steps().last() };
        if let Some(left) = left {
            crate::editor::code::file_editor::reconcile_source_history(&mut self.file_editor, left, self.project.get());
        }
        self.project.take_changed();
        self.fix_editing();
        self.dirty_at = Some(self.time);
    }

    pub fn fix_editing(&mut self) {
        let ok = match self.editing {
            Editing::Page(id) => self.project.page(id).is_some(),
            Editing::Component(id) => self.project.component(id).is_some(),
        };
        if !ok {
            self.editing = Editing::Page(self.project.pages[0].id);
        }
        if let Some(s) = self.selected {
            if self.root().and_then(|r| r.find(s)).is_none() {
                self.selected = None;
            }
        }
    }

    pub fn save(&mut self) -> bool {
        match self.write_project() {
            Ok(()) => true,
            Err(error) => {
                self.toast(error);
                false
            }
        }
    }

    pub fn write_project(&mut self) -> ModuleResult {
        if self.no_save {
            return Ok(());
        }
        let path = self.path.clone().unwrap_or_else(|| projects_dir().join(format!("{}.json", now_secs_pub())));
        let mut project = self.project.project.clone();
        crate::core::project_setting::cloud_backup::ensure(&mut project);
        project.updated = now_secs_pub();
        match save_project(&path, &project) {
            Ok(()) => {
                self.project.silent(|current| *current = project);
                self.path = Some(path);
                self.sync_status = crate::render::status_rules::SyncStatus::Sent;
                self.dirty_at = None;
                Ok(())
            }
            Err(error) => {
                self.sync_status = crate::render::status_rules::SyncStatus::TimedOut;
                Err(format!("Could not save project: {error}"))
            }
        }
    }

    pub fn issues(&self) -> Vec<(u8, String, Option<(u64, u64)>)> {
        self.project.diagnostics().iter().map(|d| (d.severity as u8, d.message.clone(), d.at)).collect()
    }

    pub fn download_yamls(&mut self) {
        let dir = std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join("Downloads")).unwrap_or_else(std::env::temp_dir);
        let path = dir.join(crate::export::project_yaml::archive_name(&self.project));
        match std::fs::write(&path, crate::export::project_yaml::zip(&crate::export::project_yaml::files(&self.project))) {
            Ok(()) => self.toast(t!("build-editor-yamls-downloaded")),
            Err(e) => self.toast(t!("build-editor-yamls-failed", error = e.to_string())),
        }
    }

    pub fn open_in_vscode(&mut self) {
        let dir = self.path.as_ref().and_then(|p| p.parent().map(|d| d.join(format!("{}-code", self.project.package_name))))
            .unwrap_or_else(|| std::env::temp_dir().join(format!("{}-code", self.project.package_name)));
        match crate::export::codegen::export_report(&self.project, &dir) {
            Ok((_, kept)) => {
                let opened = fullapp_platform::open_with::open_in_ide("Visual Studio Code", &dir);
                if let Some(error) = crate::export::codegen::hand_edit_errors(&kept).first() { self.toast(error.clone()); }
                else { match opened { Ok(()) => self.toast(t!("build-editor-opened-in-vscode", path = dir.display().to_string())), Err(e) => self.toast(e) } }
            }
            Err(e) => self.toast(t!("build-editor-export-failed", error = e.to_string())),
        }
    }
}

fn root_of(p: &mut Project, editing: Editing) -> Option<&mut Node> {
    match editing {
        Editing::Page(id) => p.pages.iter_mut().find(|p| p.id == id).map(|p| &mut p.root),
        Editing::Component(id) => p.components.iter_mut().find(|c| c.id == id).map(|c| &mut c.root),
    }
}

fn widget_of(p: &mut Project, editing: Editing, id: u64) -> Option<&mut Node> {
    if root_of(p, editing)?.find(id).is_some() {
        return root_of(p, editing)?.find_mut(id);
    }
    match editing {
        Editing::Page(page) => p.pages.iter_mut().find(|p| p.id == page)?.find_in_slots_mut(id),
        Editing::Component(_) => None,
    }
}

pub mod bottom_bar;
pub mod canvas;
pub mod code;
pub mod data;
pub mod left;
pub mod preview;
pub mod property;
pub mod refactor;
pub mod test_pilot;
pub mod theme;
pub mod tone;
pub mod versions;
pub mod visual_issues;

#[cfg(test)]
mod tests;
