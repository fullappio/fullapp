//! Custom-code definitions, typed calls and links back to their action flows.
use crate::{core::model::*, editor::data::sources::SourceFile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub use crate::core::model::sources::Parameter;

pub const TYPES: &[&str] = &[
    "String", "int", "double", "bool", "DateTime", "Color", "dynamic",
];
pub const BEGIN: &str = "  // BEGIN CUSTOM CODE\n";
pub const END: &str = "  // END CUSTOM CODE";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FunctionValue {
    pub name: String,
    pub args: BTreeMap<String, String>,
}
pub fn decode(value: &str) -> Option<FunctionValue> {
    serde_json::from_str(value.strip_prefix("{{fn:")?.strip_suffix("}}")?).ok()
}
pub fn encode(value: &FunctionValue) -> String {
    format!("{{{{fn:{}}}}}", serde_json::to_string(value).unwrap())
}
pub fn ty(name: &str, list: bool, nullable: bool) -> String {
    if name == "Action" {
        return "Future<void> Function()?".into();
    }
    // The media path types are strings (orig/08-custom-items type lists).
    let name = if matches!(name, "ImagePath" | "VideoPath" | "AudioPath") { "String" } else { name };
    // A data struct of the project (« AppBoardStruct », a FlutterFlow function's argument) keeps its class.
    let structure = name.len() > 6 && name.ends_with("Struct") && name.starts_with(|c: char| c.is_ascii_uppercase()) && name.chars().all(|c| c.is_ascii_alphanumeric());
    let base = if TYPES.contains(&name) || name == "void" || structure {
        name
    } else {
        "dynamic"
    };
    let base = if list {
        format!("List<{base}>")
    } else {
        base.into()
    };
    format!(
        "{base}{}",
        if nullable && base != "dynamic" && base != "void" {
            "?"
        } else {
            ""
        }
    )
}

pub fn string_dart(value: &str, project: &Project) -> String {
    // A value set from a variable source (crate::core::bindings::bound_value), as text.
    if let Some(b) = crate::core::bindings::bound(value) {
        return format!("({}).toString()", crate::editor::data::variable_sources::dart(&b, project));
    }
    if let Some(binding) = decode(value) {
        // A function that returns a String is one already (`unnecessary_string_interpolations`).
        let string = find(project, "Functions", &binding.name).is_some_and(|f| f.return_type == "String" && !f.return_list && !f.return_nullable);
        return if string { function_dart(&binding, project) } else { format!("'${{{}}}'", function_dart(&binding, project)) };
    }
    let mut result = String::from("'");
    let mut rest = value;
    while let Some((before, after)) = rest.split_once("{{") {
        result.push_str(&quote(before)[1..quote(before).len() - 1]);
        if let Some((key, tail)) = after.split_once("}}") {
            let expr = value_dart(&format!("{{{{{key}}}}}"), &Parameter::default(), project);
            result.push_str(&format!("${{{expr}}}"));
            rest = tail;
        } else {
            result.push_str(
                &quote(&format!("{{{{{after}"))[1..quote(&format!("{{{{{after}")).len() - 1],
            );
            rest = "";
            break;
        }
    }
    let tail = quote(rest);
    result.push_str(&tail[1..tail.len() - 1]);
    result.push('\'');
    result
}
/// What makes a custom code file not Dart, found without the analyzer (the builder's « Code analyzer is up and
/// running » never analyzed anything): a character Dart can't read outside a string or a comment (tasks'
/// customAction1 kept a line « è¨olpèok » and the export said ok), a bracket closed by another or never closed, a
/// string or a comment never closed. "line L: …", or None.
pub fn syntax_error(source: &str) -> Option<String> {
    let chars: Vec<char> = source.chars().collect();
    let mut line = 1;
    let mut i = 0;
    // Open brackets (with their line) and, for each `${` of a string, the string to go back to.
    enum Open { Bracket(char, usize), Interpolation(char, bool, bool, usize) }
    let mut open: Vec<Open> = vec![];
    // Inside a string: (quote, triple, raw, line it started on).
    let mut string: Option<(char, bool, bool, usize)> = None;
    let at = |i: usize, s: &str| chars[i..].iter().take(s.chars().count()).copied().eq(s.chars());
    while i < chars.len() {
        let c = chars[i];
        if let Some((q, triple, raw, start)) = string {
            let close: String = if triple { [q; 3].iter().collect() } else { q.to_string() };
            if c == '\n' {
                if !triple { return Some(format!("line {start}: a string isn't closed on its line")); }
                line += 1;
            } else if !raw && c == '\\' {
                if chars.get(i + 1) == Some(&'\n') { line += 1; }
                i += 2;
                continue;
            } else if !raw && at(i, "${") {
                open.push(Open::Interpolation(q, triple, raw, start));
                string = None;
                i += 2;
                continue;
            } else if at(i, &close) {
                string = None;
                i += close.chars().count();
                continue;
            }
            i += 1;
            continue;
        }
        if at(i, "//") {
            while i < chars.len() && chars[i] != '\n' { i += 1; }
            continue;
        }
        if at(i, "/*") {
            let (start, mut depth) = (line, 0);
            while i < chars.len() {
                if at(i, "/*") { depth += 1; i += 2; continue; }
                if at(i, "*/") { depth -= 1; i += 2; if depth == 0 { break; } continue; }
                if chars[i] == '\n' { line += 1; }
                i += 1;
            }
            if depth > 0 { return Some(format!("line {start}: a /* comment isn't closed")); }
            continue;
        }
        let raw = c == 'r' && matches!(chars.get(i + 1), Some('\'' | '"')) && !chars.get(i.wrapping_sub(1)).is_some_and(|p| i > 0 && (p.is_ascii_alphanumeric() || *p == '_' || *p == '$'));
        let quote_at = if raw { i + 1 } else { i };
        if let Some(&q) = chars.get(quote_at).filter(|q| matches!(q, '\'' | '"')).filter(|_| raw || c == '\'' || c == '"') {
            let triple = at(quote_at, &[q; 3].iter().collect::<String>());
            string = Some((q, triple, raw, line));
            i = quote_at + if triple { 3 } else { 1 };
            continue;
        }
        match c {
            '\n' => line += 1,
            '(' | '[' | '{' => open.push(Open::Bracket(c, line)),
            ')' | ']' | '}' => {
                let want = match c { ')' => '(', ']' => '[', _ => '{' };
                match open.pop() {
                    Some(Open::Bracket(o, _)) if o == want => {}
                    Some(Open::Interpolation(q, triple, raw, start)) if c == '}' => string = Some((q, triple, raw, start)),
                    Some(Open::Bracket(o, l)) => return Some(format!("line {line}: {c} closes the {o} of line {l}")),
                    _ => return Some(format!("line {line}: {c} closes nothing")),
                }
            }
            c if c.is_ascii() && (c.is_ascii_graphic() || c.is_ascii_whitespace()) => {}
            '\u{feff}' | '\u{a0}' => {}
            c => return Some(format!("line {line}: « {c} » isn't Dart outside a string or a comment")),
        }
        i += 1;
    }
    if let Some((_, _, _, start)) = string { return Some(format!("line {start}: a string isn't closed")); }
    match open.pop() {
        Some(Open::Bracket(o, l)) => Some(format!("line {l}: this {o} is never closed")),
        Some(Open::Interpolation(_, _, _, l)) => Some(format!("line {l}: a ${{ of a string is never closed")),
        None => None,
    }
}

pub fn label(category: &str) -> &str {
    match category {
        "Actions" => "Custom Actions",
        "Functions" => "Custom Functions",
        "Widgets" => "Custom Widgets",
        crate::editor::data::sources::CODE_FILES => "Code Files",
        other => other,
    }
}

/// A new code file (« Add Code File »): `code_file.dart`, else the first `code_file<n>.dart` no source has.
pub fn new_code_file(project: &Project) -> SourceFile {
    let taken = |name: &str| project.custom_code.iter().any(|f| f.category == crate::editor::data::sources::CODE_FILES && f.name.eq_ignore_ascii_case(name));
    let name = std::iter::once("code_file.dart".to_string()).chain((2..).map(|i| format!("code_file{i}.dart"))).find(|n| !taken(n)).unwrap();
    SourceFile { name, category: crate::editor::data::sources::CODE_FILES.into(), source: "// Classes, helpers and constants the custom code imports\n// (import '/custom_code/code_file.dart';).\n".into(),
        return_type: "void".into(), include_context: false, ..Default::default() }
}
pub fn new_file(project: &Project, category: &str) -> SourceFile {
    let base = match category {
        "Widgets" => "CustomWidget",
        "Functions" => "customFunction",
        "Cloud Functions" => "cloudFunction",
        crate::action::online::EDGE => "edgeFunction",
        _ => "customAction",
    };
    let name = (1..)
        .map(|i| format!("{base}{i}"))
        .find(|name| {
            !project.custom_code.iter().any(|f| {
                f.name == *name
                    || (f.category == category
                        && crate::export::codegen::snake(&f.name) == crate::export::codegen::snake(name))
            })
        })
        .unwrap();
    let mut file = SourceFile {
        name,
        category: category.into(),
        return_type: if category == "Functions" {
            "String".into()
        } else {
            "dynamic".into()
        },
        include_context: category == "Actions",
        ..Default::default()
    };
    file.source.clear();
    update_signature(&mut file);
    if category == "Cloud Functions" {
        file.source = crate::editor::data::sources::cloud_boilerplate_with_region(&file, crate::core::project_setting::firebase::REGION.str(project));
    }
    // A Supabase Edge Function verifies the caller's JWT unless turned off (Supabase's default); its code is Supabase's
    // template.
    if category == crate::action::online::EDGE {
        file.cloud.require_authentication = true;
        file.source = crate::action::online::edge_boilerplate(&file);
    }
    file
}
/// The original's import block over a new custom function (orig/08-custom-items/03), said with tokens
/// (crate::export::codegen::Names::apply).
pub const FUNCTION_IMPORTS: &str = "import 'dart:convert';\nimport 'dart:math' as math;\n\nimport 'package:flutter/material.dart';\nimport 'package:google_fonts/google_fonts.dart';\nimport 'package:intl/intl.dart';\nimport 'package:timeago/timeago.dart' as timeago;\nimport '/«support_dir»/custom_functions.dart';\nimport '/«support_dir»/lat_lng.dart';\nimport '/«support_dir»/place.dart';\nimport '/«support_dir»/uploaded_file.dart';\nimport '/backend/schema/structs/index.dart';\nimport '/«support_dir»/«builtin_enums_file»';\nimport '/backend/sqlite/sqlite_manager.dart';\n\n";
pub const BELOW: &str = "  /// MODIFY CODE ONLY BELOW THIS LINE\n";
pub const ABOVE: &str = "  /// MODIFY CODE ONLY ABOVE THIS LINE\n";

/// The comment-only start of a new custom action or widget (orig/08-custom-items/27, 46).
pub fn original_template(names: &crate::export::codegen::Names, category: &str) -> String {
    let (kind, plural) = if category == "Widgets" { ("widget", "widgets") } else { ("action", "actions") };
    let mut text = format!("// Automatic {product} imports\nimport '/backend/schema/structs/index.dart';\nimport '/{support_dir}/{builtin_enums_file}';\nimport '/backend/sqlite/sqlite_manager.dart';\nimport '/{support_dir}/{theme_file}';\nimport '/{support_dir}/{util_file}';\nimport '/custom_code/{plural}/index.dart'; // Imports other custom {plural}\nimport '/{support_dir}/custom_functions.dart'; // Imports custom functions\nimport 'package:flutter/material.dart' hide RepeatMode;\n// Begin custom {kind} code\n// DO NOT REMOVE OR MODIFY THE CODE ABOVE!\n\n", product = names.product, support_dir = names.support_dir, builtin_enums_file = names.builtin_enums_file, theme_file = names.theme_file, util_file = names.util_file);
    text.push_str(if category == "Widgets" { "// Set your widget name, define your parameter, and then add the\n// boilerplate code using the `</>` button on the right!\n" }
        else { "// Set your action name, define your arguments and return parameter,\n// and then add the boilerplate code using the `</>` button on the right!\n" });
    text
}

/// The code "View Boilerplate Code" offers for an action or widget: the template's header and the
/// signature its settings describe (orig/08-custom-items/33).
pub fn boilerplate(names: &crate::export::codegen::Names, file: &SourceFile) -> String {
    let header = original_template(names, &file.category);
    let header = header.split("\n\n").next().unwrap_or("").to_string() + "\n\n";
    let params: Vec<String> = file.parameters.iter().filter(|p| !p.name.is_empty()).map(|p| format!("{} {}", ty(&p.ty, p.is_list, p.nullable), p.name)).collect();
    if file.category == "Widgets" {
        let class = crate::export::codegen::pascal(&file.name);
        let fields: String = file.parameters.iter().filter(|p| !p.name.is_empty()).map(|p| format!("  final {} {};\n", ty(&p.ty, p.is_list, p.nullable), p.name)).collect();
        let args: String = file.parameters.iter().filter(|p| !p.name.is_empty()).map(|p| format!("    {}this.{},\n", if p.nullable { "" } else { "required " }, p.name)).collect();
        format!("{header}class {class} extends StatefulWidget {{\n  const {class}({{\n    super.key,\n    this.width,\n    this.height,\n{args}  }});\n\n  final double? width;\n  final double? height;\n{fields}\n  @override\n  State<{class}> createState() => _{class}State();\n}}\n\nclass _{class}State extends State<{class}> {{\n  @override\n  Widget build(BuildContext context) {{\n    return Container();\n  }}\n}}\n")
    } else {
        let mut params = params;
        if file.include_context { params.insert(0, "BuildContext context".into()); }
        let ret = if file.return_type == "void" || file.return_type.is_empty() { "Future".to_string() } else { format!("Future<{}>", ty(&file.return_type, file.return_list, file.return_nullable)) };
        format!("{header}{ret} {}({}) async {{\n  // Add your function code here!\n}}\n", file.name, params.join(", "))
    }
}

/// A new custom function, action or widget as the original makes one from "Add Custom Code":
/// newCustomFunction (String, nullable), newCustomAction (no return value, no BuildContext),
/// NewCustomWidget, then numbered.
pub fn new_original(project: &Project, category: &str) -> SourceFile {
    if category == crate::editor::data::sources::CODE_FILES { return new_code_file(project); }
    let base = match category { "Widgets" => "NewCustomWidget", "Functions" => "newCustomFunction", _ => "newCustomAction" };
    let taken = |name: &str| project.custom_code.iter().any(|f| f.name.eq_ignore_ascii_case(name) || (f.category == category && crate::export::codegen::snake(&f.name) == crate::export::codegen::snake(name)));
    let name = std::iter::once(base.to_string()).chain((2..).map(|i| format!("{base}{i}"))).find(|n| !taken(n)).unwrap();
    let mut file = SourceFile { name, category: category.into(), return_type: if category == "Functions" { "String".into() } else { "void".into() },
        return_nullable: category == "Functions", include_context: false, ..Default::default() };
    // The custom code says the names of the exported code (codegen::custom_rewrite).
    let names = &crate::export::codegen::Names::STANDARD;
    file.source = if category == "Functions" { String::new() } else { original_template(names, category) };
    if category == "Functions" { managed_function(names, &mut file); }
    file
}

/// Rewrites a function's signature from its settings, keeping its imports and the code between the
/// "MODIFY CODE ONLY" lines (the original manages the signature, orig/08-custom-items/03).
pub fn managed_function(names: &crate::export::codegen::Names, file: &mut SourceFile) {
    let (head, body) = match (file.source.find("/// MODIFY CODE ONLY BELOW THIS LINE"), file.source.find("  /// MODIFY CODE ONLY ABOVE THIS LINE")) {
        (Some(b), Some(a)) if a > b => {
            let start = file.source[b..].find('\n').map(|i| b + i + 1).unwrap_or(file.source.len());
            let sig = file.source[..b].rfind('\n').map(|i| file.source[..i].rfind('\n').map(|j| j + 1).unwrap_or(0)).unwrap_or(0);
            (file.source[..sig].to_string(), file.source[start..a].to_string())
        }
        _ if file.source.is_empty() => (names.apply(FUNCTION_IMPORTS), "\n".to_string()),
        _ => { update_signature(file); return; }
    };
    // An argument joins the signature once it has a name (orig/08-custom-items/14).
    let params: Vec<String> = file.parameters.iter().filter(|p| !p.name.is_empty()).map(|p| format!("{} {}", ty(&p.ty, p.is_list, p.nullable), p.name)).collect();
    let ret = ty(&file.return_type, file.return_list, file.return_nullable);
    file.source = format!("{head}{ret} {}({}) {{\n{BELOW}{body}{ABOVE}}}\n", file.name, params.join(", "));
}

pub fn update_signature(file: &mut SourceFile) {
    if file.category == "Cloud Functions" {
        file.source = crate::editor::data::sources::cloud_boilerplate(file);
        return;
    }
    // An Edge Function's TypeScript is the person's: its definition never rewrites it.
    if file.category == crate::action::online::EDGE {
        return;
    }
    let body = file
        .source
        .split_once(BEGIN)
        .and_then(|(_, rest)| rest.split_once(END))
        .map(|(body, _)| body.to_string());
    let params: Vec<String> = file
        .parameters
        .iter()
        .map(|p| format!("{} {}", ty(&p.ty, p.is_list, p.nullable), p.name))
        .collect();
    let ret = ty(&file.return_type, file.return_list, file.return_nullable);
    let default = if file.category == "Widgets" {
        "return const SizedBox.shrink();".into()
    } else if ret == "void" {
        "// Add your code here.".into()
    } else if file.return_nullable || ret == "dynamic" {
        "return null;".into()
    } else if file.return_list {
        "return [];".into()
    } else {
        format!(
            "return {};",
            match file.return_type.as_str() {
                "String" => "''",
                "int" => "0",
                "double" => "0.0",
                "bool" => "false",
                "DateTime" => "DateTime.now()",
                "Color" => "Colors.transparent",
                _ => "null",
            }
        )
    };
    let body = body.unwrap_or_else(|| format!("  {default}\n"));
    let import = "import 'package:flutter/material.dart';\n\n";
    if file.category == "Widgets" {
        let fields = file
            .parameters
            .iter()
            .map(|p| format!("  final {} {};\n", ty(&p.ty, p.is_list, p.nullable), p.name))
            .collect::<String>();
        let args = file
            .parameters
            .iter()
            .map(|p| format!(", required this.{}", p.name))
            .collect::<String>();
        file.source = format!("{import}class {} extends StatelessWidget {{\n  const {}({{super.key, this.width, this.height{args}}});\n  final double? width;\n  final double? height;\n{fields}\n  @override\n  Widget build(BuildContext context) {{\n{BEGIN}{body}{END}\n  }}\n}}\n", crate::export::codegen::pascal(&file.name), crate::export::codegen::pascal(&file.name));
    } else {
        let mut params = params;
        if file.category == "Actions" && file.include_context {
            params.insert(0, "BuildContext context".into());
        }
        let (ret, suffix) = if file.category == "Actions" {
            (format!("Future<{ret}>"), " async")
        } else {
            (ret, "")
        };
        file.source = format!(
            "{import}{ret} {}({}){suffix} {{\n{BEGIN}{body}{END}\n}}\n",
            file.name,
            params.join(", ")
        );
    }
}

pub fn definition_error(file: &SourceFile) -> Option<&'static str> {
    if file.category != "Widgets"
        && file.return_type == "void"
        && (file.return_nullable || file.return_list)
    {
        return Some("A void return cannot be nullable or a list.");
    }
    let mut names = std::collections::HashSet::new();
    for p in &file.parameters {
        // Original custom-code validation messages at 0x427f380 and 0x41e7d30.
        if p.name.is_empty() {
            return Some("Parameter name cannot be empty");
        }
        if !p.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Some("Parameter names must contain only English letter characters, digits or underscores.");
        }
        if !crate::editor::data::sources::valid_identifier(&p.name) {
            return Some("Every argument needs a valid Dart name.");
        }
        if !names.insert(&p.name) {
            return Some("Argument names must be unique.");
        }
        // A widget's constructor has its key, width and height; an action may be given the BuildContext. A function's
        // arguments, and an action's width, height or key, are plain Dart parameters (« Caption Generator »'s
        // getPicsumUrlFromId(id, width, height), « supabase - storage »'s download(…, width, height)).
        let reserved: &[&str] = match file.category.as_str() { "Widgets" => &["context", "width", "height", "key"], "Actions" => &["context"], _ => &[] };
        if reserved.contains(&p.name.as_str()) {
            return Some("context, width, height and key are reserved argument names.");
        }
        if p.ty == "Action" && (file.category != "Widgets" || p.is_list) {
            return Some("Action callbacks belong to widgets and cannot be lists.");
        }
    }
    None
}

