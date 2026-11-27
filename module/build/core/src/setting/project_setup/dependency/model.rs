//! PROJECT SETUP › Project Dependencies, what the page edits and what the export does with it
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/06-project-dependencies).
//!
//! - Custom pub dependencies (`deps.custom`, rows `[name, constraint]` or `[name, "", source]` for a git or local
//!   path source written as YAML): checked as the original checks them, written to pubspec.yaml (`^1.2.3`, `1.2.3`,
//!   a range, `any`, or the source's YAML block).
//! - Custom class sources (`deps.classes`, rows `[uri, uri]`): library URIs exported by the generated
//!   `custom_classes.dart`.
//! - FullApp libraries (`deps.libraries`, rows `[name, project id, version]`): another local FullApp project
//!   published as a library (`lib.project_id`, `lib.published`, a copy of its content per version in
//!   `lib.release.<version>`). The dependent project keeps a copy of the library's content at the version chosen
//!   (`deps.library.<id>`), its pages' paths and nav bar items (`deps.library_pages`); the export adds the library's
//!   pages, components, custom code, pub dependencies and configuration file snippets to the app (`with_libraries`).
//! - « Dependencies are up to date » compares what pubspec.yaml depends on with what was last resolved
//!   (`deps.resolved`, written by « Update Dependencies »).
//! - pub.dev: suggestions and versions from its public API (`curl`, no credentials), kept in a local cache; an index
//!   embedded in the binary (`dependencies_pub_index.json`, read from pub.dev and the pub cache on 21/11/2026) answers
//!   offline and whenever the settings states are rendered (`settings_parity::rendering`), so they stay the same.
use crate::core::model::{Kind, Node, Project};
use crate::core::project_setting as setting;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

/// The version that follows the library project as it is now, published or not.
pub const CURRENT: &str = "current";

// ------------------------------------------------------------------------------------------------ messages

pub const NAME_EMPTY: &str = "Dependency name cannot be empty";
pub const VERSION_EMPTY: &str = "Dependency version cannot be empty. Use \"any\" for no constraint";
/// The original cuts it (« …and can... »); FullApp says it whole.
pub const NAME_CHARS: &str = "Dependency name must contain only letters, numbers, and underscores, and cannot start with a number.";
pub const NAME_LOWER: &str = "Dependency name must be lowercase.";
pub const NO_PACKAGES: &str = "No packages found.";
pub const SOURCE_KIND: &str = "A custom source needs a git: or path: entry.";
pub fn invalid_constraint(c: &str) -> String { format!("Invalid version constraint: {c}") }
pub fn not_found(name: &str) -> String { format!("Package \"{name}\" was not found on pub.dev \u{2014} check the spelling.") }
pub fn failed_versions(name: &str) -> String { format!("Failed to load versions for \"{name}\".") }
pub fn duplicate(name: &str) -> String { format!("\"{name}\" is already a dependency of this project.") }
pub fn invalid_git(url: &str) -> String { format!("Invalid git URL: {url}. Use an https://, ssh:// or git@ address.") }

pub const CLASS_EMPTY: &str = "Please select a library from the dropdown or enter a library URI.";
pub const CLASS_SCHEME: &str = "Please enter a valid URI with a scheme (e.g., package:, dart:, file:).";
pub const CLASS_PATH: &str = "Package URI must include a path (e.g., package:flutter/material.dart).";
pub const CLASS_DART: &str = "A library URI ends with .dart (e.g., package:flutter/material.dart).";
pub const CLASS_DUPLICATE: &str = "This class source is already added.";
pub fn class_not_dependency(package: &str) -> String {
    format!("Package \"{package}\" isn't a dependency of this project: add it under Custom Pub Dependencies first.")
}

pub const LIBRARY_FAILED: &str = "Failed to add the library. Missing or insufficient permissions.";
pub const LIBRARY_DUPLICATE: &str = "This library is already a dependency of this project.";
pub const PATH_EMPTY: &str = "Path cannot be empty.";
pub const PATH_CHARS: &str = "Path can only contain letters, numbers, -, _ and /.";
pub const PATH_TAKEN: &str = "Another page of this app already uses this path.";

// ------------------------------------------------------------------------------------------------ pub dependencies

#[derive(Clone, Debug, PartialEq, Default)]
pub struct PubDep {
    pub name: String,
    /// `^1.2.3`, `1.2.3`, a range or `any` (empty with a custom source).
    pub constraint: String,
    /// A custom source's YAML under the name (`git:\n  url: …`), empty for pub.dev.
    pub source: String,
}

impl PubDep {
    /// What the Version column shows: the constraint, or the custom source's kind (« Git », « Path »).
    pub fn version_label(&self) -> String {
        match source_kind(&self.source) {
            Some(kind) => kind.to_string(),
            None if self.constraint.trim().is_empty() => "any".into(),
            None => self.constraint.clone(),
        }
    }
    /// The text the dialog edits: `name: constraint`, or the name then the source's YAML.
    pub fn text(&self) -> String {
        if self.source.trim().is_empty() { format!("{}: {}", self.name, self.constraint) } else { custom_text(&self.name, &self.source) }
    }
}

/// The project's custom pub dependencies (rows `[name, constraint]` as before, `[name, "", source]` for a custom source).
pub fn pub_deps(p: &Project) -> Vec<PubDep> {
    setting::deps::CUSTOM.rows(p).into_iter().filter_map(|r| {
        let name = r.first()?.trim().to_string();
        if name.is_empty() { return None; }
        Some(PubDep { name, constraint: r.get(1).map(|s| s.trim().to_string()).unwrap_or_default(), source: r.get(2).cloned().unwrap_or_default() })
    }).collect()
}
pub fn set_pub_deps(p: &mut Project, deps: &[PubDep]) {
    let rows: Vec<Vec<String>> = deps.iter().map(|d| if d.source.trim().is_empty() { vec![d.name.clone(), d.constraint.clone()] }
        else { vec![d.name.clone(), String::new(), d.source.clone()] }).collect();
    setting::deps::CUSTOM.set_rows(p, &rows);
}

/// « Git », « Path », « Hosted » or « SDK »: the first key of a custom source.
pub fn source_kind(source: &str) -> Option<&'static str> {
    let first = source.lines().map(str::trim).find(|l| !l.is_empty())?;
    let key = first.split(':').next().unwrap_or("").trim();
    Some(match key { "git" => "Git", "path" => "Path", "hosted" => "Hosted", "sdk" => "SDK", _ => return None })
}

