//! File Explorer's persistent file settings and the inline source workspace.
//! Original file-variable rules: 0x192fb00 -> 0x1644ec / 0xbb8cf0.
//! Placeholder recognition: 0x1931010. XML hook validation: 0x1930738.
//! Full-file structure checks remain local export safeguards; see MECHANICS.md.
use crate::{studio::*, export::codegen::CodeFile, core::model::Project};
use egui::{RichText, Ui};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use crate::editor::code::check::Checker;
use crate::run::dart_preview::DartPreview;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use crate::editor::data::schema::SchemaUi;
use crate::core::project_setting::{self as setting, file_explorer::CONFIGURATION};

// Sampled from the supplied File Explorer capture (picture-4.png).
pub(crate) const FILE_SURFACE: egui::Color32 = egui::Color32::from_rgb(22, 24, 27);
pub(crate) const FILE_BORDER: egui::Color32 = egui::Color32::from_rgb(47, 52, 58);
pub(crate) const FILE_TEXT: egui::Color32 = egui::Color32::from_rgb(243, 245, 247);
pub(crate) const FILE_MUTED: egui::Color32 = egui::Color32::from_rgb(156, 170, 181);

pub const MAIN: &str = "lib/main.dart";
pub const FILES: &[(&str, &str, &str)] = &[
    ("Flutter", "main.dart", MAIN),
    ("Android", "AndroidManifest.xml", "android/app/src/main/AndroidManifest.xml"),
    ("Android", "proguard-rules.pro", "android/app/proguard-rules.pro"),
    ("Android", "build.gradle", "android/app/build.gradle"),
    ("Android", "MainActivity.kt", "android/app/src/main/kotlin/com/example/app/MainActivity.kt"),
    ("iOS", "Info.plist", "ios/Runner/Info.plist"),
    ("iOS", "Runner.entitlements", "ios/Runner/Runner.entitlements"),
    ("iOS", "AppDelegate.swift", "ios/Runner/AppDelegate.swift"),
    ("iOS", "Podfile", "ios/Podfile"),
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Configuration {
    pub files: BTreeMap<String, FileSettings>,
    pub folders: Vec<Folder>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Folder {
    pub name: String,
    pub flow: bool,
    pub pages: Vec<u64>,
    pub components: Vec<u64>,
    pub sources: Vec<String>,
    /// The folder it sits in (a FlutterFlow project's « pages › OnBoard »); empty at the root.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub parent: String,
    /// The custom code this folder holds of itself (FlutterFlow's « CustomCode › Actions, Functions, Widgets »): every
    /// file of that category no folder lists; "*" for the folder holding those three. Empty for the person's folders.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub code: String,
}

impl Configuration {
    /// The folders in the explorer's order, each with its depth: a folder, then the folders inside it, by name whatever
    /// the case as FlutterFlow 7.2.44 lists them (« components, CustomCode, pages », « main, OnBoard, Settings »). A
    /// folder whose parent is gone sits at the root.
    pub fn folder_tree(&self) -> Vec<(usize, usize)> {
        let mut out = vec![];
        fn visit(c: &Configuration, parent: &str, depth: usize, out: &mut Vec<(usize, usize)>) {
            let mut inside: Vec<(usize, &Folder)> = c.folders.iter().enumerate().filter(|(_, f)| f.parent == parent && f.name != parent).collect();
            inside.sort_by_key(|(_, f)| f.name.to_lowercase());
            for (i, f) in inside {
                if out.iter().any(|(j, _)| *j == i) { continue; }
                out.push((i, depth));
                visit(c, &f.name, depth + 1, out);
            }
        }
        visit(self, "", 0, &mut out);
        for (i, f) in self.folders.iter().enumerate() {
            if !out.iter().any(|(j, _)| *j == i) && !self.folders.iter().any(|p| p.name == f.parent) {
                out.push((i, 0));
                visit(self, &f.name, 1, &mut out);
            }
        }
        out
    }

    /// The folder a custom code file sits in: the one listing it, else the folder holding its category's code.
    pub fn source_folder(&self, file: &crate::editor::data::sources::SourceFile) -> Option<usize> {
        let path = crate::editor::data::sources::source_path(file);
        self.folders.iter().position(|f| f.sources.contains(&path))
            .or_else(|| self.folders.iter().position(|f| !f.code.is_empty() && f.code == file.category))
            // A code file no folder lists sits in FlutterFlow's CustomCode folder itself.
            .or_else(|| self.folders.iter().position(|f| f.code == "*" && file.category == crate::editor::data::sources::CODE_FILES))
    }

    /// The folders inside `name`, at any depth.
    pub fn descendants(&self, name: &str) -> Vec<usize> {
        let mut out: Vec<usize> = vec![];
        let mut parents = vec![name.to_string()];
        while let Some(p) = parents.pop() {
            for (i, f) in self.folders.iter().enumerate().filter(|(_, f)| f.parent == p && f.name != p) {
                if out.contains(&i) { continue; }
                out.push(i);
                parents.push(f.name.clone());
            }
        }
        out
    }

    /// Removes a folder: what it held goes back to the root, the folders inside it to its own parent.
    pub fn remove_folder(&mut self, name: &str) {
        let parent = self.folders.iter().find(|f| f.name == name).map(|f| f.parent.clone()).unwrap_or_default();
        for f in self.folders.iter_mut().filter(|f| f.parent == name) { f.parent = parent.clone(); }
        self.folders.retain(|f| f.name != name);
    }

    /// Renames a folder, and the parent of the folders inside it.
    pub fn rename_folder(&mut self, old: &str, name: &str) {
        for f in self.folders.iter_mut() {
            if f.parent == old { f.parent = name.to_string(); }
            if f.name == old { f.name = name.to_string(); }
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileSettings {
    /// Original FFCustomFile Boolean field 3 (0x25b72d8).
    pub unlocked: bool,
    pub initial_actions: Vec<String>,
    pub final_actions: Vec<String>,
    pub variables: Vec<FileVariable>,
    pub entries: Vec<FileEntry>,
    pub source: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileVariable { pub name: String, pub ty: String, pub value: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileEntry { pub kind: String, pub name: String, pub value: String }
#[derive(Clone)]
pub struct Draft { pub settings: FileSettings, pub baseline: FileSettings }
#[derive(Default)]
pub struct EditorState {
    pub path: Option<String>,
    pub drafts: BTreeMap<String, Draft>,
    pub new_folder: Option<(String, bool)>,
    pub lock_confirmation: Option<String>,
    /// View preference only; hiding settings never drops unsaved file drafts.
    pub settings_hidden: bool,
    /// Each original action chooser starts with an empty search (0x2340258).
    pub action_search: [String; 2],
    /// Actual editor rename events, used to distinguish a rename combined with
    /// other edits in one Undo transaction from an unrelated source replacement.
    pub source_renames: Vec<(String, String, String)>,
    /// The open "Add activity tag" / "Add property"... dialog: (path, section kind, name, snippet).
    pub dialog: Option<(String, String, String, String)>,
    /// "Discard current changes to custom code?" (the header's Cancel).
    pub discard_prompt: bool,
    /// The main.dart chooser to open on the next frame (true: Initial actions).
    pub open_picker: Option<bool>,
    /// The variable whose "Set Variable" popup to open on the next frame.
    pub open_variable_picker: Option<usize>,
    /// "Turn on references to custom code in your project" (the settings header's first icon).
    pub references: bool,
    /// The file whose Save was refused: its problems are listed until it saves.
    pub save_attempted: Option<String>,
    /// The line the custom code editor of this file shows, its cursor on it, at its next frame (`open_at`: a
    /// diagnostic of Dart's analyzer clicked).
    pub goto_line: Option<(String, usize)>,
}

/// One section of a file's settings in the original (rubriques20261114/orig/03-custom-code):
/// kind stored on its entries, title, empty text, help, add dialog's title and its example.
pub struct Section { pub kind: &'static str, pub title: &'static str, pub empty: &'static str, pub help: &'static str, pub dialog: &'static str, pub example: &'static str }

pub fn sections(path: &str) -> &'static [Section] {
    const MANIFEST: &[Section] = &[
        Section { kind: "activity", title: "Activity tags", empty: "No activity tags", help: "XML added inside the <activity> tag.", dialog: "Add activity tag",
            example: "Tag definition as an XML snippet, example:\n\n<activity\n    android:name=\".MyActivity\"\n    android:label=\"@string/app_name\"\n    android:theme=\"@style/AppTheme\">\n</activity>" },
        Section { kind: "application", title: "Application tags", empty: "No application tags", help: "Attributes added to the <application> tag.", dialog: "Add application tag",
            example: "Tag definition as a property snippet, example:\n\nandroid:icon=\"@mipmap/ic_launcher\"\nandroid:label=\"@string/app_name\"\nandroid:theme=\"@style/AppTheme\"" },
        Section { kind: "component", title: "App component tags", empty: "No app component tags", help: "Services, receivers and providers inside <application>.", dialog: "Add app component tag",
            example: "Tag definition as an XML snippet, example:\n\n<meta-data\n    android:name=\"com.example.myapp.internal_application_tag\"\n    android:value=\"true\" />" },
    ];
    const PROGUARD: &[Section] = &[Section { kind: "rule", title: "Proguard rules", empty: "No proguard rules", help: "Rules added to proguard-rules.pro.", dialog: "Add rule",
        example: "Proguard rule definitions, example:\n\n-keep class com.example.myapp.** { *; }\n-keepclassmembers class com.example.myapp.** { *; }\n-dontwarn com.example.myapp.**" }];
    const GRADLE: &[Section] = &[
        Section { kind: "dependency", title: "Dependencies", empty: "No dependencies", help: "Dependencies added to build.gradle.", dialog: "Add dependency",
            example: "Dependency definition as a property snippet, example:\n\nimplementation 'com.google.firebase:firebase-analytics:21.5.0'" },
        Section { kind: "plugin", title: "Plugins", empty: "No plugins", help: "Plugins added to build.gradle.", dialog: "Add plugin",
            example: "Plugin definition as a property snippet, example:\n\nid 'com.google.gms.google-services' version '4.4.2' apply false" },
        Section { kind: "repository", title: "Repositories", empty: "No repositories", help: "Repositories added to build.gradle.", dialog: "Add repository",
            example: "Repository definition as a property snippet, example:\n\nmaven { url 'https://maven.google.com' }" },
    ];
    const PLIST: &[Section] = &[Section { kind: "property", title: "Properties", empty: "No properties", help: "Keys added to Info.plist.", dialog: "Add property",
        example: "Property definition as an XML snippet, including the key, example:\n\n<key>branch_key</key>\n<dict>\n   <key>live</key>\n   <string>{{myKey}}</string>\n   <key>test</key>\n   <string>{{myTestKey}}</string>\n</dict>" }];
    const ENTITLEMENTS: &[Section] = &[Section { kind: "entitlement", title: "Entitlements", empty: "No entitlements", help: "Keys added to Runner.entitlements.", dialog: "Add entitlement",
        example: "Entitlement definition as an XML snippet, example:\n\n<key>aps-environment</key>\n<string>development</string>\n\n<key>aps-environment</key>\n<string>production</string>" }];
    const DELEGATE: &[Section] = &[
        Section { kind: "import", title: "Imports", empty: "No imports", help: "Imports added to AppDelegate.swift.", dialog: "Add app delegate", example: "" },
        Section { kind: "snippet", title: "Initialization snippets", empty: "No initialization snippets", help: "Snippets called from AppDelegate.swift.", dialog: "Add app delegate", example: "" },
    ];
    match path.rsplit('/').next().unwrap_or(path) {
        "AndroidManifest.xml" => MANIFEST, "proguard-rules.pro" => PROGUARD, "build.gradle" => GRADLE,
        "Info.plist" => PLIST, "Runner.entitlements" => ENTITLEMENTS, "AppDelegate.swift" => DELEGATE, _ => &[],
    }
}

/// The comment markers of a file: XML, Gradle / Kotlin / Swift, or ProGuard.
fn comment(path: &str, text: &str) -> String {
    if path.ends_with(".xml") || path.ends_with(".plist") || path.ends_with(".entitlements") { format!("<!-- {text} -->") }
    else if path.ends_with(".pro") || path.ends_with("Podfile") { format!("# {text}") } else { format!("// {text}") }
}

/// Inserts every entry of the file's sections where the original puts it (inside <activity>,
/// on <application>, inside <application>, in the top <dict>, the Gradle blocks, the Swift
/// imports and didFinishLaunching), each section between replaceable markers.
fn apply_sections(path: &str, mut source: String, settings: &FileSettings) -> String {
    for section in sections(path) {
        let entries: Vec<&FileEntry> = settings.entries.iter().filter(|e| e.kind == section.kind).collect();
        if entries.is_empty() { continue; }
        if section.kind == "application" {
            // Attributes go on the <application> tag itself (no comments allowed there).
            if let Some(start) = source.find("<application") {
                if let Some(end) = source[start..].find('>').map(|e| start + e) {
                    let at = if source[..end].ends_with('/') { end - 1 } else { end };
                    let attrs: String = entries.iter().map(|e| e.value.split_whitespace().collect::<Vec<_>>().join(" "))
                        .filter(|a| !source[start..end].contains(a.as_str())).map(|a| format!(" {a}")).collect();
                    source.insert_str(at, &attrs);
                }
            }
            continue;
        }
        let mut block = format!("{}\n", comment(path, &format!("FULLAPP FILE SETTINGS {}", section.kind)));
        for e in &entries {
            if !e.name.trim().is_empty() { block.push_str(&format!("{}\n", comment(path, e.name.trim()))); }
            block.push_str(e.value.trim_end());
            block.push('\n');
        }
        block.push_str(&format!("{}\n", comment(path, &format!("END FULLAPP FILE SETTINGS {}", section.kind))));
        let line_after = |source: &str, needle: &str| source.find(needle).map(|i| source[i..].find('\n').map(|n| i + n + 1).unwrap_or(source.len()));
        let at = match section.kind {
            "activity" => source.find("<activity").and_then(|a| source[a..].find("</activity>").map(|b| a + b)),
            "component" => source.rfind("</application>"),
            "property" | "entitlement" => source.rfind("</dict>"),
            "dependency" => line_after(&source, "dependencies {"),
            "plugin" => line_after(&source, "plugins {"),
            "repository" => line_after(&source, "repositories {"),
            "import" => {
                let last = source.match_indices("\nimport ").last().map(|(i, _)| i + 1).or_else(|| source.starts_with("import ").then_some(0));
                Some(last.and_then(|i| source[i..].find('\n').map(|n| i + n + 1)).unwrap_or(0))
            }
            "snippet" => source.find("return super.application(").map(|i| source[..i].rfind('\n').map(|n| n + 1).unwrap_or(0)),
            _ => None,
        };
        match at {
            Some(i) => source.insert_str(i, &block),
            None => {
                // No such block yet: add one (Gradle), else append.
                let wrapper = match section.kind { "dependency" => Some("dependencies"), "plugin" => Some("plugins"), "repository" => Some("repositories"), _ => None };
                if !source.ends_with('\n') { source.push('\n'); }
                match wrapper { Some(w) => source.push_str(&format!("{w} {{\n{block}}}\n")), None => source.push_str(&block) }
            }
        }
    }
    source
}

/// Removes the blocks apply_sections wrote, so a re-export of an existing file stays idempotent.
fn strip_sections(path: &str, mut source: String) -> String {
    for section in sections(path) {
        let start = comment(path, &format!("FULLAPP FILE SETTINGS {}", section.kind));
        let end = comment(path, &format!("END FULLAPP FILE SETTINGS {}", section.kind));
        while let Some(a) = source.find(&start) {
            let Some(b) = source[a..].find(&end) else { break };
            let mut stop = a + b + end.len();
            if source[stop..].starts_with('\n') { stop += 1; }
            source.replace_range(a..stop, "");
        }
    }
    source
}

/// A project with a Google Map gives its Maps SDK the keys of Settings › Google Maps, as FlutterFlow's
/// (androidManifestContentForGoogleMaps, iosAppDelegateContentForGoogleMaps): the manifest's
/// `com.google.android.geo.API_KEY` meta-data, `import GoogleMaps` and `GMSServices.provideAPIKey("…")` in the
/// AppDelegate. Without them the map stopped the app on Android ("API key not found") and on iOS (the SDK must be
/// given a key before a map is made).
fn with_google_maps(project: &Project, path: &str, mut settings: FileSettings) -> FileSettings {
    if !crate::export::codegen::used_package_names(project).iter().any(|n| n == "google_maps_flutter") { return settings; }
    let key = |k: &setting::Key| k.str(project).trim().to_string();
    match path {
        "android/app/src/main/AndroidManifest.xml" if !settings.entries.iter().any(|e| e.kind == "Metadata" && e.name == "com.google.android.geo.API_KEY") =>
            settings.entries.push(FileEntry { kind: "Metadata".into(), name: "com.google.android.geo.API_KEY".into(), value: key(&setting::maps::ANDROID) }),
        "ios/Runner/AppDelegate.swift" => {
            settings.entries.push(FileEntry { kind: "import".into(), name: String::new(), value: "import GoogleMaps".into() });
            let swift = key(&setting::maps::IOS).replace('\\', "\\\\").replace('"', "\\\"");
            settings.entries.push(FileEntry { kind: "snippet".into(), name: String::new(), value: format!("    GMSServices.provideAPIKey(\"{swift}\")") });
        }
        _ => {}
    }
    settings
}

/// A file variable set from a Constant or an Environment Value (its ⚙), resolved to the value it
/// stands for; others are kept as written.
fn resolve_variables(project: &Project, settings: &FileSettings) -> FileSettings {
    let mut out = settings.clone();
    for v in &mut out.variables {
        let found = match v.ty.as_str() {
            "Constant" => project.constants.iter().find(|c| c.name == v.value).map(|c| (c.ty, c.default.clone())),
            "Environment" => project.env_values.iter().find(|e| e.name == v.value).map(|e| (e.ty, e.values.first().cloned().unwrap_or_default())),
            _ => None,
        };
        if let Some((ty, value)) = found {
            v.ty = match ty { crate::core::model::VarType::Integer => "Integer", crate::core::model::VarType::Double => "Double", crate::core::model::VarType::Boolean => "Boolean", _ => "String" }.into();
            v.value = value;
        } else if matches!(v.ty.as_str(), "Constant" | "Environment") {
            v.ty = "String".into();
            v.value.clear();
        }
    }
    out
}

pub fn configuration(project: &Project) -> Configuration {
    CONFIGURATION.raw(project).and_then(|s| {
        let mut value: serde_json::Value = serde_json::from_str(s).ok()?;
        // Older local projects saved edited templates before storing the lock.
        // Keep those edits active when loading that earlier format.
        if let Some(files) = value.get_mut("files").and_then(|v| v.as_object_mut()) {
            for file in files.values_mut().filter_map(|v| v.as_object_mut()) {
                if !file.contains_key("unlocked") {
                    let edited = file.get("source").is_some_and(|v| v.is_string());
                    file.insert("unlocked".into(), edited.into());
                }
            }
        }
        serde_json::from_value(value).ok()
    }).unwrap_or_default()
}
pub fn store(project: &mut Project, configuration: &Configuration) {
    CONFIGURATION.set(project, serde_json::to_string(configuration).unwrap());
}
pub fn active(editor: &Editor) -> bool { editor.left == LeftTab::Pages && editor.file_editor.path.is_some() }
pub fn open(schema: &mut SchemaUi, editor: &mut Editor, path: &str) {
    if let Some(index) = editor.project.custom_code.iter().position(|f| crate::editor::data::sources::source_path(f) == path) {
        schema.code_sel = index;
        schema.code_tab = 0;
        schema.code_return = None;
    } else if FILES.iter().any(|f| f.2 == path) {
        let settings = configuration(&editor.project).files.get(path).cloned().unwrap_or_default();
        let draft=editor.file_editor.drafts.entry(path.into()).or_insert(Draft { baseline:settings.clone(), settings:settings.clone() });
        if draft.settings==draft.baseline {draft.settings=settings.clone();draft.baseline=settings;}
    } else { return; }
    editor.file_editor.path = Some(path.into());
    editor.left = LeftTab::Pages;
}
/// Open the custom code file at `path` (lib/custom_code/…, as `sources::source_path` names it) at `line` of its
/// source, as its editor numbers it: where a diagnostic of Dart's analyzer (`code_check`) is clicked. False when no
/// custom code has that path (an error the custom code makes in another file).
pub fn open_at(schema: &mut SchemaUi, editor: &mut Editor, path: &str, line: usize) -> bool {
    if !editor.project.custom_code.iter().any(|f| crate::editor::data::sources::source_path(f) == path) {
        return false;
    }
    open(schema, editor, path);
    editor.file_editor.goto_line = Some((path.to_string(), line.max(1)));
    true
}
pub fn close(editor: &mut Editor) { editor.file_editor.path = None; editor.file_editor.lock_confirmation = None; }

/// Audit states (panel_parity::FILE_STATES): what the original's capture showed open.
pub fn audit_state(app: &mut FlowApp, name: &str) {
    let Some(path) = app.file_editor.path.clone() else { return };
    let dialog = |app: &mut FlowApp, kind: &str| app.file_editor.dialog = Some((path.clone(), kind.into(), String::new(), String::new()));
    let new_variable = |app: &mut FlowApp| if let Some(d) = app.file_editor.drafts.get_mut(&path) { d.settings.variables.push(FileVariable { name: String::new(), ty: "String".into(), value: String::new() }); };
    match name.split_once('-').map(|(_, rest)| rest).unwrap_or("") {
        "main-initial" => app.file_editor.open_picker = Some(true),
        "main-final" => app.file_editor.open_picker = Some(false),
        "main-variable" | "manifest-variable" => new_variable(app),
        "main-setvariable" => { new_variable(app); app.file_editor.open_variable_picker = Some(0); }
        "main-discard" => { new_variable(app); app.file_editor.discard_prompt = true; }
        "manifest-activity" => dialog(app, "activity"),
        "manifest-application" => dialog(app, "application"),
        "manifest-component" => dialog(app, "component"),
        "proguard-rule" => dialog(app, "rule"),
        "gradle-dependency" => dialog(app, "dependency"),
        "gradle-plugin" => dialog(app, "plugin"),
        "gradle-repository" => dialog(app, "repository"),
        "plist-property" => dialog(app, "property"),
        "entitlements-entitlement" => dialog(app, "entitlement"),
        "appdelegate-import" => dialog(app, "import"),
        "appdelegate-snippet" => dialog(app, "snippet"),
        _ => {}
    }
}
pub fn eligible_action(project: &Project, name: &str) -> bool {
    project.custom_code.iter().any(|f| f.name == name && f.category == "Actions"
        && !f.include_context && f.parameters.is_empty()
        && crate::editor::data::sources::source_error(f, &project.custom_code).is_none())
}
pub fn uses_action(project: &Project, name: &str) -> bool {
    configuration(project).files.get(MAIN).is_some_and(|f|
        f.initial_actions.iter().chain(&f.final_actions).any(|n| n == name))
}

/// Saved references remain live until Save; a draft can also add a reference
/// that must not be broken while the person edits the action in another file.
pub fn uses_action_in_editor(editor: &Editor, name: &str) -> bool {
    uses_action(&editor.project, name) || editor.file_editor.drafts.get(MAIN).is_some_and(|draft|
        draft.settings.initial_actions.iter().chain(&draft.settings.final_actions).any(|n| n == name))
}

pub fn rename_editor_references(state: &mut EditorState, category: &str, old: &str, new: &str) {
    state.source_renames.push((category.into(),old.into(),new.into()));
    rebase_editor_references(state,category,old,new);
}

fn rebase_editor_references(state: &mut EditorState, category: &str, old: &str, new: &str) {
    if category == "Actions" {
        if let Some(draft) = state.drafts.get_mut(MAIN) {
            for settings in [&mut draft.settings, &mut draft.baseline] {
                rename_startup_action(settings, old, new);
            }
        }
    }
    let path = |name: &str| crate::editor::data::sources::source_path(&crate::editor::data::sources::SourceFile {
        name: name.into(), category: category.into(), ..Default::default()
    });
    if state.path.as_deref() == Some(path(old).as_str()) { state.path = Some(path(new)); }
}

fn rename_startup_action(settings: &mut FileSettings, old: &str, new: &str) {
    for name in settings.initial_actions.iter_mut().chain(&mut settings.final_actions) {
        if name == old { *name = new.into(); }
    }
}

/// History contains projects, while unsaved file buffers live in the editor.
/// Rebase only an unambiguous source rename, never arbitrary source-text edits
/// or a deletion followed by creation of an unrelated source.
pub fn reconcile_source_history(state: &mut EditorState, before: &Project, after: &Project) {
    let source_renames=state.source_renames.clone();
    let recorded_rename = |category: &str, old: &str, new: &str| {
        let mut visited=HashSet::from([old.to_string()]);
        let mut pending=vec![old.to_string()];
        while let Some(name)=pending.pop() {
            for (kind,a,b) in &source_renames {
                if kind!=category {continue;}
                let next=if a==&name {b} else if b==&name {a} else {continue};
                if next==new {return true;}
                if visited.insert(next.clone()) {pending.push(next.clone());}
            }
        }
        false
    };
    let name_exists = |project: &Project, file: &crate::editor::data::sources::SourceFile|
        project.custom_code.iter().any(|other| other.category == file.category && other.name == file.name);
    for old in before.custom_code.iter().filter(|file| !name_exists(after, file)) {
        let matches: Vec<_> = after.custom_code.iter().filter(|new| !name_exists(before, new)
            && new.category == old.category).filter(|new| {
                if recorded_rename(&old.category,&old.name,&new.name) {return true;}
                let mut renamed = old.clone();
                renamed.name = new.name.clone();
                renamed.source = crate::editor::data::sources::rename_identifier(&old.source, &old.name, &new.name);
                if old.category == "Widgets" {
                    renamed.source = crate::editor::data::sources::rename_identifier(&renamed.source,
                        &crate::export::codegen::pascal(&old.name), &crate::export::codegen::pascal(&new.name));
                }
                renamed == **new
            }).collect();
        if let [new] = matches.as_slice() {
            rebase_editor_references(state, &old.category, &old.name, &new.name);
        }
    }
}

pub fn rename_source(project: &mut Project, category: &str, old: &str, new: &str) {
    let mut c = configuration(project);
    if category == "Actions" {
        if let Some(f) = c.files.get_mut(MAIN) {
            rename_startup_action(f, old, new);
        }
    }
    let old_path = crate::editor::data::sources::source_path(&crate::editor::data::sources::SourceFile { name:old.into(), category:category.into(), ..Default::default() });
    let new_path = crate::editor::data::sources::source_path(&crate::editor::data::sources::SourceFile { name:new.into(), category:category.into(), ..Default::default() });
    for folder in &mut c.folders { for path in &mut folder.sources { if *path == old_path { *path = new_path.clone(); } } }
    if CONFIGURATION.is_set(project) { store(project, &c); }
}

fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;") }

/// ReCase's original word splitting (0xecfb0) and camel joining (0x1645a4).
/// File names still pass the shared ASCII identifier validator afterwards.
fn variable_camel_case(name: &str) -> String {
    let chars: Vec<_> = name.chars().collect();
    let all_caps = name == name.to_uppercase();
    let separator = |c| matches!(c, ' ' | '.' | '/' | '_' | '\\' | '-');
    let mut words = Vec::new();
    let mut word = String::new();
    for (i, ch) in chars.iter().copied().enumerate() {
        if separator(ch) { continue; }
        word.push(ch);
        if chars.get(i + 1).is_none_or(|c| separator(*c) || (c.is_ascii_uppercase() && !all_caps)) {
            words.push(std::mem::take(&mut word));
        }
    }
    words.into_iter().enumerate().map(|(i, word)| {
        let lower = word.to_lowercase();
        if i == 0 { lower } else {
            let mut chars = lower.chars();
            chars.next().map(|first| first.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
        }
    }).collect()
}

/// 0x192fb00 checks equality to ReCase.camelCase before 0xbb8cf0.
fn variable_name_error(name: &str) -> Option<&'static str> {
    if name != variable_camel_case(name) { return Some("Variable name must be camelCase"); }
    crate::editor::property::inspector::dynamic_name_error(name)
}

/// Exact matching language of the original regex: \{\{([^}]+)\}\}.
/// Return byte ranges as well as names so inserted values are never rescanned.
fn snippet_variables(source: &str) -> Vec<(std::ops::Range<usize>, &str)> {
    let mut found = Vec::new();
    let mut cursor = 0;
    while let Some(start) = source[cursor..].find("{{").map(|i| cursor + i) {
        let body = start + 2;
        let Some(close) = source[body..].find('}').map(|i| body + i) else { break; };
        if close > body && source[close..].starts_with("}}") {
            found.push((start..close + 2, &source[body..close]));
            cursor = close + 2;
        } else { cursor = start + 1; }
    }
    found
}

/// 0x1930738 parses a nonempty fragment inside <xml>...</xml>.
/// roxmltree requires the Android namespace to be bound in this wrapper.
fn xml_body_error(body: &str) -> Option<String> {
    if body.is_empty() { return Some("XML body cannot be empty".into()); }
    let wrapped = format!("<xml xmlns:android=\"http://schemas.android.com/apk/res/android\">{body}</xml>");
    roxmltree::Document::parse(&wrapped).err().map(|error| format!("Invalid XML body: {error}"))
}

fn value_error(v: &FileVariable) -> Option<String> {
    let valid = match v.ty.as_str() {
        "String" => true, "Integer" => v.value.parse::<i64>().is_ok(),
        "Double" => v.value.parse::<f64>().is_ok_and(f64::is_finite),
        "Boolean" => matches!(v.value.as_str(), "true" | "false"), _ => false,
    };
    (!valid).then(|| format!("{} needs a valid {} value.", v.name, v.ty))
}
fn variable_dart(v: &FileVariable) -> String {
    let ty = match v.ty.as_str() { "Integer" => "int", "Double" => "double", "Boolean" => "bool", _ => "String" };
    let value = if v.ty == "String" { crate::localization::dart_string(&v.value) } else { v.value.clone() };
    format!("const {ty} {} = {value};\n", v.name)
}
fn plist_json(value: &serde_json::Value) -> String {
    use serde_json::Value::*;
    match value {
        Bool(v) => format!("<{} />", if *v { "true" } else { "false" }),
        Number(v) => format!("<{tag}>{v}</{tag}>", tag=if v.is_i64() || v.is_u64() { "integer" } else { "real" }),
        Array(values) => format!("<array>{}</array>", values.iter().map(plist_json).collect::<std::string::String>()),
        Object(values) => format!("<dict>{}</dict>", values.iter().map(|(k,v)|format!("<key>{}</key>{}",xml(k),plist_json(v))).collect::<std::string::String>()),
        String(v) => format!("<string>{}</string>",xml(v)), Null => "<string></string>".into(),
    }
}
fn entry_xml(entry: &FileEntry) -> String {
    let n = xml(&entry.name); let v = xml(&entry.value);
    match entry.kind.as_str() {
        "XML" => format!("{}\n", entry.value),
        "Permission" => format!("    <uses-permission android:name=\"{n}\" />\n"),
        "Feature" => format!("    <uses-feature android:name=\"{n}\" android:required=\"{v}\" />\n"),
        "Metadata" => format!("        <meta-data android:name=\"{n}\" android:value=\"{v}\" />\n"),
        _ => {
            let value = match entry.kind.as_str() {
                "Boolean" => format!("<{} />",entry.value),
                "Integer" => format!("<integer>{v}</integer>"),
                "Real" => format!("<real>{v}</real>"),
                "Array" | "Dictionary" => serde_json::from_str(&entry.value).map(|v|plist_json(&v)).unwrap_or_default(),
                _ => format!("<string>{v}</string>"),
            };
            format!("    <key>{n}</key>\n    {value}\n")
        }
    }
}
fn substitute(source: String, path: &str, settings: &FileSettings) -> String {
    let mut output = String::new();
    let mut cursor = 0;
    for (range, name) in snippet_variables(&source) {
        output.push_str(&source[cursor..range.start]);
        if let Some(variable) = settings.variables.iter().find(|v| v.name == name) {
            if path.ends_with(".xml") || path.ends_with(".plist") || path.ends_with(".entitlements") {
                output.push_str(&xml(&variable.value));
            } else { output.push_str(&variable.value); }
        } else { output.push_str(&source[range.clone()]); }
        cursor = range.end;
    }
    output.push_str(&source[cursor..]);
    output
}
pub fn decorate_main(project: &Project, source: String) -> String {
    // The person's `main()` says the standard names (codegen::custom_rewrite).
    let mut settings = configuration(project).files.remove(MAIN).unwrap_or_default();
    // Only the project's custom actions that are compiled: one left out of compilation (it uses a FlutterFlow library)
    // or gone isn't called (VocoStar's initApp).
    let compiled = |n: &String| project.custom_code.iter().any(|f| f.category == "Actions" && !f.exclude && &f.name == n);
    settings.initial_actions.retain(compiled);
    settings.final_actions.retain(compiled);
    main_with_settings(&source, &resolve_variables(project, &settings))
}
fn main_with_settings(source: &str, settings: &FileSettings) -> String {
    let mut source = source.to_string();
    if !settings.initial_actions.is_empty() || !settings.final_actions.is_empty() {
        source.insert_str(0, "import 'custom_code/actions/index.dart' as startup_actions;\n");
    }
    let main_offset = main_section(&source).map(|r| r.start).unwrap_or(source.len());
    let calls = |names:&[String]| names.iter().map(|n|format!("  await startup_actions.{n}();\n")).collect::<String>();
    // 0x2d34d8..0x2d35a4: use the saved nonblank custom main section
    // only when unlocked. Imports and the generated app classes remain.
    let custom = settings.source.as_deref().filter(|s| settings.unlocked && !s.trim().is_empty());
    if let Some(custom) = custom {
        if let Some(range) = main_section(&source) { source.replace_range(range, custom); }
    } else {
        source = source.replacen("  WidgetsFlutterBinding.ensureInitialized();\n", &format!("  WidgetsFlutterBinding.ensureInitialized();\n{}",calls(&settings.initial_actions)),1);
        source = source.replacen("  runApp(", &format!("{}  runApp(",calls(&settings.final_actions)),1);
    }
    let variables = settings.variables.iter().map(variable_dart).collect::<String>();
    if !variables.is_empty() {
        // This insertion point belongs to our generator, not a parser for
        // user Dart. Custom main may return Future<void> or add declarations.
        source.insert_str(main_offset, &format!("{variables}\n"));
    }
    source
}

/// Locate our generated entry section. This never parses arbitrary user Dart.
fn main_section(source: &str) -> Option<std::ops::Range<usize>> {
    let start = source.find("void main() async {\n")?;
    let end = start + source[start..].find("\n}\n")? + 3;
    Some(start..end)
}

fn editable_source(project: &Project, path: &str, settings: &FileSettings) -> String {
    if let Some(source) = &settings.source { return source.clone(); }
    if path == MAIN {
        // Kept with the standard names, as the custom code (codegen::custom_rewrite).
        let source = render(project, path, settings);
        let section = main_section(&source).map(|range|source[range].to_string()).unwrap_or(source);
        crate::export::codegen::custom_rewrite::to_standard(project, &section).0
    } else { template(project, path) }
}

/// 0x25b8608 snapshots generated code on unlock; 0x25b7e40 clears it on lock.
fn toggle_lock(project: &Project, path: &str, settings: &mut FileSettings) {
    if settings.unlocked { settings.source = None; settings.unlocked = false; }
    else {
        settings.source = Some(editable_source(project, path, settings));
        settings.unlocked = true;
    }
}

pub fn template(project: &Project, path: &str) -> String {
    // Platform templates are complete source files; local-run's existing
    // permission and SDK patchers apply the project's settings afterwards.
    // Android's own package name when App Details gives one (« Use different names per platform »).
    let package=crate::setting::general::app_details::android_package(project);
    match path {
        MAIN => crate::export::codegen::main_file(project).text,
        "android/app/src/main/AndroidManifest.xml" => format!(r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.INTERNET" />
    <application android:label="@string/app_name" android:name="${{applicationName}}" android:icon="@mipmap/ic_launcher">
        <activity android:name="{package}.MainActivity" android:exported="true" android:launchMode="singleTop" android:theme="@style/LaunchTheme" android:configChanges="orientation|keyboardHidden|keyboard|screenSize|smallestScreenSize|locale|layoutDirection|fontScale|screenLayout|density|uiMode" android:hardwareAccelerated="true" android:windowSoftInputMode="adjustResize">
            <meta-data android:name="io.flutter.embedding.android.NormalTheme" android:resource="@style/NormalTheme" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
{deep_link}        </activity>
        <meta-data android:name="flutterEmbedding" android:value="2" />
    </application>
    <queries><intent><action android:name="android.intent.action.PROCESS_TEXT" /><data android:mimeType="text/plain" /></intent></queries>
</manifest>
"#, deep_link = crate::setting::general::app_details::android_deep_link(project) + &crate::setting::project_setup::dynamic_links::android_intent(project)),
        "android/app/proguard-rules.pro" => "# Custom ProGuard rules\n-keep class io.flutter.** { *; }\n-keep class io.flutter.plugins.** { *; }\n".into(),
        "android/app/build.gradle" => format!(r#"plugins {{
    id 'com.android.application'
    id 'kotlin-android'
    id 'dev.flutter.flutter-gradle-plugin'
}}
android {{
    namespace '{package}'
    compileSdk flutter.compileSdkVersion
    ndkVersion flutter.ndkVersion
    compileOptions {{
        sourceCompatibility JavaVersion.VERSION_17
        targetCompatibility JavaVersion.VERSION_17
    }}
    kotlinOptions {{ jvmTarget = '17' }}
    defaultConfig {{
        applicationId '{package}'
        minSdkVersion {}
        targetSdkVersion flutter.targetSdkVersion
        versionCode flutter.versionCode
        versionName flutter.versionName
    }}
    buildTypes {{
        release {{
            signingConfig signingConfigs.debug
            proguardFiles getDefaultProguardFile('proguard-android-optimize.txt'), 'proguard-rules.pro'
        }}
    }}
}}
flutter {{ source '../..' }}
"#,crate::setting::platform_settings::minimum_android(project)),
        "android/app/src/main/kotlin/com/example/app/MainActivity.kt" => format!("package {package}\n\nimport io.flutter.embedding.android.FlutterActivity\n\nclass MainActivity : FlutterActivity()\n"),
        "ios/Runner/Info.plist" => format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>$(DEVELOPMENT_LANGUAGE)</string>
    <key>CFBundleDisplayName</key><string>{}</string>
    <key>CFBundleExecutable</key><string>$(EXECUTABLE_NAME)</string>
    <key>CFBundleIdentifier</key><string>$(PRODUCT_BUNDLE_IDENTIFIER)</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>{}</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$(FLUTTER_BUILD_NAME)</string>
    <key>CFBundleSignature</key><string>????</string>
    <key>CFBundleVersion</key><string>$(FLUTTER_BUILD_NUMBER)</string>
    <key>LSRequiresIPhoneOS</key><true/>
    <key>UILaunchStoryboardName</key><string>LaunchScreen</string>
    <key>UIMainStoryboardFile</key><string>Main</string>
    <key>UISupportedInterfaceOrientations</key><array><string>UIInterfaceOrientationPortrait</string><string>UIInterfaceOrientationLandscapeLeft</string><string>UIInterfaceOrientationLandscapeRight</string></array>
    <key>CADisableMinimumFrameDurationOnPhone</key><true/>
    <key>UIApplicationSupportsIndirectInputEvents</key><true/>
{}</dict>
</plist>
"#,xml(&crate::setting::general::app_details::ios_display_name(project)),xml(&project.package_name),crate::setting::general::app_details::ios_deep_link(project)),
        "ios/Runner/Runner.entitlements" => format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\">\n<dict>\n{}</dict>\n</plist>\n", crate::setting::project_setup::dynamic_links::ios_entitlements(project)),
        "ios/Runner/AppDelegate.swift" => "import Flutter\nimport UIKit\n\n@main\n@objc class AppDelegate: FlutterAppDelegate {\n  override func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {\n    GeneratedPluginRegistrant.register(with: self)\n    return super.application(application, didFinishLaunchingWithOptions: launchOptions)\n  }\n}\n".into(),
        "ios/Podfile" => format!(r#"platform :ios, '{}'
ENV['COCOAPODS_DISABLE_STATS'] = 'true'
project 'Runner', {{ 'Debug' => :debug, 'Profile' => :release, 'Release' => :release }}
def flutter_root
  generated_xcode_build_settings_path = File.expand_path(File.join('..', 'Flutter', 'Generated.xcconfig'), __FILE__)
  raise "Run flutter pub get first" unless File.exist?(generated_xcode_build_settings_path)
  File.foreach(generated_xcode_build_settings_path) do |line|
    matches = line.match(/FLUTTER_ROOT\=(.*)/)
    return matches[1].strip if matches
  end
  raise "FLUTTER_ROOT not found"
end
require File.expand_path(File.join('packages', 'flutter_tools', 'bin', 'podhelper'), flutter_root)
flutter_ios_podfile_setup
target 'Runner' do
  use_frameworks!
  flutter_install_all_ios_pods File.dirname(File.realpath(__FILE__))
end
post_install do |installer|
  installer.pods_project.targets.each do |target|
    flutter_additional_ios_build_settings(target)
  end
end
"#,crate::setting::platform_settings::minimum_ios(project)),
        _ => String::new(),
    }
}

pub fn render(project: &Project, path: &str, settings: &FileSettings) -> String {
    if path == MAIN {
        // main_file already includes saved settings; generate against a clean
        // copy so draft changes replace them instead of injecting twice.
        let mut clean=project.clone(); let mut c=configuration(&clean); c.files.remove(MAIN);
        store(&mut clean,&c);
        return main_with_settings(&crate::export::codegen::main_file(&clean).text, &resolve_variables(project, settings));
    }
    let settings=&with_google_maps(project,path,resolve_variables(project,settings));
    let mut source=settings.source.clone().unwrap_or_else(||template(project,path));
    for entry in settings.entries.iter().filter(|e|!sections(path).iter().any(|s|s.kind==e.kind)) {
        let end=if entry.kind=="Metadata" { "</application>" } else if path.ends_with(".xml") { "</manifest>" } else { "</dict>" };
        // At the start of the closing tag's line, so the tag keeps its indentation.
        if let Some(index)=source.rfind(end) {
            let line=source[..index].rfind('\n').map(|n|n+1).unwrap_or(0);
            let at=if source[line..index].trim().is_empty() {line} else {index};
            source.insert_str(at,&entry_xml(entry));
        }
    }
    crate::setting::app_setting::auth::platform_file(project, path, substitute(apply_sections(path,source,settings),path,settings))
}
fn xml_errors(path: &str, source: &str) -> Vec<String> {
    let mut errors=vec![];
    let doc=match roxmltree::Document::parse_with_options(source,roxmltree::ParsingOptions{allow_dtd:true,..Default::default()}) {
        Ok(doc)=>doc,Err(error)=>return vec![format!("Invalid XML: {error}")],
    };
    let root=doc.root_element();
    if path.ends_with(".xml") {
        if root.tag_name().name()!="manifest" {errors.push("Keep the <manifest> root element.".into());}
        if root.children().filter(|n|n.has_tag_name("application")).count()!=1 {errors.push("The manifest must have exactly one <application>.".into());}
        if !root.descendants().any(|n|n.has_tag_name("activity")) {errors.push("Keep the Flutter activity declaration.".into());}
        let mut names=HashSet::new();
        for node in root.descendants().filter(|n|matches!(n.tag_name().name(),"uses-permission"|"uses-feature"|"meta-data")) {
            let name=node.attribute(("http://schemas.android.com/apk/res/android","name")).unwrap_or("");
            let parent=node.parent().map(|n|n.id());
            if name.is_empty() || !names.insert((parent,node.tag_name().name(),name)) {errors.push(format!("Missing or duplicate {} name: {name}",node.tag_name().name()));}
        }
    } else {
        if !root.has_tag_name("plist") || root.children().filter(|n|n.is_element()).count()!=1 || !root.children().any(|n|n.has_tag_name("dict")) {errors.push("Keep a <plist> root containing one <dict>.".into());}
        for dict in root.descendants().filter(|n|n.has_tag_name("dict")) {
            let children:Vec<_>=dict.children().filter(|n|n.is_element()).collect();
            let mut names=HashSet::new();
            if children.len()%2!=0 {errors.push("Every plist key needs a value.".into());}
            for pair in children.chunks(2) {
                let key=pair[0].text().unwrap_or("");
                if !pair[0].has_tag_name("key") || key.trim().is_empty() || !names.insert(key) {errors.push(format!("Missing or duplicate plist key: {key}"));}
            }
        }
    }
    errors
}
pub fn errors_for(project: &Project, path: &str, settings: &FileSettings) -> Vec<String> {
    let mut errors=vec![]; let mut names=HashSet::new();
    for v in settings.variables.iter().filter(|v|matches!(v.ty.as_str(),"Constant"|"Environment")) {
        let found=if v.ty=="Constant" {project.constants.iter().any(|c|c.name==v.value)} else {project.env_values.iter().any(|e|e.name==v.value)};
        if !found {errors.push(format!("{}: the variable it was set from no longer exists.",v.name));}
    }
    let settings=&resolve_variables(project,settings);
    for v in &settings.variables {
        if let Some(error)=variable_name_error(&v.name) {errors.push(error.into());}
        if !names.insert(&v.name) || matches!(v.name.as_str(),"main"|"appState"|"MyApp"|"startup_actions") {errors.push("Variable names must be unique and must not shadow main, MyApp or appState.".into());}
        if let Some(error)=value_error(v) {errors.push(error);}
    }
    if path==MAIN {
        for name in settings.initial_actions.iter().chain(&settings.final_actions) {
            if !eligible_action(project,name) {errors.push(format!("{name}: only valid custom actions without arguments or BuildContext can be added to main()."));}
        }
    }
    for e in settings.entries.iter().filter(|e|sections(path).iter().any(|s|s.kind==e.kind)) {
        // The name is only a comment (orig: "Property name (added as a comment in the file)").
        if e.value.trim().is_empty() {errors.push("Every entry needs its definition.".into());}
        if matches!(e.kind.as_str(),"activity"|"component"|"property"|"entitlement") {if let Some(error)=xml_body_error(e.value.trim()){errors.push(error);}}
    }
    for e in settings.entries.iter().filter(|e|!sections(path).iter().any(|s|s.kind==e.kind)) {
        if e.name.trim().is_empty() {errors.push("Every entry needs a name or key.".into());}
        if e.kind=="XML" {if let Some(error)=xml_body_error(&e.value){errors.push(error);}}
        if matches!(e.kind.as_str(),"Permission"|"Feature") && !e.name.split('.').all(crate::editor::data::sources::valid_identifier) {errors.push(format!("{}: use a qualified Android name with letters, numbers, underscores and dots.",e.name));}
        let valid=match e.kind.as_str() {
            "Boolean"|"Feature"=>matches!(e.value.as_str(),"true"|"false"),
            "Integer"=>e.value.parse::<i64>().is_ok(),"Real"=>e.value.parse::<f64>().is_ok_and(f64::is_finite),
            "Array"=>serde_json::from_str::<serde_json::Value>(&e.value).is_ok_and(|v|v.is_array()),
            "Dictionary"=>serde_json::from_str::<serde_json::Value>(&e.value).is_ok_and(|v|v.is_object()),
            "Permission"|"Metadata"|"String"|"XML"=>true,_=>false,
        };
        if !valid {errors.push(format!("{} needs a valid {} value.",e.name,e.kind));}
    }
    let source=render(project,path,settings);
    if path.ends_with(".xml")||path.ends_with(".plist")||path.ends_with(".entitlements") {errors.extend(xml_errors(path,&source));}
    for (suffix,required) in [("build.gradle","dev.flutter.flutter-gradle-plugin"),("MainActivity.kt","class MainActivity"),("AppDelegate.swift","class AppDelegate"),("Podfile","flutter_install_all_ios_pods")] {
        if path.ends_with(suffix) && !source.contains(required) {errors.push(format!("Keep the required Flutter declaration: {required}"));}
    }
    let unresolved:Vec<_>=snippet_variables(&source).into_iter().map(|(_,name)|name).collect();
    if !unresolved.is_empty() {errors.push(format!("Define every {{{{variable}}}} placeholder before saving: {}.",unresolved.join(", ")));}
    errors
}
pub fn project_errors(project: &Project) -> Vec<String> {
    configuration(project).files.iter().flat_map(|(path,settings)| {
        if !FILES.iter().any(|f|f.2==path) {return vec![format!("Unsupported project file: {path}")];}
        errors_for(project,path,settings).into_iter().map(|e|format!("{path}: {e}")).collect()
    }).collect()
}
pub fn export_files(project: &Project) -> Vec<CodeFile> {
    let c=configuration(project);
    let mut files: Vec<CodeFile>=FILES.iter().filter(|f|f.2!=MAIN).map(|(_,_,path)|CodeFile {path:(*path).into(),text:render(project,path,c.files.get(*path).unwrap_or(&FileSettings::default()))}).collect();
    // The manifest's label names this resource, as FlutterFlow's (res/values/strings.xml, escapeForAndroidStringResource):
    // the name written in the manifest's attribute broke the build with `${…}` (the merger's placeholders).
    files.push(CodeFile { path: ANDROID_STRINGS.into(), text: format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    <string name=\"app_name\">{}</string>\n{}</resources>\n",
        crate::export::platform_scaffold::android_string(&crate::setting::general::app_details::android_label(project)), crate::setting::app_setting::auth::android_strings(project)) });
    crate::setting::app_setting::mobile_deployment::export_files(project, &mut files);
    files
}

/// The Android app's name, as a string resource the manifest names (`@string/app_name`).
pub const ANDROID_STRINGS: &str = "android/app/src/main/res/values/strings.xml";

/// Preserve a platform scaffold already created by Flutter. Explicit source
/// overrides remain authoritative; structured additions are applied to the
/// existing file with a replaceable block so repeated exports are idempotent.
pub fn for_export(project: &Project, dir: &std::path::Path, files: &[CodeFile]) -> Vec<CodeFile> {
    let c=configuration(project);
    files.iter().filter_map(|file| {
        let Some((_,_,path))=FILES.iter().find(|f|f.2==file.path && f.2!=MAIN) else {
            return Some(CodeFile{path:file.path.clone(),text:file.text.clone()});
        };
        let settings=c.files.get(*path).cloned().unwrap_or_default();
        if path.ends_with("MainActivity.kt") {
            let expected=format!("android/app/src/main/kotlin/com/fullapp/{}/MainActivity.kt",project.package_name);
            fn find_activity(dir:&std::path::Path,depth:usize,out:&mut Vec<std::path::PathBuf>){
                if depth==0{return;}
                if let Ok(entries)=std::fs::read_dir(dir){for entry in entries.flatten(){let path=entry.path();if path.is_dir(){find_activity(&path,depth-1,out);}else if path.file_name().is_some_and(|n|n=="MainActivity.kt"){out.push(path);}}}
            }
            let mut candidates=vec![];find_activity(&dir.join("android/app/src/main/kotlin"),12,&mut candidates);candidates.sort();
            let target=if dir.join(&expected).exists(){Some(dir.join(expected))}else{candidates.iter().find(|p|p.as_path()!=dir.join(path)).cloned().or_else(||candidates.first().cloned())};
            if let Some(target)=target.filter(|target|target!=&dir.join(path)){
                if settings.source.is_none(){return None;}
                let existing=std::fs::read_to_string(&target).ok()?;
                let package=existing.lines().find(|line|line.trim_start().starts_with("package ")).map(str::trim);
                let mut text=file.text.clone();
                if let Some(package)=package {
                    if let Some(line)=text.lines().find(|line|line.trim_start().starts_with("package ")).map(str::to_string){text=text.replacen(&line,package,1);}
                }
                return Some(CodeFile{path:target.strip_prefix(dir).ok()?.to_string_lossy().replace('\\',"/"),text});
            }
        }
        if settings.source.is_some() { return Some(CodeFile{path:file.path.clone(),text:file.text.clone()}); }
        if *path=="android/app/build.gradle" && dir.join("android/app/build.gradle.kts").exists() && !dir.join(path).exists() { return None; }
        let Ok(mut source)=std::fs::read_to_string(dir.join(path)) else {
            return Some(CodeFile{path:file.path.clone(),text:file.text.clone()});
        };
        // Remove only this editor's own prior blocks, never user content.
        let settings=with_google_maps(project,path,resolve_variables(project,&settings));
        source=strip_sections(path,source);
        for block in ["root","application"] {
            let start=format!("<!-- FULLAPP FILE SETTINGS {block} -->");
            let end=format!("<!-- END FULLAPP FILE SETTINGS {block} -->");
            if let Some(a)=source.find(&start) { if let Some(b)=source[a..].find(&end) {source.replace_range(a..a+b+end.len(),"");} }
        }
        // General permission settings may have regenerated the same key.
        // Explicit per-file entries take precedence, without duplicate XML.
        if !settings.entries.is_empty() {
            if let Ok(doc)=roxmltree::Document::parse_with_options(&source,roxmltree::ParsingOptions{allow_dtd:true,..Default::default()}) {
                let mut ranges=vec![];
                for entry in settings.entries.iter().filter(|e|!sections(path).iter().any(|s|s.kind==e.kind)) {
                    // A snippet's display name is not a plist key to replace.
                    if entry.kind=="XML" {continue;}
                    if path.ends_with(".xml") {
                        let tag=match entry.kind.as_str(){"Permission"=>"uses-permission","Feature"=>"uses-feature","Metadata"=>"meta-data",_=>continue};
                        for node in doc.descendants().filter(|n|n.has_tag_name(tag)&&n.attribute(("http://schemas.android.com/apk/res/android","name"))==Some(entry.name.as_str())) {ranges.push(node.range());}
                    } else {
                        for node in doc.root_element().children().find(|n|n.has_tag_name("dict")).into_iter().flat_map(|d|d.children()).filter(|n|n.has_tag_name("key")&&n.text()==Some(entry.name.as_str())) {
                            if let Some(value)=node.next_siblings().skip(1).find(|n|n.is_element()){ranges.push(node.range().start..value.range().end);}
                        }
                    }
                }
                ranges.sort_by_key(|r|r.start);ranges.dedup();
                for range in ranges.into_iter().rev(){source.replace_range(range,"");}
            }
        }
        for (block,metadata) in [("root",false),("application",true)] {
            let entries=settings.entries.iter().filter(|e|!sections(path).iter().any(|s|s.kind==e.kind)).filter(|e|(e.kind=="Metadata")==metadata).map(entry_xml).collect::<String>();
            if entries.is_empty(){continue;}
            let anchor=if metadata {"</application>"}else if path.ends_with(".xml") {"</manifest>"}else{"</dict>"};
            if let Some(i)=source.rfind(anchor){source.insert_str(i,&format!("<!-- FULLAPP FILE SETTINGS {block} -->\n{entries}<!-- END FULLAPP FILE SETTINGS {block} -->"));}
        }
        let source=apply_sections(path,source,&settings);
        Some(CodeFile{path:file.path.clone(),text:substitute(source,path,&settings)})
    }).collect()
}

pub fn finish_export(project:&Project,dir:&std::path::Path,kept:&[String]) -> std::io::Result<()> {
    let configuration=configuration(project);
    let files:Vec<_>=export_files(project).into_iter().filter(|f|configuration.files.contains_key(&f.path)&&!kept.contains(&f.path)).collect();
    let files:Vec<_>=for_export(project,dir,&files).into_iter().filter(|f|!kept.contains(&f.path)).collect();
    validate_export(&files)?;
    for file in files {let path=dir.join(&file.path);if let Some(parent)=path.parent(){std::fs::create_dir_all(parent)?;}std::fs::write(path,file.text)?;}
    remember_platforms(dir,kept)
}

pub fn preserve_kept(dir:&std::path::Path,kept:&[String]) -> Vec<(std::path::PathBuf,Vec<u8>)> {
    FILES.iter().filter(|f|f.2!=MAIN&&kept.iter().any(|path|path==f.2)).filter_map(|f|{
        let path=dir.join(f.2);std::fs::read(&path).ok().map(|bytes|(path,bytes))
    }).collect()
}
pub fn restore_kept(files:Vec<(std::path::PathBuf,Vec<u8>)>) -> std::io::Result<()> {
    for (path,bytes) in files{std::fs::write(path,bytes)?;}Ok(())
}

pub fn validate_export(files: &[CodeFile]) -> std::io::Result<()> {
    let errors:Vec<_>=files.iter().filter(|f|FILES.iter().any(|(_,_,p)|*p==f.path)
        && (f.path.ends_with(".xml")||f.path.ends_with(".plist")||f.path.ends_with(".entitlements")))
        .flat_map(|f|xml_errors(&f.path,&f.text).into_iter().map(|e|format!("{}: {e}",f.path))).collect();
    if errors.is_empty(){Ok(())}else{Err(std::io::Error::new(std::io::ErrorKind::InvalidInput,errors.join("\n")))}
}
pub fn remember_platforms(dir:&std::path::Path,kept:&[String]) -> std::io::Result<()> {
    let path=dir.join(".fullapp/generated.json");
    let mut record:BTreeMap<String,String>=std::fs::read_to_string(&path).ok().and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
    for (_,_,relative) in FILES.iter().filter(|f|f.2!=MAIN) {
        if !kept.iter().any(|p|p==relative) {if let Ok(bytes)=std::fs::read(dir.join(relative)){record.insert((*relative).into(),crate::run::localrun::podfile_hash(&bytes));}}
    }
    if let Some(parent)=path.parent(){std::fs::create_dir_all(parent)?;}
    std::fs::write(path,serde_json::to_vec_pretty(&record)?)
}

fn heading(ui: &mut Ui, title: &str, tip: &str) -> egui::Response {
    ui.add_space(20.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).family(egui::FontFamily::Name("storyboard-bold".into())).color(FILE_TEXT).size(14.0));
        let response=ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
            ui.add_sized([32.0,32.0],egui::Button::new(RichText::new("+").size(18.0).color(FILE_TEXT))
                .fill(FILE_SURFACE).stroke(egui::Stroke::new(1.0,FILE_BORDER)).corner_radius(8)).on_hover_text(tip)
        }).inner;
        ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("file_heading",title)),response.rect));
        response
    }).inner
}
/// Original 0x25de1b0 inserts before removing the old slot. `new` is a
/// pre-removal insertion boundary, including the boundary after the last item.
fn reorder_action(names: &mut Vec<String>, old: usize, new: usize) {
    if old >= names.len() || new > names.len() { return; }
    names.insert(new, names[old].clone());
    names.remove(if old < new { old } else { old + 1 });
}