pub fn find<'a>(project: &'a Project, category: &str, name: &str) -> Option<&'a SourceFile> {
    project
        .custom_code
        .iter()
        .find(|f| f.category == category && f.name == name)
}

pub fn value_errors(value: &str, project: &Project) -> Vec<String> {
    let Some(binding) = decode(value) else {
        return vec![];
    };
    let mut errors = vec![];
    if find(project, "Functions", &binding.name).is_none() {
        errors.push(format!(
            "Custom function '{}' has no definition",
            binding.name
        ));
    }
    for arg in binding.args.values() {
        errors.extend(value_errors(arg, project));
    }
    errors
}

pub fn project_errors(project: &Project) -> Vec<String> {
    let mut errors = vec![];
    let mut actions = |list: &[Action]| {
        crate::action::walk(list, &mut |a| {
            if let Action::Do(c) = a {
                if !c.disabled {
                    let category = match c.kind.as_str() {
                        "custom_action" => "Actions",
                        "custom_function" => "Functions",
                        _ => "",
                    };
                    if !category.is_empty() && find(project, category, c.get("name")).is_none() {
                        errors.push(format!(
                            "{} '{}' has no definition",
                            label(category),
                            c.get("name")
                        ));
                    }
                    for v in c.params.values() {
                        errors.extend(value_errors(v, project));
                    }
                }
            }
        })
    };
    for p in &project.pages {
        actions(&p.on_load);
        actions(&p.on_dispose);
    }
    for root in project
        .pages
        .iter()
        .map(|p| &p.root)
        .chain(project.components.iter().map(|c| &c.root))
    {
        root.walk(&mut |n| {
            for flow in &n.flows {
                actions(&flow.actions);
            }
        });
    }
    for (owner, root) in project
        .pages
        .iter()
        .map(|p| (&p.name, &p.root))
        .chain(project.components.iter().map(|c| (&c.name, &c.root)))
    {
        root.walk(&mut |n| {
            // A Custom Widget without a definition or a size (crate::widget::custom_widget), said with where it is:
            // its name alone was empty for a new one (": Dimensions not specified…").
            let at = format!("{owner} › {} #{}", n.display_name(), n.id);
            if let Some(error) = crate::widget::custom_widget::missing_definition(project, n) {
                errors.push(format!("{at}: {error}"));
            }
            if let Some(error) = crate::widget::custom_widget::dimension_error(n) {
                errors.push(format!("{at}: {error}"));
            }
            errors.extend(value_errors(n.props.text(), project));
            for v in n.props.custom_args().values() {
                errors.extend(value_errors(v, project));
            }
        });
    }
    errors.sort();
    errors.dedup();
    errors
}

