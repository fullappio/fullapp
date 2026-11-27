//! Local schema and source editors corresponding to report captures 201, 208 and 360–361.
use crate::core::model::*;

pub use crate::core::model::sources::{CloudSettings, SourceFile};

pub const DEFAULT_CLOUD_PACKAGE: &str = "{\n  \"name\": \"cloud-functions\",\n  \"private\": true,\n  \"main\": \"index.js\",\n  \"engines\": { \"node\": \"22\" },\n  \"dependencies\": { \"firebase-admin\": \"*\", \"firebase-functions\": \"*\" }\n}\n";

pub fn cloud_package(project: &Project) -> String {
    crate::core::project_setting::cloud::PACKAGE_JSON.or(project, DEFAULT_CLOUD_PACKAGE)
}

pub fn cloud_package_error(project: &Project) -> Option<String> {
    let value = crate::core::project_setting::cloud::PACKAGE_JSON.raw(project)?;
    match serde_json::from_str::<serde_json::Value>(value) {
        Ok(value) if value.is_object() => None,
        Ok(_) => Some("Cloud Functions package.json must contain a JSON object.".into()),
        Err(error) => Some(format!("Cloud Functions package.json: {error}")),
    }
}

/// Whether the source runs on a server (a Firebase Cloud Function or a Supabase Edge Function), not in the app.
/// The category of the custom code's own Dart files (FlutterFlow's « Add Code File »): classes, services and helpers
/// its widgets and actions import (`/custom_code/intl_phone_field.dart`). Its name is its path under lib/custom_code
/// (`providers/chat_provider.dart`).
pub const CODE_FILES: &str = "Files";

/// Whether a name is a code file's: path segments of letters, digits and `_`, the last one a `.dart` file.
pub fn code_file_name_ok(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".dart") else { return false };
    !stem.is_empty() && stem.split('/').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !part.starts_with(|c: char| c.is_ascii_digit()))
}

/// Whether `name` may be this source's name: a code file's path, else a Dart identifier.
pub fn valid_name(file: &SourceFile, name: &str) -> bool {
    if file.category == CODE_FILES { code_file_name_ok(name) } else { valid_identifier(name) }
}

pub fn is_server(file: &SourceFile) -> bool {
    file.category == "Cloud Functions" || file.category == crate::action::online::EDGE
}

pub fn source_path(file: &SourceFile) -> String {
    let name = crate::export::codegen::snake(&file.name);
    match file.category.as_str() {
        "Cloud Functions" => format!("functions/{name}.js"),
        crate::action::online::EDGE => crate::action::online::edge_path(file),
        CODE_FILES => format!("lib/custom_code/{}", file.name.trim_start_matches('/')),
        "Functions" => format!("lib/custom_code/functions/{name}.dart"),
        "Widgets" => format!("lib/custom_code/widgets/{name}.dart"),
        _ => format!("lib/custom_code/actions/{name}.dart"),
    }
}

pub fn source_error(file: &SourceFile, all: &[SourceFile]) -> Option<&'static str> {
    if file.category == CODE_FILES {
        if !code_file_name_ok(&file.name) { return Some("Use a file name ending in .dart, of letters, numbers and underscores (folders with /)."); }
        if all.iter().filter(|f| source_path(f) == source_path(file)).count() > 1 { return Some("Another source has the same file name."); }
        return None;
    }
    if !valid_identifier(&file.name) {
        return Some("Use a valid Dart identifier for this source.");
    }
    let mut chars = file.name.chars();
    if !chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Some(
            "Use a name starting with a letter, followed by letters, numbers or underscores.",
        );
    }
    if crate::export::codegen::snake(&file.name) == "index" {
        return Some("Choose a name other than index.");
    }
    if all
        .iter()
        .filter(|f| source_path(f) == source_path(file))
        .count()
        > 1
    {
        return Some("Another source has the same file name.");
    }
    crate::editor::code::custom::definition_error(file)
}

/// Which mark a Cloud Functions category header carries.
#[derive(Clone, Copy)]
pub enum CloudMark { Firebase, Supabase }

pub fn cloud_boilerplate(file: &SourceFile) -> String {
    cloud_boilerplate_with_region(file, "")
}

