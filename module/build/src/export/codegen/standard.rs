//! The passes over the whole export (PLAN_CODE_PROPRE.md phases 4, 6 and 6c), run by `all_files` after every file is
//! written (`finish`). The generator writes each expression as it is exported; these passes work on whole files: the
//! widgets of FullApp go to a file each and the helpers to a file by subject (lots 4f, 4g: `split_support`), each Dart
//! file imports what it uses (Provider, gen-l10n's texts) and keeps only the imports it uses (lot 4a), the theme file
//! gets `AppThemeNames` when some code reads it. Three passes need the finished code: the `context.mounted` guard after
//! an `await` (`standard_mounted`), the lints' small forms (`standard_lints`) and `const` (`standard_const`). The
//! person's custom code written with FlutterFlow's names says the standard ones (`custom_code`, called by
//! crate::editor::data::sources when it exports the code), and its theme and texts Flutter's (`standard_theme`, `standard_l10n`).
//!
//! The passes read the Dart word by word (`parts`): a string's text and a comment are never changed (an
//! interpolation, `${…}` or `$name`, is code).

use super::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// The passes over every file of the export (see the top of this file).
pub fn finish(project: &Project, files: &mut Vec<CodeFile>) {
    let names = &Names::STANDARD;
    super::standard_state::finish(names, files);
    super::standard_theme::finish(project, files);
    super::standard_l10n::finish(project, files);
    let written = split_support(names, files);
    prune_imports(files);
    drop_unused(files, &written);
    super::standard_mounted::finish(files);
    super::standard_lints::finish(files);
    super::standard_const::finish(files);
}

// ---------------------------------------------------------------- reading Dart word by word

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// Code outside strings.
    Code,
    /// Code inside a string: an interpolation (`${…}`, `$name`).
    Interpolation,
    /// A string's text, with its quotes.
    Text,
    Comment,
}

/// The parts of a Dart text, in order and covering it whole: code, strings' text, comments, interpolations.
pub(crate) fn parts(src: &str) -> Vec<(std::ops::Range<usize>, Part)> {
    let mut out = vec![];
    lex_code(src.as_bytes(), 0, false, Part::Code, &mut out);
    out.retain(|(r, _)| !r.is_empty());
    out
}

fn ident_start(c: u8) -> bool { c.is_ascii_alphabetic() || c == b'_' }
fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

/// Code from `i` to the end, or (`in_braces`) to the `}` that closes an interpolation, whose position it returns.
fn lex_code(b: &[u8], mut i: usize, in_braces: bool, part: Part, out: &mut Vec<(std::ops::Range<usize>, Part)>) -> usize {
    let mut start = i;
    let mut depth = 0usize;
    while i < b.len() {
        let c = b[i];
        if in_braces && c == b'{' { depth += 1; }
        if in_braces && c == b'}' {
            if depth == 0 { out.push((start..i, part)); return i; }
            depth -= 1;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            out.push((start..i, part));
            let end = b[i..].iter().position(|&c| c == b'\n').map_or(b.len(), |p| i + p);
            out.push((i..end, Part::Comment));
            i = end;
            start = i;
            continue;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'*') {
            out.push((start..i, part));
            let mut j = i + 2;
            let mut nested = 1;
            while j < b.len() && nested > 0 {
                if b[j] == b'/' && b.get(j + 1) == Some(&b'*') { nested += 1; j += 2; } else if b[j] == b'*' && b.get(j + 1) == Some(&b'/') { nested -= 1; j += 2; } else { j += 1; }
            }
            out.push((i..j, Part::Comment));
            i = j;
            start = i;
            continue;
        }
        let raw = c == b'r' && matches!(b.get(i + 1), Some(b'\'' | b'"')) && (i == 0 || !ident_char(b[i - 1]));
        if c == b'\'' || c == b'"' || raw {
            if i > 0 && ident_char(b[i - 1]) && !raw { i += 1; continue; }
            out.push((start..i, part));
            i = lex_string(b, i, raw, out);
            start = i;
            continue;
        }
        i += 1;
    }
    out.push((start..b.len(), part));
    b.len()
}

/// A string literal starting at `i` (its `r` if raw): its text and interpolations; returns its end.
fn lex_string(b: &[u8], i: usize, raw: bool, out: &mut Vec<(std::ops::Range<usize>, Part)>) -> usize {
    let q0 = if raw { i + 1 } else { i };
    let q = b[q0];
    let triple = b.get(q0 + 1) == Some(&q) && b.get(q0 + 2) == Some(&q);
    let mut j = q0 + if triple { 3 } else { 1 };
    let mut text = i;
    while j < b.len() {
        let c = b[j];
        if !raw && c == b'\\' { j += 2; continue; }
        if c == q && (!triple || (b.get(j + 1) == Some(&q) && b.get(j + 2) == Some(&q))) {
            let end = j + if triple { 3 } else { 1 };
            out.push((text..end, Part::Text));
            return end;
        }
        if !triple && c == b'\n' { out.push((text..j, Part::Text)); return j; }
        if !raw && c == b'$' && b.get(j + 1) == Some(&b'{') {
            out.push((text..j + 2, Part::Text));
            let close = lex_code(b, j + 2, true, Part::Interpolation, out);
            text = close;
            j = close + 1;
            continue;
        }
        if !raw && c == b'$' && b.get(j + 1).is_some_and(|&c| ident_start(c)) {
            out.push((text..j + 1, Part::Text));
            let mut k = j + 1;
            while k < b.len() && (b[k].is_ascii_alphanumeric() || b[k] == b'_') { k += 1; }
            out.push((j + 1..k, Part::Interpolation));
            text = k;
            j = k;
            continue;
        }
        j += 1;
    }
    out.push((text..b.len(), Part::Text));
    b.len()
}

