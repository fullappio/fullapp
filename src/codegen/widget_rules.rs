//! The widget code rules of the standard style (lot 4i, PLAN_CODE_PROPRE.md phase 4), applied to a page's or a
//! component's file as `page.rs` writes it (`page_file`, `component_file`), in the standard style only:
//!
//! 1. **Only the state it uses.** The generator gives every page the same State fields (maps of focus nodes, page and
//!    scroll controllers, signatures, subscriptions…) and listens to the app's variable services. A field no widget
//!    or action reads is left out with its `dispose` loop; the listener (`_variableChanged`) only stays when the code
//!    reads `variableServices` or a focus node; an empty `initState`, post-frame callback or `dispose` goes, and the
//!    Scaffold's key when no action opens a drawer.
//! 2. **Every controller freed in `dispose`.** The generator already disposes the focus nodes, page, scroll, table and
//!    expandable controllers, signatures and subscriptions; a periodic action the page starts (`periodicTimers['x']`)
//!    is now cancelled with the page, as FlutterFlow's page model did. (The timer, swipeable stack, flip card and
//!    carousel controllers hold no resource; a RiveAnimation disposes its controllers itself.)
//! 3. **`StatelessWidget` when nothing is left.** A page or component whose State keeps nothing but its `build` (no
//!    field, `initState`, `dispose`, `setState`, `mounted`) becomes a `StatelessWidget`: its build moves into the widget,
//!    `widget.x` becomes `x`.
//! 4. **Big builds cut into named widgets** (`split_builds`, see there).
//!
//! The generator writes the private fields `_ff…` here (`standard::finish` renames them later), and the app state as
//! `AppState()` (`standard_state` turns each build's reads into `context.select` later, in every build of the file).

use super::dart_tokens::tokens;
use super::*;

/// The rules over a page's or component's file (`class`: its widget class, `root`: its widget tree, `state`: the
/// names of its state variables), in the standard style.
pub(super) fn apply(project: &Project, class: &str, root: &Node, state: &[String], text: String) -> String {
    let n = Names::of(project);
    let text = split_builds(class, root, state, text);
    let text = MARK.replace_all(&text, "").into_owned();
    let text = unused_state(n, text);
    let text = cancel_periodic_timers(n, class, text);
    let text = empty_lifecycle(text);
    let text = stateless(class, text);
    // One blank line between the members of a class, none after its `{`.
    text.replace("  }\n  @override\n", "  }\n\n  @override\n").replace(";\n  @override\n", ";\n\n  @override\n").replace(&format!("class _{class}State extends State<{class}> {{\n\n"), &format!("class _{class}State extends State<{class}> {{\n"))
}

/// Whether `name` is said in `text` as a whole word.
fn says(text: &str, name: &str) -> bool {
    let b = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    let mut from = 0;
    while let Some(i) = text[from..].find(name) {
        let at = from + i;
        let end = at + name.len();
        if (at == 0 || !word(b[at - 1])) && (end >= b.len() || !word(b[end])) { return true; }
        from = end;
    }
    false
}

/// `widget.x` → `x` in the code and the interpolations of `src` (not in a string's text nor a comment);
/// `${widget.x}` → `$x`.
fn without_widget(src: &str) -> String {
    use super::standard::{parts, Part};
    let braces = regex::Regex::new(r"\$\{widget\.([A-Za-z_][A-Za-z0-9_]*)\}([^A-Za-z0-9_]|$)").unwrap();
    let src = braces.replace_all(src, |c: &regex::Captures| format!("${}{}", &c[1], &c[2])).into_owned();
    let mut out = String::with_capacity(src.len());
    for (range, part) in parts(&src) {
        let text = &src[range.clone()];
        if !matches!(part, Part::Code | Part::Interpolation) { out.push_str(text); continue; }
        let mut i = 0;
        while let Some(at) = text[i..].find("widget.") {
            let start = i + at;
            let before = if start > 0 { text.as_bytes()[start - 1] } else if range.start > 0 { src.as_bytes()[range.start - 1] } else { b' ' };
            out.push_str(&text[i..start]);
            if before.is_ascii_alphanumeric() || before == b'_' || before == b'.' { out.push_str("widget."); }
            i = start + "widget.".len();
        }
        out.push_str(&text[i..]);
    }
    out
}