pub fn cloud_boilerplate_with_region(file: &SourceFile, project_region: &str) -> String {
    // Original generator 0x2293f8c, config 0x2294884, region 0x2294b40.
    let selected_region = if file.cloud.region.is_empty() { project_region } else { &file.cloud.region };
    let region = if selected_region.is_empty() { String::new() } else {
        format!("region({}).", serde_json::to_string(selected_region).unwrap())
    };
    let mut options = Vec::new();
    if file.cloud.timeout_seconds != 0 { options.push(format!("timeoutSeconds: {}", file.cloud.timeout_seconds)); }
    if !file.cloud.memory.is_empty() {
        // Migrate the earlier v2 adapter's saved unit spellings for the v1 generator.
        let memory = file.cloud.memory.replace("MiB", "MB").replace("GiB", "GB");
        options.push(format!("memory: {}", serde_json::to_string(&memory).unwrap()));
    }
    let config = if options.is_empty() { String::new() } else {
        format!("runWith({{\n    {}\n  }}).", options.join(",\n    "))
    };
    let auth = if file.cloud.require_authentication {
        "    if (!context.auth.uid) {\n      return;\n    }\n"
    } else { "" };
    let params = file.parameters.iter().filter(|parameter| valid_identifier(&parameter.name))
        .map(|parameter| format!("    const {} = data.{};\n", parameter.name, parameter.name)).collect::<String>();
    // _getReturnTypeCode 0x2294324 deliberately seeds lists with one value.
    let scalar = match file.return_type.as_str() {
        "String" => Some("''"), "bool" => Some("false"), "int" => Some("0"),
        "double" => Some("0.0"), "JSON" => Some("{}"), _ => None,
    };
    let result = scalar.map(|value| {
        let value = if file.return_list { format!("[{value}]") } else { value.into() };
        format!("    return {value};\n")
    }).unwrap_or_default();
    format!("const functions = require('firebase-functions/v1');\n\nexports.{} = functions.{region}{config}https.onCall(\n  (data, context) => {{\n{params}{auth}    // Write your code below!\n\n    // Write your code above!\n{result}  }}\n);\n", file.name)
}

pub fn valid_identifier(name: &str) -> bool {
    if [
        "class", "return", "void", "null", "true", "false", "import", "export", "async", "await",
        "if", "else", "for", "while", "switch", "case", "break", "const", "final", "var", "new",
        "this", "super", "extends", "enum", "try", "catch", "throw", "in", "is", "as", "assert",
        "continue", "default", "do", "rethrow", "with",
    ]
    .contains(&name)
    {
        return false;
    }
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn rename_identifier(source: &str, old: &str, new: &str) -> String {
    if old.is_empty() {
        return source.into();
    }
    let mut output = String::new();
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if matches!(ch, '\'' | '"' | '`') {
            output.push(ch);
            while let Some(next) = chars.next() {
                output.push(next);
                if next == '\\' {
                    if let Some(escaped) = chars.next() {
                        output.push(escaped);
                    }
                } else if next == ch {
                    break;
                }
            }
        } else if ch == '/' && chars.peek() == Some(&'/') {
            output.push(ch);
            for next in chars.by_ref() {
                output.push(next);
                if next == '\n' {
                    break;
                }
            }
        } else if ch == '/' && chars.peek() == Some(&'*') {
            output.push(ch);
            output.push(chars.next().unwrap());
            while let Some(next) = chars.next() {
                output.push(next);
                if next == '*' && chars.peek() == Some(&'/') {
                    output.push(chars.next().unwrap());
                    break;
                }
            }
        } else if ch.is_ascii_alphanumeric() || ch == '_' {
            let mut token = ch.to_string();
            while chars
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
            {
                token.push(chars.next().unwrap());
            }
            output.push_str(if token == old { new } else { &token });
        } else {
            output.push(ch);
        }
    }
    output
}

/// Whether a source goes into the build: valid, not excluded from compilation, and holding its
/// definition (a new action or widget is only comments until its boilerplate is copied in).
pub fn exportable(file: &SourceFile, all: &[SourceFile]) -> bool {
    if file.exclude || source_error(file, all).is_some() { return false; }
    // A code file holds what it holds (classes, helpers): no definition to look for.
    if file.category == CODE_FILES { return true; }
    let name = if file.category == "Widgets" { crate::export::codegen::pascal(&file.name) } else { file.name.clone() };
    file.category == "Cloud Functions" || file.source.contains(&format!("{name}("))
}