/// The name of a dependency: letters, digits and underscores, not starting with a digit, in lower case.
pub fn name_error(name: &str) -> Option<&'static str> {
    if name.is_empty() { return Some(NAME_EMPTY); }
    if name.starts_with(|c: char| c.is_ascii_digit()) || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return Some(NAME_CHARS); }
    if name.chars().any(|c| c.is_ascii_uppercase()) { return Some(NAME_LOWER); }
    None
}

/// A semantic version (`1.2.3`, `6.1.0-dev.1`, `6.1.5+1`).
pub fn version_valid(v: &str) -> bool {
    let (core, rest) = match v.find(['-', '+']) { Some(i) => (&v[..i], &v[i..]), None => (v, "") };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 || !parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())) { return false; }
    let ident = |s: &str| !s.is_empty() && s.split('.').all(|i| !i.is_empty() && i.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    match rest.split_once('+') {
        Some((pre, build)) => (pre.is_empty() || pre.strip_prefix('-').is_some_and(ident)) && ident(build),
        None => rest.is_empty() || rest.strip_prefix('-').is_some_and(ident),
    }
}

/// A version constraint pub accepts: `any`, `1.2.3`, `^1.2.3`, or bounds (`>=1.2.3 <2.0.0`).
pub fn constraint_valid(c: &str) -> bool {
    let c = c.trim();
    if c == "any" { return true; }
    if let Some(v) = c.strip_prefix('^') { return version_valid(v.trim()); }
    let parts: Vec<&str> = c.split_whitespace().collect();
    if parts.is_empty() || parts.len() > 2 { return false; }
    if parts.len() == 1 && version_valid(parts[0]) { return true; }
    parts.iter().all(|p| {
        let v = p.strip_prefix(">=").or_else(|| p.strip_prefix("<=")).or_else(|| p.strip_prefix('>')).or_else(|| p.strip_prefix('<'));
        v.is_some_and(|v| version_valid(v))
    })
}

/// `name: constraint` (the dialog's field, pub.dev): the name and the constraint, or the original's message.
pub fn parse_hosted(text: &str) -> Result<(String, String), String> {
    let t = text.trim();
    if t.is_empty() { return Err(NAME_EMPTY.into()); }
    let (name, rest) = match t.split_once(':') { Some((n, r)) => (n.trim(), Some(r.trim())), None => (t, None) };
    if let Some(e) = name_error(name) { return Err(e.into()); }
    let Some(constraint) = rest.filter(|r| !r.is_empty()) else { return Err(VERSION_EMPTY.into()) };
    if !constraint_valid(constraint) { return Err(invalid_constraint(constraint)); }
    Ok((name.to_string(), constraint.to_string()))
}

/// The name typed so far (before `:`), for the pub.dev suggestions.
pub fn typed_name(text: &str) -> String {
    text.split(':').next().unwrap_or("").trim().to_string()
}

/// A git URL: `https://`, `http://`, `ssh://`, `git://`, `file://` with something after, or `user@host:path`.
pub fn git_url_valid(url: &str) -> bool {
    let url = url.trim();
    if url.is_empty() || url.contains(char::is_whitespace) { return false; }
    for scheme in ["https://", "http://", "ssh://", "git://", "file://"] {
        if let Some(rest) = url.strip_prefix(scheme) {
            let host = rest.split('/').next().unwrap_or("");
            return !rest.is_empty() && (scheme == "file://" || (!host.is_empty() && host.contains(|c: char| c.is_ascii_alphanumeric())));
        }
    }
    match url.split_once('@').and_then(|(user, rest)| Some((user, rest.split_once(':')?))) {
        Some((user, (host, path))) => !user.is_empty() && !host.is_empty() && !path.is_empty() && !host.contains('/'),
        None => false,
    }
}

/// The text of a custom source: the name then its YAML, indented under it.
pub fn custom_text(name: &str, source: &str) -> String {
    let mut out = format!("{name}:");
    for line in source.lines() { out.push_str(&format!("\n  {line}")); }
    out
}

/// A custom source typed in the dialog (`mon_paquet:\n  git:\n    url: …`): its name and its YAML (the lines under the
/// name, unindented), or the message.
pub fn parse_custom(text: &str) -> Result<(String, String), String> {
    let mut lines = text.lines().skip_while(|l| l.trim().is_empty());
    let Some(first) = lines.next() else { return Err(NAME_EMPTY.into()) };
    let (name, inline) = match first.split_once(':') { Some((n, r)) => (n.trim(), r.trim()), None => (first.trim(), "") };
    if let Some(e) = name_error(name) { return Err(e.into()); }
    let body: Vec<&str> = lines.collect();
    let indent = body.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    let mut source: String = body.iter().map(|l| if l.len() >= indent { &l[indent..] } else { l.trim_start() }).map(str::trim_end).collect::<Vec<_>>().join("\n");
    source = source.trim_matches('\n').to_string();
    if source.trim().is_empty() {
        // `name: any` or `name: ^1.0.0` on one line: a pub.dev constraint, not a custom source.
        if inline.is_empty() { return Err(VERSION_EMPTY.into()); }
        return Err(SOURCE_KIND.into());
    }
    if !inline.is_empty() { return Err(SOURCE_KIND.into()); }
    let docs = yaml_rust2::YamlLoader::load_from_str(&source).map_err(|e| format!("Invalid YAML: {e}"))?;
    let Some(yaml_rust2::Yaml::Hash(map)) = docs.into_iter().next() else { return Err(SOURCE_KIND.into()) };
    let key = |k: &str| map.get(&yaml_rust2::Yaml::String(k.into()));
    if let Some(git) = key("git") {
        let url = match git {
            yaml_rust2::Yaml::String(u) => u.clone(),
            yaml_rust2::Yaml::Hash(g) => g.get(&yaml_rust2::Yaml::String("url".into())).and_then(|u| u.as_str()).unwrap_or("").to_string(),
            _ => String::new(),
        };
        if !git_url_valid(&url) { return Err(invalid_git(&url)); }
    } else if let Some(path) = key("path") {
        if path.as_str().is_none_or(|s| s.trim().is_empty()) { return Err("A path dependency needs a folder path.".into()); }
    } else if key("hosted").is_none() && key("sdk").is_none() {
        return Err(SOURCE_KIND.into());
    }
    Ok((name.to_string(), source))
}