/// Whether the code of `text` (not its strings and comments) says `name` on its own (not after a `.`).
fn bare(text: &str, name: &str) -> bool {
    let t = tokens(text);
    (0..t.toks.len()).any(|k| t.ident(k) == Some(name) && !(k > 0 && t.is(k - 1, b'.')))
}

/// Rule 1: the State fields, the listener and the Scaffold's key the code doesn't use.
fn unused_state(n: &Names, mut text: String) -> String {
    let field = regex::Regex::new(r"(?m)^  final Map<String, .*> (_ff[A-Za-z]+) = \{.*\};\n").unwrap();
    let fields: Vec<(String, String)> = field.captures_iter(&text).map(|c| (c[0].to_string(), c[1].to_string())).collect();
    for (line, name) in fields {
        let mut without = text.replacen(&line, "", 1);
        let dispose = regex::Regex::new(&format!(r"(?m)^    for \(final \w+ in {name}\.values\) \{{ .* \}}\n")).unwrap();
        without = dispose.replace_all(&without, "").into_owned();
        for listener in [format!("    for (final node in {name}.values) {{ node.addListener(_ffVariableChanged); }}\n"), format!(" for (final node in {name}.values) {{ node.addListener(_ffVariableChanged); }}")] {
            without = without.replace(&listener, "");
        }
        if !says(&without, &name) { text = without; }
    }
    // The variable services' listener: kept when the code reads them or a focus node calls it.
    let services = n.variable_services;
    let add = [format!("    {services}.addListener(_ffVariableChanged);\n"), format!(" {services}.addListener(_ffVariableChanged);")];
    let remove = format!("    {services}.removeListener(_ffVariableChanged);\n");
    let method = "  void _ffVariableChanged() { if (mounted) setState(() {}); }\n";
    let mut without = text.replace(&remove, "").replacen(method, "", 1);
    for a in &add { without = without.replace(a.as_str(), ""); }
    if !says(&without, services) && !says(&without, "_ffVariableChanged") { text = without; }
    // The Scaffold's key, when no action opens or closes a drawer.
    let key_field = "  final scaffoldKey = GlobalKey<ScaffoldState>();\n";
    let key_use = "        key: scaffoldKey,\n";
    let without = text.replacen(key_field, "", 1).replacen(key_use, "", 1);
    if !says(&without, "scaffoldKey") { text = without; }
    text
}

/// Rule 2: each periodic action the file starts is cancelled in its `dispose`.
fn cancel_periodic_timers(n: &Names, class: &str, mut text: String) -> String {
    let start = regex::Regex::new(&format!(r"{}\['(\w+)'\] = InstantTimer\.periodic\(", regex::escape(n.periodic_timers))).unwrap();
    let mut names: Vec<String> = start.captures_iter(&text).map(|c| c[1].to_string()).collect();
    names.sort();
    names.dedup();
    if names.is_empty() { return text; }
    let cancels: String = names.iter().map(|x| format!("    {}['{x}']?.cancel();\n", n.periodic_timers)).collect();
    if let Some(at) = text.find("    super.dispose();\n") {
        text.insert_str(at, &cancels);
    } else {
        let header = format!("class _{class}State extends State<{class}> {{\n");
        if let Some(at) = text.find(&header) {
            text.insert_str(at + header.len(), &format!("  @override\n  void dispose() {{\n{cancels}    super.dispose();\n  }}\n\n"));
        }
    }
    text
}

/// An `initState`, post-frame callback or `dispose` with nothing left in it.
fn empty_lifecycle(text: String) -> String {
    text.replace("    SchedulerBinding.instance.addPostFrameCallback((_) async {\n    });\n", "")
        .replace("  @override\n  void initState() {\n    super.initState();\n  }\n\n", "")
        .replace("  @override\n  void initState() { super.initState(); }\n", "")
        .replace("  @override\n  void dispose() {\n    super.dispose();\n  }\n", "")
}