/// The source as exported: the original's editor imports FlutterFlow paths ('/flutter_flow/…',
/// '/backend/…') and packages this export doesn't generate; those lines are left out.
pub fn exported_source(names: &crate::export::codegen::Names, source: &str) -> String {
    // google_mobile_ads has an `AppState` of its own (its app's foreground state): the app's state class keeps the name
    // the code reads (`AppState.instance`), the package's is hidden.
    const ADS: &str = "import 'package:google_mobile_ads/google_mobile_ads.dart';";
    let hide_ads = source.contains(ADS) && source.contains(&format!("{}.", names.app_state));
    let source = if hide_ads { source.replace(ADS, "import 'package:google_mobile_ads/google_mobile_ads.dart' hide AppState;") } else { source.to_string() };
    if !source.lines().any(|line| unresolved_import(names, line)) { return source; }
    source.split_inclusive('\n').filter(|line| !unresolved_import(names, line)).collect()
}
/// The relative imports of a Dart file at `path` (lib/…) said from lib's root (`'../../custom_code/x.dart'` →
/// `'/custom_code/x.dart'`), as FlutterFlow's own files say them: an import climbing above lib (a widget FlutterFlow
/// kept in a folder of its own, `'../../../custom_code/intl_phone_field.dart'`) stops at lib, and a code file's
/// imports of its neighbours (`'../models/message.dart'`) are kept wherever the file is.
pub fn rooted_imports(path: &str, source: &str) -> String {
    let dir: Vec<&str> = path.strip_prefix("lib/").unwrap_or(path).rsplit_once('/').map(|(d, _)| d.split('/').collect()).unwrap_or_default();
    let mut changed = false;
    let out: String = source.split_inclusive('\n').map(|line| {
        let l = line.trim_start();
        let Some(rest) = l.strip_prefix("import '").or_else(|| l.strip_prefix("export '")) else { return line.to_string() };
        let Some((target, tail)) = rest.split_once('\'') else { return line.to_string() };
        if target.starts_with('/') || target.contains(':') || !target.ends_with(".dart") { return line.to_string() }
        let mut parts: Vec<&str> = dir.clone();
        for segment in target.split('/') {
            match segment { "." | "" => {} ".." => { parts.pop(); } s => parts.push(s) }
        }
        changed = true;
        let keyword = if l.starts_with("import") { "import" } else { "export" };
        format!("{}{keyword} '/{}'{tail}", &line[..line.len() - l.len()], parts.join("/"))
    }).collect();
    if changed { out } else { source.to_string() }
}

/// An import line `exported_source` leaves out.
pub fn unresolved_import(names: &crate::export::codegen::Names, line: &str) -> bool {
    // These the export does generate (codegen): a widget brought from the original keeps them.
    let support = [names.theme_file, names.util_file, names.widgets_file, "lat_lng.dart", "internationalization.dart"].map(|f| format!("import '{}'", names.support_import(f)));
    let generated: Vec<&str> = support.iter().map(String::as_str).chain(["import '/app_state.dart'", "import '/app_constants.dart'", "import '/custom_code/widgets/index.dart'", "import '/custom_code/actions/index.dart'", "import '/backend/schema/structs/", "import '/backend/schema/enums/enums.dart'", "import '/custom_code/ff_uploaded_file.dart'", "import '/library_values.dart'"]).collect();
    let l = line.trim_start();
    // Another custom code file (`import '../widgets/circulat_indicator.dart' as custom_widgets;`): the export writes it.
    if ["import '/custom_code/", "import '../widgets/", "import '../actions/", "import '../functions/"].iter().any(|p| l.starts_with(p)) { return false; }
    // google_fonts stays: every export depends on it (the theme's fonts, codegen::theme), and a custom widget naming
    // GoogleFonts didn't compile without its import (Smart Utilities Pack, Content Creator Toolkit).
    ((l.starts_with("import '/") || l.starts_with("import '../")) && (!generated.iter().any(|g| l.starts_with(g)) || l.contains("/structs/index.dart"))) || l.starts_with("import 'package:timeago/")
}
/// For each line of `exported_source(names, source)`, the line of `source` it comes from (1-based): an error the
/// analyzer finds in the exported file is shown at its line in the editor. `source` is the code in the export's style
/// (`exported_custom_code`, which keeps the lines).
pub fn exported_lines(names: &crate::export::codegen::Names, source: &str) -> Vec<usize> {
    source.split_inclusive('\n').enumerate().filter(|(_, line)| !unresolved_import(names, line)).map(|(i, _)| i + 1).collect()
}

/// For each line of `exported` (the custom code file as the export wrote it, 1-based), the line of `code` (the file in
/// export, `exported_custom_code`) it comes from: the export leaves out some imports, removes
/// the unused ones, adds those of the files it splits and says some lines another way (codegen::standard). A line
/// found again within the next lines is that one; one that isn't is a line added (when the next one is the line
/// expected) or said another way.
pub fn line_origins(code: &str, exported: &str) -> Vec<usize> {
    let code: Vec<&str> = code.lines().map(str::trim).collect();
    let exported: Vec<&str> = exported.lines().map(str::trim).collect();
    let mut out = Vec::with_capacity(exported.len());
    let mut next = 0;
    for (i, line) in exported.iter().enumerate() {
        let window = &code[next.min(code.len())..(next + 60).min(code.len())];
        match window.iter().position(|c| c == line) {
            Some(k) => { out.push(next + k + 1); next += k + 1; }
            None if exported.get(i + 1).is_some_and(|after| code.get(next) == Some(after)) => out.push(next.max(1)),
            None => { out.push((next + 1).min(code.len().max(1))); next += 1; }
        }
    }
    out
}