/// The custom sources' blocks for pubspec.yaml's `dependencies:` (each replaces a line the generator wrote for the same
/// package).
pub fn apply_custom_sources(project: &Project, deps: &mut String) {
    for d in pub_deps(project).into_iter().filter(|d| !d.source.trim().is_empty() && name_error(&d.name).is_none()) {
        let mut out = String::new();
        let mut skipping = false;
        for line in deps.lines() {
            if line.starts_with(&format!("  {}:", d.name)) { skipping = true; continue; }
            if skipping && line.starts_with("    ") { continue; }
            skipping = false;
            out.push_str(line);
            out.push('\n');
        }
        out.push_str(&format!("  {}:\n", d.name));
        for line in d.source.lines() { out.push_str(&format!("    {line}\n")); }
        *deps = out;
    }
}

/// The packages pubspec.yaml depends on (the export's `dependencies:`), without the Flutter SDK's and the project's own
/// custom ones (their own tab): each with its version, « Bundled » for a local path, « Git » for a repository.
pub fn used_packages(p: &Project) -> Vec<(String, String)> {
    let merged = with_libraries(p);
    let text = crate::export::codegen::pubspec(&merged).text;
    let own: Vec<String> = pub_deps(p).into_iter().map(|d| d.name).collect();
    let mut out: Vec<(String, String)> = vec![];
    let mut inside = false;
    let mut current: Option<usize> = None;
    for line in text.lines() {
        if !line.starts_with(' ') { inside = line.trim_end() == "dependencies:"; current = None; continue; }
        if !inside { continue; }
        if let Some(rest) = line.strip_prefix("  ").filter(|r| !r.starts_with(' ')) {
            let (name, version) = rest.split_once(':').map(|(n, v)| (n.trim(), v.trim())).unwrap_or((rest.trim(), ""));
            current = None;
            if matches!(name, "flutter" | "flutter_localizations") || own.iter().any(|o| o == name) { continue; }
            out.push((name.to_string(), version.trim_matches(['\'', '"']).to_string()));
            current = Some(out.len() - 1);
        } else if let Some(i) = current {
            let key = line.trim().split(':').next().unwrap_or("");
            if out[i].1.is_empty() || out[i].1 == "Git" || out[i].1 == "Bundled" {
                match key { "git" => out[i].1 = "Git".into(), "path" => out[i].1 = "Bundled".into(), "sdk" => out[i].1 = "SDK".into(), _ => {} }
            }
        }
    }
    // The Flutter SDK's own packages (flutter_web_plugins…) aren't packages to fetch.
    out.retain(|(_, v)| v != "SDK");
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

// ------------------------------------------------------------------------------------------------ class sources

pub fn class_sources(p: &Project) -> Vec<String> {
    setting::deps::CLASSES.rows(p).into_iter().filter_map(|r| r.get(1).filter(|s| !s.trim().is_empty()).or(r.first()).map(|s| s.trim().to_string()))
        .filter(|s| !s.is_empty()).collect()
}
pub fn set_class_sources(p: &mut Project, uris: &[String]) {
    setting::deps::CLASSES.set_rows(p, &uris.iter().map(|u| vec![u.clone(), u.clone()]).collect::<Vec<_>>());
}

/// The original's three checks of a class source URI, then FullApp's own (the package must be one the export depends
/// on, the library a `.dart` file, no duplicate), so the exported code compiles. `except` is the row being edited.
pub fn class_source_error(p: &Project, uri: &str, except: Option<usize>) -> Option<String> {
    let uri = uri.trim();
    if uri.is_empty() { return Some(CLASS_EMPTY.into()); }
    let Some((scheme, path)) = uri.split_once(':') else { return Some(CLASS_SCHEME.into()) };
    if scheme.is_empty() || !scheme.starts_with(|c: char| c.is_ascii_alphabetic()) || !scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
        || uri.contains(char::is_whitespace) {
        return Some(CLASS_SCHEME.into());
    }
    if scheme == "package" {
        let Some((package, file)) = path.split_once('/').filter(|(p, f)| !p.is_empty() && !f.is_empty()) else { return Some(CLASS_PATH.into()) };
        if !file.ends_with(".dart") { return Some(CLASS_DART.into()); }
        let known = package == "flutter" || package == "flutter_localizations" || used_packages(p).iter().any(|(n, _)| n == package)
            || pub_deps(p).iter().any(|d| d.name == package);
        if !known { return Some(class_not_dependency(package)); }
    } else if path.is_empty() {
        return Some(CLASS_SCHEME.into());
    }
    if class_sources(p).iter().enumerate().any(|(i, u)| Some(i) != except && u == uri) { return Some(CLASS_DUPLICATE.into()); }
    None
}

// ------------------------------------------------------------------------------------------------ libraries

/// A configuration file snippet of a library (an entry of its Configuration Files: Runner.entitlements…).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snippet {
    /// The file's path in the export (`ios/Runner/Runner.entitlements`).
    pub path: String,
    /// The entry's kind (`entitlement`, `property`, `activity`…).
    pub kind: String,
    pub name: String,
    pub value: String,
}

impl Snippet {
    pub fn file(&self) -> &str { self.path.rsplit('/').next().unwrap_or(&self.path) }
    /// « Entitlement », « Property »…
    pub fn kind_label(&self) -> String {
        let mut c = self.kind.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }
}

/// What a library brings to the projects that depend on it, at one version.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryContent {
    pub pages: Vec<crate::core::model::Page>,
    pub components: Vec<crate::core::model::Component>,
    pub custom_code: Vec<crate::editor::data::sources::SourceFile>,
    /// Its custom pub dependencies (`deps.custom` rows).
    pub deps: Vec<Vec<String>>,
    pub snippets: Vec<Snippet>,
}

impl LibraryContent {
    pub fn widgets(&self) -> Vec<&str> { self.code("Widgets") }
    pub fn actions(&self) -> Vec<&str> { self.code("Actions") }
    pub fn code(&self, category: &str) -> Vec<&str> {
        self.custom_code.iter().filter(|f| f.category == category && !f.exclude).map(|f| f.name.as_str()).collect()
    }
}