/// Rule 3: a State that keeps nothing but its builds becomes a StatelessWidget.
fn stateless(class: &str, text: String) -> String {
    let header = format!("class _{class}State extends State<{class}> {{\n");
    let Some(state_at) = text.find(&header) else { return text };
    let t = tokens(&text);
    let Some(open) = (0..t.toks.len()).find(|&k| t.toks[k].start == state_at + header.len() - 2 && t.is(k, b'{')) else { return text };
    let Some(close) = t.pair[open] else { return text };
    let body = &text[t.toks[open].end..t.toks[close].start];
    // The members: only builds (`Widget build(…)`, `Widget _buildX(…)`), each `@override` or not.
    let mut k = open + 1;
    while k < close {
        if t.is(k, b'@') && t.ident(k + 1) == Some("override") { k += 2; continue; }
        let is_build = t.ident(k) == Some("Widget") && t.ident(k + 1).is_some_and(|m| m == "build" || m.starts_with("_build")) && t.is(k + 2, b'(');
        if !is_build { return text; }
        let Some(params_close) = t.pair[k + 2] else { return text };
        if !t.is(params_close + 1, b'{') { return text; }
        k = t.pair[params_close + 1].map_or(close, |c| c + 1);
    }
    // Nothing of a State in them; `widget.x` becomes `x`, unless an `x` of its own is there.
    for word in ["setState", "safeSetState", "mounted", "this", "initState", "dispose"] {
        if bare(body, word) { return text; }
    }
    let mut fields = vec![];
    let mut i = 0;
    while let Some(at) = body[i..].find("widget.") {
        let start = i + at;
        let name: String = body[start + 7..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        if start == 0 || !body.as_bytes()[start - 1].is_ascii_alphanumeric() && body.as_bytes()[start - 1] != b'.' && body.as_bytes()[start - 1] != b'_' {
            fields.push(name);
        }
        i = start + 7;
    }
    let plain = body.replace("widget.", "widget_ref_");
    if fields.iter().any(|f| bare(&plain, f)) || bare(&plain, "widget") { return text; }
    let body = without_widget(body);
    let widget_header = format!("class {class} extends StatefulWidget {{\n");
    let create = format!("\n  @override\n  State<{class}> createState() => _{class}State();\n}}\n\n");
    let Some(w) = text.find(&widget_header) else { return text };
    let Some(c) = text[w..].find(&create).map(|c| w + c) else { return text };
    let end = t.toks[close].end + usize::from(text[t.toks[close].end..].starts_with('\n'));
    format!(
        "{}class {class} extends StatelessWidget {{\n{}\n{}}}\n{}",
        &text[..w],
        &text[w + widget_header.len()..c],
        body.trim_start_matches('\n'),
        &text[end..],
    )
}

// ---------------------------------------------------------------- rule 4: big builds cut into named widgets

/// A build longer than this (in lines) has its biggest parts taken out, until it fits (when its parts allow it).
pub(crate) const BUILD_LINES: usize = 60;
/// A part shorter than this stays where it is.
pub(crate) const PART_LINES: usize = 10;

/// The mark `Gen` writes before each widget's code (`Gen::mark_nodes`), with its line.
static MARK: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"[ ]*/\*@node (\d+)\*/\n?").unwrap());

/// The widgets a part may be: all but those whose code is not a Widget (a RichText's span, a table's column header)
/// or whose parent reads their type (a TabBar measures its `Tab`s, a PreferredSizeWidget), and a component's child
/// slot (its parameter).
fn may_be_a_part(kind: Kind) -> bool {
    !matches!(kind, Kind::Tab | Kind::RichTextSpan | Kind::DataTableHeader | Kind::ChildSlot)
}