/// A custom code file's Dart as the export says it, line for line: the project's custom code says the standard names
/// (codegen::custom_rewrite), and what is left over is said in them (`codegen::standard::custom_code`).
pub fn exported_custom_code(project: &Project, source: &str) -> String {
    crate::export::codegen::standard::custom_code(project, source)
}

/// The imports custom code needs that its own lines don't give (an import's code: FlutterFlow writes every function in
/// one file, custom_functions.dart, under the same imports, and an action or a widget under its automatic imports,
/// which export `Uint8List`, `DocumentReference`, `FFUploadedFile`…): the ones its code uses, and for a function the
/// other functions (`index.dart`), which it may call (Autocomplete's parseValue and parsePartialArray, thetrailmix's
/// getLimit). Without them `json`, `math`, `Uint8List`, the structs, the enums and the documents were undefined.
pub fn custom_imports(project: &Project, file: &SourceFile, text: &str) -> String {
    let word = |w: &str| text.match_indices(w).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + w.len()..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    });
    let any = |words: &[&str]| words.iter().any(|w| word(w));
    let names = &crate::export::codegen::Names::STANDARD;
    let function = file.category == "Functions";
    let mut wanted: Vec<String> = vec![];
    if any(&["json", "jsonEncode", "jsonDecode", "utf8", "base64", "base64Encode", "base64Decode"]) { wanted.push("import 'dart:convert';".into()); }
    if text.contains("math.") { wanted.push("import 'dart:math' as math;".into()); }
    if any(&["Uint8List", "ByteData", "Int32List", "Float64List"]) { wanted.push("import 'dart:typed_data';".into()); }
    if any(&["Timer", "Completer", "StreamSubscription", "StreamController"]) { wanted.push("import 'dart:async';".into()); }
    if function { wanted.push("import 'package:flutter/material.dart';".into()); }
    if any(&["DateFormat", "NumberFormat"]) { wanted.push("import 'package:intl/intl.dart';".into()); }
    // package:collection's extensions and equalities, which FlutterFlow's automatic imports give its custom code
    // (Kumquat's PopupMenu: `values.mapIndexed`).
    let extension = |m: &str| text.contains(&format!(".{m}("));
    if ["mapIndexed", "forEachIndexed", "whereIndexed", "expandIndexed", "firstWhereOrNull", "lastWhereOrNull", "singleWhereOrNull", "sortedBy", "sortedByCompare", "groupListsBy", "groupFoldBy", "whereNotIndexed", "slices", "splitBefore", "splitAfter"].iter().any(|m| extension(m))
        || any(&["ListEquality", "DeepCollectionEquality", "MapEquality", "SetEquality", "IterableEquality", "PriorityQueue", "HeapPriorityQueue", "groupBy", "mergeSort", "lowerBound", "binarySearch"]) {
        wanted.push("import 'package:collection/collection.dart';".into());
    }
    // What FlutterFlow's util file gives through Flutter's services and material.dart doesn't (a phone field's
    // TextInputFormatter, the clipboard).
    if any(&["TextInputFormatter", "FilteringTextInputFormatter", "LengthLimitingTextInputFormatter", "Clipboard", "ClipboardData", "HapticFeedback",
        "SystemChrome", "SystemUiOverlayStyle", "DeviceOrientation", "MethodChannel", "EventChannel", "PlatformException", "rootBundle", "LogicalKeyboardKey", "SystemNavigator", "SystemSound"]) {
        wanted.push("import 'package:flutter/services.dart';".into());
    }
    let firestore = crate::setting::project_setup::dependency::model::detected_dependencies(project).iter().any(|d| d.name == "cloud_firestore");
    if firestore && any(&["DocumentReference", "FirebaseFirestore", "Timestamp", "DocumentSnapshot", "QuerySnapshot", "FieldValue", "GeoPoint", "SetOptions"]) {
        wanted.push("import 'package:cloud_firestore/cloud_firestore.dart';".into());
    }
    if word("LatLng") { wanted.push(format!("import '{}';", names.support_import("lat_lng.dart"))); }
    if word("FFUploadedFile") && !text.contains("class FFUploadedFile") { wanted.push(format!("import '{UPLOADED_FILE_IMPORT}';")); }
    for d in project.data_types.iter().filter(|d| word(&format!("{}Struct", crate::export::codegen::pascal(&d.name)))) {
        wanted.push(format!("import '/backend/schema/structs/{}_struct.dart';", crate::export::codegen::snake(&d.name)));
    }
    if project.enums.iter().any(|e| word(&crate::export::codegen::pascal(&e.name))) { wanted.push("import '/backend/schema/enums/enums.dart';".into()); }
    // The records of the project's collections (`List<ProductsRecord>`) and the rows of its Supabase tables
    // (`ProductsRow`), as FlutterFlow's automatic imports give them (ElectroStock's exportProductsToCSV).
    if crate::action::export::uses_records(project) && project.collections.iter().any(|c| word(&crate::action::export::record_class(&c.name))) {
        wanted.push("import '/backend/backend.dart';".into());
    }
    if project.data_types.iter().any(|t| t.folder == "Supabase" && (word(&format!("{}Row", crate::export::codegen::pascal(&t.name))) || word(&format!("{}Table", crate::export::codegen::pascal(&t.name))))) {
        wanted.push("import '/backend/supabase/supabase.dart';".into());
    }
    // The util file's helpers FlutterFlow's custom code calls (`dateTimeFormat`, `launchURL`: Voyago's date pickers).
    if any(&["dateTimeFormat", "launchURL", "showSnackbar", "isMobileWidth", "responsiveVisibility", "getCurrentTimestamp", "safeSetState"]) {
        wanted.push(format!("import '{}';", names.support_import(names.util_file)));
    }
    // A component or page the code builds (`Sonner(…)`, Aumadi's customSonner): its file.
    if !function {
        for c in &project.components {
            let class = names.component_class(&c.name);
            if text.contains(&format!("{class}(")) && word(&class) && !text.contains(&format!("class {class} ")) { wanted.push(format!("import '/{}';", names.component_path(&c.name))); }
        }
        for page in &project.pages {
            let class = names.page_class(&page.name);
            if (text.contains(&format!("{class}(")) || text.contains(&format!("{class}.route"))) && word(&class) && !text.contains(&format!("class {class} ")) { wanted.push(format!("import '/{}';", names.page_path(&page.name))); }
        }
    }
    if function {
        let mut others = project.custom_code.iter().filter(|f| f.category == "Functions" && f.name != file.name && exportable(f, &project.custom_code));
        if others.any(|f| text.contains(&format!("{}(", f.name)) && word(&f.name)) { wanted.push("import 'index.dart';".into()); }
    }
    // A package or a file imported already (by another path, or with a prefix) isn't again.
    let target = |line: &str| line.split('\'').nth(1).map(str::to_string).unwrap_or_default();
    let have: Vec<String> = text.lines().filter(|l| l.trim_start().starts_with("import ")).map(|l| target(l.trim())).collect();
    let lines: String = wanted.into_iter().filter(|l| !have.contains(&target(l))).map(|l| l + "\n").collect();
    if lines.is_empty() { lines } else { lines + "\n" }
}