/// A project's content as a library: its pages, components, Dart custom code, custom pub dependencies and
/// configuration file entries.
pub fn content_of(p: &Project) -> LibraryContent {
    let config = crate::editor::code::file_editor::configuration(p);
    let mut snippets = vec![];
    for (path, file) in &config.files {
        for e in &file.entries { snippets.push(Snippet { path: path.clone(), kind: e.kind.clone(), name: e.name.clone(), value: e.value.clone() }); }
    }
    LibraryContent {
        pages: p.pages.clone(),
        components: p.components.clone(),
        custom_code: p.custom_code.iter().filter(|f| matches!(f.category.as_str(), "Actions" | "Widgets" | "Functions")).cloned().collect(),
        deps: setting::deps::CUSTOM.rows(p),
        snippets,
    }
}

/// A library project's id (`waveform-display-qz4b4f`), set when it is first published.
pub fn project_id(p: &Project) -> Option<String> {
    setting::lib::PROJECT_ID.raw(p).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// A new project id: the name in lower case with dashes, then six letters and digits (`waveform-display-qz4b4f`).
pub fn new_project_id(name: &str) -> String {
    let slug: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let slug = slug.split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
    let mut seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(7) as u64 ^ crate::core::model::new_id();
    let suffix: String = (0..6).map(|_| {
        seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
        b"abcdefghijklmnopqrstuvwxyz0123456789"[(seed % 36) as usize] as char
    }).collect();
    format!("{}-{suffix}", if slug.is_empty() { "library" } else { &slug })
}

/// The library's name as the dependent shows it: its id without the suffix, in words (« Waveform Display »).
pub fn display_name(id: &str) -> String {
    let mut parts: Vec<&str> = id.split('-').filter(|s| !s.is_empty()).collect();
    if parts.len() > 1 && parts.last().is_some_and(|s| s.len() == 6 && s.chars().all(|c| c.is_ascii_alphanumeric())) { parts.pop(); }
    parts.iter().map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() })
        .collect::<Vec<_>>().join(" ")
}

pub fn version_key(v: &str) -> (Vec<u64>, bool, String) {
    let (core, rest) = match v.find(['-', '+']) { Some(i) => (&v[..i], &v[i..]), None => (v, "") };
    (core.split('.').map(|p| p.parse().unwrap_or(0)).collect(), !rest.starts_with('-'), rest.to_string())
}

/// The versions published, newest first.
pub fn published_versions(p: &Project) -> Vec<String> {
    let mut v: Vec<String> = setting::lib::PUBLISHED.rows(p).into_iter().filter_map(|r| r.first().cloned()).filter(|s| !s.is_empty()).collect();
    v.sort_by_key(|s| std::cmp::Reverse(version_key(s)));
    v.dedup();
    v
}

/// Publish the project as it is now as a new version of the library (Publish as Library › Commit Changes and Publish).
pub fn publish(p: &mut Project, version: &str, description: &str) -> Result<(), String> {
    let version = version.trim();
    if !version_valid(version) { return Err(format!("\"{version}\" is not a version (e.g. 1.0.0).")); }
    if published_versions(p).iter().any(|v| v == version) { return Err(format!("Version {version} is already published.")); }
    if project_id(p).is_none() { let id = new_project_id(&p.name); setting::lib::PROJECT_ID.set(p, id); }
    let content = content_of(p);
    setting::lib::release(version).set(p, serde_json::to_string(&content).map_err(|e| e.to_string())?);
    let mut published = setting::lib::PUBLISHED.rows(p);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    published.push(vec![version.to_string(), now.to_string(), description.trim().to_string()]);
    setting::lib::PUBLISHED.set_rows(p, &published);
    Ok(())
}

/// A library's content at a version (`current`: as the project is now).
pub fn release(library: &Project, version: &str) -> Option<LibraryContent> {
    if version == CURRENT { return Some(content_of(library)); }
    setting::lib::release(version).parse(library)
}

/// A library a project depends on.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LibraryDep { pub name: String, pub id: String, pub version: String }

pub fn library_deps(p: &Project) -> Vec<LibraryDep> {
    setting::deps::LIBRARIES.rows(p).into_iter().filter_map(|r| {
        let name = r.first().cloned().unwrap_or_default();
        let id = r.get(1).cloned().unwrap_or_default();
        if name.trim().is_empty() && id.trim().is_empty() { return None; }
        Some(LibraryDep { name: if name.trim().is_empty() { display_name(&id) } else { name }, id, version: r.get(2).cloned().unwrap_or_default() })
    }).collect()
}
pub fn set_library_deps(p: &mut Project, deps: &[LibraryDep]) {
    setting::deps::LIBRARIES.set_rows(p, &deps.iter().map(|d| vec![d.name.clone(), d.id.clone(), d.version.clone()]).collect::<Vec<_>>());
}

/// The content kept for a library the project depends on (the version chosen, as it was copied).
pub fn vendored(p: &Project, id: &str) -> Option<LibraryContent> {
    setting::deps::library(id).parse(p)
}
pub fn set_vendored(p: &mut Project, id: &str, content: &LibraryContent) {
    setting::deps::library(id).store(p, content);
}

/// Add a library project as a dependency, at its latest published version (`current` while it has none); its index.
pub fn add_library(p: &mut Project, library: &Project) -> Result<usize, String> {
    let Some(id) = project_id(library) else { return Err(LIBRARY_FAILED.into()) };
    if project_id(p).as_deref() == Some(id.as_str()) { return Err(LIBRARY_FAILED.into()); }
    let mut deps = library_deps(p);
    if deps.iter().any(|d| d.id == id) { return Err(LIBRARY_DUPLICATE.into()); }
    let version = published_versions(library).into_iter().next().unwrap_or_else(|| CURRENT.into());
    let content = release(library, &version).ok_or(LIBRARY_FAILED)?;
    deps.push(LibraryDep { name: display_name(&id), id: id.clone(), version });
    set_library_deps(p, &deps);
    set_vendored(p, &id, &content);
    Ok(deps.len() - 1)
}