/// `src` with each identifier of its code that `rename` names again replaced (strings' text and comments kept).
pub(crate) fn rename_identifiers(src: &str, rename: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(src.len());
    for (range, part) in parts(src) {
        let text = &src[range];
        if !matches!(part, Part::Code | Part::Interpolation) { out.push_str(text); continue; }
        let b = text.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if ident_start(b[i]) && (i == 0 || !ident_char(b[i - 1])) {
                let mut j = i;
                while j < b.len() && ident_char(b[j]) { j += 1; }
                let word = &text[i..j];
                match rename(word) { Some(new) => out.push_str(&new), None => out.push_str(word) }
                i = j;
            } else {
                let c = text[i..].chars().next().unwrap();
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    out
}

// ---------------------------------------------------------------- the custom code

/// The custom code of a project in the standard style, written with FlutterFlow's names (every project made before,
/// and FlutterFlow's imports): its code says the standard ones (classes and helpers of the table, the pages' and
/// components' classes) and its imports the standard files; the automatic imports' comment names the product.
/// Strings' text and the person's comments are kept. Phase 5 does the same when a project is opened.
pub fn custom_code(project: &Project, source: &str) -> String {
    let (old, new) = (&Names::FLUTTERFLOW, &Names::STANDARD);
    let mut words: HashMap<String, String> = HashMap::new();
    // The names of classes and helpers (not the files, suffixes and words of the table's end).
    for field in Names::FIELDS.iter().filter(|f| !Names::is_file_field(f) && !f.ends_with("_suffix") && !NOT_IDENTIFIERS.contains(f)) {
        let (from, to) = (old.get(field).unwrap(), new.get(field).unwrap());
        if from != to && !to.is_empty() { words.insert(from.into(), to.into()); }
    }
    let mut paths: Vec<(String, String)> = vec![];
    for page in &project.pages {
        words.insert(old.page_class(&page.name), new.page_class(&page.name));
        paths.push((format!("/{}", old.page_path(&page.name)), format!("/{}", new.page_path(&page.name))));
    }
    for c in &project.components {
        words.insert(old.component_class(&c.name), new.component_class(&c.name));
        paths.push((format!("/{}", old.component_path(&c.name)), format!("/{}", new.component_path(&c.name))));
    }
    for field in Names::FIELDS.iter().filter(|f| Names::is_file_field(f)) {
        paths.push((old.support_import(old.get(field).unwrap()), new.support_import(new.get(field).unwrap())));
    }
    paths.push((format!("/{}/", old.support_dir), format!("/{}/", new.support_dir)));
    let text = rename_identifiers(source, |word| words.get(word).cloned());
    // `AppState()`: the one way to the state without a BuildContext (lot 4b).
    let text = super::standard_state::custom_code_instance(new, &text);
    // The paths of the import and export directives (`import '/core/util.dart';`).
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let directive = line.starts_with("import ") || line.starts_with("export ");
        if line.trim_end() == format!("// Automatic {} imports", old.product) {
            out.push_str(&line.replace(old.product, new.product));
        } else if directive {
            let mut line = line.to_string();
            if let Some((from, to)) = paths.iter().find(|(from, _)| line.contains(&format!("'{from}")) || line.contains(&format!("/{}", from.trim_start_matches('/')))) {
                line = line.replacen(from.as_str(), to, 1);
            }
            out.push_str(&line);
        } else {
            out.push_str(line);
        }
    }
    out
}

/// The fields of the table that aren't names of the code.
const NOT_IDENTIFIERS: [&str; 5] = ["support_dir", "private_prefix", "persist_prefix", "brightness_define", "product"];

// ---------------------------------------------------------------- the support files by subject (lots 4f, 4g)

/// The widgets of FullApp, each in a file of its own under lib/core/widgets/ (named after its class: `FullTimer`,
/// `widgets/full_timer.dart`), with the names that go with it (its controller, options, helpers): fields of the table.
const WIDGET_FILES: &[&[&str]] = &[
    &["button"],
    &["icon_button"],
    &["timer", "timer_controller"],
    &["swipeable_stack", "swipeable_stack_controller"],
    &["data_table", "data_table_controller", "table_source"],
    &["drop_down"],
    &["radio_button"],
    &["choice_chips", "chip_data", "chip_style"],
    &["count_controller"],
    &["checkbox_group"],
    &["credit_card_form"],
    &["embed"],
    &["calendar"],
    &["video_player"],
    &["audio_player"],
    &["youtube_player"],
    &["web_view"],
    &["lottie_animation", "lottie_controller"],
    &["tooltip_on_focus"],
    &["pdf_viewer"],
    &["chat"],
    &["genui_chat"],
    &["mux_broadcast"],
    &["ad_banner", "ad_mob_supported", "ad_mob_initialize"],
    &["google_map", "move_google_map", "google_map_controllers"],
    // In the standard style the button's options are only the Place Picker's (crate::widget::support).
    &["place_picker", "place", "places_error", "place_of", "button_options"],
    &["animated_widget", "run_widget_animation", "flip_effect", "radians_per_degree"],
];

/// The helpers by subject, in lib/core/<subject>.dart: fields of the table, or names of the exported code.
const SUBJECT_FILES: &[(&str, &[&str])] = &[
    ("random.dart", &["random_int", "random_double", "random_string", "random_color", "random_name", "random_image", "random_date"]),
    ("dates.dart", &["format_date", "chat_time"]),
    ("json.dart", &["list_item", "json_field"]),
    ("languages.dart", &["language_name", "language_flag", "language_names", "language_flags"]),
    ("api.dart", &["api", "api_response"]),
    ("navigation.dart", &["TransitionInfo", "PageTransitionType", "RouteArguments", "pageRoute", "initialRoutes"]),
    ("queries.dart", &["backend_query", "query_request_key", "query_path", "query_limit", "clear_query_cache", "clear_query_cache_named", "backend_configurations", "backend_stream", "firestore_query", "supabase_query", "algolia_query", "listen_to_loaded_documents"]),
];

/// Where a top-level name of a support file goes, from lib/core/ (`widgets/full_timer.dart`, `random.dart`).
fn destination(n: &Names, name: &str) -> Option<String> {
    let named = |field: &str| n.get(field).unwrap_or(field) == name;
    if let Some(group) = WIDGET_FILES.iter().find(|group| group.iter().any(|f| named(f))) {
        return Some(format!("widgets/{}.dart", snake(n.get(group[0]).unwrap())));
    }
    SUBJECT_FILES.iter().find(|(_, fields)| fields.iter().any(|f| named(f))).map(|(file, _)| file.to_string())
}

/// A top-level part of a Dart file: a declaration with the comments before it, or a directive.
struct Item {
    range: std::ops::Range<usize>,
    directive: bool,
    /// The names it declares (an extension's members too).
    names: Vec<String>,
}

/// The top-level parts of a Dart file, in order and covering it whole (but what follows the last one).
fn items(src: &str) -> Vec<Item> {
    let b = src.as_bytes();
    let mut ends = vec![];
    let mut depth = 0usize;
    for (range, part) in parts(src) {
        if part != Part::Code { continue; }
        for i in range {
            match b[i] {
                b'{' | b'(' | b'[' => depth += 1,
                b')' | b']' => depth = depth.saturating_sub(1),
                b'}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        // The end of a body (class, function), unless the declaration goes on (`};`, `}.x`, `},`).
                        let next = src[i + 1..].trim_start().bytes().next();
                        if !matches!(next, Some(b';' | b'.' | b',' | b')' | b'?' | b'[')) { ends.push(i + 1); }
                    }
                }
                b';' if depth == 0 => ends.push(i + 1),
                _ => {}
            }
        }
    }
    let mut out = vec![];
    let mut start = 0;
    for end in ends {
        // The rest of its line (spaces and the line break).
        let rest = src[end..].find('\n').filter(|&p| src[end..end + p].trim().is_empty()).map_or(end, |p| end + p + 1);
        let text = src[start..rest].trim_start();
        let directive = ["import ", "export ", "library ", "part "].iter().any(|d| text.lines().find(|l| !l.trim_start().starts_with("//") && !l.trim().is_empty()).is_some_and(|l| l.starts_with(d)));
        let d = declared(&src[start..rest]);
        let mut names: Vec<String> = d.names.into_iter().chain(d.members).collect();
        names.sort();
        out.push(Item { range: start..rest, directive, names });
        start = rest;
    }
    out
}

/// The packages the support files import whole for their helpers, with the names the helpers use: a file split out
/// keeps such an import only when its code uses one of them (an import it doesn't use was an `unused_import`).
const HELPER_PACKAGES: &[(&str, &[&str])] = &[
    ("package:video_player/", &["VideoPlayerController", "VideoPlayer"]),
    ("package:chewie/", &["Chewie", "ChewieController"]),
    ("package:assets_audio_player/", &["AssetsAudioPlayer", "Audio", "PlayInBackground"]),
    ("package:youtube_player_iframe/", &["YoutubePlayer", "YoutubePlayerController", "YoutubePlayerParams"]),
    ("package:webview_flutter/", &["WebViewController", "WebViewWidget", "JavaScriptMode", "NavigationDelegate"]),
    ("package:aligned_tooltip/", &["AlignedTooltip", "AlignedTooltipController"]),
    ("package:dropdown_button2/", &["DropdownButton2", "ButtonStyleData", "DropdownStyleData", "MenuItemStyleData", "IconStyleData", "DropdownSearchData"]),
    ("package:pdfx/", &["PdfControllerPinch", "PdfDocument", "PdfViewPinch"]),
    ("package:internet_file/", &["InternetFile"]),
    ("package:google_mobile_ads/", &["BannerAd", "BannerAdListener", "AdWidget", "MobileAds", "AdRequest", "AdSize", "RequestConfiguration", "TagForChildDirectedTreatment", "TagForUnderAgeOfConsent"]),
    ("package:url_launcher/", &["launchUrl", "canLaunchUrl", "LaunchMode"]),
    ("package:intl/", &["DateFormat", "NumberFormat", "Intl"]),
    ("package:cloud_firestore/", &["FirebaseFirestore", "DocumentReference", "DocumentSnapshot", "Query", "QuerySnapshot", "CollectionReference", "FieldPath", "FieldValue", "Timestamp", "GeoPoint", "SetOptions"]),
    ("package:firebase_core/", &["Firebase", "FirebaseApp", "FirebaseOptions", "FirebaseException"]),
    ("package:flutter_animate/", &["Animate", "animate", "BlurEffect", "CustomEffect", "FadeEffect", "FlipEffect", "MoveEffect", "RotateEffect", "SaturateEffect", "ScaleEffect", "ShakeEffect", "ShimmerEffect", "TintEffect", "Effect"]),
];

/// Whether `text`'s code uses `name`.
fn uses(text: &str, name: &str) -> bool {
    let u = usage(text, &[]);
    u.all.contains(name)
}