/// The top-level types a code file declares (`class GroqModelRegistry`, `enum MessageRole`, `mixin`, `typedef`,
/// `extension type`).
pub fn declared_types(source: &str) -> Vec<String> {
    let mut out = vec![];
    for line in source.lines().filter(|l| !l.starts_with(char::is_whitespace)) {
        let mut words = line.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty());
        let mut kind = false;
        for w in words.by_ref() {
            match w {
                "abstract" | "sealed" | "final" | "base" | "interface" if !kind => continue,
                "class" | "enum" | "mixin" | "typedef" | "type" => { kind = true; continue }
                "extension" => { kind = true; continue }
                name if kind => { if name.starts_with(|c: char| c.is_ascii_uppercase()) { out.push(name.to_string()) } break }
                _ => break,
            }
        }
    }
    out
}

/// The code files (« Add Code File ») imported by the generated files that name their classes (a page calling
/// `GroqModelRegistry.getMultiModalModels()`, a component's parameter of custom class `Message`), as FlutterFlow imports
/// them into its generated code. A class named like a page or a component is that page's or component's there.
pub fn import_code_files(project: &Project, files: &mut [crate::export::codegen::CodeFile]) {
    let names = &crate::export::codegen::Names::STANDARD;
    let taken: std::collections::HashSet<String> = project.pages.iter().map(|p| names.page_class(&p.name))
        .chain(project.components.iter().map(|c| names.component_class(&c.name))).collect();
    let code: Vec<(String, Vec<String>)> = project.custom_code.iter().filter(|f| f.category == CODE_FILES && exportable(f, &project.custom_code))
        .map(|f| (source_path(f), declared_types(&f.source).into_iter().filter(|n| !taken.contains(n)).collect::<Vec<_>>()))
        .filter(|(_, types)| !types.is_empty()).collect();
    if code.is_empty() { return }
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart") && f.path.starts_with("lib/") && !f.path.starts_with("lib/custom_code/")) {
        let text = &file.text;
        let word = |w: &str| text.match_indices(w).any(|(i, _)| {
            let before = text[..i].chars().next_back();
            let after = text[i + w.len()..].chars().next();
            !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
        });
        let imports: String = code.iter().filter(|(path, types)| types.iter().any(|t| word(t)) && !text.contains(&format!("'/{}'", path.trim_start_matches("lib/"))))
            .map(|(path, _)| format!("import '/{}';\n", path.trim_start_matches("lib/"))).collect();
        if imports.is_empty() { continue }
        let at = file.text.find("import ").unwrap_or(0);
        file.text.insert_str(at, &imports);
    }
}