pub fn quote(value: &str) -> String {
    format!(
        "'{}'",
        value
            .replace('\\', "\\\\")
            .replace('\'', "\\'")
            .replace('$', "\\$")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
    )
}
/// A value given to an argument typed with one of the project's data structs (`CartItemStruct`,
/// `List<CartItemStruct>`): the struct, from the map the app state keeps or as it is (a page's or component's state
/// holds `dynamic` values), as FlutterFlow's typed state gives it. A `List<dynamic>` given as is didn't compile
/// (CartComponent's findIndexAndUpdate).
pub fn struct_argument(code: String, p: &Parameter, project: &Project) -> String {
    let ty = p.ty.trim().trim_end_matches('?');
    let (inner, list) = match ty.strip_prefix("List<").and_then(|t| t.strip_suffix('>')) { Some(t) => (t.trim().trim_end_matches('?'), true), None => (ty, p.is_list) };
    // The argument names the struct by its class (`TrailDataStruct`) or by its name (`trailData`).
    let Some(d) = project.data_types.iter().find(|d| { let class = crate::export::codegen::pascal(&d.name); inner == format!("{class}Struct") || inner == class || inner == d.name }) else {
        // A list of numbers, texts or Booleans read as a list of anything (`(x as List? ?? const [])…`): its items as
        // the argument's type (Footique's filterData(…, List<int> filterList) was given a List<dynamic>).
        let element = match inner { "int" => "(e as num).toInt()", "double" => "(e as num).toDouble()", "num" => "e as num", "String" => "e.toString()", "bool" => "e == true", _ => return code };
        if !list || !code.contains("as List?") { return code; }
        return format!("((({code}) as List?) ?? const []).map((e) => {element}).toList()");
    };
    let inner = format!("{}Struct", crate::export::codegen::pascal(&d.name));
    let one = format!("(e is {inner} ? e : {inner}.fromMap(Map<String, dynamic>.from(e as Map)))");
    if list { format!("((({code}) as List?) ?? const []).map((e) => {one}).toList()") }
    // An argument that can't be null is given the struct itself (`MessageStruct`, not `MessageStruct?`).
    else if p.nullable { format!("((e) => e == null ? null : {one})({code})") }
    else { format!("((e) => {one})({code})") }
}