/// The widgets of FullApp and the helpers, out of the big support files (widgets.dart, variable_sources.dart,
/// inspector_runtime.dart…) into a file each (lib/core/widgets/full_timer.dart) or by subject (lib/core/random.dart);
/// each file that uses one imports its file, and a file nothing imports is left out (a widget the project doesn't use).
fn split_support(n: &Names, files: &mut Vec<CodeFile>) -> BTreeSet<String> {
    let package = files.iter().find(|f| f.path == "pubspec.yaml").and_then(|f| f.text.lines().next()?.strip_prefix("name: ").map(|n| n.trim().to_string())).unwrap_or_default();
    let core = format!("lib/{}/", n.support_dir);
    // What goes where: destination path → (imports, the sources it comes from, its code).
    let mut moved: BTreeMap<String, (BTreeSet<String>, BTreeSet<String>, String)> = BTreeMap::new();
    let mut emptied = vec![];
    // The names each source file gave and no longer gives.
    let mut moved_out: HashMap<String, HashSet<String>> = HashMap::new();
    for file in files.iter_mut() {
        let Some(rest) = file.path.strip_prefix(&core) else { continue };
        if rest.contains('/') || !rest.ends_with(".dart") { continue; }
        let parts_of = items(&file.text);
        let items = parts_of;
        let mut dest: Vec<Option<String>> = items.iter().map(|it| {
            if it.directive { return None; }
            it.names.iter().find_map(|name| destination(n, name)).map(|d| format!("{core}{d}")).filter(|d| *d != file.path)
        }).collect();
        if dest.iter().all(Option::is_none) { continue; }
        // A private declaration goes with the declarations that use it, when they all go to the same file.
        loop {
            let mut changed = false;
            for i in 0..items.len() {
                if dest[i].is_some() || items[i].directive || items[i].names.is_empty() || !items[i].names.iter().all(|n| n.starts_with('_')) { continue; }
                // Its users, but the private ones not placed yet (two private classes name each other).
                let users: Vec<&Option<String>> = (0..items.len())
                    .filter(|&j| j != i && !items[j].directive && (dest[j].is_some() || !items[j].names.iter().all(|n| n.starts_with('_'))))
                    .filter(|&j| items[i].names.iter().any(|name| uses(&file.text[items[j].range.clone()], name)))
                    .map(|j| &dest[j]).collect();
                if let Some(Some(d)) = users.first() {
                    if users.iter().all(|u| u.as_ref() == Some(d)) { dest[i] = Some(d.clone()); changed = true; }
                }
            }
            if !changed { break; }
        }
        let imports: BTreeSet<String> = items.iter().filter(|it| it.directive).map(|it| file.text[it.range.clone()].trim().to_string()).filter(|d| d.starts_with("import ")).map(|d| {
            // A relative path is said from lib/ (the file moves to another folder).
            let uri = d.split('\'').nth(1).unwrap_or_default().to_string();
            match resolve(&file.path, &uri, &package) {
                Some(path) if !uri.starts_with('/') && !uri.starts_with("package:") => d.replacen(&format!("'{uri}'"), &format!("'/{}'", path.trim_start_matches("lib/")), 1),
                _ => d,
            }
        }).collect();
        let mut kept = String::new();
        let mut at = 0;
        for (it, d) in items.iter().zip(&dest) {
            kept.push_str(&file.text[at..it.range.start]);
            at = it.range.end;
            match d {
                Some(d) => {
                    let entry = moved.entry(d.clone()).or_default();
                    entry.0.extend(imports.iter().cloned());
                    entry.1.insert(file.path.clone());
                    entry.2.push_str(&file.text[it.range.clone()]);
                }
                None => kept.push_str(&file.text[it.range.clone()]),
            }
        }
        kept.push_str(&file.text[at..]);
        // The helpers' packages its code no longer uses.
        let used = usage(&kept, &directives(&kept).iter().map(|d| d.range.clone()).collect::<Vec<_>>());
        let unused: Vec<_> = directives(&kept).into_iter().filter(|d| !d.export && d.prefix.is_none() && d.show.is_none())
            .filter(|d| HELPER_PACKAGES.iter().any(|(prefix, names)| d.uri.starts_with(prefix) && !names.iter().any(|n| used.all.contains(*n))))
            .map(|d| d.range).collect();
        for range in unused.into_iter().rev() { kept.replace_range(range, ""); }
        file.text = tidy_shows(&kept);
        moved_out.insert(file.path.clone(), items.iter().zip(&dest).filter(|(_, d)| d.is_some()).flat_map(|(it, _)| it.names.clone()).collect::<HashSet<_>>());
        // Without declarations nor exports but Dart's names (the widgets file keeps those of the packages).
        if self::items(&file.text).iter().all(|it| it.directive) && directives(&file.text).iter().all(|d| !d.export || (d.uri.starts_with("dart:") && d.show.is_some())) { emptied.push(file.path.clone()); }
    }
    if moved.is_empty() { return BTreeSet::new(); }
    // A file left with Dart's names only goes when another file gives them too, or no file uses them
    // (`export 'dart:convert' show jsonDecode;`, also exported by variable_sources.dart).
    let all_used: HashSet<String> = files.iter().filter(|f| f.path.ends_with(".dart") && !emptied.contains(&f.path)).flat_map(|f| usage(&f.text, &directives(&f.text).iter().map(|d| d.range.clone()).collect::<Vec<_>>()).all).collect();
    let candidates = emptied.clone();
    let given_elsewhere = |uri: &str, name: &str, from: &str| files.iter().any(|f| f.path != from && !candidates.contains(&f.path) && directives(&f.text).iter().any(|d| d.export && d.uri == uri && d.show.as_ref().is_some_and(|s| s.iter().any(|n| n == name))));
    emptied.retain(|path| {
        let Some(file) = files.iter().find(|f| f.path == *path) else { return true };
        directives(&file.text).iter().filter(|d| d.export).all(|d| d.show.iter().flatten().all(|n| !all_used.contains(n) || given_elsewhere(&d.uri, n, path)))
    });
    // The files left without declarations go, with the directives that name them.
    files.retain(|f| !emptied.contains(&f.path));
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart")) {
        let gone: Vec<_> = directives(&file.text).into_iter().filter(|d| resolve(&file.path, &d.uri, &package).is_some_and(|p| emptied.contains(&p))).map(|d| d.range).collect();
        for range in gone.into_iter().rev() { file.text.replace_range(range, ""); }
    }
    // An import showing a name that moved shows it no more (the import of its new file is added below).
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart")) {
        let mut edits = vec![];
        for d in directives(&file.text).into_iter().filter(|d| !d.export && d.prefix.is_none()) {
            let Some(show) = &d.show else { continue };
            let Some(gone) = resolve(&file.path, &d.uri, &package).and_then(|p| moved_out.get(&p)) else { continue };
            if !show.iter().any(|n| gone.contains(n)) { continue; }
            let left: Vec<&String> = show.iter().filter(|n| !gone.contains(*n)).collect();
            let text = if left.is_empty() { String::new() } else { format!("import '{}' show {};\n", d.uri, left.iter().map(|n| n.as_str()).collect::<Vec<_>>().join(", ")) };
            edits.push((d.range, text));
        }
        for (range, text) in edits.into_iter().rev() { file.text.replace_range(range, &text); }
    }
    // The new files: the imports of the files they come from (and those files), then their code.
    let mut written = BTreeSet::new();
    for (path, (imports, sources, code)) in moved {
        let used = usage(&code, &[]);
        let mut head: Vec<String> = imports.into_iter().filter(|d| {
            let plain = !d.contains(" as ") && !d.contains(" show ");
            match HELPER_PACKAGES.iter().find(|(prefix, _)| d.contains(&format!("'{prefix}"))) {
                Some((_, names)) if plain => names.iter().any(|n| used.all.contains(*n)),
                _ => true,
            }
        }).collect();
        // A source file's own names (not those it exports, which its code never saw), when the code uses one.
        for source in sources.iter().filter(|s| !emptied.contains(s)) {
            let Some(text) = files.iter().find(|f| f.path == *source).map(|f| &f.text) else { continue };
            let d = declared(text);
            if d.names.iter().any(|n| !n.starts_with('_') && used.free.contains(n)) || d.members.iter().any(|m| used.all.contains(m)) {
                head.push(format!("import '/{}';", source.trim_start_matches("lib/")));
            }
        }
        // Dart's, the packages', then the project's.
        head.sort_by_key(|d| (if d.contains("'dart:") { 0 } else if d.contains("'package:") { 1 } else { 2 }, d.clone()));
        match files.iter_mut().find(|f| f.path == path) {
            Some(file) => {
                let directives = directives(&file.text);
                let at = directives.iter().map(|d| d.range.end).max().unwrap_or(0);
                let missing: String = head.iter().filter(|h| !file.text.contains(h.as_str())).map(|h| format!("{h}\n")).collect();
                file.text.insert_str(at, &missing);
                if !file.text.ends_with('\n') { file.text.push('\n'); }
                file.text.push_str(&code);
            }
            None => files.push(CodeFile { path: path.clone(), text: tidy_shows(&format!("{}\n{}", head.iter().map(|h| format!("{h}\n")).collect::<String>(), code.trim_start_matches('\n'))) }),
        }
        written.insert(path);
    }
    add_imports(files, &written, &package);
    written
}