/// FlutterFlow's `FFUploadedFile` for the custom code naming it (its automatic imports give it): a file's name and
/// bytes, as FlutterFlow's uploaded_file.dart declares it (dkCS « Legacy »'s convertAudioPathToUploadedFile).
pub const UPLOADED_FILE_IMPORT: &str = "/custom_code/ff_uploaded_file.dart";
pub const UPLOADED_FILE: &str = "import 'dart:typed_data';\n\nclass FFUploadedFile {\n  const FFUploadedFile({this.name, this.bytes, this.height, this.width, this.blurHash});\n\n  final String? name;\n  final Uint8List? bytes;\n  final double? height;\n  final double? width;\n  final String? blurHash;\n}\n";

pub fn export_files(project: &Project) -> Vec<crate::export::codegen::CodeFile> {
    use crate::export::codegen::CodeFile;
    let mut files = vec![];
    for file in project.custom_code.iter().filter(|f| f.category != crate::action::online::EDGE) {
        if exportable(file, &project.custom_code) {
            // A Cloud Function is JavaScript: as it is.
            let text = if crate::export::codegen::custom_rewrite::is_dart(file) { exported_custom_code(project, &file.source) } else { file.source.clone() };
            let text = if crate::export::codegen::custom_rewrite::is_dart(file) { rooted_imports(&source_path(file), &text) } else { text };
            // The imports it needs, after the original's that don't resolve are left out (`exported_source`): those
            // name the export's own files (its records, components, pages), which that filter takes for the original's.
            let text = if crate::export::codegen::custom_rewrite::is_dart(file) { custom_imports(project, file, &text) + &exported_source(&crate::export::codegen::Names::STANDARD, &text) } else { exported_source(&crate::export::codegen::Names::STANDARD, &text) };
            files.push(CodeFile { path: source_path(file), text });
        }
    }
    // FFUploadedFile, for the custom code naming it without declaring it (`custom_imports`).
    let uploaded = project.custom_code.iter().filter(|f| exportable(f, &project.custom_code) && crate::export::codegen::custom_rewrite::is_dart(f))
        .any(|f| f.source.contains("FFUploadedFile") && !f.source.contains("class FFUploadedFile"));
    if uploaded { files.push(CodeFile { path: format!("lib{UPLOADED_FILE_IMPORT}"), text: UPLOADED_FILE.into() }); }
    for category in ["Functions", "Widgets"] {
        let exports = project
            .custom_code
            .iter()
            .filter(|f| f.category == category && exportable(f, &project.custom_code))
            .map(|f| format!("export '{}.dart';\n", crate::export::codegen::snake(&f.name)))
            .collect::<String>();
        {
            files.push(CodeFile {
                path: format!("lib/custom_code/{}/index.dart", category.to_lowercase()),
                text: exports,
            });
        }
    }
    let cloud = project
        .custom_code
        .iter()
        .filter(|f| {
            f.category == "Cloud Functions" && source_error(f, &project.custom_code).is_none()
        })
        .map(|f| {
            format!(
                "Object.assign(exports, require('./{}.js'));\n",
                crate::export::codegen::snake(&f.name)
            )
        })
        .collect::<String>();
    // The Cloud Functions the actions call (crate::action::export: payments, push notifications, OneSignal, AI agents),
    // with their npm packages.
    let modules = crate::action::export::function_modules(project);
    let cloud = cloud + &modules.iter().map(|m| format!("Object.assign(exports, require('./{m}.js'));\n")).collect::<String>();
    if !cloud.is_empty() || crate::core::project_setting::cloud::PACKAGE_JSON.is_set(project) {
        files.push(CodeFile {
            path: "functions/index.js".into(),
            text: cloud,
        });
        let mut package = cloud_package(project);
        if let Ok(serde_json::Value::Object(mut json)) = serde_json::from_str::<serde_json::Value>(&package) {
            let deps = crate::action::export::function_dependencies(project);
            if !deps.is_empty() {
                let entry = json.entry("dependencies").or_insert_with(|| serde_json::json!({}));
                if let Some(map) = entry.as_object_mut() {
                    for (name, version) in deps {
                        map.entry(name.to_string()).or_insert_with(|| version.into());
                    }
                }
                package = serde_json::to_string_pretty(&json).unwrap_or(package) + "\n";
            }
        }
        files.push(CodeFile { path: "functions/package.json".into(), text: package });
    }
    if !project.collections.is_empty() {
        files.push(CodeFile {
            path: "lib/backend/schema/firestore_schema.json".into(),
            text: serde_json::to_string_pretty(&project.collections).unwrap_or_default(),
        });
    }
    files
}

