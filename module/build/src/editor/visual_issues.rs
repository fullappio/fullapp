use crate::core::diagnostics::{self, Diagnostic, Place, Severity};
use crate::core::model::{ColorRef, Node, Project, VarType, Variable};
use crate::editor::data::schema::SchemaUi;
use crate::editor::Editor;
use crate::export::codegen::source_map::{CodeOrigin, VisualArea};
use crate::studio::{Editing, LeftTab, RightTab};
use fullapp_i18n::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueKind {
    Visual,
    CustomCode,
    GeneratorBug,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuickFix {
    ClearBinding { owner: u64, node: u64, key: String },
    ResetIcon { owner: u64, node: u64 },
    DeleteNode { owner: u64, node: u64 },
    ResetThemeColor { owner: u64, node: u64 },
    CreateAppState { name: String, ty: VarType },
}

#[derive(Clone, Debug)]
pub struct VisualIssue {
    pub title: String,
    pub message: String,
    pub place: Place,
    pub area: Option<VisualArea>,
    pub kind: IssueKind,
    pub technical: Option<String>,
    pub fix: Option<QuickFix>,
    pub severity: Severity,
}

fn area_label(area: VisualArea) -> Option<String> {
    match area {
        VisualArea::Properties => None,
        VisualArea::Actions => Some(t!("build-issue-area-actions")),
        VisualArea::BackendQuery => Some(t!("build-issue-area-backend")),
        VisualArea::DynamicChildren => Some(t!("build-issue-area-dynamic")),
        VisualArea::Animations => Some(t!("build-issue-area-animations")),
        VisualArea::LocalState => Some(t!("build-issue-area-state")),
    }
}

fn widget_title(project: &Project, owner: u64, node: u64, area: Option<VisualArea>) -> String {
    let owner_info = project
        .page(owner)
        .map(|pg| (pg.name.clone(), pg.root.find(node).or_else(|| pg.slots().into_iter().find_map(|s| s.find(node)))))
        .or_else(|| project.component(owner).map(|c| (c.name.clone(), c.root.find(node))));
    let mut title = match owner_info {
        Some((name, Some(n))) if node != 0 => {
            if !n.name.trim().is_empty() {
                format!("{name} › {} « {} »", n.kind.label(), n.name.trim())
            } else {
                format!("{name} › {} #{node}", n.kind.label())
            }
        }
        Some((name, _)) => name,
        None => "Project".into(),
    };
    if let Some(suffix) = area.and_then(area_label) {
        title.push_str(&format!(" · {suffix}"));
    }
    title
}

fn friendly_dart_type(ty: &str) -> String {
    let clean = ty.trim().trim_end_matches('?');
    if clean.starts_with("List<") || clean.starts_with("Iterable<") || clean.starts_with("Set<") {
        return t!("build-issue-type-list");
    }
    match clean {
        "String" => t!("build-issue-type-text"),
        "int" | "double" | "num" => t!("build-issue-type-number"),
        "bool" => t!("build-issue-type-boolean"),
        "Color" => t!("build-issue-type-color"),
        "DateTime" => t!("build-issue-type-date"),
        other => other.to_string(),
    }
}

fn quoted_parts(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut rest = s;
    while let Some((_, after)) = rest.split_once('\'') {
        let Some((inside, tail)) = after.split_once('\'') else { break };
        out.push(inside);
        rest = tail;
    }
    out
}

/// Translates a Dart analyzer error into plain, non-technical visual language.
/// Returns `(visual_message, is_generator_bug)`.
pub fn translate_dart_error(code: &str, raw_message: &str, on_widget: bool) -> (String, bool) {
    let code = code.to_lowercase();
    let msg = raw_message.trim();

    if code == "pub_get_failed" || msg.starts_with("Package resolution failed") {
        return (t!("build-issue-dart-pub-get"), false);
    }

    if code == "uri_does_not_exist" || msg.starts_with("Target of URI doesn't exist:") {
        if let Some(uri) = quoted_parts(msg).first().copied() {
            if let Some(pkg) = uri.strip_prefix("package:").and_then(|u| u.split('/').next()) {
                return (t!("build-issue-dart-missing-pkg", name = pkg), false);
            }
            if uri.starts_with("/custom_code/") {
                return (t!("build-issue-dart-missing-custom-file"), false);
            }
        }
        return (t!("build-issue-dart-missing-custom-file"), false);
    }

    if matches!(
        code.as_str(),
        "undefined_identifier" | "undefined_getter" | "undefined_setter" | "undefined_class" | "undefined_function" | "non_type_as_type_argument"
    ) || msg.starts_with("Undefined name '")
        || msg.starts_with("The getter '")
        || msg.starts_with("The setter '")
        || msg.starts_with("The name '")
        || msg.starts_with("Undefined class '")
    {
        if let Some(sym) = quoted_parts(msg).first().copied() {
            if let Some(base) = sym.strip_suffix("Struct").filter(|b| !b.is_empty()) {
                return (t!("build-issue-dart-undefined-struct", name = base), false);
            }
            if let Some(base) = sym.strip_suffix("Record").filter(|b| !b.is_empty()) {
                return (t!("build-issue-dart-undefined-record", name = base), false);
            }
            return (t!("build-issue-dart-undefined-name", name = sym), false);
        }
    }

    if matches!(code.as_str(), "argument_type_not_assignable" | "invalid_assignment" | "return_of_invalid_type" | "list_element_type_not_assignable")
        || msg.contains("can't be assigned to")
    {
        let parts = quoted_parts(msg);
        if parts.len() >= 2 {
            let actual = friendly_dart_type(parts[0]);
            let expected = friendly_dart_type(parts[1]);
            return (t!("build-issue-dart-type-mismatch", expected = expected, actual = actual), false);
        }
    }

    if code.contains("nullable") || msg.contains("unconditionally") && msg.contains("can be 'null'") {
        return (t!("build-issue-dart-nullable"), false);
    }

    if code == "undefined_method" || msg.starts_with("The method '") {
        return (t!("build-issue-dart-method"), false);
    }

    if matches!(
        code.as_str(),
        "undefined_named_parameter" | "missing_required_argument" | "extra_positional_arguments" | "not_enough_positional_arguments" | "extra_positional_arguments_could_be_named"
    ) {
        return (t!("build-issue-dart-params"), false);
    }

    if code.contains("const") || msg.contains("constant expression") || msg.contains("const constructor") {
        return (t!("build-issue-dart-const"), true);
    }

    if on_widget {
        (t!("build-issue-dart-widget-generic"), true)
    } else {
        (t!("build-issue-dart-generator-generic"), true)
    }
}

fn infer_area_from_visual_message(message: &str) -> Option<VisualArea> {
    if message.starts_with("Update App State")
        || message.starts_with("Navigate action")
        || message.starts_with("Conditional execution")
        || message.starts_with("Action Block")
        || message.starts_with("Start Periodic Action")
        || message.starts_with("action ")
    {
        return Some(VisualArea::Actions);
    }
    if message.starts_with("dynamic children") {
        return Some(VisualArea::DynamicChildren);
    }
    if message.contains("Backend Query") || message.contains("Appwrite Query") || message.contains("Firestore") {
        return Some(VisualArea::BackendQuery);
    }
    None
}

fn extract_guillemet(s: &str) -> Option<&str> {
    let (_, after) = s.split_once("« ")?;
    let (inside, _) = after.split_once(" »")?;
    Some(inside.trim())
}

fn infer_quick_fix(d: &Diagnostic) -> Option<QuickFix> {
    if d.file.is_some() {
        return None;
    }
    let msg = d.message.trim();
    if let Some((owner, node)) = d.at {
        if node != 0 {
            if let Some((key, _)) = msg.split_once(" is set from ") {
                if !key.contains(' ') {
                    return Some(QuickFix::ClearBinding { owner, node, key: key.trim().to_string() });
                }
            }
            if let Some((key, _)) = msg.split_once(" expects ") {
                if !key.contains(' ') {
                    return Some(QuickFix::ClearBinding { owner, node, key: key.trim().to_string() });
                }
            }
            if msg.starts_with("the icon « ") && msg.contains("doesn't exist") {
                return Some(QuickFix::ResetIcon { owner, node });
            }
            if msg.starts_with("Component reference #") && msg.contains("no longer exists") {
                return Some(QuickFix::DeleteNode { owner, node });
            }
            if msg.starts_with("the theme color « ") && msg.contains("doesn't exist") {
                return Some(QuickFix::ResetThemeColor { owner, node });
            }
        }
    }
    if msg.starts_with("Update App State targets App State « ") && msg.contains("doesn't exist") {
        if let Some(name) = extract_guillemet(msg) {
            return Some(QuickFix::CreateAppState { name: name.to_string(), ty: VarType::String });
        }
    }
    if msg.contains(" references variable « ") && msg.contains("doesn't exist") {
        if let Some(name) = extract_guillemet(msg) {
            return Some(QuickFix::CreateAppState { name: name.to_string(), ty: VarType::String });
        }
    }
    None
}

fn fallback_origin_from_path(project: &Project, path: &str, at: Option<(u64, u64)>) -> CodeOrigin {
    if let Some((owner, node)) = at {
        return CodeOrigin::Widget { owner, node, area: VisualArea::Properties };
    }
    if path == "pubspec.yaml" {
        return CodeOrigin::Dependencies;
    }
    if path.starts_with("lib/custom_code/") {
        let name = project
            .custom_code
            .iter()
            .find(|f| crate::editor::data::sources::source_path(f) == path)
            .map(|f| f.name.clone())
            .unwrap_or_else(|| path.strip_prefix("lib/custom_code/").unwrap_or(path).to_string());
        return CodeOrigin::CustomCode { name };
    }
    let names = &crate::export::codegen::Names::STANDARD;
    if let Some(pg) = project.pages.iter().find(|pg| format!("lib/{}", names.page_path(&pg.name)) == path) {
        return CodeOrigin::Widget { owner: pg.id, node: 0, area: VisualArea::Properties };
    }
    if let Some(c) = project.components.iter().find(|c| format!("lib/{}", names.component_path(&c.name)) == path) {
        return CodeOrigin::Widget { owner: c.id, node: 0, area: VisualArea::Properties };
    }
    if path == "lib/app_state.dart" {
        return CodeOrigin::AppState { name: None };
    }
    if path.starts_with("lib/backend/schema/structs/") {
        return CodeOrigin::DataType { name: String::new() };
    }
    if path.starts_with("lib/backend/api_requests/") {
        return CodeOrigin::ApiCalls;
    }
    if path == format!("lib/{}", names.support(names.theme_file)) {
        return CodeOrigin::Theme;
    }
    if path.starts_with("lib/l10n/") || path == format!("lib/{}", names.support("internationalization.dart")) {
        return CodeOrigin::Languages;
    }
    if path == "lib/firebase_options.dart" || path.starts_with("lib/backend/firebase") || path.starts_with("lib/auth/firebase_auth/") {
        return CodeOrigin::Backend("Firebase".into());
    }
    if path.starts_with("lib/backend/supabase/") || path.starts_with("lib/auth/supabase_auth/") {
        return CodeOrigin::Backend("Supabase".into());
    }
    if path.starts_with("lib/backend/appwrite/") || path.starts_with("lib/auth/appwrite_auth/") {
        return CodeOrigin::Backend("Appwrite".into());
    }
    if path.starts_with("lib/backend/sqlite/") {
        return CodeOrigin::Backend("SQLite".into());
    }
    CodeOrigin::GeneratedInternal
}

/// Converts any raw `Diagnostic` into a visual-builder-friendly `VisualIssue`
/// (localized, mapped to its visual widget/panel, with Dart jargon hidden behind `technical`).
pub fn present(project: &Project, d: &Diagnostic) -> VisualIssue {
    if let Some((path, line)) = &d.file {
        let known = crate::editor::code::check::known_error_at(project, path, *line);
        let raw_msg = known
            .as_ref()
            .map(|e| e.message.as_str())
            .unwrap_or_else(|| {
                d.message
                    .strip_prefix(path.as_str())
                    .map(|r| r.trim_start_matches(|c: char| c == ':' || c.is_ascii_digit()).trim_start())
                    .unwrap_or(d.message.as_str())
            });
        let raw_code = known.as_ref().map(|e| e.code.as_str()).unwrap_or("");
        let technical = Some(d.message.clone());

        if path.starts_with("lib/custom_code/") {
            let name = known
                .as_ref()
                .and_then(|e| e.source.clone())
                .or_else(|| {
                    project
                        .custom_code
                        .iter()
                        .find(|f| crate::editor::data::sources::source_path(f) == *path)
                        .map(|f| f.name.clone())
                })
                .unwrap_or_else(|| path.strip_prefix("lib/custom_code/").unwrap_or(path).to_string());
            let title = if *line > 0 {
                format!("{} › {name} · {}", t!("build-issue-kind-custom-code"), t!("build-issue-line", line = *line))
            } else {
                format!("{} › {name}", t!("build-issue-kind-custom-code"))
            };
            return VisualIssue {
                title,
                message: diagnostics::explain_analyzer_message(raw_msg),
                place: Place::File(path.clone(), *line),
                area: None,
                kind: IssueKind::CustomCode,
                technical,
                fix: None,
                severity: d.severity,
            };
        }

        let origin = known
            .as_ref()
            .and_then(|e| e.origin.clone())
            .unwrap_or_else(|| fallback_origin_from_path(project, path, d.at));

        return match origin {
            CodeOrigin::Widget { owner, node, area } => {
                let (message, is_gen_bug) = translate_dart_error(raw_code, raw_msg, true);
                VisualIssue {
                    title: widget_title(project, owner, node, Some(area)),
                    message,
                    place: Place::Widget(owner, node),
                    area: Some(area),
                    kind: if is_gen_bug { IssueKind::GeneratorBug } else { IssueKind::Visual },
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
            CodeOrigin::AppState { name } => {
                let (message, is_gen_bug) = translate_dart_error(raw_code, raw_msg, false);
                let title = match name {
                    Some(n) => format!("{} › {n}", t!("build-issue-app-state-title")),
                    None => t!("build-issue-app-state-title"),
                };
                VisualIssue {
                    title,
                    message,
                    place: Place::AppState,
                    area: None,
                    kind: if is_gen_bug { IssueKind::GeneratorBug } else { IssueKind::Visual },
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
            CodeOrigin::DataType { name } => {
                let (message, is_gen_bug) = translate_dart_error(raw_code, raw_msg, false);
                let title = if name.is_empty() {
                    t!("build-issue-data-types-title")
                } else {
                    format!("{} › {name}", t!("build-issue-data-types-title"))
                };
                VisualIssue {
                    title,
                    message,
                    place: Place::DataTypes,
                    area: None,
                    kind: if is_gen_bug { IssueKind::GeneratorBug } else { IssueKind::Visual },
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
            CodeOrigin::ApiCalls => {
                let (message, is_gen_bug) = translate_dart_error(raw_code, raw_msg, false);
                VisualIssue {
                    title: t!("build-issue-api-calls-title"),
                    message,
                    place: Place::ApiCalls,
                    area: None,
                    kind: if is_gen_bug { IssueKind::GeneratorBug } else { IssueKind::Visual },
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
            CodeOrigin::Theme => {
                let (message, is_gen_bug) = translate_dart_error(raw_code, raw_msg, false);
                VisualIssue {
                    title: t!("build-issue-theme-title"),
                    message,
                    place: Place::Theme,
                    area: None,
                    kind: if is_gen_bug { IssueKind::GeneratorBug } else { IssueKind::Visual },
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
            CodeOrigin::Languages => {
                let (message, is_gen_bug) = translate_dart_error(raw_code, raw_msg, false);
                VisualIssue {
                    title: t!("build-issue-languages-title"),
                    message,
                    place: Place::Settings("Languages"),
                    area: None,
                    kind: if is_gen_bug { IssueKind::GeneratorBug } else { IssueKind::Visual },
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
            CodeOrigin::Backend(name) => {
                let (message, is_gen_bug) = translate_dart_error(raw_code, raw_msg, false);
                let section = match name.as_str() {
                    "Firebase" => "Firebase",
                    "Supabase" => "Supabase",
                    "Appwrite" => "Appwrite",
                    "SQLite" => "SQLite",
                    _ => "Backend",
                };
                VisualIssue {
                    title: name,
                    message,
                    place: Place::Settings(section),
                    area: None,
                    kind: if is_gen_bug { IssueKind::GeneratorBug } else { IssueKind::Visual },
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
            CodeOrigin::Dependencies => {
                let (message, _) = translate_dart_error(raw_code, raw_msg, false);
                VisualIssue {
                    title: t!("build-issue-dependencies-title"),
                    message,
                    place: Place::Settings("Project Dependencies"),
                    area: None,
                    kind: IssueKind::Visual,
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
            CodeOrigin::ActionBlock { name } => {
                let (message, is_gen_bug) = translate_dart_error(raw_code, raw_msg, true);
                VisualIssue {
                    title: t!("build-issue-action-block-title", name = name),
                    message,
                    place: Place::Nowhere,
                    area: Some(VisualArea::Actions),
                    kind: if is_gen_bug { IssueKind::GeneratorBug } else { IssueKind::Visual },
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
            CodeOrigin::CustomCode { name } => VisualIssue {
                title: format!("{} › {name}", t!("build-issue-kind-custom-code")),
                message: diagnostics::explain_analyzer_message(raw_msg),
                place: Place::File(path.clone(), *line),
                area: None,
                kind: IssueKind::CustomCode,
                technical,
                fix: None,
                severity: d.severity,
            },
            CodeOrigin::GeneratedInternal => {
                let (message, _) = translate_dart_error(raw_code, raw_msg, false);
                VisualIssue {
                    title: t!("build-issue-kind-generator"),
                    message,
                    place: Place::Nowhere,
                    area: None,
                    kind: IssueKind::GeneratorBug,
                    technical,
                    fix: None,
                    severity: d.severity,
                }
            }
        };
    }

    let base = diagnostics::entry(project, d);
    let area = infer_area_from_visual_message(&d.message);
    let title = match (&base.place, area) {
        (Place::Widget(owner, node), Some(a)) => widget_title(project, *owner, *node, Some(a)),
        _ => base.title,
    };
    VisualIssue {
        title,
        message: base.message,
        place: base.place,
        area,
        kind: IssueKind::Visual,
        technical: None,
        fix: infer_quick_fix(d),
        severity: d.severity,
    }
}

pub fn apply_fix(editor: &mut Editor, fix: &QuickFix) -> bool {
    let changed = match fix {
        QuickFix::ClearBinding { owner, node, key } => editor.project.edit(|p| {
            find_node_mut(p, *owner, *node).is_some_and(|n| n.props.bindings.remove(key).is_some())
        }),
        QuickFix::ResetIcon { owner, node } => editor.project.edit(|p| {
            if let Some(n) = find_node_mut(p, *owner, *node) {
                *n.props.icon_mut() = "star".into();
                true
            } else {
                false
            }
        }),
        QuickFix::DeleteNode { owner, node } => {
            let removed = editor.project.edit(|p| remove_node(p, *owner, *node));
            if removed && editor.selected == Some(*node) {
                editor.selected = None;
            }
            removed
        }
        QuickFix::ResetThemeColor { owner, node } => editor.project.edit(|p| {
            let valid: std::collections::HashSet<String> = p.theme.colors.iter().map(|c| c.name.clone()).collect();
            let fallback = p.theme.colors.first().map(|c| ColorRef::theme(&c.name)).unwrap_or(ColorRef::None);
            let Some(n) = find_node_mut(p, *owner, *node) else { return false };
            let mut fixed = false;
            if let ColorRef::Theme(ref name) = *n.props.color() {
                if !valid.contains(name) { *n.props.color_mut() = fallback.clone(); fixed = true; }
            }
            if let ColorRef::Theme(ref name) = *n.props.fill() {
                if !valid.contains(name) { *n.props.fill_mut() = fallback.clone(); fixed = true; }
            }
            if let ColorRef::Theme(ref name) = *n.props.border_color() {
                if !valid.contains(name) { *n.props.border_color_mut() = ColorRef::None; fixed = true; }
            }
            if let ColorRef::Theme(ref name) = *n.props.gradient_to() {
                if !valid.contains(name) { *n.props.gradient_to_mut() = ColorRef::None; fixed = true; }
            }
            fixed
        }),
        QuickFix::CreateAppState { name, ty } => editor.project.edit(|p| {
            if p.app_state.iter().any(|v| v.name == *name) {
                return false;
            }
            p.app_state.push(Variable::new(name, *ty, ""));
            true
        }),
    };
    if changed {
        editor.toast(t!("build-issue-fix-applied"));
    }
    changed
}

fn find_node_mut<'a>(p: &'a mut Project, owner: u64, node: u64) -> Option<&'a mut Node> {
    if let Some(pg) = p.pages.iter_mut().find(|pg| pg.id == owner) {
        if let Some(n) = pg.root.find_mut(node) {
            return Some(n);
        }
        if let Some(bar) = pg.app_bar.as_mut() {
            if let Some(n) = bar.title_widget.as_deref_mut().and_then(|r| r.find_mut(node)) { return Some(n); }
            if let Some(n) = bar.leading.as_deref_mut().and_then(|r| r.find_mut(node)) { return Some(n); }
            for a in &mut bar.actions { if let Some(n) = a.find_mut(node) { return Some(n); } }
            if let Some(n) = bar.bottom.as_deref_mut().and_then(|r| r.find_mut(node)) { return Some(n); }
        }
        if let Some(n) = pg.fab_options.child.as_mut().and_then(|r| r.find_mut(node)) { return Some(n); }
        if let Some(n) = pg.drawer_options.child.as_mut().and_then(|r| r.find_mut(node)) { return Some(n); }
        if let Some(n) = pg.end_drawer_options.child.as_mut().and_then(|r| r.find_mut(node)) { return Some(n); }
        return None;
    }
    p.components.iter_mut().find(|c| c.id == owner).and_then(|c| c.root.find_mut(node))
}

fn remove_node(p: &mut Project, owner: u64, node: u64) -> bool {
    fn detach(parent: &mut Node, id: u64) -> bool {
        if let Some(pos) = parent.children.iter().position(|c| c.id == id) {
            parent.children.remove(pos);
            return true;
        }
        parent.children.iter_mut().any(|c| detach(c, id))
    }
    if let Some(pg) = p.pages.iter_mut().find(|pg| pg.id == owner) {
        return detach(&mut pg.root, node);
    }
    p.components.iter_mut().find(|c| c.id == owner).is_some_and(|c| detach(&mut c.root, node))
}

pub fn navigate(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context, place: &Place, area: Option<VisualArea>) {
    match place {
        Place::Settings(name) => {
            crate::editor::bottom_bar::open_settings(schema, editor, name);
        }
        Place::Widget(owner, node) => {
            crate::editor::code::file_editor::close(editor);
            let is_component = editor.project.component(*owner).is_some();
            editor.editing = if is_component { Editing::Component(*owner) } else { Editing::Page(*owner) };
            editor.selected = if *node == 0 { None } else { Some(*node) };
            if matches!(
                editor.left,
                LeftTab::Settings | LeftTab::CustomCode | LeftTab::AppState | LeftTab::DataTypes | LeftTab::Theme | LeftTab::ApiCalls | LeftTab::Backend
            ) {
                editor.left = LeftTab::Pages;
            }
            if *node != 0 {
                // Expand every ancestor so the faulty widget is immediately visible in the tree.
                if let Some(root) = editor.root().cloned() {
                    let mut cur = *node;
                    while let Some((parent, _)) = root.parent_of(cur) {
                        editor.collapsed.remove(&parent);
                        cur = parent;
                    }
                }
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("reveal_widget"), *node));
            }
            if let Some(area) = area {
                editor.right = match area {
                    VisualArea::Properties => RightTab::Properties,
                    VisualArea::Actions => RightTab::Actions,
                    VisualArea::BackendQuery => RightTab::BackendQuery,
                    VisualArea::DynamicChildren => RightTab::DynamicChildren,
                    VisualArea::Animations => RightTab::Animations,
                    VisualArea::LocalState => RightTab::LocalState,
                };
            }
        }
        Place::AppState => {
            crate::editor::code::file_editor::close(editor);
            editor.left = LeftTab::AppState;
        }
        Place::DataTypes => {
            crate::editor::code::file_editor::close(editor);
            editor.left = LeftTab::DataTypes;
        }
        Place::ApiCalls => {
            crate::editor::code::file_editor::close(editor);
            editor.left = LeftTab::ApiCalls;
        }
        Place::Theme => {
            crate::editor::code::file_editor::close(editor);
            editor.left = LeftTab::Theme;
        }
        Place::File(path, line) => {
            crate::editor::code::file_editor::open_at(schema, editor, path, *line);
        }
        Place::Nowhere => {}
    }
}

/// Counts errors/warnings attached to each widget on `owner`, plus the first visual message for tooltip display.
pub fn widget_issue_summary(project: &Project, diagnostics: &[Diagnostic], owner: u64, node: u64) -> Option<(Severity, usize, String)> {
    let mut best: Option<Severity> = None;
    let mut count = 0usize;
    let mut first: Option<&Diagnostic> = None;
    for d in diagnostics {
        if d.at == Some((owner, node)) && matches!(d.severity, Severity::Error | Severity::Warning) {
            count += 1;
            if best.is_none_or(|b| d.severity > b) {
                best = Some(d.severity);
                first = Some(d);
            }
        }
    }
    let severity = best?;
    let msg = first.map(|d| present(project, d).message).unwrap_or_default();
    Some((severity, count, msg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bindings::{Binding, Source};
    use crate::core::model::{Action, ActionFlow, Kind, StateOp, Trigger};

    #[test]
    fn dart_errors_on_generated_widgets_translate_to_visual_messages_without_filenames() {
        let mut p = Project::blank("VisualTest");
        let mut btn = Node::new(Kind::Button);
        btn.name = "SubmitBtn".into();
        let btn_id = btn.id;
        p.pages[0].root.children.push(btn);
        let page_id = p.pages[0].id;
        let path = format!("lib/{}", crate::export::codegen::Names::STANDARD.page_path(&p.pages[0].name));
        let d = Diagnostic {
            severity: Severity::Error,
            message: format!("{path}:42:9: The argument type 'String' can't be assigned to the parameter type 'double'. (argument_type_not_assignable)"),
            at: Some((page_id, btn_id)),
            blocks_export: false,
            file: Some((path, 42)),
        };
        let shown = present(&p, &d);
        assert_eq!(shown.place, Place::Widget(page_id, btn_id));
        assert_eq!(shown.kind, IssueKind::Visual);
        assert!(shown.title.contains("SubmitBtn"), "{shown:?}");
        assert!(!shown.title.contains(".dart") && !shown.title.contains(":42"), "no raw dart filename in visual title: {shown:?}");
        assert!(!shown.message.contains("argument_type_not_assignable"), "{shown:?}");
        assert!(shown.technical.is_some());
    }

    #[test]
    fn binding_type_mismatch_and_update_app_state_errors_have_visual_quick_fixes() {
        let mut p = Project::blank("FixTest");
        p.app_state.push(Variable::new("userName", VarType::String, "Ada"));
        let mut box_node = Node::new(Kind::Container);
        box_node.props.bindings.insert("width".into(), Binding::new(Source::AppState, "userName"));
        box_node.flows.push(ActionFlow {
            trigger: Trigger::OnTap,
            actions: vec![Action::UpdateAppState {
                variable: "deletedFlag".into(),
                op: StateOp::Toggle,
                value: String::new(),
                index: String::new(),
            }],
        });
        let box_id = box_node.id;
        p.pages[0].root.children.push(box_node);
        let page_id = p.pages[0].id;

        let diags = crate::core::diagnostics::of_project(&p);
        let width_err = diags.iter().find(|d| d.at == Some((page_id, box_id)) && d.message.contains("width expects Double")).expect("binding type mismatch");
        let shown_width = present(&p, width_err);
        assert_eq!(shown_width.fix, Some(QuickFix::ClearBinding { owner: page_id, node: box_id, key: "width".into() }));

        let action_err = diags.iter().find(|d| d.at == Some((page_id, box_id)) && d.message.contains("deletedFlag")).expect("deleted app state in action");
        let shown_action = present(&p, action_err);
        assert_eq!(shown_action.area, Some(VisualArea::Actions));
        assert_eq!(shown_action.fix, Some(QuickFix::CreateAppState { name: "deletedFlag".into(), ty: VarType::String }));

        // And generated code for this project stays syntactically safe (no broken `.toDouble()` on String, no deleted field assignment)
        let page_code = crate::export::codegen::page_file(&p, &p.pages[0]).text;
        assert!(page_code.contains("double.tryParse"), "{page_code}");
        assert!(!page_code.contains("deletedFlag ="), "{page_code}");

        // Applying quick fixes resolves both issues cleanly
        let mut editor = Editor::new(p);
        assert!(apply_fix(&mut editor, shown_width.fix.as_ref().unwrap()));
        assert!(apply_fix(&mut editor, shown_action.fix.as_ref().unwrap()));
        assert!(!editor.project.pages[0].root.find(box_id).unwrap().props.bindings.contains_key("width"));
        assert!(editor.project.app_state.iter().any(|v| v.name == "deletedFlag"));
    }
}