fn action_settings(ui: &mut Ui, project: &Project, names: &mut Vec<String>, initial: bool, query: &mut String, open: bool) {
    let title=if initial {"Initial actions"} else {"Final actions"};
    // orig/03-custom-code/05-initial-plus: the + reads "Add custom action".
    let add=heading(ui,title,"Add custom action");
    if add.clicked() || open { query.clear(); }
    let popup_id=egui::Popup::default_response_id(&add);
    if open { egui::Popup::open_id(ui.ctx(), popup_id); }
    // To the left of its +, tall (orig/03-custom-code/05-initial-plus).
    egui::Popup::menu(&add).align(egui::RectAlign::LEFT_START).gap(12.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_min_width(290.0);
        ui.set_max_width(290.0);
        ui.set_min_height(450.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Choose custom action").family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0).color(FILE_TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("\u{e1b2}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(FILE_MUTED)).frame(false)).on_hover_text("Close").clicked() { ui.close(); }
            });
        });
        let search=ui.add(egui::TextEdit::singleline(query).hint_text("Search custom actions...").desired_width(270.0));
        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new(("search_box_rect","Search custom actions...")),search.rect));
        let available=crate::editor::left::palette_search::action_items(
            project.custom_code.iter().filter(|f|eligible_action(project,&f.name)&&!names.contains(&f.name)),
            |file|file.name.as_str(),query);
        if available.is_empty() {
            ui.label("No matching actions");
            ui.label(RichText::new("Create one from \"+ Add\" in the top left, then \"Action\".").size(12.0).color(MUTED));
        }
        let mut visible=Vec::new();
        egui::ScrollArea::vertical().max_height(240.0).show(ui,|ui| {
            for file in available {
                let choice=ui.button(&file.name);
                if ui.clip_rect().contains(choice.rect.center()) { visible.push(file.name.clone()); }
                if choice.clicked() {names.push(file.name.clone());ui.close();break;}
            }
        });
        info_box(ui, "Only actions without arguments are listed");
        ui.label(RichText::new("Actions that take BuildContext count as having arguments.").size(12.0).color(MUTED));
        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new("file_action_picker"),(popup_id,initial,query.clone(),visible)));
    });
    if names.is_empty() {ui.label(RichText::new("No actions").color(FILE_MUTED).size(12.0));}
    let mut remove=None;let mut reorder=None;
    for (i,name) in names.iter().enumerate() {
        ui.push_id((title,i),|ui|ui.horizontal(|ui| {
            ui.label(RichText::new(name).color(if eligible_action(project,name) {TEXT}else{RED}));
            if ui.small_button("×").on_hover_text("Remove action").clicked(){remove=Some(i);}
            if ui.add_enabled(i>0,egui::Button::new("↑").small()).clicked(){reorder=Some((i,i-1));}
            if ui.add_enabled(i+1<names.len(),egui::Button::new("↓").small()).clicked(){reorder=Some((i,i+2));}
        }));
    }
    if let Some(i)=remove {names.remove(i);} if let Some((a,b))=reorder {reorder_action(names,a,b);}
    ui.add(egui::Label::new(RichText::new(if initial {"Custom actions added here run at the start of main()."}else{"Custom actions added here run at the end of main()."}).color(FILE_MUTED).size(12.0)).wrap());
}
/// The original's ⓘ notice: a framed box, the icon in the accent, the text beside it.
fn info_box(ui: &mut Ui, text: &str) {
    egui::Frame::new().fill(egui::Color32::from_rgb(28,30,40)).stroke(egui::Stroke::new(1.0,egui::Color32::from_rgb(60,55,98))).corner_radius(8).inner_margin(12).show(ui,|ui|{
        ui.horizontal_top(|ui|{
            ui.label(RichText::new(crate::render::icon_glyph("info_outline").to_string()).family(egui::FontFamily::Name("material".into())).size(16.0).color(egui::Color32::from_rgb(148,129,255)));
            ui.add(egui::Label::new(RichText::new(text).size(13.0).color(FILE_TEXT)).wrap());
        });
    });
}