#[cfg(test)]
mod tests {
    #[test]
    fn relative_imports_are_said_from_lib() {
        let widget = "import '../../../custom_code/intl_phone_field.dart';\nimport 'package:flutter/material.dart';\n  import '../actions/x.dart' as a;\n";
        assert_eq!(super::rooted_imports("lib/custom_code/widgets/w.dart", widget),
            "import '/custom_code/intl_phone_field.dart';\nimport 'package:flutter/material.dart';\n  import '/custom_code/actions/x.dart' as a;\n");
        assert_eq!(super::rooted_imports("lib/custom_code/services/s.dart", "export './m.dart';\n"), "export '/custom_code/services/m.dart';\n");
        assert!(super::code_file_name_ok("providers/chat_provider.dart") && super::code_file_name_ok("ElevenLabsAudioSource.dart"));
        assert!(!super::code_file_name_ok("a.txt") && !super::code_file_name_ok("../x.dart") && !super::code_file_name_ok(".dart"));
        assert_eq!(super::declared_types("abstract class A {}\nenum MessageRole { user }\n  class Inner {}\nfinal class B {}\nvoid f() {}\n"), ["A", "MessageRole", "B"]);
    }

    /// Custom functions imported without imports (FlutterFlow writes them all in one file under the same imports): the
    /// imports their code uses, the other functions they call; a struct's enum field typed with its enum. And an action
    /// naming FlutterFlow's FFUploadedFile and Uint8List.
    #[test]
    fn imported_custom_code_gets_the_imports_it_uses() {
        use super::*;
        let mut p = Project::blank("Functions");
        p.enums.push(crate::editor::data::schema::EnumDef { name: "Mode".into(), values: vec!["A".into(), "B".into()], folder: String::new() });
        let mut field = crate::core::model::Variable::new("mode", crate::core::model::VarType::Enum, "");
        field.data_type = "Mode".into();
        p.data_types.push(crate::core::model::DataType { name: "item".into(), fields: vec![field], folder: String::new() });
        p.custom_code.push(SourceFile { name: "first".into(), category: "Functions".into(), return_type: "String".into(),
            source: "String first(String s) {\n  final m = Mode.A;\n  return jsonEncode([second(s).mode?.name, m.name, math.max(1, 2)]);\n}\n".into(), ..Default::default() });
        p.custom_code.push(SourceFile { name: "second".into(), category: "Functions".into(), return_type: "String".into(),
            source: "ItemStruct second(String s) {\n  return ItemStruct(mode: Mode.B);\n}\n".into(), ..Default::default() });
        p.custom_code.push(SourceFile { name: "toFile".into(), category: "Actions".into(), return_type: "void".into(),
            source: "Future<FFUploadedFile?> toFile(String path) async {\n  Uint8List? bytes;\n  return FFUploadedFile(name: path, bytes: bytes);\n}\n".into(), ..Default::default() });
        let files = crate::export::codegen::all_files(&p);
        let text = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap_or_else(|| panic!("{path}: {:?}", files.iter().map(|f| &f.path).collect::<Vec<_>>()));
        let first = text("lib/custom_code/functions/first.dart");
        for line in ["import 'dart:convert';", "import 'dart:math' as math;", "import '/backend/schema/enums/enums.dart';", "import 'index.dart';"] { assert!(first.contains(line), "{line}\n{first}"); }
        assert!(text("lib/custom_code/functions/second.dart").contains("import '/backend/schema/structs/item_struct.dart';"));
        let item = text("lib/backend/schema/structs/item_struct.dart");
        assert!(item.contains("Mode? mode;") && item.contains("deserializeEnum<Mode>") && item.contains("mode?.serialize()"), "{item}");
        let action = text("lib/custom_code/actions/to_file.dart");
        assert!(action.contains("import 'dart:typed_data';") && action.contains("import '/custom_code/ff_uploaded_file.dart';"), "{action}");
        assert!(text("lib/custom_code/ff_uploaded_file.dart").contains("class FFUploadedFile {"));
    }

    #[test]
    fn cloud_package_edits_are_persisted_and_invalid_json_blocks_export() {
        use super::*;
        let mut project = Project::blank("Cloud package");
        let package = "{\"name\":\"functions\",\"dependencies\":{\"firebase-functions\":\"6.0.0\"}}";
        crate::core::project_setting::cloud::PACKAGE_JSON.set(&mut project, package);
        let restored: Project = serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        assert_eq!(cloud_package(&restored), package);
        assert!(cloud_package_error(&restored).is_none());
        assert_eq!(crate::export::codegen::all_files(&restored).into_iter().find(|file| file.path == "functions/package.json").unwrap().text, package);
        crate::core::project_setting::cloud::PACKAGE_JSON.set(&mut project, "{");
        assert!(cloud_package_error(&project).is_some());
        let destination = std::env::temp_dir().join(format!("invalid-cloud-package-{}", crate::core::model::new_id()));
        assert!(crate::export::codegen::export(&project, &destination).is_err());
        assert!(!destination.exists());
    }