/// Choose another version of a library (its content copied again from the library project).
pub fn set_library_version(p: &mut Project, index: usize, library: &Project, version: &str) -> Result<(), String> {
    let mut deps = library_deps(p);
    let Some(dep) = deps.get_mut(index) else { return Err("No such library.".into()) };
    let content = release(library, version).ok_or_else(|| format!("Version {version} of {} is not available.", dep.name))?;
    dep.version = version.to_string();
    let id = dep.id.clone();
    set_library_deps(p, &deps);
    set_vendored(p, &id, &content);
    Ok(())
}

/// Copy a library's content again at the version chosen (Update Dependencies: `current` follows the library project).
pub fn refresh_library(p: &mut Project, library: &Project) -> bool {
    let Some(id) = project_id(library) else { return false };
    let Some(dep) = library_deps(p).into_iter().find(|d| d.id == id) else { return false };
    match release(library, &dep.version) { Some(content) => { set_vendored(p, &id, &content); true } None => false }
}

/// Remove a library: its row, its copy and its pages' settings.
pub fn remove_library(p: &mut Project, index: usize) {
    let mut deps = library_deps(p);
    if index >= deps.len() { return; }
    let dep = deps.remove(index);
    set_library_deps(p, &deps);
    setting::deps::library(&dep.id).clear(p);
    let pages: Vec<Vec<String>> = setting::deps::LIBRARY_PAGES.rows(p).into_iter().filter(|r| r.first() != Some(&dep.id)).collect();
    if pages.is_empty() { setting::deps::LIBRARY_PAGES.clear(p); } else { setting::deps::LIBRARY_PAGES.set_rows(p, &pages); }
}

/// A library page's settings in this project: its Path and its Nav Bar item.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PageSettings { pub path: String, pub show: bool, pub label: String, pub icon: String, pub different: bool, pub active_icon: String }

/// The path a library page gets at first: its name in camelCase (« WaveformDemo » → « waveformDemo »).
pub fn default_path(page: &str) -> String {
    crate::core::model::route_for(page).trim_start_matches('/').to_string()
}

pub fn page_settings(p: &Project, id: &str, page: &str) -> PageSettings {
    let row = setting::deps::LIBRARY_PAGES.rows(p).into_iter().find(|r| r.first().map(String::as_str) == Some(id) && r.get(1).map(String::as_str) == Some(page));
    let col = |r: &Option<Vec<String>>, i: usize| r.as_ref().and_then(|r| r.get(i).cloned()).unwrap_or_default();
    let path = col(&row, 2);
    PageSettings {
        path: if path.is_empty() { default_path(page) } else { path },
        show: col(&row, 3) == "true",
        label: col(&row, 4),
        icon: col(&row, 5),
        different: col(&row, 6) == "true",
        active_icon: col(&row, 7),
    }
}
pub fn set_page_settings(p: &mut Project, id: &str, page: &str, s: &PageSettings) {
    let mut all: Vec<Vec<String>> = setting::deps::LIBRARY_PAGES.rows(p).into_iter().filter(|r| !(r.first().map(String::as_str) == Some(id) && r.get(1).map(String::as_str) == Some(page))).collect();
    all.push(vec![id.into(), page.into(), s.path.clone(), s.show.to_string(), s.label.clone(), s.icon.clone(), s.different.to_string(), s.active_icon.clone()]);
    setting::deps::LIBRARY_PAGES.set_rows(p, &all);
}

/// A library page's path: letters, digits, `-`, `_` and `/` between parts, not another page's.
pub fn path_error(p: &Project, id: &str, page: &str, path: &str) -> Option<&'static str> {
    let path = path.trim();
    if path.is_empty() { return Some(PATH_EMPTY); }
    if path.split('/').any(|part| part.is_empty() || !part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')) { return Some(PATH_CHARS); }
    let route = format!("/{path}");
    if p.pages.iter().any(|pg| pg.route == route) { return Some(PATH_TAKEN); }
    for dep in library_deps(p) {
        let Some(content) = vendored(p, &dep.id) else { continue };
        if content.pages.iter().any(|pg| !(dep.id == id && pg.name == page) && page_settings(p, &dep.id, &pg.name).path == path) { return Some(PATH_TAKEN); }
    }
    None
}

/// The project the export writes: the app with each library's pages (their paths and nav bar items), components,
/// custom code, pub dependencies and configuration file snippets. The same project when it has no library.
pub fn with_libraries(project: &Project) -> Cow<'_, Project> {
    if setting::deps::MERGED.is_set(project) { return Cow::Borrowed(project); }
    let libraries: Vec<(LibraryDep, LibraryContent)> = library_deps(project).into_iter().filter_map(|d| { let c = vendored(project, &d.id)?; Some((d, c)) }).collect();
    if libraries.is_empty() { return Cow::Borrowed(project); }
    let mut p = project.clone();
    setting::deps::MERGED.set(&mut p, "true");
    // Ids after every id of the app: two projects number their pages, components and widgets from the same start.
    let mut next = 1;
    for (id, root) in p.owned_roots().into_iter() {
        next = next.max(id + 1);
        root.walk(&mut |n: &Node| next = next.max(n.id + 1));
    }
    let mut take = || { let id = next; next += 1; id };
    let mut rows_custom = setting::deps::CUSTOM.rows(&p);
    let mut config = crate::editor::code::file_editor::configuration(&p);
    for (dep, content) in libraries {
        let mut components: HashMap<u64, u64> = HashMap::new();
        for mut c in content.components {
            if p.components.iter().any(|o| o.name == c.name) { continue; }
            let id = take();
            components.insert(c.id, id);
            c.id = id;
            c.root.walk_mut(&mut |n| n.id = take());
            p.components.push(c);
        }
        let remap = |root: &mut Node, map: &HashMap<u64, u64>| root.walk_mut(&mut |n| {
            if n.kind == Kind::ComponentRef { if let Some(new) = map.get(&n.props.component()) { *n.props.component_mut() = *new; } }
        });
        for c in p.components.iter_mut().filter(|c| components.values().any(|v| *v == c.id)) { remap(&mut c.root, &components); }
        for mut page in content.pages {
            if p.pages.iter().any(|o| o.name == page.name) { continue; }
            let s = page_settings(project, &dep.id, &page.name);
            page.id = take();
            page.root.walk_mut(&mut |n| n.id = take());
            remap(&mut page.root, &components);
            page.route = format!("/{}", s.path);
            page.nav_item = s.show.then(|| crate::core::model::NavItem { label: if s.label.trim().is_empty() { page.name.clone() } else { s.label.clone() }, icon: s.icon.clone() });
            page.nav_style.different_active_icon = s.show && s.different;
            page.nav_style.active_icon = if s.show && s.different { s.active_icon.clone() } else { String::new() };
            p.pages.push(page);
        }
        for file in content.custom_code {
            if p.custom_code.iter().any(|o| o.category == file.category && o.name == file.name) { continue; }
            p.custom_code.push(file);
        }
        for row in content.deps {
            if row.first().is_some_and(|n| !rows_custom.iter().any(|r| r.first() == Some(n))) { rows_custom.push(row); }
        }
        for s in content.snippets {
            let file = config.files.entry(s.path.clone()).or_default();
            if !file.entries.iter().any(|e| e.kind == s.kind && e.value == s.value) {
                file.entries.push(crate::editor::code::file_editor::FileEntry { kind: s.kind, name: s.name, value: s.value });
            }
        }
    }
    setting::deps::CUSTOM.set_rows(&mut p, &rows_custom);
    if config != crate::editor::code::file_editor::configuration(project) { crate::editor::code::file_editor::store(&mut p, &config); }
    crate::setting::app_setting::auth::resolve_library_pages(&mut p);
    Cow::Owned(p)
}