/// A trash glyph button (Lucide trash-2).
fn trash(ui: &mut Ui, tip: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new("\u{e18e}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(FILE_MUTED)).frame(false)).on_hover_text(tip)
}

fn settings_ui(ui: &mut Ui, project: &Project, path: &str, settings: &mut FileSettings, state: &mut EditorState) {
    ui.label(RichText::new("File settings").family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0).color(FILE_TEXT));
    ui.add_space(8.0);
    let open_picker = state.open_picker.take();
    if path==MAIN && !settings.unlocked {
        ui.add(egui::Label::new(RichText::new("Add and organize custom actions that you want to use in your main() function.").size(12.0).color(FILE_MUTED)).wrap());
        ui.add_space(8.0);
        info_box(ui, "Only actions without arguments can be added");
        ui.add(egui::Label::new(RichText::new("Actions that take BuildContext count as having arguments.").size(12.0).color(FILE_MUTED)).wrap());
        action_settings(ui,project,&mut settings.initial_actions,true,&mut state.action_search[0],open_picker==Some(true));
        action_settings(ui,project,&mut settings.final_actions,false,&mut state.action_search[1],open_picker==Some(false));
        ui.add_space(14.0);ui.separator();
    } else if path!=MAIN {
        // Recovered per-file explanations from 0x25d7184, PP+0x14aca8..0x14ad08.
        let description=match path.rsplit('/').next().unwrap_or(path) {
            "AndroidManifest.xml"=>"Add and organize custom tags and variables that you want to use in your AndroidManifest.xml file.",
            "Info.plist"=>"Add and organize custom properties and variables that you want to use in your Info.plist file.",
            "Runner.entitlements"=>"Add and organize custom entitlements and variables that you want to use in your Runner.entitlements file.",
            "proguard-rules.pro"=>"Add and organize custom rules and variables that you want to use in your proguard-rules.pro file.",
            "build.gradle"=>"Add and organize custom dependencies and variables that you want to use in your build.gradle file.",
            "AppDelegate.swift"=>"Add and organize custom hooks and variables that you want to use in your AppDelegate.swift file.",
            "MainActivity.kt"=>"Add and organize custom variables that you want to use in your MainActivity.kt file, the entry point of your Android app.",
            "Podfile"=>"Add and organize custom variables that you want to use in your Podfile, which declares the CocoaPods dependencies of your iOS app.",
            _=>"",
        };
        ui.add(egui::Label::new(RichText::new(description).color(FILE_MUTED).size(12.0)).wrap());
        // Each section: its title with +, its entries (or the empty text) and its help
        // (orig/03-custom-code: Activity tags, Properties, Proguard rules, Dependencies...).
        for section in sections(path) {
            if heading(ui, section.title, section.dialog).clicked() {
                state.dialog = Some((path.into(), section.kind.into(), String::new(), String::new()));
            }
            let mut remove = None;
            let mut edit = None;
            let mut any = false;
            for (i, entry) in settings.entries.iter().enumerate().filter(|(_, e)| e.kind == section.kind) {
                any = true;
                ui.push_id(("entry", i), |ui| ui.horizontal(|ui| {
                    let shown = if entry.name.trim().is_empty() { entry.value.lines().next().unwrap_or("").trim().to_string() } else { entry.name.clone() };
                    ui.add(egui::Label::new(RichText::new(shown).color(FILE_TEXT).size(13.0)).truncate());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if trash(ui, "Delete").clicked() { remove = Some(i); }
                        if ui.add(egui::Button::new(RichText::new("\u{e1f9}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(FILE_MUTED)).frame(false)).on_hover_text("Edit").clicked() { edit = Some(i); }
                    });
                }));
            }
            if let Some(i) = edit { let e = &settings.entries[i]; state.dialog = Some((path.into(), format!("{}#{i}", e.kind), e.name.clone(), e.value.clone())); }
            if let Some(i) = remove { settings.entries.remove(i); }
            if !any { ui.label(RichText::new(section.empty).color(FILE_MUTED).size(12.0)); }
            ui.add(egui::Label::new(RichText::new(section.help).color(FILE_MUTED).size(12.0)).wrap());
            // The original's rhythm: 59 px from a section's help to the next title.
            ui.add_space(13.0);
        }
        // Entries saved by the earlier typed panel (Permission, Feature...) stay listed.
        let mut remove = None;
        for (i, entry) in settings.entries.iter_mut().enumerate().filter(|(_, e)| !sections(path).iter().any(|s| s.kind == e.kind)) {
            ui.push_id(("legacy", i), |ui| ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} · {}", entry.kind, entry.name)).color(FILE_MUTED).size(12.0));
                if trash(ui, "Delete").clicked() { remove = Some(i); }
            }));
        }
        if let Some(i) = remove { settings.entries.remove(i); }
        if !sections(path).is_empty() { ui.add_space(6.0); ui.separator(); }
    }
    // Variables: "+" adds a "New variable" card (trash, fold) with Name and Value ⚙ ("Unset"),
    // the value from a Constant or an Environment Value (orig/03-custom-code/09, 10).
    if heading(ui,"Variables","Add variable").clicked(){
        settings.variables.push(FileVariable{name:String::new(),ty:"String".into(),value:String::new()});
    }
    if settings.variables.is_empty(){
        ui.label(RichText::new("No variables").size(12.0).color(FILE_MUTED));
        ui.add(egui::Label::new(RichText::new("Add variables to customize your file configuration.").size(12.0).color(FILE_MUTED)).wrap());
    }
    let open_variable = state.open_variable_picker.take();
    let choices: Vec<(String, &'static str, crate::core::model::VarType)> = project.constants.iter().map(|c| (c.name.clone(), "Constant", c.ty))
        .chain(project.env_values.iter().filter(|e| !e.private).map(|e| (e.name.clone(), "Environment", e.ty))).collect();
    let mut remove=None;
    for (i,v) in settings.variables.iter_mut().enumerate(){ui.push_id(("file_variable",i),|ui|{
        let fold_id = ui.make_persistent_id("folded");
        let mut folded = ui.data(|d| d.get_temp::<bool>(fold_id)).unwrap_or(false);
        egui::Frame::new().stroke(egui::Stroke::new(1.0,FILE_BORDER)).corner_radius(8).show(ui,|ui|{
            ui.set_width(ui.available_width());
            egui::Frame::new().inner_margin(egui::Margin::symmetric(12,8)).show(ui,|ui|{
                ui.horizontal(|ui|{
                    ui.label(RichText::new(if v.name.is_empty() {"New variable"} else {v.name.as_str()}).color(FILE_TEXT).size(13.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                        let chevron = if folded {"\u{e06f}"} else {"\u{e06d}"};
                        if ui.add(egui::Button::new(RichText::new(chevron).family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(FILE_MUTED)).frame(false)).clicked() { folded = !folded; }
                        if trash(ui, "Delete variable").clicked(){remove=Some(i);}
                    });
                });
            });
            if folded { return; }
            ui.separator();
            egui::Frame::new().inner_margin(12).show(ui,|ui|{
                ui.label(RichText::new("Name").size(12.5).color(FILE_MUTED));
                ui.add_sized([ui.available_width(),30.0],egui::TextEdit::singleline(&mut v.name).id(egui::Id::new(("file_variable_name",path,i))).vertical_align(egui::Align::Center));
                ui.add_space(4.0);
                let gear = ui.horizontal(|ui|{
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.label(RichText::new("Value").size(12.5).color(FILE_MUTED));
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(20.0, 21.0), egui::Sense::click());
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "\u{e986}", egui::FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), egui::Color32::from_rgb(221, 151, 109));
                    response.on_hover_text("Set from variable")
                }).inner;
                let bound = matches!(v.ty.as_str(), "Constant" | "Environment");
                if bound {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), egui::Sense::hover());
                    ui.painter().rect_stroke(rect, 8, egui::Stroke::new(1.0, FILE_BORDER), egui::StrokeKind::Inside);
                    ui.painter().text(rect.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, format!("{} · {}", if v.ty == "Constant" {"Constants"} else {"Environment Values"}, v.value), egui::FontId::proportional(13.0), crate::studio::ACCENT_HI);
                    let x = egui::Rect::from_min_size(egui::pos2(rect.right() - 26.0, rect.top() + 4.0), egui::vec2(22.0, 22.0));
                    ui.painter().text(x.center(), egui::Align2::CENTER_CENTER, "\u{e1b2}", egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), FILE_MUTED);
                    if ui.interact(x, ui.make_persistent_id("unbind"), egui::Sense::click()).on_hover_text("Remove Variable").clicked() { v.ty = "String".into(); v.value.clear(); }
                } else {
                    ui.add_sized([ui.available_width(),30.0],egui::TextEdit::singleline(&mut v.value).id(egui::Id::new(("file_variable_value",path,i))).hint_text("Unset").vertical_align(egui::Align::Center));
                }
                // "Set Variable · Type: String" with its search and the sources (orig/03-custom-code/10).
                let popup_id = egui::Popup::default_response_id(&gear);
                if open_variable == Some(i) { egui::Popup::open_id(ui.ctx(), popup_id); }
                // To the left of the panel, beside the ⚙ (orig/03-custom-code/10-value-gear).
                egui::Popup::menu(&gear).align(egui::RectAlign::LEFT_START).gap(75.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui|{
                    ui.set_min_width(290.0);
                    ui.set_max_width(290.0);
                    ui.set_min_height(400.0);
                    let query_id = ui.make_persistent_id("variable_query");
                    let mut query: String = ui.data(|d| d.get_temp(query_id)).unwrap_or_default();
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Set Variable").family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0).color(FILE_TEXT));
                            ui.label(RichText::new("Type: String").size(12.0).color(FILE_MUTED));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            if ui.add(egui::Button::new(RichText::new("\u{e1b2}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(FILE_MUTED)).frame(false)).clicked() { ui.close(); }
                        });
                    });
                    ui.add(egui::TextEdit::singleline(&mut query).hint_text("Search variables").desired_width(276.0));
                    ui.data_mut(|d| d.insert_temp(query_id, query.clone()));
                    ui.separator();
                    ui.label(RichText::new("SOURCE").size(11.5).strong().color(FILE_MUTED));
                    let q = query.to_lowercase();
                    let shown: Vec<_> = choices.iter().filter(|(n, _, _)| n.to_lowercase().contains(&q)).collect();
                    if shown.is_empty() { ui.label(RichText::new("No variables available").size(12.5).color(FILE_TEXT)); }
                    for (name, source, ty) in shown {
                        if ui.add(egui::Button::selectable(false, RichText::new(format!("{name}  ·  {}  ·  {}", if *source == "Constant" {"Constants"} else {"Environment Values"}, ty.label()))).truncate()).clicked() {
                            v.ty = (*source).into(); v.value = name.clone(); ui.close();
                        }
                    }
                });
            });
        });
        ui.data_mut(|d| d.insert_temp(fold_id, folded));
        ui.add_space(6.0);
    });}
    if let Some(i)=remove{settings.variables.remove(i);}
}