struct Part {
    id: u64,
    /// The expression's tokens and bytes.
    first: usize,
    end: usize,
    start_byte: usize,
    end_byte: usize,
    parent: Option<usize>,
    children: Vec<usize>,
    /// Lines once its parts taken out are one line each.
    size: usize,
    out: Option<Out>,
}

#[derive(Clone)]
enum Out {
    /// A private StatelessWidget of the file: `const _Name()`.
    Widget(String),
    /// A method of the State (or of the widget): `_buildName(context)`.
    Method(String),
}

impl Out {
    fn call(&self) -> String {
        match self {
            Out::Widget(name) => format!("_{name}()"),
            Out::Method(name) => format!("_build{name}(context)"),
        }
    }
}

fn lines(s: &str) -> usize { s.matches('\n').count() + 1 }

/// The identifiers `src` says on their own (code and interpolations, not after a `.`).
fn identifiers(src: &str) -> std::collections::HashSet<String> {
    use super::standard::{parts, Part as P};
    let mut out = std::collections::HashSet::new();
    let b = src.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    for (range, part) in parts(src) {
        if !matches!(part, P::Code | P::Interpolation) { continue; }
        let mut i = range.start;
        while i < range.end {
            if (b[i].is_ascii_alphabetic() || b[i] == b'_') && (i == 0 || !(word(b[i - 1]) || b[i - 1] == b'.')) {
                let mut j = i;
                while j < range.end && word(b[j]) { j += 1; }
                out.insert(src[i..j].to_string());
                i = j;
            } else {
                i += 1;
            }
        }
    }
    out
}

/// The parameters of the closure whose parameter list opens at `open`: `(context, i)`, `({this.x = 1})`.
fn parameters(t: &super::dart_tokens::Tokens, open: usize, names: &mut std::collections::HashSet<String>) {
    for (a, b) in t.items(open) {
        let name = (a..b).find(|&k| t.is(k, b'=')).and_then(|eq| t.ident(eq - 1))
            .or_else(|| (a..b).rev().find_map(|k| t.ident(k)));
        if let Some(name) = name { names.insert(name.to_string()); }
    }
}

/// The names declared around the tokens `first..end` inside the bracket that opens at `outer`: the parameters of
/// each closure around them, the locals of each block around them before them, a collection `for`'s variable.
fn names_around(t: &super::dart_tokens::Tokens, outer: usize, first: usize, end: usize) -> std::collections::HashSet<String> {
    let mut names = std::collections::HashSet::new();
    for o in outer..first {
        let Some(c) = t.pair[o] else { continue };
        if !(t.is(o, b'(') || t.is(o, b'[') || t.is(o, b'{')) || c < end { continue; }
        // A block (a closure's body): its parameters, then its locals before the part.
        if t.is(o, b'{') && o > 0 {
            let mut before = o - 1;
            if t.ident(before) == Some("async") && before > 0 { before -= 1; }
            if t.is(before, b')') {
                if let Some(p) = t.pair[before] {
                    if p > 0 && t.ident(p - 1) == Some("for") {
                        if let Some(k) = (p..before).find(|&k| t.ident(k) == Some("in")) { if let Some(v) = t.ident(k - 1) { names.insert(v.into()); } }
                    } else {
                        parameters(t, p, &mut names);
                    }
                }
            }
            let mut k = o + 1;
            while k < first {
                if t.is(k, b'(') || t.is(k, b'[') || t.is(k, b'{') { k = t.pair[k].unwrap_or(k) + 1; continue; }
                if t.is(k, b'=') && !t.is(k + 1, b'=') && !t.is(k + 1, b'>') && !t.is(k - 1, b'=') && !t.is(k - 1, b'!') {
                    if let Some(name) = t.ident(k - 1) { names.insert(name.to_string()); }
                }
                k += 1;
            }
        }
        // The item of the bracket the part is in: an arrow closure (`(context, i) => …`) or a collection `for`
        // before it.
        for (a, b) in t.items(o) {
            if !(a <= first && end <= b) { continue; }
            let mut k = a;
            while k < first {
                if t.arrow(k) && k > 0 && t.is(k - 1, b')') {
                    if let Some(p) = t.pair[k - 1] { parameters(t, p, &mut names); }
                }
                if t.ident(k) == Some("for") && t.is(k + 1, b'(') {
                    if let Some(close) = t.pair[k + 1] {
                        if let Some(i) = (k + 1..close).find(|&i| t.ident(i) == Some("in")) { if let Some(v) = t.ident(i - 1) { names.insert(v.into()); } }
                    }
                }
                if t.is(k, b'(') || t.is(k, b'[') || t.is(k, b'{') { k = t.pair[k].unwrap_or(k); }
                k += 1;
            }
        }
    }
    names
}