// ------------------------------------------------------------------------------------------------ resolution

/// What « Update Dependencies » resolves: the libraries at their versions and the custom pub dependencies.
pub fn tracked(p: &Project) -> String {
    let libs: Vec<(String, String)> = library_deps(p).into_iter().map(|d| (d.id, d.version)).collect();
    let pubs: Vec<(String, String, String)> = pub_deps(p).into_iter().map(|d| (d.name, d.constraint, d.source)).collect();
    serde_json::to_string(&(libs, pubs)).unwrap_or_default()
}
/// Whether the dependencies were resolved as they are now (a project that never resolved any has none to resolve).
pub fn up_to_date(p: &Project) -> bool {
    let empty = serde_json::to_string(&(Vec::<(String, String)>::new(), Vec::<(String, String, String)>::new())).unwrap_or_default();
    setting::deps::RESOLVED.or(p, &empty) == tracked(p)
}
pub fn mark_resolved(p: &mut Project) {
    let t = tracked(p);
    setting::deps::RESOLVED.set(p, t);
}

// ------------------------------------------------------------------------------------------------ pub.dev

#[derive(Deserialize, Default)]
pub struct Index {
    #[serde(default)]
    pub packages: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub searches: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub libraries: HashMap<String, Vec<String>>,
}

pub fn index() -> &'static Index {
    static INDEX: std::sync::OnceLock<Index> = std::sync::OnceLock::new();
    INDEX.get_or_init(|| serde_json::from_str(include_str!("pub_index.json")).unwrap_or_default())
}

#[derive(Default, Serialize, Deserialize)]
pub struct Cache {
    pub searches: HashMap<String, Vec<String>>,
    /// A package's versions, newest first; empty when pub.dev doesn't know it.
    pub packages: HashMap<String, Vec<String>>,
    #[serde(skip)]
    pub pending: std::collections::HashSet<String>,
    /// What pub.dev could not be asked (offline): not asked again until FullApp restarts.
    #[serde(skip)]
    pub failed: std::collections::HashSet<String>,
    #[serde(skip)]
    pub loaded: bool,
}

pub fn cache() -> &'static std::sync::Mutex<Cache> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<Cache>> = std::sync::OnceLock::new();
    CACHE.get_or_init(Default::default)
}
pub fn cache_file() -> std::path::PathBuf { crate::brand::cache_dir().join("pub-dev.json") }
pub fn with_cache<T>(f: impl FnOnce(&mut Cache) -> T) -> T {
    let mut c = cache().lock().unwrap_or_else(|e| e.into_inner());
    if !c.loaded {
        c.loaded = true;
        if let Some(saved) = std::fs::read_to_string(cache_file()).ok().and_then(|t| serde_json::from_str::<Cache>(&t).ok()) {
            c.searches = saved.searches;
            c.packages = saved.packages;
        }
    }
    f(&mut c)
}
pub fn save_cache(c: &Cache) {
    let _ = std::fs::create_dir_all(crate::brand::cache_dir());
    let _ = std::fs::write(cache_file(), serde_json::to_string(c).unwrap_or_default());
}

/// `curl` a pub.dev API URL: the JSON, `Ok(None)` when pub.dev says it doesn't exist (404), an error offline.
pub fn fetch(url: &str) -> Result<Option<serde_json::Value>, String> {
    let out = std::process::Command::new("curl").args(["-sS", "--max-time", "10", "-w", "\n%{http_code}", url]).output().map_err(|e| e.to_string())?;
    if !out.status.success() { return Err(String::from_utf8_lossy(&out.stderr).into()); }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, code) = text.rsplit_once('\n').unwrap_or((&text, ""));
    match code.trim() {
        "404" => Ok(None),
        "200" => serde_json::from_str(body).map(Some).map_err(|e| e.to_string()),
        other => Err(format!("pub.dev answered {other}")),
    }
}

pub fn local_search(q: &str) -> Vec<String> {
    let mut found: Vec<&String> = index().packages.keys().filter(|n| n.contains(q)).collect();
    found.sort_by_key(|n| (n.as_str() != q, !n.starts_with(q), n.len(), n.to_string()));
    found.into_iter().take(6).cloned().collect()
}

/// What is known of a package's versions.
#[derive(Clone, Debug, PartialEq)]
pub enum Versions { Known(Vec<String>), NotFound, Loading }

/// The newest stable version (the first without a pre-release), else the newest.
pub fn latest(list: &[String]) -> Option<String> {
    list.iter().find(|v| !v.contains('-')).or(list.first()).cloned()
}


/// A local library project like the original's « Audio Waveform Display » (its page WaveformDemo, the custom widget
/// WaveformDisplay and the custom action startAudio, the audio-input entitlement, just_audio), for the tests.
#[cfg(any(test, feature = "test-support"))]
pub mod tests_support {
    use super::*;

    pub fn library() -> Project { library_named("Audio Waveform Display", "waveform-display-qz4b4f") }