pub(crate) fn source_highlight(source: &str) -> egui::text::LayoutJob {
    let mut job=crate::studio::dialogs::highlight_editable(source);
    for section in &mut job.sections {
        let token=&source[section.byte_range.clone()];
        section.format.color=if token.starts_with(['\'', '"']) {
            egui::Color32::from_rgb(185,134,110)
        } else if token.trim_start().starts_with("//") {
            egui::Color32::from_rgb(106,153,85)
        } else if section.format.color==egui::Color32::from_rgb(0xC6,0x92,0xF5) {
            egui::Color32::from_rgb(98,146,206)
        } else {
            egui::Color32::from_rgb(206,206,206)
        };
        section.format.font_id=egui::FontId::monospace(12.0);
        section.format.line_height=Some(18.0);
    }
    job
}

/// Apply a file draft only after the project has actually been saved. A failed
/// write must keep both the previous project configuration and the edit buffer.
fn save_draft(editor: &mut Editor, path: &str, draft: &mut Draft) -> bool {
    let previous = CONFIGURATION.raw(&editor.project).cloned();
    let previous_updated = editor.project.updated;
    let mut configuration = configuration(&editor.project);
    configuration.files.insert(path.into(), draft.settings.clone());
    store(editor.project.scope(), &configuration);
    if editor.save() {
        draft.baseline = draft.settings.clone();
        editor.toast("File settings updated");
        true
    } else {
        if let Some(previous) = previous {
            CONFIGURATION.set(editor.project.scope(), previous);
        } else {
            CONFIGURATION.clear(editor.project.scope());
        }
        editor.project.scope().updated = previous_updated;
        false
    }
}