/// The imports that show names (`import '…' show a, b;`): one per library, showing only the names the code uses (none:
/// no import). A file split out had its source's, with names its code doesn't use (`unused_shown_name`).
fn tidy_shows(src: &str) -> String {
    let dirs = directives(src);
    let skip: Vec<_> = dirs.iter().map(|d| d.range.clone()).collect();
    let used = usage(src, &skip);
    let mut groups: BTreeMap<String, Vec<&Directive>> = BTreeMap::new();
    for d in dirs.iter().filter(|d| !d.export && d.prefix.is_none() && d.show.is_some() && d.hide.is_empty() && !d.conditional) {
        groups.entry(d.uri.clone()).or_default().push(d);
    }
    let mut edits: Vec<(std::ops::Range<usize>, String)> = vec![];
    for (uri, ds) in groups {
        let mut names: Vec<String> = ds.iter().flat_map(|d| d.show.clone().unwrap_or_default()).filter(|n| used.all.contains(n)).collect();
        names.sort();
        names.dedup();
        if ds.len() == 1 && ds[0].show.as_ref().is_some_and(|s| s.len() == names.len()) { continue; }
        edits.push((ds[0].range.clone(), if names.is_empty() { String::new() } else { format!("import '{uri}' show {};\n", names.join(", ")) }));
        edits.extend(ds[1..].iter().map(|d| (d.range.clone(), String::new())));
    }
    edits.sort_by_key(|(r, _)| r.start);
    let mut out = src.to_string();
    for (range, text) in edits.into_iter().rev() { out.replace_range(range, &text); }
    out
}

/// Each Dart file of lib/ imports the `targets` whose names it uses.
fn add_imports(files: &mut [CodeFile], targets: &BTreeSet<String>, package: &str) {
    let given: Vec<(String, HashSet<String>, HashSet<String>)> = files.iter().filter(|f| targets.contains(&f.path)).map(|f| {
        let d = declared(&f.text);
        let public = |names: HashSet<String>| names.into_iter().filter(|n| !n.starts_with('_')).collect::<HashSet<_>>();
        (f.path.clone(), public(d.names), public(d.members))
    }).collect();
    for file in files.iter_mut().filter(|f| f.path.starts_with("lib/") && f.path.ends_with(".dart")) {
        let all = directives(&file.text);
        let skip: Vec<_> = all.iter().map(|d| d.range.clone()).collect();
        let mut u = usage(&file.text, &skip);
        let own = declared(&file.text);
        for name in own.names.iter().chain(&own.types) { u.free.remove(name); u.all.remove(name); }
        let imported: HashSet<String> = all.iter().filter_map(|d| resolve(&file.path, &d.uri, package)).collect();
        let mut add = String::new();
        for (path, names, members) in &given {
            if *path == file.path || imported.contains(path) { continue; }
            if names.iter().any(|n| u.free.contains(n)) || members.iter().any(|m| u.all.contains(m)) {
                add.push_str(&format!("import '/{}';\n", path.trim_start_matches("lib/")));
            }
        }
        if add.is_empty() { continue; }
        let at = all.iter().map(|d| d.range.end).max().unwrap_or(0);
        file.text.insert_str(at, &add);
    }
}

/// The files `split_support` wrote that no file imports any more (after `prune_imports`): left out, until none is.
fn drop_unused(files: &mut Vec<CodeFile>, written: &BTreeSet<String>) {
    let package = files.iter().find(|f| f.path == "pubspec.yaml").and_then(|f| f.text.lines().next()?.strip_prefix("name: ").map(|n| n.trim().to_string())).unwrap_or_default();
    loop {
        let named: HashSet<String> = files.iter().filter(|f| f.path.ends_with(".dart")).flat_map(|f| directives(&f.text).into_iter().filter_map(|d| resolve(&f.path, &d.uri, &package)).filter(|p| *p != f.path).collect::<Vec<_>>()).collect();
        let before = files.len();
        files.retain(|f| !written.contains(&f.path) || named.contains(&f.path));
        if files.len() == before { break; }
    }
}

// ---------------------------------------------------------------- imports (lot 4a)

/// An import or export directive of a Dart file.
#[derive(Debug, Clone)]
struct Directive {
    /// Its text, from `import`/`export` to its `;` and the end of its line.
    range: std::ops::Range<usize>,
    export: bool,
    uri: String,
    prefix: Option<String>,
    show: Option<Vec<String>>,
    hide: Vec<String>,
    /// A conditional import (`if (dart.library.io) '…'`): kept as it is.
    conditional: bool,
}

fn directives(src: &str) -> Vec<Directive> {
    let mut out = vec![];
    let mut at = 0;
    for line in src.split_inclusive('\n') {
        let start = at;
        at += line.len();
        let export = line.starts_with("export ");
        if !(line.starts_with("import ") || export) { continue; }
        let Some(end) = src[start..].find(';').map(|e| start + e) else { continue };
        let end = src[end..].find('\n').map_or(src.len(), |n| end + n + 1);
        let text = &src[start..end];
        let mut quoted = text.split('\'').skip(1).step_by(2);
        let Some(uri) = quoted.next() else { continue };
        let code = text[..text.find(';').unwrap()].replace(&format!("'{uri}'"), " ");
        let words: Vec<&str> = code.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).collect();
        let after = |key: &str| words.iter().position(|w| *w == key);
        let list = |key: &str| after(key).map(|p| words[p + 1..].iter().take_while(|w| !["show", "hide", "as", "deferred"].contains(w)).map(|w| w.to_string()).collect::<Vec<_>>());
        out.push(Directive {
            range: start..end,
            export,
            uri: uri.to_string(),
            prefix: after("as").and_then(|p| words.get(p + 1)).map(|w| w.to_string()),
            show: list("show"),
            hide: list("hide").unwrap_or_default(),
            conditional: words.contains(&"if") || words.contains(&"deferred"),
        });
    }
    out
}

/// The identifiers a file's code uses: all of them (a member after a dot too: an extension's), and those not after a
/// dot (a top-level name, a prefix, a class).
struct Usage {
    all: HashSet<String>,
    free: HashSet<String>,
}

fn usage(src: &str, skip: &[std::ops::Range<usize>]) -> Usage {
    let mut usage = Usage { all: HashSet::new(), free: HashSet::new() };
    for (range, part) in parts(src) {
        if !matches!(part, Part::Code | Part::Interpolation) { continue; }
        let b = src.as_bytes();
        let mut i = range.start;
        while i < range.end {
            if ident_start(b[i]) && (i == range.start || !ident_char(b[i - 1])) {
                let mut j = i;
                while j < range.end && ident_char(b[j]) { j += 1; }
                // A directive's words, a named argument's name (`actions: []`) and an annotation (`@override`) use
                // nothing.
                if skip.iter().any(|s| s.contains(&i)) || (b.get(j) == Some(&b':') && b.get(j + 1) != Some(&b':')) || (i > 0 && b[i - 1] == b'@') { i = j; continue; }
                let word = src[i..j].to_string();
                let before = src[..i].trim_end().as_bytes().last().copied();
                if before != Some(b'.') { usage.free.insert(word.clone()); }
                usage.all.insert(word);
                i = j;
            } else { i += 1; }
        }
    }
    usage
}

/// The names a Dart file declares at its top: classes, enums, mixins, typedefs, functions, variables (`names`), and
/// its extensions' members (`members`, used after a dot).
#[derive(Default, Debug)]
struct Declared {
    names: HashSet<String>,
    members: HashSet<String>,
    /// Every class-like name declared anywhere in the file (for `material_needed`).
    types: HashSet<String>,
}