    use super::*;

    #[test]
    fn export_cloud_runtime_fixtures_for_browser() {
        let mut project = Project::blank("Cloud mechanics");
        let mut fixtures = Vec::new();
        for (ty, value) in [("String", serde_json::json!("")), ("bool", serde_json::json!(false)),
            ("int", serde_json::json!(0)), ("double", serde_json::json!(0.0)), ("JSON", serde_json::json!({}))] {
            for is_list in [false, true] {
                let mut file = SourceFile { name: format!("probe{}", fixtures.len()), category: "Cloud Functions".into(),
                    return_type: ty.into(), return_list: is_list, include_context: false,
                    parameters: vec![crate::editor::code::custom::Parameter { name: "message".into(), ..Default::default() }], ..Default::default() };
                file.source = cloud_boilerplate(&file);
                fixtures.push(serde_json::json!({"name": file.name, "expected": if is_list { serde_json::json!([value.clone()]) } else { value.clone() }, "region": null, "options": {}, "auth": false}));
                project.custom_code.push(file);
            }
        }
        for (region, project_region, configured) in [("", "", false), ("", "europe-west3", false), ("us-east1", "europe-west3", true)] {
            let mut file = SourceFile { name: format!("probe{}", fixtures.len()), category: "Cloud Functions".into(),
                return_type: "String".into(), include_context: false, ..Default::default() };
            file.cloud.region = region.into();
            if configured { file.cloud.memory = "256MiB".into(); file.cloud.timeout_seconds = 90; file.cloud.require_authentication = true; }
            file.source = cloud_boilerplate_with_region(&file, project_region);
            let selected = if region.is_empty() { project_region } else { region };
            fixtures.push(serde_json::json!({"name": file.name, "expected": "", "region": if selected.is_empty() { None } else { Some(selected) },
                "options": if configured { serde_json::json!({"memory":"256MB", "timeoutSeconds":90}) } else { serde_json::json!({}) }, "auth": configured}));
            project.custom_code.push(file);
        }
        let files = export_files(&project);
        for (fixture, source) in fixtures.iter_mut().zip(&project.custom_code) {
            let exported = files.iter().find(|file| file.path == source_path(source)).unwrap();
            fixture["source"] = exported.text.clone().into();
        }
        let directory = crate::repo::root().join("target/test-scratch/left-pages-deep");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("cloud-fixtures.json"), serde_json::to_string_pretty(&fixtures).unwrap()).unwrap();
        assert_eq!(fixtures.len(), 13);
    }

    #[test]
    fn edited_actions_export_without_duplicate_stubs() {
        let mut p = Project::blank("Code");
        let source = SourceFile {
            name: "premiumCheck".into(),
            source: "Future<dynamic> premiumCheck(context) async => true;".into(),
            ..Default::default()
        };
        p.custom_code.push(source.clone());
        let files = crate::export::codegen::all_files(&p);
        assert_eq!(
            files
                .iter()
                .find(|f| f.path == source_path(&source))
                .unwrap()
                .text,
            source.source
        );
        let index = &files
            .iter()
            .find(|f| f.path == "lib/custom_code/actions/index.dart")
            .unwrap()
            .text;
        assert!(index.contains("export 'premium_check.dart';"));
        assert!(!index.contains("Future<dynamic> premiumCheck"));
    }

    #[test]
    fn invalid_paths_and_normalized_collisions_are_rejected() {
        let bad = SourceFile {
            name: "../index".into(),
            ..Default::default()
        };
        assert!(source_error(&bad, &[bad.clone()]).is_some());
        let a = SourceFile {
            name: "myAction".into(),
            ..Default::default()
        };
        let b = SourceFile {
            name: "my_action".into(),
            ..Default::default()
        };
        assert!(source_error(&a, &[a.clone(), b]).is_some());
        assert_eq!(
            rename_identifier("myAction(myActionValue)", "myAction", "copyAction"),
            "copyAction(myActionValue)"
        );
        assert_eq!(
            rename_identifier(
                "// myAction\nmyAction('myAction') /* myAction */",
                "myAction",
                "copyAction"
            ),
            "// myAction\ncopyAction('myAction') /* myAction */"
        );
        assert_eq!(rename_identifier("a()", "", "copy"), "a()");
    }
}

pub const CREATE_COLLECTION: &str = "create_collection_dialog";
pub const CREATE_COLLECTION_ERROR: &str = "create_collection_error";
pub const FIRESTORE_SETTINGS: &str = "firestore_settings_view";