pub fn workspace(local: &mut LocalRun, schema: &mut SchemaUi, dart_preview: &mut DartPreview, code_check: &mut Checker, editor: &mut Editor, ui: &mut Ui) {
    let Some(path)=editor.file_editor.path.clone() else{return};
    if let Some(index)=editor.project.custom_code.iter().position(|f|crate::editor::data::sources::source_path(f)==path){
        schema.code_sel=index;
        // Cloud functions keep the source editor; functions, actions and widgets the original's
        // workspace (orig/08-custom-items).
        // A code file (classes, helpers) has no definition: the source editor.
        let plain=crate::editor::data::sources::is_server(&editor.project.custom_code[index]) || editor.project.custom_code[index].category==crate::editor::data::sources::CODE_FILES;
        if plain {crate::editor::data::sources::editor(local, schema, dart_preview, editor,ui);} else {crate::editor::code::custom_editor::workspace(local, schema, code_check, editor,ui,index);}
        return;
    }
    let Some(mut draft)=editor.file_editor.drafts.remove(&path) else {close(editor);return};
    let saved=configuration(&editor.project).files.get(&path).cloned().unwrap_or_default();
    if draft.settings==draft.baseline && saved!=draft.baseline {draft.settings=saved.clone();draft.baseline=saved.clone();}
    let bounds=ui.available_rect_before_wrap();
    let right_width=340.0_f32.min(bounds.width()*0.42).max(240.0);
    let right=egui::Rect::from_min_max(egui::pos2(bounds.right()-right_width,bounds.top()),bounds.max);
    let left=if editor.file_editor.settings_hidden {bounds} else {
        egui::Rect::from_min_max(bounds.min,egui::pos2(right.left()-6.0,bounds.bottom()))
    };
    ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new("file_source_rect"),left));
    let errors=errors_for(&editor.project,&path,&draft.settings);
    let mut save=false;let mut discard=false;let mut closing=false;
    let mut reset=false;let mut open_dependencies=false;let mut vs_code=false;
    if !editor.file_editor.settings_hidden {ui.scope_builder(egui::UiBuilder::new().id_salt(("file_settings",&path)).max_rect(right),|ui|{
        ui.set_clip_rect(right);
        egui::Frame::new().fill(FILE_SURFACE).stroke(egui::Stroke::new(1.0,FILE_BORDER)).corner_radius(12).show(ui,|ui|{
            ui.spacing_mut().item_spacing.y=0.0;
            ui.set_min_height((right.height()-2.0).max(0.0));ui.set_width((right.width()-2.0).max(0.0));
            egui::Frame::new().inner_margin(egui::Margin::symmetric(12,8)).show(ui,|ui|{
                ui.horizontal(|ui|{
                // orig/03-custom-code/13..15: references, Manage Project Dependencies, Open in VS Code.
                let icon=|ui:&mut Ui,glyph:&str,on:bool,tip:&str|ui.add_sized([26.0,32.0],egui::Button::new(RichText::new(glyph).family(egui::FontFamily::Name("lucide-light".into())).size(15.0).color(if on {FILE_TEXT} else {FILE_MUTED})).frame(on).fill(egui::Color32::from_rgb(40,44,50))).on_hover_text(tip);
                if icon(ui,"\u{e0cb}",editor.file_editor.references,"Turn on references to custom code in your project.\n\nThis will highlight any functions, widgets or actions that are not used in your project, and show you where they are used if they are.\n\nTurning this on may increase loading time of the custom code editor.").clicked(){editor.file_editor.references=!editor.file_editor.references;}
                if icon(ui,"\u{e129}",false,"Manage Project Dependencies").clicked(){open_dependencies=true;}
                // The VS Code mark (not in Lucide), drawn as the capture shows it.
                let (rect,vs)=ui.allocate_exact_size(egui::vec2(26.0,32.0),egui::Sense::click());
                let c=rect.center();let stroke=egui::Stroke::new(1.6,if vs.hovered(){FILE_TEXT}else{FILE_MUTED});
                for (a,b) in [((5.0,-7.0),(5.0,7.0)),((5.0,-7.0),(-4.0,1.5)),((5.0,7.0),(-4.0,-1.5)),((-6.5,-3.5),(-4.0,-1.5)),((-6.5,3.5),(-4.0,1.5))] {
                    ui.painter().line_segment([c+egui::vec2(a.0,a.1),c+egui::vec2(b.0,b.1)],stroke);
                }
                if vs.on_hover_text("Open in VS Code").clicked(){vs_code=true;}
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    // The supplied main.dart capture shows Save inactive for
                    // an unchanged file. Keep it available after a failed write.
                    // Active as soon as something changed (the original's capture); a Save with
                    // problems lists them instead of saving.
                    let enabled=saved!=draft.settings;
                    let button=ui.add_enabled(enabled,egui::Button::new("Save").fill(ACCENT).min_size(egui::vec2(62.0,32.0)));
                    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("file_save_enabled"),enabled));
                    if button.clicked(){save=true;if !errors.is_empty(){editor.file_editor.save_attempted=Some(path.clone());}}
                    button.on_hover_text(if saved==draft.settings {"Saved"}else{"Unsaved changes"});
                    // Cancel while there are changes: asks to discard them (orig/03-custom-code/28).
                    if saved!=draft.settings && ui.add(egui::Button::new("Cancel").min_size(egui::vec2(62.0,32.0)).stroke(egui::Stroke::new(1.0,FILE_BORDER))).clicked(){editor.file_editor.discard_prompt=true;}
                });
                });
            });
            ui.separator();
            egui::Frame::new().inner_margin(12).show(ui,|ui|{
                ui.spacing_mut().item_spacing.y=6.0;
                ui.set_width((right.width()-26.0).max(0.0));
                ui.style_mut().wrap_mode=Some(egui::TextWrapMode::Wrap);
                egui::ScrollArea::vertical().id_salt("settings_scroll").auto_shrink([false,false]).max_height(ui.available_height().max(100.0)).show(ui,|ui|{
                    settings_ui(ui,&editor.project,&path,&mut draft.settings,&mut editor.file_editor);
                    if editor.file_editor.save_attempted.as_deref()==Some(path.as_str()) {for error in &errors {ui.colored_label(RED,RichText::new(error).size(12.0));}}
                });
            });
        });
    });}
    ui.scope_builder(egui::UiBuilder::new().id_salt(("project_source",&path)).max_rect(left),|ui|{
        ui.set_clip_rect(left);
        egui::Frame::new().fill(FILE_SURFACE).stroke(egui::Stroke::new(1.0,FILE_BORDER)).corner_radius(12).show(ui,|ui|{
            ui.spacing_mut().item_spacing.y=0.0;
            ui.set_min_height((left.height()-2.0).max(0.0));ui.set_width((left.width()-2.0).max(0.0));
            let toolbar=egui::Frame::new().inner_margin(egui::Margin::symmetric(12,8)).show(ui,|ui|{
                ui.horizontal(|ui|{
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    let lock=RichText::new(crate::render::icon_glyph(if draft.settings.unlocked {"lock_open_outlined"}else{"lock_outline"}).to_string()).family(egui::FontFamily::Name("material".into())).size(16.0).color(FILE_MUTED);
                    let button=ui.add_sized([24.0,32.0],egui::Button::new(lock).frame(false)).on_hover_text(if draft.settings.unlocked {"Lock file"}else{"Unlock editing"});
                    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("file_toolbar","Lock")),button.rect));
                    if button.clicked(){editor.file_editor.lock_confirmation=Some(path.clone());}
                    let label=if editor.file_editor.settings_hidden {"Show Settings"} else {"Hide Settings"};
                    let glyph=if editor.file_editor.settings_hidden {'\u{e0ba}'} else {'\u{e0bb}'};
                    let button=ui.add_sized([24.0,32.0],egui::Button::new(RichText::new(glyph.to_string())
                        .family(egui::FontFamily::Name("lucide-light".into())).size(16.0).color(FILE_MUTED)).frame(false))
                        .on_hover_text(label);
                    button.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,label));
                    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("file_toolbar","Settings")),button.rect));
                    if button.clicked(){editor.file_editor.settings_hidden=!editor.file_editor.settings_hidden;}
                });
                });
            });
            ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("file_source_toolbar"),toolbar.response.rect));
            // Keep the context-menu hit area clear of the lock button.
            let menu_rect=egui::Rect::from_min_max(toolbar.response.rect.min,
                egui::pos2((toolbar.response.rect.right()-88.0).max(toolbar.response.rect.left()),toolbar.response.rect.bottom()));
            ui.interact(menu_rect,ui.id().with("source_commands"),egui::Sense::click()).context_menu(|ui|{
                if ui.button("Copy").clicked(){ui.ctx().copy_text(render(&editor.project,&path,&draft.settings));ui.close();}
                if ui.button("Discard changes").clicked(){discard=true;ui.close();}
                if ui.button("Reset file settings").clicked(){reset=true;ui.close();}
                if ui.button("Close file").clicked(){closing=true;ui.close();}
            });
            ui.separator();
            if draft.settings.unlocked {ui.label(RichText::new(if path==MAIN {"Edit main(). Imports and app classes are generated separately."}else{"Edit the source template. File entries and variables are applied on export."}).size(11.0).color(MUTED));}
            let mut source=if draft.settings.unlocked {editable_source(&editor.project,&path,&draft.settings)}else{render(&editor.project,&path,&draft.settings)};
            egui::Frame::new().inner_margin(egui::Margin::symmetric(30,0)).show(ui,|ui|{
            egui::ScrollArea::both().id_salt("source_scroll").auto_shrink([false,false]).max_height(ui.available_height().max(100.0)).show(ui,|ui|{
                ui.horizontal_top(|ui|{
                    let numbers=(1..=source.lines().count().max(1)).map(|n|n.to_string()).collect::<Vec<_>>().join("\n");
                    let mut number_job=egui::text::LayoutJob::simple(numbers,egui::FontId::monospace(12.0),FILE_MUTED,f32::INFINITY);
                    number_job.sections[0].format.line_height=Some(18.0);
                    ui.label(number_job);
                    ui.add_space(6.0);
                    if draft.settings.unlocked {
                        let mut layouter=|ui:&egui::Ui,text:&dyn egui::TextBuffer,_width:f32|ui.fonts_mut(|fonts|fonts.layout_job(source_highlight(text.as_str())));
                        if ui.add(egui::TextEdit::multiline(&mut source).id(egui::Id::new(("file_source",&path))).code_editor().font(egui::FontId::monospace(13.0)).layouter(&mut layouter).desired_width((left.width()-65.0).max(240.0)).desired_rows(35)).changed(){draft.settings.source=Some(source);}
                    } else {ui.add(egui::Label::new(source_highlight(&source)).extend());}
                });
            });
            });
        });
    });
    if editor.file_editor.lock_confirmation.as_deref()==Some(path.as_str()) {
        let locking=draft.settings.unlocked;
        let filename=path.rsplit('/').next().unwrap_or(&path);
        let verb=if locking {"Lock"}else{"Unlock"};
        egui::Modal::new(egui::Id::new("file_lock_confirmation")).show(ui.ctx(),|ui|{
            ui.set_max_width(420.0);
            ui.heading(format!("{verb} {filename}?"));
            // Original confirmation messages, 0x25b7ec4 / PP+0x179fb8..0x179ff8.
            ui.add(egui::Label::new(if locking {
                format!("This will overwrite {filename} to the version generated by FullApp.")
            }else{
                format!("You will have to fully manage {filename} yourself, which could diverge when adding new integrations.")
            }).wrap());
            ui.horizontal(|ui|{
                if ui.button("Cancel").clicked(){editor.file_editor.lock_confirmation=None;}
                if ui.button(verb).clicked(){
                    toggle_lock(&editor.project,&path,&mut draft.settings);
                    editor.file_editor.lock_confirmation=None;
                    save=true;
                }
            });
        });
    }
    // "Add activity tag" / "Add property"...: Property name, the snippet with its example, Cancel / Save
    // (orig/03-custom-code/21..50).
    if let Some((dialog_path,kind,mut name,mut body))=editor.file_editor.dialog.clone().filter(|d|d.0==path) {
        let (base,index)=match kind.split_once('#') {Some((k,i))=>(k.to_string(),i.parse::<usize>().ok()),None=>(kind.clone(),None)};
        if let Some(section)=sections(&path).iter().find(|s|s.kind==base) {
            let mut keep=true;let mut add=false;
            egui::Modal::new(egui::Id::new(("file_entry_dialog",&path))).backdrop_color(egui::Color32::from_black_alpha(150)).frame(egui::Frame::popup(&ui.ctx().style()).fill(FILE_SURFACE).corner_radius(14).inner_margin(28)).show(ui.ctx(),|ui|{
                ui.set_width(560.0);
                ui.horizontal(|ui|{
                    ui.label(RichText::new(section.dialog).family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0).color(FILE_TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                        if ui.add(egui::Button::new(RichText::new("\u{e1b2}").family(egui::FontFamily::Name("lucide-light".into())).size(16.0).color(FILE_MUTED)).frame(false)).clicked(){keep=false;}
                    });
                });
                ui.add_space(14.0);
                ui.add_sized([560.0,32.0],egui::TextEdit::singleline(&mut name).hint_text("Property name (added as a comment in the file)").vertical_align(egui::Align::Center));
                ui.add_space(14.0);
                egui::Frame::new().fill(egui::Color32::from_rgb(18,20,23)).stroke(egui::Stroke::new(1.0,FILE_BORDER)).corner_radius(8).show(ui,|ui|{
                    ui.horizontal_top(|ui|{
                        let lines=body.lines().count().max(section.example.lines().count()).max(6);
                        egui::Frame::new().fill(egui::Color32::from_rgb(30,33,38)).inner_margin(egui::Margin{left:12,right:12,top:10,bottom:10}).show(ui,|ui|{
                            let numbers=(1..=lines).map(|n|n.to_string()).collect::<Vec<_>>().join("\n");
                            let mut job=egui::text::LayoutJob::simple(numbers,egui::FontId::monospace(12.5),FILE_TEXT,f32::INFINITY);
                            job.sections[0].format.line_height=Some(21.0);
                            ui.label(job);
                        });
                        ui.add(egui::TextEdit::multiline(&mut body).hint_text(RichText::new(section.example).monospace().color(egui::Color32::from_rgb(80,86,94))).font(egui::FontId::monospace(13.0)).frame(false).desired_rows(lines.max(6)).desired_width(480.0).margin(egui::Margin::symmetric(8,10)));
                    });
                });
                ui.add_space(18.0);
                ui.horizontal(|ui|{
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                        if ui.add_enabled(!body.trim().is_empty(),egui::Button::new(RichText::new("Save").color(egui::Color32::WHITE)).fill(ACCENT).min_size(egui::vec2(62.0,34.0))).clicked(){add=true;}
                        if ui.add(egui::Button::new("Cancel").min_size(egui::vec2(72.0,34.0)).stroke(egui::Stroke::new(1.0,FILE_BORDER))).clicked(){keep=false;}
                    });
                });
            });
            if add {
                let entry=FileEntry{kind:base.clone(),name:name.trim().to_string(),value:body.trim_end().to_string()};
                match index.filter(|i|*i<draft.settings.entries.len()) {Some(i)=>draft.settings.entries[i]=entry,None=>draft.settings.entries.push(entry)}
                editor.file_editor.dialog=None;
            } else if keep { editor.file_editor.dialog=Some((dialog_path,kind,name,body)); } else { editor.file_editor.dialog=None; }
        } else { editor.file_editor.dialog=None; }
    }
    // "Discard current changes to custom code?" Cancel / Yes (orig/03-custom-code/19, 28).
    if editor.file_editor.discard_prompt {
        egui::Modal::new(egui::Id::new("file_discard_prompt")).frame(egui::Frame::popup(&ui.ctx().style()).fill(FILE_SURFACE).corner_radius(12).inner_margin(20)).show(ui.ctx(),|ui|{
            ui.set_width(330.0);
            ui.label(RichText::new("Discard current changes to custom code?").family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0).color(FILE_TEXT));
            ui.add_space(16.0);
            ui.horizontal(|ui|{
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if ui.add(egui::Button::new(RichText::new("Yes").color(egui::Color32::WHITE)).fill(ACCENT).min_size(egui::vec2(48.0,30.0))).clicked(){discard=true;editor.file_editor.discard_prompt=false;}
                    if ui.add(egui::Button::new("Cancel").min_size(egui::vec2(62.0,30.0)).stroke(egui::Stroke::new(1.0,FILE_BORDER))).clicked(){editor.file_editor.discard_prompt=false;}
                });
            });
        });
    }
    if open_dependencies { editor.toast("Project dependencies are in Settings › Project Dependencies."); }
    if vs_code { editor.toast("Open in VS Code needs FlutterFlow's VS Code extension, which isn't part of this app."); }
    if reset {draft.settings=FileSettings::default();}
    if discard {draft.settings=saved.clone();draft.baseline=saved;}
    if save && errors_for(&editor.project,&path,&draft.settings).is_empty() {
        if save_draft(editor,&path,&mut draft) { editor.file_editor.save_attempted=None; }
    }
    editor.file_editor.drafts.insert(path,draft);
    if closing {close(editor);}
    ui.allocate_rect(bounds,egui::Sense::hover());
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Project {
        let mut p=Project::blank("File settings");
        let mut action=crate::editor::code::custom::new_file(&p,"Actions");
        action.include_context=false;action.return_type="void".into();action.source.clear();crate::editor::code::custom::update_signature(&mut action);
        p.custom_code.push(action);p
    }
    #[test]
    fn failed_file_save_keeps_the_previous_configuration_and_retryable_draft() {
        let dir=crate::repo::root().join("target/test-scratch/file-save-failure");
        std::fs::create_dir_all(&dir).unwrap();
        let blocker=dir.join("not-a-directory");
        std::fs::write(&blocker,b"block parent creation").unwrap();
        for existing in [false,true] {
            let ctx=egui::Context::default();
            let mut app=FlowApp::for_test_sample(&ctx);
            app.project.open(fixture());
            if existing {
                let mut configuration=configuration(&app.project);
                configuration.folders.push(Folder{name:"Saved folder".into(),..Default::default()});
                configuration.files.insert(MAIN.into(),FileSettings {variables:vec![FileVariable{name:"savedLabel".into(),ty:"String".into(),value:"Before".into()}],..Default::default()});
                store(app.project.setup(),&configuration);
            }
            let before=app.project.clone();
            let baseline=configuration(&app.project).files.remove(MAIN).unwrap_or_default();
            let mut draft=Draft{settings:baseline.clone(),baseline:baseline.clone()};
            draft.settings.variables.push(FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"Keep this edit".into()});
            let edit=draft.settings.clone();
            app.no_save=false;
            app.path=Some(blocker.join("project.json"));
            assert!(!save_draft(&mut app,MAIN,&mut draft));
            assert_eq!(app.project,before);
            assert_eq!(draft.settings,edit);
            assert_eq!(draft.baseline,baseline);
            assert!(app.toasts.iter().any(|(message,_)|message.starts_with("Could not save project:")));
            assert!(!app.toasts.iter().any(|(message,_)|message=="File settings updated"));

            let path=dir.join(format!("retry-{existing}.json"));
            app.path=Some(path.clone());
            assert!(save_draft(&mut app,MAIN,&mut draft));
            let loaded=crate::core::model::project_from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
            assert_eq!(configuration(&loaded).files[MAIN],edit);
            assert_eq!(draft.baseline,edit);
            assert_eq!(configuration(&loaded).folders,configuration(&before).folders);
            assert_eq!(app.toasts.last().unwrap().0,"File settings updated");
        }
    }
    #[test]
    fn unlocked_main_replaces_only_startup_section_and_survives_reload() {
        let mut project=fixture();
        let mut settings=FileSettings {
            initial_actions:vec![project.custom_code[0].name.clone()],
            variables:vec![FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"Custom launch".into()}],
            ..Default::default()
        };
        toggle_lock(&project,MAIN,&mut settings);
        let snapshot=settings.source.as_deref().unwrap();
        assert!(snapshot.starts_with("void main() async {\n"));
        assert_eq!(snapshot.matches("await startup_actions.").count(),1);
        assert!(!snapshot.contains("class MyApp"));
        let custom="Future<void> main() async {\n  WidgetsFlutterBinding.ensureInitialized();\n  debugPrint(launchLabel);\n  runApp(MyApp());\n}\n";
        settings.source=Some(custom.into());
        let mut configuration=configuration(&project);
        configuration.files.insert(MAIN.into(),settings.clone());
        store(&mut project,&configuration);
        let loaded:Project=serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        let loaded_settings=super::configuration(&loaded).files.remove(MAIN).unwrap();
        assert_eq!(loaded_settings,settings);
        let code=crate::export::codegen::main_file(&loaded).text;
        assert!(code.contains(custom));
        assert!(code.contains("const String launchLabel = 'Custom launch';"));
        assert!(code.contains("import 'package:flutter/material.dart';"));
        assert!(code.contains("class MyApp extends StatelessWidget"));
        assert_eq!(code.matches("main() async {").count(),1);
        assert!(!code.contains("await startup_actions."));
        assert!(errors_for(&loaded,MAIN,&loaded_settings).is_empty());
        for source in [Some(" \n\t".into()),None] {
            let blank=FileSettings{source,..loaded_settings.clone()};
            assert!(render(&loaded,MAIN,&blank).contains("await startup_actions."));
        }
        let mut relocked=loaded_settings;
        toggle_lock(&loaded,MAIN,&mut relocked);
        assert!(!relocked.unlocked);
        assert_eq!(relocked.source,None);
        let code=render(&loaded,MAIN,&relocked);
        assert!(code.contains("await startup_actions."));
        assert!(!code.contains("debugPrint(launchLabel)"));
    }
    #[test]
    fn legacy_source_migrates_to_unlocked_without_losing_platform_entries() {
        let mut project=fixture();
        let path="ios/Runner/Info.plist";
        let mut config=serde_json::json!({"files":{path:{"source":template(&project,path),"entries":[{"kind":"String","name":"CustomLabel","value":"Kept"}]}}});
        CONFIGURATION.set(&mut project,config.to_string());
        let migrated=configuration(&project);
        let settings=&migrated.files[path];
        assert!(settings.unlocked);
        assert_eq!(render(&project,path,settings).matches("<key>CustomLabel</key>").count(),1);
        config["files"][path]["unlocked"]=false.into();
        CONFIGURATION.set(&mut project,config.to_string());
        assert!(!configuration(&project).files[path].unlocked);
        let mut edited=settings.clone();
        toggle_lock(&project,path,&mut edited);
        assert_eq!(edited.source,None);
        assert_eq!(render(&project,path,&edited).matches("<key>CustomLabel</key>").count(),1);
    }
    #[test]
    fn startup_hooks_are_argument_free_ordered_and_exported_once() {
        let mut p=fixture();let name=p.custom_code[0].name.clone();
        let mut c=configuration(&p);
        c.files.insert(MAIN.into(),FileSettings{initial_actions:vec![name.clone()],final_actions:vec![name.clone()],variables:vec![FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"Bob's app".into()}],..Default::default()});
        store(&mut p,&c);
        assert!(project_errors(&p).is_empty());
        let code=crate::export::codegen::main_file(&p).text;
        assert_eq!(code.matches("await startup_actions.").count(),2);
        assert!(code.find("WidgetsFlutterBinding.ensureInitialized();").unwrap()<code.find("await startup_actions.").unwrap());
        assert!(code.rfind("await startup_actions.").unwrap()<code.find("runApp(").unwrap());
        assert!(code.contains("const String launchLabel = 'Bob\\'s app';"));
        crate::editor::code::custom::rename_references(&mut p,"Actions",&name,"renamedAction");
        p.custom_code[0].name="renamedAction".into();crate::editor::code::custom::update_signature(&mut p.custom_code[0]);
        assert!(uses_action(&p,"renamedAction"));assert!(project_errors(&p).is_empty());
        p.custom_code[0].include_context=true;
        assert!(!project_errors(&p).is_empty());
        p.custom_code[0].include_context=false;p.custom_code[0].parameters.push(crate::editor::code::custom::Parameter{name:"argument".into(),..Default::default()});
        assert!(!project_errors(&p).is_empty());
    }
    #[test]
    fn history_rebases_startup_drafts_when_renaming_keeps_the_same_dart_path() {
        let mut before=fixture();
        let old=before.custom_code[0].name.clone();
        let new=format!("{}{}",old[..1].to_ascii_uppercase(),&old[1..]);
        let baseline=FileSettings{initial_actions:vec![old.clone()],..Default::default()};
        let settings=FileSettings{final_actions:vec![old.clone()],
            variables:vec![FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"Keep this edit".into()}],
            ..baseline.clone()};
        let mut config=configuration(&before);config.files.insert(MAIN.into(),baseline.clone());store(&mut before,&config);
        let mut after=before.clone();
        after.custom_code[0].name=new.clone();
        after.custom_code[0].source=crate::editor::data::sources::rename_identifier(&after.custom_code[0].source,&old,&new);
        crate::editor::code::custom::rename_references(&mut after,"Actions",&old,&new);
        assert_eq!(crate::editor::data::sources::source_path(&before.custom_code[0]),crate::editor::data::sources::source_path(&after.custom_code[0]));
        let mut state=EditorState::default();state.drafts.insert(MAIN.into(),Draft{settings:settings.clone(),baseline:baseline.clone()});
        reconcile_source_history(&mut state,&before,&after);
        let draft=&state.drafts[MAIN];
        assert_eq!(draft.settings.initial_actions,vec![new.clone()]);
        assert_eq!(draft.settings.final_actions,vec![new.clone()]);
        assert_eq!(draft.baseline.initial_actions,vec![new]);
        assert_eq!(draft.settings.variables,settings.variables);
        assert!(errors_for(&after,MAIN,&draft.settings).is_empty());
        assert_ne!(draft.settings,draft.baseline);
        reconcile_source_history(&mut state,&after,&before);
        assert_eq!(state.drafts[MAIN].settings,settings);
        assert_eq!(state.drafts[MAIN].baseline,baseline);
    }
    #[test]
    fn recorded_source_renames_rebase_grouped_body_and_description_edits() {
        let before=fixture();let old=before.custom_code[0].name.clone();let new="renamedStartup";
        let mut after=before.clone();after.custom_code[0].name=new.into();
        after.custom_code[0].source=crate::editor::data::sources::rename_identifier(&after.custom_code[0].source,&old,new)
            .replace("// Add your code here.","debugPrint('Changed body');");
        after.custom_code[0].description="Changed in the same history transaction".into();
        let mut state=EditorState::default();
        state.drafts.insert(MAIN.into(),Draft{settings:FileSettings{initial_actions:vec![old.clone()],..Default::default()},baseline:Default::default()});
        rename_editor_references(&mut state,"Actions",&old,"intermediateStartup");
        rename_editor_references(&mut state,"Actions","intermediateStartup",new);
        reconcile_source_history(&mut state,&after,&before);
        assert_eq!(state.drafts[MAIN].settings.initial_actions,vec![old.clone()]);
        reconcile_source_history(&mut state,&before,&after);
        assert_eq!(state.drafts[MAIN].settings.initial_actions,vec![new.to_string()]);
        assert!(errors_for(&after,MAIN,&state.drafts[MAIN].settings).is_empty());
        // Without an observed rename event, unrelated replacements are never
        // treated as a rename just because a source occupies the same slot.
        state.source_renames.clear();
        reconcile_source_history(&mut state,&after,&before);
        assert_eq!(state.drafts[MAIN].settings.initial_actions,vec![new.to_string()]);
    }
    #[test]
    fn action_reordering_uses_original_insertion_boundaries() {
        for (old,new,expected) in [
            (0,4,["b","c","d","a"]),
            (3,0,["d","a","b","c"]),
            (1,3,["a","c","b","d"]),
            (2,1,["a","c","b","d"]),
            (1,1,["a","b","c","d"]),
            (1,2,["a","b","c","d"]),
        ] {
            let mut names=["a","b","c","d"].map(str::to_string).to_vec();
            reorder_action(&mut names,old,new);
            assert_eq!(names,expected,"old={old} new={new}");
        }
    }
    #[test]
    fn file_variables_use_original_camel_case_then_shared_name_rules() {
        let reference:serde_json::Value=serde_json::from_str(include_str!("../../../../../evidence/file-explorer-deep20261111/reference-vectors.json")).unwrap();
        for row in reference["names"].as_array().unwrap() {
            let name=row["name"].as_str().unwrap();
            assert_eq!(variable_camel_case(name),row["camel"].as_str().unwrap(),"{name:?}");
        }
        for name in ["launchLabel","apiURL","aBC","variable1"] {assert_eq!(variable_name_error(name),None,"{name}");}
        assert_eq!(variable_name_error("launch_label"),Some("Variable name must be camelCase"));
        assert_eq!(variable_name_error("LaunchLabel"),Some("Variable name must be camelCase"));
        assert_eq!(variable_name_error("a"),Some("Name must be at least 2 characters long."));
        assert!(variable_name_error("class").is_some());
        let p=fixture();
        let mut settings=FileSettings{variables:vec![FileVariable{name:"launch_label".into(),ty:"String".into(),value:"Launch".into()}],..Default::default()};
        assert!(errors_for(&p,MAIN,&settings).iter().any(|e|e=="Variable name must be camelCase"));
        settings.variables[0].name="launchLabel".into();assert!(errors_for(&p,MAIN,&settings).is_empty());
        settings.variables.push(settings.variables[0].clone());assert!(!errors_for(&p,MAIN,&settings).is_empty());
    }
    #[test]
    fn placeholders_follow_original_nonempty_regex_and_keep_xml_escaping() {
        let reference:serde_json::Value=serde_json::from_str(include_str!("../../../../../evidence/file-explorer-deep20261111/reference-vectors.json")).unwrap();
        for row in reference["snippets"].as_array().unwrap() {
            let source=row["source"].as_str().unwrap();
            let names:Vec<_>=snippet_variables(source).into_iter().map(|(_,name)|name).collect();
            let expected:Vec<_>=row["matches"].as_array().unwrap().iter().map(|v|v.as_str().unwrap()).collect();
            assert_eq!(names,expected,"{source:?}");
        }
        let p=fixture();let path="ios/Runner/Info.plist";
        let mut settings=FileSettings{entries:vec![FileEntry{kind:"String".into(),name:"LaunchMessage".into(),value:"Literal {{}} and {{".into()}],..Default::default()};
        assert!(errors_for(&p,path,&settings).is_empty());
        settings.entries[0].value="{{launchLabel}}".into();assert!(!errors_for(&p,path,&settings).is_empty());
        settings.variables.push(FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"A & <B>".into()});
        assert!(errors_for(&p,path,&settings).is_empty());
        assert!(render(&p,path,&settings).contains("A &amp; &lt;B&gt;"));
    }
    #[test]
    fn xml_hooks_validate_fragments_and_export_siblings_without_deleting_named_keys() {
        assert_eq!(xml_body_error(""),Some("XML body cannot be empty".into()));
        assert_eq!(xml_body_error("   "),None);
        assert_eq!(xml_body_error("<key>Enabled</key><true/>"),None);
        assert!(xml_body_error("<key>Broken</dict>").unwrap().starts_with("Invalid XML body: "));
        assert_eq!(xml_body_error("<uses-permission android:name=\"android.permission.CAMERA\"/>"),None);
        let mut p=fixture();let path="ios/Runner/Info.plist";
        let settings=FileSettings{entries:vec![FileEntry{kind:"XML".into(),name:"CFBundleName".into(),value:"<key>CustomEnabled</key><true/>\n<key>CustomLabel</key><string>Hello</string>".into()}],..Default::default()};
        assert!(errors_for(&p,path,&settings).is_empty());
        let mut c=configuration(&p);c.files.insert(path.into(),settings);store(&mut p,&c);
        let dir=crate::repo::root().join("target/test-scratch/file-explorer-xml-hook");
        let _=std::fs::remove_dir_all(&dir);std::fs::create_dir_all(dir.join("ios/Runner")).unwrap();
        std::fs::write(dir.join(path),template(&p,path)).unwrap();
        for _ in 0..2 {
            crate::export::codegen::export(&p,&dir).unwrap();
            let text=std::fs::read_to_string(dir.join(path)).unwrap();
            assert_eq!(text.matches("<key>CFBundleName</key>").count(),1);
            assert_eq!(text.matches("<key>CustomEnabled</key>").count(),1);
            assert_eq!(text.matches("<key>CustomLabel</key>").count(),1);
            assert!(xml_errors(path,&text).is_empty());
        }
    }
    #[test]
    fn all_reference_files_exist_and_bad_xml_or_duplicate_keys_cannot_save() {
        let p=fixture();assert_eq!(export_files(&p).len(),9); // the 8 reference files and res/values/strings.xml
        for (_,_,path) in FILES {assert!(errors_for(&p,path,&FileSettings::default()).is_empty(),"{path}");}
        let path="ios/Runner/Info.plist";
        let mut cfg=FileSettings{entries:vec![FileEntry{kind:"String".into(),name:"NSCameraUsageDescription".into(),value:"Scan & attach <photos>".into()}],..Default::default()};
        assert!(errors_for(&p,path,&cfg).is_empty());assert!(render(&p,path,&cfg).contains("Scan &amp; attach &lt;photos&gt;"));
        cfg.entries[0].name="CFBundleName".into();assert!(!errors_for(&p,path,&cfg).is_empty());
        cfg.entries.clear();cfg.source=Some("<plist><dict><key>bad</dict>".into());assert!(!errors_for(&p,path,&cfg).is_empty());
        cfg.source=None;cfg.variables=vec![FileVariable{name:"two words".into(),ty:"Integer".into(),value:"1x".into()}];assert!(!errors_for(&p,path,&cfg).is_empty());
    }
    #[test]
    fn settings_roundtrip_export_and_preserve_scaffold_and_manual_changes() {
        let mut p=fixture();let path="ios/Runner/Info.plist";
        let mut c=configuration(&p);c.files.insert(path.into(),FileSettings{entries:vec![FileEntry{kind:"String".into(),name:"NSCameraUsageDescription".into(),value:"Take a photo".into()}],..Default::default()});store(&mut p,&c);
        p=serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();assert_eq!(configuration(&p),c);
        let dir=crate::repo::root().join("target/test-scratch/file-explorer-export");let _=std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ios/Runner")).unwrap();
        let source=template(&p,path).replace("<dict>","<dict>\n<!-- Existing scaffold retained -->");std::fs::write(dir.join(path),source).unwrap();
        crate::export::codegen::export(&p,&dir).unwrap();let first=std::fs::read_to_string(dir.join(path)).unwrap();
        assert!(first.contains("Existing scaffold retained"));assert!(first.contains("NSCameraUsageDescription"));
        crate::export::codegen::export(&p,&dir).unwrap();assert_eq!(std::fs::read_to_string(dir.join(path)).unwrap(),first);
        let manual=format!("{first}\n<!-- User edit -->\n");std::fs::write(dir.join(path),&manual).unwrap();
        c.files.get_mut(path).unwrap().entries[0].value="Updated photo message".into();store(&mut p,&c);
        let (_,kept)=crate::export::codegen::export_report(&p,&dir).unwrap();assert!(kept.iter().any(|f|f==path));assert_eq!(std::fs::read_to_string(dir.join(path)).unwrap(),manual);
    }
    #[test]
    fn activity_edits_target_the_existing_android_package_and_keep_external_edits() {
        let mut p=fixture();let path=FILES.iter().find(|f|f.1=="MainActivity.kt").unwrap().2;
        let dir=crate::repo::root().join("target/test-scratch/file-activity-export");let _=std::fs::remove_dir_all(&dir);
        let actual="android/app/src/main/kotlin/com/acme/client/MainActivity.kt";
        std::fs::create_dir_all(dir.join(actual).parent().unwrap()).unwrap();
        std::fs::write(dir.join(actual),"package com.acme.client\nimport io.flutter.embedding.android.FlutterActivity\nclass MainActivity : FlutterActivity()\n").unwrap();
        let manifest=template(&p,FILES[1].2).replace(&crate::core::model::bundle_id(&p),"com.acme.client");std::fs::write(dir.join(FILES[1].2),manifest).unwrap();
        crate::export::codegen::export(&p,&dir).unwrap();assert!(!dir.join(path).exists());
        let mut c=configuration(&p);c.files.insert(path.into(),FileSettings{source:Some(format!("{}\n// Activity edit\n",template(&p,path))),..Default::default()});store(&mut p,&c);
        crate::export::codegen::export(&p,&dir).unwrap();let exported=std::fs::read_to_string(dir.join(actual)).unwrap();
        assert!(exported.starts_with("package com.acme.client\n"));assert!(exported.contains("// Activity edit"));assert!(!dir.join(path).exists());
        let manual=format!("{exported}\n// External activity edit\n");std::fs::write(dir.join(actual),&manual).unwrap();
        c.files.get_mut(path).unwrap().source=Some(format!("{}\n// New builder edit\n",template(&p,path)));store(&mut p,&c);
        let (_,kept)=crate::export::codegen::export_report(&p,&dir).unwrap();assert!(kept.iter().any(|p|p==actual));assert_eq!(std::fs::read_to_string(dir.join(actual)).unwrap(),manual);
    }
}