fn declared(src: &str) -> Declared {
    let mut d = Declared::default();
    // The code at the file's top, as tokens: identifiers and punctuation; a string is one token "'".
    let mut tokens: Vec<(String, usize)> = vec![];
    let mut depth = 0usize;
    for (range, part) in parts(src) {
        match part {
            Part::Text => { if depth == 0 || tokens.last().is_some_and(|t| t.0 != "'") { tokens.push(("'".into(), depth)); } continue }
            Part::Comment | Part::Interpolation => continue,
            Part::Code => {}
        }
        let b = src.as_bytes();
        let mut i = range.start;
        while i < range.end {
            let c = b[i];
            if ident_start(c) && (i == range.start || !ident_char(b[i - 1])) {
                let mut j = i;
                while j < range.end && ident_char(b[j]) { j += 1; }
                tokens.push((src[i..j].to_string(), depth));
                i = j;
                continue;
            }
            match c {
                b'{' | b'(' | b'[' => { tokens.push(((c as char).to_string(), depth)); depth += 1; }
                b'}' | b')' | b']' => { depth = depth.saturating_sub(1); tokens.push(((c as char).to_string(), depth)); }
                b';' | b'=' | b'<' | b'>' | b'@' => tokens.push(((c as char).to_string(), depth)),
                _ => {}
            }
            i += 1;
        }
    }
    const TYPE_WORDS: [&str; 5] = ["class", "enum", "mixin", "typedef", "extension"];
    for w in tokens.windows(2) {
        if TYPE_WORDS.contains(&w[0].0.as_str()) && w[1].0 != "on" && w[1].0.bytes().next().is_some_and(ident_start) { d.types.insert(w[1].0.clone()); }
    }
    // Top-level declarations: from a token at depth 0 to its `;` at depth 0, or to the `}` that ends its body.
    let mut i = 0;
    while i < tokens.len() {
        let start = i;
        let mut end = i;
        while end < tokens.len() {
            let (t, dep) = (&tokens[end].0, tokens[end].1);
            if dep == 0 && (t == ";" || t == "}") { break; }
            end += 1;
        }
        let stmt = &tokens[start..end.min(tokens.len())];
        i = end + 1;
        // Annotations (`@pragma(…)`) skipped.
        let mut k = 0;
        while k < stmt.len() && stmt[k].0 == "@" {
            k += 2;
            if stmt.get(k).is_some_and(|t| t.0 == "(") { let dep = stmt[k].1; k += 1; while k < stmt.len() && !(stmt[k].0 == ")" && stmt[k].1 == dep) { k += 1; } k += 1; }
        }
        let stmt = &stmt[k.min(stmt.len())..];
        let Some(first) = stmt.first() else { continue };
        if ["import", "export", "library", "part"].contains(&first.0.as_str()) { continue; }
        if let Some(p) = stmt.iter().position(|t| TYPE_WORDS.contains(&t.0.as_str())) {
            let word = stmt[p].0.as_str();
            if let Some(name) = stmt.get(p + 1).filter(|t| t.0 != "on" && t.0.bytes().next().is_some_and(ident_start)) { d.names.insert(name.0.clone()); }
            if word == "extension" {
                // Its members (not the static ones): each declaration of its body, at depth 1, names one after get /
                // set, or before its `(` or `=`.
                let body: Vec<&(String, usize)> = stmt.iter().skip_while(|t| t.0 != "{").skip(1).filter(|t| t.1 == 1).collect();
                for member in body.split(|t| t.0 == ";" || t.0 == "}") {
                    if member.first().is_some_and(|t| t.0 == "static") { continue; }
                    let name = match member.iter().position(|t| t.0 == "get" || t.0 == "set") {
                        Some(p) => member.get(p + 1).map(|t| t.0.clone()),
                        None => member.iter().take_while(|t| t.0 != "(" && t.0 != "=").filter(|t| t.0.bytes().next().is_some_and(ident_start)).last().map(|t| t.0.clone()),
                    };
                    if let Some(name) = name.filter(|n| !DART_WORDS.contains(&n.as_str())) { d.members.insert(name); }
                }
            }
            continue;
        }
        // A function or a variable: the last identifier before the first `(`, `=` or the end, outside `<…>`; a word of
        // Dart names nothing (`Future<String> get token async => …`: `async`, which every file with an `async` used).
        let mut angle = 0i32;
        let mut name = None;
        for t in stmt {
            match t.0.as_str() {
                "<" => angle += 1,
                ">" => angle -= 1,
                "(" | "=" | "{" if angle <= 0 => break,
                w if angle <= 0 && w.bytes().next().is_some_and(ident_start) && !DART_WORDS.contains(&w) => name = Some(w.to_string()),
                _ => {}
            }
        }
        if let Some(name) = name { d.names.insert(name); }
    }
    d
}

/// Dart's reserved words, which name nothing.
const DART_WORDS: &[&str] = &["assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "default", "do", "else", "enum", "extends", "false", "final", "finally", "for", "if", "in", "is", "new", "null", "on", "return", "super", "switch", "this", "throw", "true", "try", "var", "void", "while", "with", "yield"];

/// What an imported library gives the file that imports it.
#[derive(Default, Clone)]
struct Provides {
    names: HashSet<String>,
    members: HashSet<String>,
    /// Packages it exports whole, whose names are only known from `PACKAGE_NAMES`.
    packages: BTreeSet<String>,
    /// It exports something whose names aren't known.
    unknown: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Use { Used, Unused, Unknown }

/// The file a project URI names (`/pages/x.dart`, `package:app/x.dart`, `x.dart` from `from`): its path in the export.
fn resolve(from: &str, uri: &str, package: &str) -> Option<String> {
    if let Some(rest) = uri.strip_prefix(&format!("package:{package}/")) { return Some(format!("lib/{rest}")); }
    if uri.starts_with("package:") || uri.starts_with("dart:") { return None; }
    if let Some(rest) = uri.strip_prefix('/') { return Some(format!("lib/{rest}")); }
    let mut path: Vec<&str> = from.split('/').collect();
    path.pop();
    for seg in uri.split('/') {
        match seg { "." => {}, ".." => { path.pop(); } s => path.push(s) }
    }
    Some(path.join("/"))
}

struct Library<'a> {
    files: HashMap<&'a str, &'a str>,
    package: String,
    cache: std::cell::RefCell<HashMap<String, Provides>>,
}

impl Library<'_> {
    /// What the file at `path` gives an importer: its declarations and what it exports.
    fn provides(&self, path: &str, seen: &mut HashSet<String>) -> Provides {
        if let Some(p) = self.cache.borrow().get(path) { return p.clone(); }
        let Some(src) = self.files.get(path) else { return Provides { unknown: true, ..Default::default() } };
        if !seen.insert(path.to_string()) { return Provides::default(); }
        let d = declared(src);
        let public = |names: HashSet<String>| names.into_iter().filter(|n| !n.starts_with('_')).collect::<HashSet<_>>();
        let mut p = Provides { names: public(d.names), members: public(d.members), ..Default::default() };
        for e in directives(src).into_iter().filter(|e| e.export) {
            if let Some(show) = &e.show { p.names.extend(show.iter().cloned()); continue; }
            match resolve(path, &e.uri, &self.package) {
                Some(target) => {
                    let mut sub = self.provides(&target, seen);
                    for h in &e.hide { sub.names.remove(h); }
                    p.names.extend(sub.names);
                    p.members.extend(sub.members);
                    p.packages.extend(sub.packages);
                    p.unknown |= sub.unknown;
                }
                None => match sdk_names(&e.uri) {
                    Some(names) => p.names.extend(names.iter().map(|n| n.to_string())),
                    None => { p.packages.insert(e.uri.clone()); }
                },
            }
        }
        self.cache.borrow_mut().insert(path.to_string(), p.clone());
        p
    }

    /// Whether the file at `path` uses what `import` gives it.
    fn import_use(&self, path: &str, import: &Directive, usage: &Usage) -> Use {
        if import.conditional { return Use::Unknown; }
        if let Some(prefix) = &import.prefix { return if usage.free.contains(prefix) { Use::Used } else { Use::Unused }; }
        if let Some(show) = &import.show { return if show.iter().any(|n| usage.all.contains(n)) { Use::Used } else { Use::Unused }; }
        let Some(target) = resolve(path, &import.uri, &self.package) else {
            return match sdk_names(&import.uri) {
                // A lower-case name may be an extension's member (`context.watch`).
                Some(names) if names.iter().any(|n| usage.free.contains(*n) || (n.starts_with(|c: char| c.is_ascii_lowercase()) && usage.all.contains(*n))) => Use::Used,
                Some(_) => Use::Unused,
                None => Use::Unknown,
            };
        };
        let p = self.provides(&target, &mut HashSet::new());
        let hidden = |n: &String| import.hide.contains(n);
        if p.names.iter().any(|n| usage.free.contains(n) && !hidden(n)) || p.members.iter().any(|n| usage.all.contains(n)) { return Use::Used; }
        let mut unknown = p.unknown;
        for package in &p.packages {
            match package_names(package) {
                Some(names) if names.iter().any(|n| usage.free.contains(*n)) => return Use::Used,
                Some(_) => {}
                None => unknown = true,
            }
        }
        if unknown { Use::Unknown } else { Use::Unused }
    }
}