    pub fn library_named(name: &str, id: &str) -> Project {
        let mut lib = crate::core::model::project_from_template("Blank", name);
        lib.pages[0].name = "WaveformDemo".into();
        lib.pages[0].route = "/waveformDemo".into();
        let mut widget = crate::editor::code::custom::new_file(&lib, "Widgets");
        widget.name = "WaveformDisplay".into();
        crate::editor::code::custom::update_signature(&mut widget);
        lib.custom_code.push(widget);
        let mut action = crate::editor::code::custom::new_file(&lib, "Actions");
        action.name = "startAudio".into();
        crate::editor::code::custom::update_signature(&mut action);
        lib.custom_code.push(action);
        let mut config = crate::editor::code::file_editor::Configuration::default();
        config.files.entry("ios/Runner/Runner.entitlements".into()).or_default().entries.push(crate::editor::code::file_editor::FileEntry {
            kind: "entitlement".into(), name: "audioInput".into(), value: "<key>com.apple.security.device.audio-input</key>\n<true/>".into() });
        crate::editor::code::file_editor::store(&mut lib, &config);
        setting::deps::CUSTOM.set_rows(&mut lib, &[vec!["just_audio".into(), "^0.10.4".into()]]);
        setting::lib::PROJECT_ID.set(&mut lib, id);
        lib
    }
}

pub fn custom_dependencies(p: &Project) -> Vec<(String, String)> {
    crate::core::project_setting::deps::CUSTOM.rows(p).into_iter().filter(|r| r.get(2).is_none_or(|s| s.trim().is_empty())).filter_map(|r| {
        let name = r.first()?.trim().to_string();
        let ok = !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        ok.then(|| (name, r.get(1).map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).unwrap_or_else(|| "any".into())))
    }).collect()
}

pub fn custom_class_exports(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    let mut imports = String::new();
    for row in crate::core::project_setting::deps::CLASSES.rows(p) {
        if let Some(path) = row.get(1).filter(|s| !s.trim().is_empty()) {
            imports.push_str(&format!(
                "export {};\n",
                crate::localization::dart_string(path)
            ));
        }
    }
    (!imports.is_empty()).then(|| crate::export::codegen::CodeFile {
        path: format!("lib/{}", crate::export::codegen::Names::STANDARD.support("custom_classes.dart")),
        text: imports,
    })
}

#[derive(Clone, Debug)]
pub struct Dependency {
    pub name: String,
    pub version: String,
    pub sources: Vec<String>,
}