/// A value given to a custom action's or widget's argument `p`: its Dart (`value_dart`), a data struct as the type the
/// argument declares (`struct_argument`), and a custom function's result given to an argument that can't be null with
/// a default for none (a custom function's `double?` to a widget's `double ratio`: thetrailmix's VerticalProgressBar), as
/// FlutterFlow's code gives it (`valueOrDefault`).
pub fn argument_dart(value: &str, p: &Parameter, project: &Project) -> String {
    let code = value_dart(value, p, project);
    if value.trim().is_empty() || code == "null" { return code; }
    let code = struct_argument(code, p, project);
    // A custom function's result may be null (its return type is nullable); a variable's value is its type's.
    let from_function = (crate::core::bindings::bound(value).is_some() || value.trim_start().starts_with("{{")) && code.contains("functions.");
    if !from_function || p.nullable || p.is_list { return code; }
    let default = match p.ty.trim() { "double" => "0.0", "int" => "0", "num" => "0", "String" => "''", "bool" => "false", _ => return code };
    format!("(({code}) ?? {default})")
}

pub fn value_dart(value: &str, p: &Parameter, project: &Project) -> String {
    let dart = value_dart_raw(value, p, project);
    // A variable's value given to a data struct parameter (`List<CartItemStruct>`): the app keeps a struct list as
    // `List<dynamic>` of structs or maps, the custom code's parameter is typed.
    let class = p.ty.as_str();
    let bound = value.trim_start().starts_with("{{");
    if bound && class.ends_with("Struct") && project.data_types.iter().any(|d| format!("{}Struct", crate::export::codegen::pascal(&d.name)) == class) {
        let one = format!("(e is {class} ? e : {class}.fromMap(Map<String, dynamic>.from(e as Map)))");
        return if p.is_list { format!("((({dart}) as List?) ?? const []).map((e) => {one}).toList()") }
            else { format!("((e) => e == null ? null : {one})({dart})") };
    }
    dart
}