/// Every Dart file of the export keeps only the imports it uses: those of the project's files whose names it uses (and
/// of the packages they export), Flutter's and Dart's libraries whose names it uses. An import whose use can't be known
/// (another package, a conditional import) is kept; so is a library imported for the names another import gives too
/// unless that one is a file of the project.
fn prune_imports(files: &mut [CodeFile]) {
    let package = files.iter().find(|f| f.path == "pubspec.yaml").and_then(|f| f.text.lines().next()?.strip_prefix("name: ").map(|n| n.trim().to_string())).unwrap_or_default();
    let mut removals: Vec<(usize, Vec<std::ops::Range<usize>>)> = vec![];
    {
        let library = Library { files: files.iter().filter(|f| f.path.ends_with(".dart")).map(|f| (f.path.as_str(), f.text.as_str())).collect(), package, cache: Default::default() };
        for (index, file) in files.iter().enumerate() {
            if !file.path.starts_with("lib/") || !file.path.ends_with(".dart") { continue; }
            let all = directives(&file.text);
            let imports: Vec<&Directive> = all.iter().filter(|d| !d.export).collect();
            if imports.is_empty() { continue; }
            let skip: Vec<_> = all.iter().map(|d| d.range.clone()).collect();
            let mut usage = usage(&file.text, &skip);
            // The file's own names come from no import (a custom action imports the index that exports it).
            let own = declared(&file.text);
            for name in own.names.iter().chain(&own.types) { usage.free.remove(name); usage.all.remove(name); }
            // A local variable named like a function an import gives (`final max = …` beside util.dart's `max`) and never
            // called is the file's own, not that function (VocoStar's AudioRecord kept an unused import of util.dart).
            static LOCAL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"\b(?:final|var|late)\s+(?:[A-Za-z_][\w<>?, ]*\s+)?([a-z_]\w*)\s*[=;]").unwrap());
            let locals: HashSet<String> = LOCAL.captures_iter(&file.text).map(|c| c[1].to_string()).collect();
            for name in locals {
                let called = regex::Regex::new(&format!(r"(?:^|[^.\w$]){}\s*\(", regex::escape(&name))).is_ok_and(|r| r.is_match(&file.text));
                if !called { usage.free.remove(&name); }
            }
            let uses: Vec<Use> = imports.iter().map(|i| library.import_use(&file.path, i, &usage)).collect();
            let mut keep: Vec<bool> = uses.iter().map(|u| *u != Use::Unused).collect();
            // Material: needed for a name no other import gives.
            let mut given: HashSet<String> = HashSet::new();
            for (import, kept) in imports.iter().zip(&keep) {
                if !kept || import.uri == MATERIAL { continue; }
                if let Some(show) = &import.show { given.extend(show.iter().cloned()); continue; }
                if import.prefix.is_some() { continue; }
                match resolve(&file.path, &import.uri, &library.package) {
                    Some(target) => { let p = library.provides(&target, &mut HashSet::new()); given.extend(p.names); for pkg in &p.packages { if let Some(n) = package_names(pkg) { given.extend(n.iter().map(|s| s.to_string())) } } }
                    None => if let Some(n) = sdk_names(&import.uri) { given.extend(n.iter().map(|s| s.to_string())) },
                }
            }
            let material = imports.iter().position(|i| i.uri == MATERIAL && i.prefix.is_none() && i.show.is_none());
            if let Some(m) = material {
                keep[m] = material_needed(&usage, &given, &imports[m].hide);
            }
            // Flutter's other libraries, kept for their own names only (Material gives the others): without Material,
            // for any of Material's names too.
            let material_kept = material.is_some_and(|m| keep[m]);
            let flutter_names = !material_kept && material_needed(&usage, &HashSet::new(), &[]);
            for (k, import) in imports.iter().enumerate() {
                if import.uri.starts_with("package:flutter/") && import.uri != MATERIAL && uses[k] == Use::Unused && flutter_names { keep[k] = true; }
            }
            // A project file imported for names another kept project import gives too (`internationalization.dart`
            // next to the util file that exports it).
            for k in 0..imports.len() {
                if !keep[k] || imports[k].prefix.is_some() || imports[k].show.is_some() { continue; }
                let Some(target) = resolve(&file.path, &imports[k].uri, &library.package) else { continue };
                let p = library.provides(&target, &mut HashSet::new());
                if p.unknown || !p.packages.is_empty() { continue; }
                let used: Vec<&String> = p.names.iter().filter(|n| usage.free.contains(*n)).chain(p.members.iter().filter(|n| usage.all.contains(*n))).collect();
                // An extension's member another file declares too is not the same one (Adapty's `toFFStruct` on
                // AdaptyError and on AdaptyPaywall): members used are covered by a file that gives this one's names
                // (exports it), not by one that has members of the same name.
                let members_used = p.members.iter().any(|n| usage.all.contains(n));
                let covered = (0..imports.len()).any(|o| o != k && keep[o] && imports[o].prefix.is_none() && imports[o].show.is_none() && match resolve(&file.path, &imports[o].uri, &library.package) {
                    Some(t) => { let q = library.provides(&t, &mut HashSet::new()); used.iter().all(|n| q.names.contains(*n) || q.members.contains(*n)) && (!members_used || p.names.iter().all(|n| q.names.contains(n))) }
                    None => sdk_names(&imports[o].uri).is_some_and(|q| used.iter().all(|n| q.contains(&n.as_str()))),
                });
                if covered { keep[k] = false; }
            }
            let gone: Vec<_> = imports.iter().zip(&keep).filter(|(_, k)| !**k).map(|(i, _)| i.range.clone()).collect();
            if !gone.is_empty() { removals.push((index, gone)); }
        }
    }
    for (index, gone) in removals {
        let file = &mut files[index];
        for range in gone.into_iter().rev() { file.text.replace_range(range, ""); }
    }
}

const MATERIAL: &str = "package:flutter/material.dart";

/// Whether a file needs `package:flutter/material.dart`: it uses one of its names (but those it hides) that no
/// other import gives.
fn material_needed(usage: &Usage, given: &HashSet<String>, hidden: &[String]) -> bool {
    static NAMES: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| super::material_names::MATERIAL_NAMES.split_whitespace().collect());
    usage.free.iter().any(|word| names.contains(word.as_str()) && !given.contains(word) && !hidden.contains(word))
}

/// The names of Dart's and Flutter's libraries the generator uses (for Flutter's: the ones Material doesn't give
/// too), measured from the SDK of Flutter 3.38.9.
fn sdk_names(uri: &str) -> Option<&'static [&'static str]> {
    SDK_NAMES.iter().find(|(u, _)| *u == uri).map(|(_, n)| *n)
}