/// A part's name: the widget's name in the editor, else the first words of the first text in it with the kind
/// (`VotreEspaceColumn`), else the kind; a number when it is already taken.
fn part_name(node: &Node, taken: &mut std::collections::HashSet<String>) -> String {
    let words = |s: &str| -> String {
        let plain = crate::localization::fold_accents(s);
        plain.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).take(3)
            .map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase()).unwrap_or_default() })
            .collect()
    };
    let kind = pascal(node.kind.label());
    let mut base = words(&node.name);
    if base.is_empty() || base.eq_ignore_ascii_case(&kind) || base.starts_with(|c: char| c.is_ascii_digit()) {
        let mut text = String::new();
        // A Text's or a Button's text, the widget's own first.
        node.walk(&mut |n| if text.is_empty() && matches!(n.kind, Kind::Text | Kind::Button) && !n.props.text().contains("{{") { text = words(n.props.text()); });
        base = if text.is_empty() || text.starts_with(|c: char| c.is_ascii_digit()) { kind.clone() } else { format!("{text}{kind}") };
    }
    let mut name = base.clone();
    let mut i = 2;
    while !taken.insert(name.clone()) { name = format!("{base}{i}"); i += 1; }
    name
}

/// The text of the part `i`, each of its parts taken out replaced by its call.
fn written(text: &str, parts: &[Part], i: usize) -> String {
    let p = &parts[i];
    let mut out = String::new();
    let mut at = p.start_byte;
    for c in taken_out(parts, &p.children) {
        out.push_str(&text[at..parts[c].start_byte]);
        out.push_str(&parts[c].out.as_ref().unwrap().call());
        at = parts[c].end_byte;
    }
    out.push_str(&text[at..p.end_byte]);
    out
}

/// The parts taken out first found under `children`, in their order.
fn taken_out(parts: &[Part], children: &[usize]) -> Vec<usize> {
    let mut stack: Vec<usize> = children.to_vec();
    let mut found = vec![];
    while let Some(c) = stack.pop() {
        if parts[c].out.is_some() { found.push(c); } else { stack.extend(parts[c].children.iter().copied()); }
    }
    found.sort_by_key(|&c| parts[c].start_byte);
    found
}

/// `code` (whose first line goes after a `return `) with its other lines at `margin`.
fn reindent(code: &str, margin: &str) -> String {
    let mut lines = code.lines();
    let mut out = lines.next().unwrap_or("").to_string();
    let rest: Vec<&str> = lines.collect();
    let cut = rest.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    for l in rest {
        out.push('\n');
        if !l.trim().is_empty() { out.push_str(margin); out.push_str(&l[cut.min(l.len())..]); }
    }
    out
}