pub fn value_dart_raw(value: &str, p: &Parameter, project: &Project) -> String {
    let n = &crate::export::codegen::Names::STANDARD;
    // A value set from a variable source (crate::core::bindings::bound_value).
    if let Some(mut b) = crate::core::bindings::bound(value) {
        // A list item's field given to a typed parameter (an int, a double, a switch): read as that type, not as text
        // (Kumquat's SlidingTile took `unreadCount` as a String).
        if b.source == crate::core::bindings::Source::DynamicItem && b.ty == Some(crate::core::model::VarType::String) && !p.is_list {
            b.ty = match p.ty.trim() { "int" => Some(crate::core::model::VarType::Integer), "double" => Some(crate::core::model::VarType::Double), "bool" => Some(crate::core::model::VarType::Boolean), _ => b.ty };
        }
        return crate::editor::data::variable_sources::dart(&b, project);
    }
    if let Some(binding) = decode(value) {
        return function_dart(&binding, project);
    }
    if let Some(key) = value.strip_prefix("{{").and_then(|v| v.strip_suffix("}}")) {
        let key = key.trim();
        // A callback written where it is given (`actions::inline_callback`): its Dart.
        if let Some(code) = key.strip_prefix("dart:") { return code.to_string(); }
        // A Widget Builder (crate::import::flutterflow::Reader::widget_builder): a closure building its component, its
        // arguments the builder's parameters.
        if let Some(spec) = key.strip_prefix("builder:").and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok()) {
            let Some(c) = spec.get("component").and_then(serde_json::Value::as_u64).and_then(|id| project.components.iter().find(|c| c.id == id)) else { return "() => const SizedBox()".into() };
            let params: Vec<String> = spec.get("params").and_then(serde_json::Value::as_array).map(|a| a.iter().filter_map(|p| p.as_str().map(crate::export::codegen::camel)).collect()).unwrap_or_default();
            let declared = &c.root.inspector.component_parameters;
            let given = spec.get("args").and_then(serde_json::Value::as_object).cloned().unwrap_or_default();
            let mut args: Vec<String> = given.iter().filter_map(|(name, v)| {
                // A value for a parameter the component no longer has: not passed (it wouldn't compile).
                if !declared.iter().any(|d| d.name == *name) { return None; }
                let v = v.as_str()?;
                let dart = match v.strip_prefix("{{builderparam:").and_then(|r| r.strip_suffix("}}")) {
                    Some(param) => crate::export::codegen::camel(param),
                    None => {
                        let d = declared.iter().find(|d| d.name == *name);
                        let ty = d.map(|d| d.ty.dart().to_string()).unwrap_or_else(|| "dynamic".into());
                        value_dart(v, &Parameter { name: name.clone(), ty, is_list: d.is_some_and(|d| d.is_list), nullable: true }, project)
                    }
                };
                Some(format!("{}: {dart}", crate::export::codegen::camel(name)))
            }).collect();
            // The parameters given nothing: their defaults, as an instance of the component placed on a page gets them
            // (GemLuxe's ImageComponent and DetailComponent, built for a custom widget, missed their required ones).
            for d in declared.iter().filter(|d| !given.contains_key(&d.name)) {
                let value = match d.ty {
                    crate::core::model::VarType::ChildWidget => "const SizedBox.shrink()".to_string(),
                    crate::core::model::VarType::Action => format!("({}) async {{}}", d.action_args.iter().enumerate().map(|(i, _)| "_".repeat(i + 1)).collect::<Vec<_>>().join(", ")),
                    _ if d.is_list => crate::export::codegen::list_literal(d.ty, &d.default),
                    _ => crate::export::codegen::state_literal(d.ty, &d.default),
                };
                args.push(format!("{}: {value}", crate::export::codegen::camel(&d.name)));
            }
            return format!("({}) => {}({})", params.join(", "), n.component_class(&c.name), args.join(", "));
        }
        // An action block given as a callback (a custom action's Action argument): a function running it with its
        // arguments.
        if let Some(name) = key.strip_prefix("block:") {
            // A callback's block is named for it alone (`ff_import_actions::callback_block`): a page's or component's
            // own is a method of its State.
            let Some(block) = project.action_blocks.iter().find(|b| b.name == name.trim()) else { return "null".into() };
            let params: Vec<String> = block.params.iter().map(|v| crate::export::codegen::camel(&v.name)).collect();
            let passed: String = params.iter().map(|p| format!(", {p}: {p}")).collect();
            return format!("({}) async {{ await {}(context{passed}); }}", params.join(", "), crate::action::block_callee(project, &block.name, block.page));
        }
        // A code expression (crate::action::code_expr): its names read as `{{name}}` is; one that can't be read is an error of
        // the project (crate::core::diagnostics), written null.
        if let Some(source) = crate::action::code_expr::of_key(key) {
            return match crate::action::code_expr::parse(source) {
                Ok(e) => crate::action::code_expr::dart(&e, &|name: &str| value_dart(&format!("{{{{{name}}}}}"), &Parameter::default(), project)),
                Err(_) => "null".into(),
            };
        }
        // A widget's value ({{widget:57}}).
        if let Some(id) = crate::editor::data::variable_sources::widget_ref(key) {
            return crate::editor::data::variable_sources::widget_value_dart(id, project);
        }
        if let Some(name) = key.strip_prefix("env.") {
            if project.env_values.iter().any(|v|v.name==name && !v.private) {
                return format!("{dev_environment}().{}",crate::export::codegen::camel(name), dev_environment = n.dev_environment);
            }
        }
        if project
            .app_state
            .iter()
            .chain(&project.constants)
            .any(|v| v.name == key)
        {
            return crate::export::codegen::app_state_value(&crate::export::codegen::camel(key));
        }
        return key
            .split('.')
            .map(crate::export::codegen::camel)
            .collect::<Vec<_>>()
            .join(".");
    }
    if value.is_empty() && p.nullable {
        return "null".into();
    }
    if p.is_list {
        return if value.trim_start().starts_with('[') {
            value.into()
        } else {
            "[]".into()
        };
    }
    // One of the project's enums: its element (a text isn't one: Ultimate Widget Pack's RadialBarCorner took '').
    if let Some(e) = project.enums.iter().find(|e| crate::export::codegen::pascal(&e.name) == p.ty.trim_end_matches('?')) {
        let class = crate::export::codegen::pascal(&e.name);
        let element = value.trim().rsplit('.').next().unwrap_or_default();
        return match e.values.iter().find(|v| v.as_str() == element) {
            Some(v) => format!("{class}.{v}"),
            None if p.nullable => "null".into(),
            None => format!("{class}.values.first"),
        };
    }
    match p.ty.as_str() {
        "int" => value.parse::<i64>().unwrap_or(0).to_string(),
        "double" => format!(
            "{:?}",
            value
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .unwrap_or(0.0)
        ),
        "bool" => (value == "true").to_string(),
        "DateTime" => format!(
            "DateTime.parse({})",
            quote(if value.is_empty() {
                "2000-01-01"
            } else {
                value
            })
        ),
        "Color" => {
            let s = value
                .trim_start_matches('#')
                .trim_start_matches("0x")
                .chars()
                .filter(|c| c.is_ascii_hexdigit())
                .collect::<String>();
            format!(
                "Color(0x{})",
                if s.len() == 6 {
                    format!("FF{s}")
                } else if s.len() == 8 {
                    s
                } else {
                    "00000000".into()
                }
            )
        }
        _ => string_dart(value, project),
    }
}
pub fn function_dart(binding: &FunctionValue, project: &Project) -> String {
    let Some(file) = find(project, "Functions", &binding.name) else {
        return "null".into();
    };
    let args = file
        .parameters
        .iter()
        .map(|p| {
            value_dart(
                binding.args.get(&p.name).map(String::as_str).unwrap_or(""),
                p,
                project,
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("functions.{}({args})", file.name)
}
pub fn action_dart(call: &ActionCall, project: &Project) -> String {
    let category = if call.kind == "custom_function" {
        "Functions"
    } else {
        "Actions"
    };
    let Some(file) = find(project, category, call.get("name")) else {
        return "null".into();
    };
    let mut args = vec![];
    if category == "Actions" && file.include_context {
        args.push("context".into());
    }
    args.extend(
        file.parameters
            .iter()
            .map(|p| {
                argument_dart(call.get(&format!("arg:{}", p.name)), p, project)
            }),
    );
    format!(
        "{}{}.{}({})",
        if category == "Actions" { "await " } else { "" },
        if category == "Actions" {
            "actions"
        } else {
            "functions"
        },
        file.name,
        args.join(", ")
    )
}
pub fn value_uses(value: &str, file: &SourceFile) -> bool {
    decode(value).is_some_and(|b| {
        file.category == "Functions"
            && (b.name == file.name || b.args.values().any(|v| value_uses(v, file)))
    })
}

pub fn rename_references(project: &mut Project, category: &str, old: &str, new: &str) {
    crate::editor::code::file_editor::rename_source(project, category, old, new);
    fn value(v: &mut String, category: &str, old: &str, new: &str) {
        if let Some(mut b) = decode(v) {
            if category == "Functions" && b.name == old {
                b.name = new.into();
            }
            for v in b.args.values_mut() {
                value(v, category, old, new);
            }
            *v = encode(&b);
        }
    }
    fn actions(list: &mut [Action], category: &str, old: &str, new: &str) {
        for a in list {
            if let Action::Do(c) = a {
                if ((category == "Actions" && c.kind == "custom_action")
                    || (category == "Functions" && c.kind == "custom_function"))
                    && c.get("name") == old
                {
                    c.params.insert("name".into(), new.into());
                }
                for v in c.params.values_mut() {
                    value(v, category, old, new);
                }
            }
            for i in 0..a.branches().len() {
                if let Some(branch) = a.branch_mut(i) {
                    actions(branch, category, old, new);
                }
            }
        }
    }
    for p in &mut project.pages {
        actions(&mut p.on_load, category, old, new);
        actions(&mut p.on_dispose, category, old, new);
    }
    for root in project
        .pages
        .iter_mut()
        .map(|p| &mut p.root)
        .chain(project.components.iter_mut().map(|c| &mut c.root))
    {
        root.walk_mut(&mut |n| {
            if category == "Widgets" && n.props.custom_name() == old {
                *n.props.custom_name_mut() = new.into();
                if n.name == old {
                    n.name = new.into();
                }
            }
            value(n.props.text_mut(), category, old, new);
            for v in n.props.custom_args_mut().values_mut() {
                value(v, category, old, new);
            }
            for flow in &mut n.flows {
                actions(&mut flow.actions, category, old, new);
            }
        });
    }
}

/// A reproducible project for checking export and the custom-code editing screens.
pub fn sample_project() -> Project {
    let mut project = Project::blank("Custom Code Demo");
    let mut function = new_file(&project, "Functions");
    function.name = "greeting".into();
    function.parameters.push(Parameter {
        name: "name".into(),
        ..Default::default()
    });
    update_signature(&mut function);
    function.source = function
        .source
        .replace("return '';", "return 'Bonjour $name';");
    project.custom_code.push(function);
    let mut action = new_file(&project, "Actions");
    action.name = "uppercaseMessage".into();
    action.return_type = "String".into();
    action.parameters.push(Parameter {
        name: "message".into(),
        ..Default::default()
    });
    update_signature(&mut action);
    action.source = action
        .source
        .replace("return null;", "return message.toUpperCase();")
        .replace("return '';", "return message.toUpperCase();");
    project.custom_code.push(action);
    let mut widget = new_file(&project, "Widgets");
    widget.name = "WelcomeCard".into();
    widget.parameters.push(Parameter {
        name: "caption".into(),
        ..Default::default()
    });
    update_signature(&mut widget);
    widget.source = widget.source.replace("return const SizedBox.shrink();", "return Container(width: width, height: height, color: Colors.deepPurple.shade50, alignment: Alignment.center, child: Text(caption, style: const TextStyle(color: Colors.deepPurple)));");
    project.custom_code.push(widget);
    let text = Node::new(Kind::Text).with(|p| {
        *p.text_mut() = encode(&FunctionValue {
            name: "greeting".into(),
            args: [("name".into(), "Ada".into())].into(),
        })
    });
    let card = Node::new(Kind::CustomWidget).with(|p| {
        *p.custom_name_mut() = "WelcomeCard".into();
        p.custom_args_mut()
            .insert("caption".into(), "Widget personnalisé".into());
        p.width_mode = SizeMode::Fixed;
        p.width = 280.0;
        p.height_mode = SizeMode::Fixed;
        p.height = 90.0;
    });
    let mut button = Node::new(Kind::Button).with(|p| *p.text_mut() = "Tester l’action".into());
    let mut call = crate::action::new_call(crate::action::def("custom_action").unwrap());
    call.params.insert("name".into(), "uppercaseMessage".into());
    call.params
        .insert("arg:message".into(), "Test réussi".into());
    call.output = "actionResult".into();
    button.flows.push(ActionFlow {
        trigger: Trigger::OnTap,
        actions: vec![
            Action::Do(call),
            Action::ShowSnackBar {
                message: "{{actionResult}}".into(),
                millis: 4000,
            },
        ],
    });
    project.pages[0].root = Node::new(Kind::Column)
        .with(|p| {
            *p.spacing_mut() = 24.0;
            p.padding = [24.0; 4];
        })
        .kids(vec![text, card, button]);
    project
}
