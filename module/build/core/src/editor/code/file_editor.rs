//! File Explorer's persistent file settings and the inline source workspace.
//! Original file-variable rules: 0x192fb00 -> 0x1644ec / 0xbb8cf0.
//! Placeholder recognition: 0x1931010. XML hook validation: 0x1930738.
//! Full-file structure checks remain local export safeguards; see MECHANICS.md.
use crate::{export::codegen::CodeFile, core::model::Project};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use crate::core::project_setting::{self as setting, file_explorer::CONFIGURATION};

// Sampled from the supplied File Explorer capture (picture-4.png).
pub const FILE_SURFACE: ecolor::Color32 = ecolor::Color32::from_rgb(22, 24, 27);
pub const FILE_BORDER: ecolor::Color32 = ecolor::Color32::from_rgb(47, 52, 58);
pub const FILE_TEXT: ecolor::Color32 = ecolor::Color32::from_rgb(243, 245, 247);
pub const FILE_MUTED: ecolor::Color32 = ecolor::Color32::from_rgb(156, 170, 181);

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
pub fn comment(path: &str, text: &str) -> String {
    if path.ends_with(".xml") || path.ends_with(".plist") || path.ends_with(".entitlements") { format!("<!-- {text} -->") }
    else if path.ends_with(".pro") || path.ends_with("Podfile") { format!("# {text}") } else { format!("// {text}") }
}

/// Inserts every entry of the file's sections where the original puts it (inside <activity>,
/// on <application>, inside <application>, in the top <dict>, the Gradle blocks, the Swift
/// imports and didFinishLaunching), each section between replaceable markers.
pub fn apply_sections(path: &str, mut source: String, settings: &FileSettings) -> String {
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
pub fn strip_sections(path: &str, mut source: String) -> String {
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
pub fn with_google_maps(project: &Project, path: &str, mut settings: FileSettings) -> FileSettings {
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
pub fn resolve_variables(project: &Project, settings: &FileSettings) -> FileSettings {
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
pub fn eligible_action(project: &Project, name: &str) -> bool {
    project.custom_code.iter().any(|f| f.name == name && f.category == "Actions"
        && !f.include_context && f.parameters.is_empty()
        && crate::editor::data::sources::source_error(f, &project.custom_code).is_none())
}
pub fn uses_action(project: &Project, name: &str) -> bool {
    configuration(project).files.get(MAIN).is_some_and(|f|
        f.initial_actions.iter().chain(&f.final_actions).any(|n| n == name))
}

pub fn rename_editor_references(state: &mut EditorState, category: &str, old: &str, new: &str) {
    state.source_renames.push((category.into(),old.into(),new.into()));
    rebase_editor_references(state,category,old,new);
}

pub fn rebase_editor_references(state: &mut EditorState, category: &str, old: &str, new: &str) {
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

pub fn rename_startup_action(settings: &mut FileSettings, old: &str, new: &str) {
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

pub fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;") }

/// ReCase's original word splitting (0xecfb0) and camel joining (0x1645a4).
/// File names still pass the shared ASCII identifier validator afterwards.
pub fn variable_camel_case(name: &str) -> String {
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
pub fn variable_name_error(name: &str) -> Option<&'static str> {
    if name != variable_camel_case(name) { return Some("Variable name must be camelCase"); }
    crate::editor::property::inspector::dynamic_name_error(name)
}

/// Exact matching language of the original regex: \{\{([^}]+)\}\}.
/// Return byte ranges as well as names so inserted values are never rescanned.
pub fn snippet_variables(source: &str) -> Vec<(std::ops::Range<usize>, &str)> {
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
pub fn xml_body_error(body: &str) -> Option<String> {
    if body.is_empty() { return Some("XML body cannot be empty".into()); }
    let wrapped = format!("<xml xmlns:android=\"http://schemas.android.com/apk/res/android\">{body}</xml>");
    roxmltree::Document::parse(&wrapped).err().map(|error| format!("Invalid XML body: {error}"))
}

pub fn value_error(v: &FileVariable) -> Option<String> {
    let valid = match v.ty.as_str() {
        "String" => true, "Integer" => v.value.parse::<i64>().is_ok(),
        "Double" => v.value.parse::<f64>().is_ok_and(f64::is_finite),
        "Boolean" => matches!(v.value.as_str(), "true" | "false"), _ => false,
    };
    (!valid).then(|| format!("{} needs a valid {} value.", v.name, v.ty))
}
pub fn variable_dart(v: &FileVariable) -> String {
    let ty = match v.ty.as_str() { "Integer" => "int", "Double" => "double", "Boolean" => "bool", _ => "String" };
    let value = if v.ty == "String" { crate::localization::dart_string(&v.value) } else { v.value.clone() };
    format!("const {ty} {} = {value};\n", v.name)
}
pub fn plist_json(value: &serde_json::Value) -> String {
    use serde_json::Value::*;
    match value {
        Bool(v) => format!("<{} />", if *v { "true" } else { "false" }),
        Number(v) => format!("<{tag}>{v}</{tag}>", tag=if v.is_i64() || v.is_u64() { "integer" } else { "real" }),
        Array(values) => format!("<array>{}</array>", values.iter().map(plist_json).collect::<std::string::String>()),
        Object(values) => format!("<dict>{}</dict>", values.iter().map(|(k,v)|format!("<key>{}</key>{}",xml(k),plist_json(v))).collect::<std::string::String>()),
        String(v) => format!("<string>{}</string>",xml(v)), Null => "<string></string>".into(),
    }
}
pub fn entry_xml(entry: &FileEntry) -> String {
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
pub fn substitute(source: String, path: &str, settings: &FileSettings) -> String {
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
pub fn main_with_settings(source: &str, settings: &FileSettings) -> String {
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
pub fn main_section(source: &str) -> Option<std::ops::Range<usize>> {
    let start = source.find("void main() async {\n")?;
    let end = start + source[start..].find("\n}\n")? + 3;
    Some(start..end)
}

pub fn editable_source(project: &Project, path: &str, settings: &FileSettings) -> String {
    if let Some(source) = &settings.source { return source.clone(); }
    if path == MAIN {
        // Kept with the standard names, as the custom code (codegen::custom_rewrite).
        let source = render(project, path, settings);
        let section = main_section(&source).map(|range|source[range].to_string()).unwrap_or(source);
        crate::export::codegen::custom_rewrite::to_standard(project, &section).0
    } else { template(project, path) }
}

/// 0x25b8608 snapshots generated code on unlock; 0x25b7e40 clears it on lock.
pub fn toggle_lock(project: &Project, path: &str, settings: &mut FileSettings) {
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
pub fn xml_errors(path: &str, source: &str) -> Vec<String> {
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
/// Original 0x25de1b0 inserts before removing the old slot. `new` is a
/// pre-removal insertion boundary, including the boundary after the last item.
pub fn reorder_action(names: &mut Vec<String>, old: usize, new: usize) {
    if old >= names.len() || new > names.len() { return; }
    names.insert(new, names[old].clone());
    names.remove(if old < new { old } else { old + 1 });
}