const SDK_NAMES: &[(&str, &[&str])] = &[
    ("dart:async", &["AsyncError", "Completer", "EventSink", "FutureOr", "MultiStreamController", "StreamConsumer", "StreamController", "StreamIterator", "StreamSink", "StreamSubscription", "StreamTransformer", "StreamTransformerBase", "StreamView", "TimeoutException", "Timer", "Zone", "runZoned", "runZonedGuarded", "scheduleMicrotask", "unawaited"]),
    ("dart:convert", &["AsciiCodec", "Base64Codec", "Base64Decoder", "Base64Encoder", "Codec", "Converter", "Encoding", "HtmlEscape", "JsonCodec", "JsonDecoder", "JsonEncoder", "LineSplitter", "Utf8Codec", "Utf8Decoder", "Utf8Encoder", "ascii", "base64", "base64Decode", "base64Encode", "base64Url", "base64UrlEncode", "htmlEscape", "json", "jsonDecode", "jsonEncode", "latin1", "utf8"]),
    ("dart:math", &["MutableRectangle", "Point", "Random", "Rectangle", "acos", "asin", "atan", "atan2", "cos", "e", "exp", "ln10", "ln2", "log", "max", "min", "pi", "pow", "sin", "sqrt", "tan"]),
    ("dart:collection", &["DoubleLinkedQueue", "HashMap", "HashSet", "IterableBase", "IterableMixin", "LinkedHashMap", "LinkedHashSet", "LinkedList", "LinkedListEntry", "ListBase", "ListMixin", "ListQueue", "MapBase", "MapMixin", "MapView", "Queue", "SetBase", "SetMixin", "SplayTreeMap", "SplayTreeSet", "UnmodifiableListView", "UnmodifiableMapBase", "UnmodifiableMapView", "UnmodifiableSetView"]),
    ("package:flutter_localizations/flutter_localizations.dart", &["GlobalCupertinoLocalizations", "GlobalMaterialLocalizations", "GlobalWidgetsLocalizations", "kMaterialSupportedLanguages", "kCupertinoSupportedLanguages", "kWidgetsSupportedLanguages"]),
    ("dart:typed_data", &["ByteBuffer", "ByteData", "Endian", "Float32List", "Float64List", "Int16List", "Int32List", "Int64List", "Int8List", "TypedData", "Uint16List", "Uint32List", "Uint64List", "Uint8ClampedList", "Uint8List"]),
    ("package:flutter/services.dart", &["Clipboard", "ClipboardData", "FilteringTextInputFormatter", "FontLoader", "HapticFeedback", "MaxLengthEnforcement", "PlatformAssetBundle", "PlatformException", "SystemUiOverlayStyle", "Uint8List", "rootBundle", "SystemChrome", "SystemNavigator", "SystemSound", "SystemSoundType", "MethodChannel", "EventChannel", "LogicalKeyboardKey", "PhysicalKeyboardKey", "KeyDownEvent", "KeyUpEvent", "KeyRepeatEvent", "HardwareKeyboard", "LengthLimitingTextInputFormatter", "TextInputFormatter", "DeviceOrientation", "SystemUiMode", "SystemUiOverlay"]),
    ("package:flutter/semantics.dart", &["SemanticsService", "AnnounceSemanticsEvent", "TooltipSemanticsEvent", "Assertiveness"]),
    ("package:flutter/scheduler.dart", &["SchedulerBinding", "timeDilation", "SchedulerPhase"]),
    ("package:flutter/gestures.dart", &["Drag", "EagerGestureRecognizer", "HorizontalDragGestureRecognizer", "OneSequenceGestureRecognizer", "TapGestureRecognizer", "VerticalDragGestureRecognizer", "LongPressGestureRecognizer", "PanGestureRecognizer", "ScaleGestureRecognizer", "PointerDeviceKind"]),
    ("package:flutter/foundation.dart", &["Factory", "Float32List", "SynchronousFuture", "Uint8List", "clampDouble", "compute", "debugDefaultTargetPlatformOverride", "defaultTargetPlatform", "TargetPlatform", "kDebugMode", "kIsWeb", "kReleaseMode", "kProfileMode", "precisionErrorTolerance", "listEquals", "mapEquals", "setEquals", "describeEnum"]),
    ("package:flutter/rendering.dart", &["ScrollDirection", "RenderBox", "RenderRepaintBoundary", "RenderProxyBox", "RenderObject", "Constraints", "BoxParentData", "ParentData", "Layer", "SliverConstraints", "RenderSliver", "RenderParagraph", "RenderEditable"]),
    ("package:flutter/cupertino.dart", &["CupertinoLocalizations", "DefaultCupertinoLocalizations", "CupertinoPageRoute", "CupertinoSwitch", "CupertinoButton", "CupertinoIcons", "CupertinoActivityIndicator", "CupertinoAlertDialog", "CupertinoDialogAction", "CupertinoDatePicker", "CupertinoDatePickerMode", "CupertinoPicker", "CupertinoColors", "CupertinoTheme", "CupertinoThemeData", "CupertinoSlider", "CupertinoTextField", "CupertinoNavigationBar", "CupertinoPageScaffold", "CupertinoSliverRefreshControl", "CupertinoTimerPicker", "CupertinoScrollbar", "CupertinoSegmentedControl", "CupertinoSlidingSegmentedControl", "showCupertinoDialog", "showCupertinoModalPopup", "CupertinoActionSheet", "CupertinoActionSheetAction", "CupertinoContextMenu", "CupertinoTabBar"]),
    ("package:provider/provider.dart", &["Provider", "ChangeNotifierProvider", "MultiProvider", "Consumer", "Selector", "ProxyProvider", "FutureProvider", "StreamProvider", "ListenableProvider", "ValueListenableProvider", "watch", "read", "select"]),
];

/// The names of the packages the util and widgets files export whole that the generated code uses (one is enough
/// to keep the import that gives them).
fn package_names(uri: &str) -> Option<&'static [&'static str]> {
    let package = uri.strip_prefix("package:")?.split('/').next()?;
    PACKAGE_NAMES.iter().find(|(p, _)| *p == package).map(|(_, n)| *n)
}