/// Rule 4: a build longer than `BUILD_LINES` has its biggest parts taken out, children first, until it fits: each
/// part a private StatelessWidget of the file (`const _Header()`), or, when it uses the State (its fields, `setState`,
/// `widget`), a method of the State (`_buildHeader(context)`). A part that uses a name of the build around it (a
/// generated child's item, a builder's parameter) stays. A part is a widget (`may_be_a_part`) of at least
/// `PART_LINES` lines; its name comes from the editor (`part_name`).
fn split_builds(class: &str, root: &Node, state: &[String], text: String) -> String {
    let marks: Vec<(usize, u64)> = MARK.captures_iter(&text).map(|c| (c.get(0).unwrap().end(), c[1].parse().unwrap_or(0))).collect();
    if marks.is_empty() { return text; }
    let t = tokens(&text);
    // The build method: its body's braces.
    let Some(build) = (0..t.toks.len()).find(|&k| t.ident(k) == Some("Widget") && t.ident(k + 1) == Some("build") && t.is(k + 2, b'(')) else { return text };
    let Some(open) = t.pair[build + 2].map(|c| c + 1).filter(|&o| t.is(o, b'{')) else { return text };
    let Some(close) = t.pair[open] else { return text };
    let mut parts: Vec<Part> = vec![];
    for &(mark_end, id) in &marks {
        let Some(first) = (open..close).find(|&k| t.toks[k].start >= mark_end) else { continue };
        let end = t.expression_end(first);
        if end <= first || end > close { continue; }
        parts.push(Part { id, first, end, start_byte: t.toks[first].start, end_byte: t.toks[end - 1].end, parent: None, children: vec![], size: 0, out: None });
    }
    // Nesting: the closest part around each one (the parts are in the order of their start).
    for i in 0..parts.len() {
        let parent = (0..i).rev().find(|&j| parts[j].first <= parts[i].first && parts[i].end <= parts[j].end);
        parts[i].parent = parent;
        if let Some(p) = parent { parts[p].children.push(i); }
    }
    let build_lines = lines(&text[t.toks[open].end..t.toks[close].start]);
    let state_words: std::collections::HashSet<&str> = ["setState", "safeSetState", "mounted", "widget", "this", "scaffoldKey"].into_iter().chain(state.iter().map(String::as_str)).collect();
    let mut taken: std::collections::HashSet<String> = identifiers(&text).into_iter().map(|w| w.trim_start_matches('_').to_string()).collect();
    taken.insert(class.into());
    // Children before their parents: in reverse order of their start.
    for i in (0..parts.len()).rev() {
        let own = lines(&text[parts[i].start_byte..parts[i].end_byte]);
        let shrink: usize = parts[i].children.iter().map(|&c| { let p = &parts[c]; lines(&text[p.start_byte..p.end_byte]) - if p.out.is_some() { 1 } else { p.size } }).sum();
        parts[i].size = own - shrink;
        // The widget at the top of the build shares it with the page's Scaffold.
        let limit = if parts[i].parent.is_none() { BUILD_LINES.saturating_sub(build_lines.saturating_sub(own)).max(PART_LINES) } else { BUILD_LINES };
        if parts[i].size <= limit { continue; }
        let mut candidates: Vec<usize> = parts[i].children.clone();
        candidates.sort_by_key(|&c| std::cmp::Reverse(parts[c].size));
        for c in candidates {
            if parts[i].size <= limit || parts[c].size < PART_LINES { break; }
            let Some(node) = root.find(parts[c].id) else { continue };
            if !may_be_a_part(node.kind) { continue; }
            let code = &text[parts[c].start_byte..parts[c].end_byte];
            if code.contains("'''") || code.contains("\"\"\"") { continue; }
            let used = identifiers(code);
            let around = names_around(&t, open, parts[c].first, parts[c].end);
            if used.iter().any(|w| w != "context" && around.contains(w)) { continue; }
            let name = part_name(node, &mut taken);
            let uses_state = used.iter().any(|w| state_words.contains(w.as_str()) || (w.starts_with('_') && !w.starts_with("_build")));
            parts[c].out = Some(if uses_state { Out::Method(name) } else { Out::Widget(name) });
            parts[i].size -= parts[c].size - 1;
        }
    }
    if parts.iter().all(|p| p.out.is_none()) { return text; }
    let mut methods = String::new();
    let mut classes = String::new();
    for (i, part) in parts.iter().enumerate() {
        let Some(out) = &part.out else { continue };
        let code = reindent(&written(&text, &parts, i), "    ");
        match out {
            Out::Widget(name) => classes.push_str(&format!("\nclass _{name} extends StatelessWidget {{\n  const _{name}();\n\n  @override\n  Widget build(BuildContext context) {{\n    return {code};\n  }}\n}}\n")),
            Out::Method(name) => methods.push_str(&format!("\n\n  Widget _build{name}(BuildContext context) {{\n    return {code};\n  }}")),
        }
    }
    // The build with its parts taken out, the methods after it, the widgets at the end of the file.
    let tops: Vec<usize> = (0..parts.len()).filter(|&i| parts[i].parent.is_none()).collect();
    let mut out = String::new();
    let mut at = 0;
    for c in taken_out(&parts, &tops) {
        out.push_str(&text[at..parts[c].start_byte]);
        out.push_str(&parts[c].out.as_ref().unwrap().call());
        at = parts[c].end_byte;
    }
    let build_end = t.toks[close].end;
    out.push_str(&text[at..build_end]);
    out.push_str(&methods);
    out.push_str(&text[build_end..]);
    out.push_str(&classes);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "class P extends StatefulWidget {\n  const P({super.key, this.title});\n  final String? title;\n\n  static String routeName = 'P';\n\n  @override\n  State<P> createState() => _PState();\n}\n\nclass _PState extends State<P> {\n  final scaffoldKey = GlobalKey<ScaffoldState>();\n\n  final Map<String, FocusNode> _ffFocus = {};\n  final Map<String, ScrollController> _ffScrollControllers = {};\n  void _ffVariableChanged() { if (mounted) setState(() {}); }\n  @override\n  void dispose() {\n    variableServices.removeListener(_ffVariableChanged);\n    for (final node in _ffFocus.values) { node.dispose(); }\n    for (final controller in _ffScrollControllers.values) { controller.dispose(); }\n    super.dispose();\n  }\n  @override\n  void initState() {\n    super.initState();\n    variableServices.addListener(_ffVariableChanged);\n    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }\n    SchedulerBinding.instance.addPostFrameCallback((_) async {\n    });\n  }\n\n  @override\n  Widget build(BuildContext context) {\n    return Scaffold(\n        key: scaffoldKey,\n        body: Text(widget.title ?? ''),\n    );\n  }\n}\n";

    #[test]
    fn widget_x_is_x_in_the_code_only() {
        assert_eq!(without_widget("Text('${widget.a}, $b ${widget.c}x widget.d', style: widget.s, key: my.widget.k)"), "Text('$a, $b ${c}x widget.d', style: s, key: my.widget.k)");
    }

    fn standard() -> Project {
        let mut p = Project::blank("t");
        CodeStyle::Standard.set(&mut p);
        p
    }

    #[test]
    fn a_page_without_state_is_a_stateless_widget() {
        let out = apply(&standard(), "P", &Node::new(Kind::Column), &[], PAGE.into());
        assert_eq!(out, "class P extends StatelessWidget {\n  const P({super.key, this.title});\n  final String? title;\n\n  static String routeName = 'P';\n\n  @override\n  Widget build(BuildContext context) {\n    return Scaffold(\n        body: Text(title ?? ''),\n    );\n  }\n}\n");
    }

    #[test]
    fn a_page_with_state_keeps_it_and_only_what_it_uses() {
        let page = PAGE.replace("body: Text(widget.title ?? '')", "body: ListView(controller: _ffScrollControllers['3'] ??= ScrollController(), children: [Text(widget.title ?? '')]), onTap: () { periodicTimers['tick'] = InstantTimer.periodic(duration: d, callback: (t) async {}); }");
        let out = apply(&standard(), "P", &Node::new(Kind::Column), &[], page);
        assert!(out.contains("class _PState extends State<P> {\n  final Map<String, ScrollController> _ffScrollControllers = {};\n\n  @override\n  void dispose() {\n    for (final controller in _ffScrollControllers.values) { controller.dispose(); }\n    periodicTimers['tick']?.cancel();\n    super.dispose();\n  }\n\n  @override\n  Widget build"), "{out}");
        assert!(out.contains("Text(widget.title ?? '')"));
    }
}
