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

/// The rules over a page's or component's file (`class`: its widget class), in the standard style.
pub(super) fn apply(project: &Project, class: &str, text: String) -> String {
    let n = Names::of(project);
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
        let out = apply(&standard(), "P", PAGE.into());
        assert_eq!(out, "class P extends StatelessWidget {\n  const P({super.key, this.title});\n  final String? title;\n\n  static String routeName = 'P';\n\n  @override\n  Widget build(BuildContext context) {\n    return Scaffold(\n        body: Text(title ?? ''),\n    );\n  }\n}\n");
    }

    #[test]
    fn a_page_with_state_keeps_it_and_only_what_it_uses() {
        let page = PAGE.replace("body: Text(widget.title ?? '')", "body: ListView(controller: _ffScrollControllers['3'] ??= ScrollController(), children: [Text(widget.title ?? '')]), onTap: () { periodicTimers['tick'] = InstantTimer.periodic(duration: d, callback: (t) async {}); }");
        let out = apply(&standard(), "P", page);
        assert!(out.contains("class _PState extends State<P> {\n  final Map<String, ScrollController> _ffScrollControllers = {};\n\n  @override\n  void dispose() {\n    for (final controller in _ffScrollControllers.values) { controller.dispose(); }\n    periodicTimers['tick']?.cancel();\n    super.dispose();\n  }\n\n  @override\n  Widget build"), "{out}");
        assert!(out.contains("Text(widget.title ?? '')"));
    }
}