const PACKAGE_NAMES: &[(&str, &[&str])] = &[
    ("fl_chart", &["AxisTitles", "BarAreaData", "BarChart", "BarChartData", "BarChartGroupData", "BarChartRodData", "BarTouchData", "FlBorderData", "FlDotData", "FlGridData", "FlSpot", "FlTitlesData", "LineChart", "LineChartBarData", "LineChartData", "LineTouchData", "PieChart", "PieChartData", "PieChartSectionData", "PieTouchData", "SideTitles", "SideTitleWidget", "RadarChart", "ScatterChart"]),
    ("carousel_slider", &["CarouselOptions", "CarouselSlider", "CarouselSliderController", "CenterPageEnlargeStrategy"]),
    ("flutter_rating_bar", &["RatingBar", "RatingBarIndicator", "RatingWidget"]),
    ("percent_indicator", &["CircularPercentIndicator", "LinearPercentIndicator", "CircularStrokeCap"]),
    ("pin_code_fields", &["AnimationType", "PinCodeFieldShape", "PinCodeTextField", "PinTheme"]),
    ("flutter_staggered_grid_view", &["MasonryGridView", "SliverMasonryGrid", "SliverSimpleGridDelegateWithFixedCrossAxisCount", "StaggeredGrid", "StaggeredGridTile"]),
    ("flip_card", &["FlipCard", "FlipCardController", "FlipDirection", "CardSide", "Fill"]),
    ("expandable", &["Expandable", "ExpandableController", "ExpandableIcon", "ExpandableNotifier", "ExpandablePanel", "ExpandablePanelHeaderAlignment", "ExpandableThemeData", "ExpandableButton", "ScrollOnExpand"]),
    ("sticky_headers", &["StickyHeader", "StickyHeaderBuilder"]),
    ("flutter_markdown", &["Markdown", "MarkdownBody", "MarkdownStyleSheet"]),
    ("barcode_widget", &["BarcodeWidget", "Barcode"]),
    ("scrollable_positioned_list", &["ItemPositionsListener", "ItemScrollController", "ScrollablePositionedList", "ItemPosition", "ScrollOffsetController"]),
    ("flutter_slidable", &["ActionPane", "ScrollMotion", "Slidable", "SlidableAction", "DrawerMotion", "BehindMotion", "StretchMotion"]),
    ("signature", &["Signature", "SignatureController"]),
    ("flutter_barcode_scanner", &["FlutterBarcodeScanner", "ScanMode"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_renamed_in_code_only() {
        let src = "final _a = {}; // _a\nText('_a ${_a[1]} $_a', r'$_a');\n";
        let out = rename_identifiers(src, |w| (w == "_a").then(|| "_b".to_string()));
        assert_eq!(out, "final _b = {}; // _a\nText('_a ${_b[1]} $_b', r'$_a');\n");
        assert_eq!(rename_identifiers("'''a ${b('}')} c''' _a", |w| (w == "_a").then(|| "_b".to_string())), "'''a ${b('}')} c''' _b");
    }

    /// Custom code written with FlutterFlow's names says the standard ones; strings and comments are kept.
    #[test]
    fn custom_code_says_the_standard_names() {
        let mut project = Project::blank("Custom");
        project.pages[0].name = "HomePage".into();
        let source = "// Automatic FlutterFlow imports\nimport '/flutter_flow/flutter_flow_theme.dart';\nimport '/flutter_flow/flutter_flow_util.dart';\nimport '/pages/home_page/home_page_widget.dart';\nimport 'package:flutter/material.dart' hide RepeatMode;\n// Begin custom action code\n// DO NOT REMOVE OR MODIFY THE CODE ABOVE!\n\nFuture f(BuildContext context) async {\n  // Reads FFAppState\n  final t = FlutterFlowTheme.of(context).primary;\n  FFAppState().update(() {});\n  print('FFAppState ${FFAppConstants.url}');\n  context.pushNamed(HomePageWidget.routeName);\n  return <Widget>[];\n}\n";
        assert_eq!(custom_code(&project, source), "// Automatic FullApp imports\nimport '/core/app_theme.dart';\nimport '/core/util.dart';\nimport '/pages/home_page/home_page.dart';\nimport 'package:flutter/material.dart' hide RepeatMode;\n// Begin custom action code\n// DO NOT REMOVE OR MODIFY THE CODE ABOVE!\n\nFuture f(BuildContext context) async {\n  // Reads FFAppState\n  final t = AppTheme.of(context).primary;\n  AppState.instance.update(() {});\n  print('FFAppState ${AppConstants.url}');\n  context.pushNamed(HomePage.routeName);\n  return <Widget>[];\n}\n");
    }

    /// The persisted values' keys lose `ff_`, and the old key is read when the new one is absent.
    #[test]
    fn persisted_keys_read_the_old_key() {
        let mut project = Project::blank("Persisted");
        let mut counts = crate::core::model::Variable::new("counts", crate::core::model::VarType::Integer, "[1,2,3]");
        counts.is_list = true;
        counts.persisted = true;
        project.app_state.push(counts);
        let shared = app_state_file(&project).text;
        assert!(shared.contains("final stored = prefs.get('counts') ?? prefs.get('ff_counts');"), "{shared}");
        assert!(shared.contains("prefs.setString('counts', jsonEncode("));
        crate::core::project_setting::state::SECURE_PERSISTED.set(&mut project, true);
        let secure = app_state_file(&project).text;
        assert!(secure.contains("await _secureStorage.read(key: 'counts') ?? await _secureStorage.read(key: 'ff_counts')"));
        assert!(secure.contains("_persistSecure('counts', jsonEncode("));
    }

    /// The standard export of the built-in projects names no file, folder, class or helper after FlutterFlow, and its
    /// comments don't say FlutterFlow (but a licence's).
    #[test]
    fn the_standard_export_has_no_flutterflow_name() {
        for project in [crate::core::model::project_from_template("Travel App", "My App"), crate::editor::code::custom::sample_project(), kitchen_sink()] {
            let files = all_files(&project);
            let old = Names::FLUTTERFLOW;
            let old_names: Vec<&str> = Names::FIELDS.iter().filter(|f| !Names::is_file_field(f) && !f.ends_with("_suffix") && !NOT_IDENTIFIERS.contains(f)).map(|f| old.get(f).unwrap()).collect();
            for file in &files {
                assert!(!file.path.contains("flutter_flow") && !file.path.contains("/ff_"), "{}", file.path);
                if !file.path.ends_with(".dart") || file.path.starts_with("lib/custom_code/") { continue; }
                for (range, part) in parts(&file.text) {
                    let text = &file.text[range];
                    match part {
                        Part::Comment => assert!(!text.contains("FlutterFlow") || text.contains("FlutterFlow, Inc."), "{}: {text}", file.path),
                        Part::Code | Part::Interpolation => {
                            let words: HashSet<&str> = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).collect();
                            for name in &old_names { assert!(!words.contains(name), "{}: {name}", file.path); }
                            assert!(!words.iter().any(|w| w.starts_with("_ff") && w[3..].starts_with(|c: char| c.is_ascii_uppercase())), "{}: a private _ff field", file.path);
                        }
                        Part::Text => {}
                    }
                }
            }
        }
    }

    #[test]
    fn top_level_declarations() {
        let d = declared("import 'a.dart';\n@pragma('x')\nvoid main() {}\nfinal Map<String, int> counts = {'a': 1};\nclass A<T> { void f() {} }\nenum E { a, b }\nextension X on BuildContext {\n  void safePop() {}\n  bool get isDark => true;\n}\nDateTime get now => DateTime.now();\nconst k = 1;\ntypedef F = void Function();\n");
        let mut names: Vec<_> = d.names.into_iter().collect();
        names.sort();
        assert_eq!(names, ["A", "E", "F", "X", "counts", "k", "main", "now"]);
        assert!(d.members.contains("safePop") && d.members.contains("isDark"));
    }

    /// The widgets of FullApp go to a file each, the helpers to their subject's file; the files that use them import
    /// them, and a file nothing uses is left out (lots 4f, 4g).
    #[test]
    fn widgets_and_helpers_get_files_of_their_own() {
        let n = &Names::STANDARD;
        let mut files = vec![
            CodeFile { path: "pubspec.yaml".into(), text: "name: app\n".into() },
            CodeFile { path: "lib/core/widgets.dart".into(), text: "import 'dart:async';\nimport 'package:flutter/material.dart';\nimport 'package:video_player/video_player.dart';\nexport 'package:expandable/expandable.dart';\n\n/// A timer.\nclass FullTimer extends StatefulWidget {\n  const FullTimer({super.key});\n  @override\n  State<FullTimer> createState() => _FullTimerState();\n}\n\nclass _FullTimerState extends State<FullTimer> {\n  Timer? timer;\n  @override\n  Widget build(BuildContext context) => const SizedBox();\n}\n\nclass FullVideoPlayer extends StatelessWidget {\n  const FullVideoPlayer({super.key});\n  @override\n  Widget build(BuildContext context) { VideoPlayerController.networkUrl(Uri.parse('')); return const SizedBox(); }\n}\n".into() },
            CodeFile { path: "lib/core/variable_sources.dart".into(), text: "import 'dart:math' as math;\n\nfinal _random = math.Random();\nint randomInt(int a, int b) => a + _random.nextInt(b - a + 1);\ndouble randomDouble() => _random.nextDouble();\nclass VariableServices {}\n".into() },
            CodeFile { path: "lib/pages/home.dart".into(), text: "import 'package:flutter/material.dart';\nimport '/core/widgets.dart';\nimport '/core/variable_sources.dart';\n\nWidget home() => Column(children: [FullTimer(), Text('${randomInt(1, 6)}')]);\nVariableServices? services;\n".into() },
        ];
        let written = split_support(n, &mut files);
        prune_imports(&mut files);
        drop_unused(&mut files, &written);
        let file = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone());
        assert_eq!(file("lib/core/widgets/full_timer.dart").unwrap(), "import 'dart:async';\nimport 'package:flutter/material.dart';\n\n/// A timer.\nclass FullTimer extends StatefulWidget {\n  const FullTimer({super.key});\n  @override\n  State<FullTimer> createState() => _FullTimerState();\n}\n\nclass _FullTimerState extends State<FullTimer> {\n  Timer? timer;\n  @override\n  Widget build(BuildContext context) => const SizedBox();\n}\n");
        assert_eq!(file("lib/core/random.dart").unwrap(), "import 'dart:math' as math;\n\nfinal _random = math.Random();\nint randomInt(int a, int b) => a + _random.nextInt(b - a + 1);\ndouble randomDouble() => _random.nextDouble();\n");
        // Nothing uses the video player: no file; the widgets file keeps its exports only.
        assert!(file("lib/core/widgets/full_video_player.dart").is_none());
        assert_eq!(file("lib/core/widgets.dart").unwrap(), "export 'package:expandable/expandable.dart';\n");
        assert_eq!(file("lib/core/variable_sources.dart").unwrap(), "class VariableServices {}\n");
        assert_eq!(file("lib/pages/home.dart").unwrap(), "import 'package:flutter/material.dart';\nimport '/core/variable_sources.dart';\nimport '/core/random.dart';\nimport '/core/widgets/full_timer.dart';\n\nWidget home() => Column(children: [FullTimer(), Text('${randomInt(1, 6)}')]);\nVariableServices? services;\n");
    }

    #[test]
    fn unused_imports_are_removed() {
        let mut files = vec![
            CodeFile { path: "pubspec.yaml".into(), text: "name: app\n".into() },
            CodeFile { path: "lib/a.dart".into(), text: "class A {}\nextension E on int { int get twice => this * 2; }\n".into() },
            CodeFile { path: "lib/b.dart".into(), text: "export 'a.dart';\nclass B {}\n".into() },
            CodeFile { path: "lib/c.dart".into(), text: "import '/a.dart';\nimport '/b.dart';\nimport 'package:flutter/material.dart';\nimport 'package:flutter/services.dart';\nimport 'dart:convert';\nimport 'package:other/other.dart';\nimport '/x.dart' as x;\n\nvoid f() { print(1.twice); }\n".into() },
            CodeFile { path: "lib/d.dart".into(), text: "import 'package:flutter/material.dart';\nimport '/b.dart';\n\nWidget g() => const SizedBox(); B? b;\n".into() },
        ];
        prune_imports(&mut files);
        // a.dart's names come with b.dart too; an unknown package is kept.
        assert_eq!(files[3].text, "import '/b.dart';\nimport 'package:other/other.dart';\n\nvoid f() { print(1.twice); }\n");
        assert_eq!(files[4].text, "import 'package:flutter/material.dart';\nimport '/b.dart';\n\nWidget g() => const SizedBox(); B? b;\n");
    }
}