pub fn imports(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut i = 0;
    let mut result = vec![];
    let mut directive = false;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i..].starts_with(b"/*") {
            i += 2;
            let mut depth = 1;
            while i + 1 < bytes.len() && depth > 0 {
                if bytes[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else if bytes[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        if bytes[i] == b';' {
            directive = false;
            i += 1;
            continue;
        }
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &source[start..i];
            if word == "import" || word == "export" {
                directive = true;
            }
            continue;
        }
        if bytes[i] == b'\'' || bytes[i] == b'"' {
            let quote = bytes[i];
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != quote {
                if bytes[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            if directive {
                if let Some(uri) = source
                    .get(start..i)
                    .and_then(|s| s.strip_prefix("package:"))
                {
                    if let Some((name, _)) = uri.split_once('/') {
                        if !result.iter().any(|s| s == name) {
                            result.push(name.into());
                        }
                    }
                }
            }
            i = (i + 1).min(bytes.len());
            continue;
        }
        i += 1;
    }
    result
}

pub const FIREBASE_STACK: &[(&str, &str)] = &[
    ("firebase_core", "4.15.2"), ("firebase_auth", "6.7.1"), ("cloud_firestore", "6.10.2"), ("firebase_storage", "13.6.1"),
    ("firebase_messaging", "16.7.1"), ("cloud_functions", "6.5.1"), ("firebase_analytics", "12.6.1"),
    ("firebase_crashlytics", "5.4.1"), ("firebase_performance", "0.11.7"), ("firebase_app_check", "0.4.9"),
];

pub fn detected_dependencies(p: &Project) -> Vec<Dependency> {
    let mut dependencies = BTreeMap::<String, Dependency>::new();
    let mut add = |name: &str, version: &str, reason: String| {
        if name == p.package_name
            || name == "flutter"
            || name == "flutter_test"
            || name == "integration_test"
        {
            return;
        }
        let d = dependencies
            .entry(name.into())
            .or_insert_with(|| Dependency {
                name: name.into(),
                version: version.into(),
                sources: vec![],
            });
        if d.version == "any" && version != "any" {
            d.version = version.into();
        }
        if !d.sources.contains(&reason) {
            d.sources.push(reason);
        }
    };
    for (name, version) in [
        ("google_fonts", "6.3.3"),
        ("provider", "6.1.5"),
        ("shared_preferences", "2.5.3"),
        ("url_launcher", "6.3.1"),
    ] {
        add(name, version, "Generated application".into());
    }
    add("intl", "any", "Set from Variable formatting".into());
    if crate::export::codegen::uses_font_awesome(p) { add("font_awesome_flutter", "11.0.0", "Font Awesome icons".into()); }
    if crate::widget::image::uses_cached_images(p) { add("cached_network_image", "3.4.1", "Cached images".into()); }
    if crate::widget::image::uses_svg(p) { add("flutter_svg", "2.0.17", "SVG images".into()); }
    if crate::widget::divider::uses_styled_divider(p) { add("styled_divider", "1.0.6", "Divider Line Style".into()); }
    if crate::widget::image::uses_blur_hash(p) {
        add("octo_image", "2.1.0", "Blur Hash placeholder".into());
        add("flutter_blurhash", "0.8.2", "Blur Hash placeholder".into());
    }
    fn masked(n: &crate::core::model::Node) -> bool { crate::widget::field::of(&n).get("mask").is_some_and(|i| !i.value.is_empty() && i.value != "custom") || n.children.iter().any(masked) }
    if p.pages.iter().any(|pg| masked(&pg.root)) || p.components.iter().any(|c| masked(&c.root)) { add("mask_text_input_formatter", "2.9.0", "TextField mask".into()); }
    if crate::editor::property::inspector_export::uses_animations(p) { add("flutter_animate", "4.5.0", "Widget animations".into()); }
    if crate::editor::property::inspector_export::uses_query(p,crate::editor::property::inspector::QueryKind::Collection) || crate::editor::property::inspector_export::uses_query(p,crate::editor::property::inspector::QueryKind::Document) {
        add("firebase_core", "4.15.2", "Backend Query".into()); add("cloud_firestore", "any", "Backend Query".into());
    }
    if crate::widget::google_map::uses_firestore(p) {
        add("firebase_core", "4.15.2", "Google Map Document markers".into()); add("cloud_firestore", "any", "Google Map Document markers".into());
    }
    if crate::editor::property::inspector_export::uses_query(p,crate::editor::property::inspector::QueryKind::Supabase) { add("supabase_flutter", "^2.16.0", "Backend Query".into()); }
    if crate::editor::property::inspector_export::uses_query(p,crate::editor::property::inspector::QueryKind::Algolia) { add("http", "^1.2.2", "Algolia Backend Query".into()); }
    if crate::editor::property::inspector_export::uses_sqlite(p) { add("sqflite", "2.3.3+1", "SQLite Backend Query".into()); }
    if crate::editor::data::variable_sources::uses_global(p, "Current Device Location") { add("geolocator", "^14.1.2", "Current Device Location".into()); }
    if crate::core::project_setting::firebase::REMOTE_CONFIG.on(p) || (crate::core::project_setting::auth::ENABLED.on(p) && crate::core::project_setting::auth::TYPE.get(p) == "Firebase Auth") {
        add("firebase_core", "4.15.2", "Firebase variable sources".into());
    }
    if crate::core::project_setting::firebase::REMOTE_CONFIG.on(p) { add("firebase_remote_config", "any", "Firebase Remote Config".into()); }
    for (name, version, reason) in crate::setting::project_setup::firebase::export::packages(p) { add(name, version, reason.into()); }
    for (name, version, reason) in crate::run::local_backend::packages(p) { add(name, version, reason.into()); }
    if crate::core::project_setting::auth::ENABLED.on(p) && crate::core::project_setting::auth::TYPE.get(p) == "Firebase Auth" { add("firebase_auth", "any", "Global authentication properties".into()); }
    for (name, version, reason) in crate::setting::integration::payment::model::packages(p) { add(name, version, reason.into()); }
    if !p.enums.is_empty() {
        add("collection", "1.19.1", "Enums".into());
    }
    for (name, version, reason) in crate::setting::app_setting::auth::packages(p) { add(name, version, reason.into()); }
    if crate::core::project_setting::state::SECURE_PERSISTED.on(p) {
        add("flutter_secure_storage", "any", "Secure persisted app state".into());
    }
    for (name, version, label) in crate::widget::text::packages(p) { add(name, version, label.into()); }
    for (name, version) in crate::export::codegen::widget_dependencies(p) {
        add(&name, &version, "Widgets / action flows / API calls".into());
    }
    if crate::widget::embed::uses_ad_banner(p) { add("google_mobile_ads", "8.0.0", "AdBanner".into()); }
    if crate::core::project_setting::supabase::ENABLED.on(p) {
        add("supabase_flutter", "^2.16.0", "Supabase integration".into());
    }
    for (name, version, reason) in crate::setting::integration::packages(p) { add(name, version, reason.into()); }
    for (name, version, reason) in crate::action::online::packages(p) {
        add(name, version, reason.into());
    }
    for (name, version, reason) in crate::action::export::packages(p) {
        add(name, version, reason.into());
    }
    for file in &p.custom_code {
        if file.category == "Cloud Functions" || file.category == crate::action::online::EDGE || file.exclude {
            continue;
        }
        for name in imports(&file.source) {
            let version = match name.as_str() { "google_sign_in" => "^6.2.1", _ => "any" };
            add(&name, version, crate::editor::data::sources::source_path(file));
        }
    }
    for row in crate::core::project_setting::deps::DETECTED.rows(p) {
        if row.len() >= 3 {
            add(&row[0], &row[1], row[2].clone());
        }
    }
    for (name, version) in custom_dependencies(p) {
        let version = FIREBASE_STACK.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string())
            .or_else(|| (name.starts_with("firebase_") || name.starts_with("cloud_firestore") || name.starts_with("cloud_functions")).then(|| "any".to_string()))
            .unwrap_or(version);
        let d = dependencies.entry(name.clone()).or_insert(Dependency {
            name,
            version: version.clone(),
            sources: vec![],
        });
        d.version = version;
        d.sources.push("Custom dependency".into());
    }
    dependencies.into_values().collect()
}


#[cfg(test)]
mod detection_tests {
    use super::*;

    #[test]
    fn imports_detect_real_packages_and_detected_rows_merge_without_duplicates() {
        let source="// import 'package:fake/a.dart';\n/* export 'package:nope/b.dart'; */\nimport 'package:dio/dio.dart';\nexport 'package:dio/src/a.dart';\nconst s = \"package:bogus/main.dart\";\nimport 'package:collection/collection.dart' if (dart.library.html) 'package:web/web.dart';";
        assert_eq!(imports(source), vec!["dio", "collection", "web"]);
        let scanned = vec![vec!["dio".to_string(), "^5.8.0".to_string()], vec!["collection".to_string(), "^1.18.0".to_string()]];
        let mut p = Project::blank("Scan");
        crate::core::project_setting::deps::DETECTED.set_rows(&mut p, &scanned);
        crate::core::project_setting::deps::CUSTOM.set_rows(&mut p, &[
                vec!["dio".into(), "^5.9.0".into()],
                vec!["provider".into(), "^6.1.5".into()],
            ],
        );
        let pubspec = crate::export::codegen::pubspec(&p).text;
        assert_eq!(pubspec.matches("  dio:").count(), 1);
        assert_eq!(pubspec.matches("  provider:").count(), 1);
        assert!(pubspec.contains("dio: ^5.9.0"));
    }

    #[test]
    fn custom_dependencies_keep_valid_names_and_reach_the_pubspec() {
        let mut p = Project::blank("x");
        crate::core::project_setting::deps::CUSTOM.set_rows(&mut p, &[vec!["intl".into(), "^0.19.0".into()], vec!["Bad Name".into(), "1".into()], vec!["dio".into(), "".into()]]);
        assert_eq!(custom_dependencies(&p), vec![("intl".to_string(), "^0.19.0".to_string()), ("dio".to_string(), "any".to_string())]);
        assert!(crate::export::codegen::pubspec(&p).text.contains("  intl: ^0.19.0
"));
    }
}
