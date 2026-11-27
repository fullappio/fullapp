//! A page's file (`lib/pages/<page>/<page>.dart`) and a component's (`lib/components/<component>.dart`): imports,
//! the State class with its fields and state, the Scaffold, and the widget tree written by `Gen`.

use crate::core::bindings::BindingDart;
use super::*;
use crate::core::project_setting as setting;

/// A slot's widget (`Page::slots`) written by the page's Gen, as an argument's value.
fn slot_code(g: &mut Gen, node: &Node) -> String {
    let start = g.out.len();
    // Outside the body: the page's own query (its root's builder) isn't in scope there (crate::editor::data::variable_sources::dart).
    let _outside = crate::editor::data::variable_sources::OutsideBody::enter();
    g.node(node, 5);
    g.out.split_off(start).trim().trim_end_matches(',').to_string()
}

/// A page's or component's own action blocks (`ActionBlock::page`, Action Blocks › Scope › Page Level): methods of its
/// State, as FlutterFlow writes them in the page's model, which read and change its state and its widgets' values.
fn block_methods(project: &Project, owner: u64, component: bool) -> String {
    let mut t = String::new();
    // A callback's block is written where it is given (`actions::inline_callback`).
    for block in project.action_blocks.iter().filter(|b| b.page == Some(owner) && !b.callback) {
        let mut g = if component { Gen { component: Some(owner), ..Gen::new(project) } } else { Gen { page: Some(owner), ..Gen::new(project) } };
        g.actions(2, &block.actions);
        if !block.description.trim().is_empty() { t.push_str(&format!("  /// {}\n", block.description.trim().replace('\n', "\n  /// "))); }
        t.push_str(&format!("  Future {}(BuildContext context, {{{}dynamic data}}) async {{\n{}  }}\n\n", crate::action::ident(&block.name), super::files::block_params(block), g.out));
    }
    t
}

/// The actions of a page's or component's own action blocks.
fn block_actions(project: &Project, owner: u64) -> Vec<Action> {
    project.action_blocks.iter().filter(|b| b.page == Some(owner)).flat_map(|b| b.actions.iter().cloned()).collect()
}

pub fn page_file(project: &Project, page: &Page) -> CodeFile {
    let mut file = page_file_inner(project, page, true);
    file.text = drop_unused_values(file.text);
    let n = &Names::STANDARD;
    file.text = search_results(file.text, &n.page_class(&page.name));
    // The widget code rules (lot 4i, crate::export::codegen::widget_rules).
    let mut state: Vec<String> = page.state.iter().map(|v| camel(&v.name)).collect();
    state.extend(promoted_fields(&file.text));
    file.text = super::widget_rules::apply(&n.page_class(&page.name), &page.root, &state, file.text);
    file.text = selected(project, file.text);
    file.text = crate::setting::app_setting::web_deployment::page_title(project, page, file.text);
    file
}

/// A page's or component's file with the app state values its builds read selected (crate::export::codegen::standard_state).
fn selected(project: &Project, text: String) -> String {
    super::standard_state::select_in_builds(&Names::STANDARD, &super::state_access::state_types(project), &text)
}

/// A page or component whose widgets and actions keep no value leaves out `_values` (an unused field), and one whose
/// actions start no shader animation `_shaderAnimRunning`.
pub fn drop_unused_values(mut text: String) -> String {
    for (name, declaration) in [("_values", "  final Map<String, dynamic> _values = {"), ("_shaderAnimRunning", "  final Map<String, bool> _shaderAnimRunning = {")] {
        if text.matches(name).count() != 1 {
            continue;
        }
        let Some(start) = text.find(declaration) else { continue };
        let Some(len) = text[start..].find(";\n") else { continue };
        text = format!("{}{}", &text[..start], &text[start + len + 2..]);
    }
    text
}

/// The page's file as `Gen` writes it: before the widget code rules (`page_file`), its widgets marked for them
/// (`rules`) or not (`widgets_page_file`).
pub fn page_file_inner(project: &Project, page: &Page, rules: bool) -> CodeFile {
    let outer = super::action_code::FLOWS.with(|f| f.replace(Some(vec![])));
    let mut file = super::state_access::with_access(super::state_access::Access::Build, || page_file_written(project, page, rules)).0;
    let flows = super::action_code::FLOWS.with(|f| f.replace(outer)).unwrap_or_default();
    let mut lists: Vec<Vec<Action>> = vec![page.on_load.clone(), page.on_dispose.clone(), block_actions(project, page.id)];
    page.walk_all(&mut |n| for f in &n.flows { lists.push(f.actions.clone()); });
    let taken: Vec<String> = page.state.iter().map(|v| camel(&v.name)).collect();
    file.text = promote_outputs(file.text, &Names::STANDARD.page_class(&page.name), &action_outputs(&lists), &flows, &taken);
    file
}

/// The names the actions of these flows give their outputs.
fn action_outputs(lists: &[Vec<Action>]) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for list in lists {
        crate::action::walk(list, &mut |a| if let Action::Do(c) = a {
            if !c.output.trim().is_empty() { out.insert(crate::action::ident(&c.output)); out.insert(crate::action::ident_public(&c.output)); }
        });
    }
    out
}

/// An action's output read outside the flow that gives it (another trigger's flow, a widget's value: Movie Template's
/// grid of the search's `movies`, Quiz - Finale's timer reading the answers' query, ElectroStock's barcode `scan`):
/// a field of the page's or component's State, set where the flow gives it, as FlutterFlow keeps every output in the
/// page's model (`_model.movies`). Before, the reads named a local of another flow and didn't compile.
pub fn promote_outputs(text: String, class: &str, outputs: &std::collections::BTreeSet<String>, flows: &[String], taken: &[String]) -> String {
    let marker = format!("class _{class}State extends State<{class}> {{\n");
    if !text.contains(&marker) { return text; }
    let mut promoted = vec![];
    let flow_lines: std::collections::HashSet<&str> = flows.iter().flat_map(|f| f.lines().map(str::trim)).collect();
    for name in outputs.iter().filter(|n| !n.is_empty() && !taken.contains(n)) {
        let e = regex::escape(name);
        let (Ok(declaration), Ok(read)) = (
            regex::Regex::new(&format!(r"^\s*(?:(?:final|var|late|dynamic|[A-Z]\w*(?:<[^=;]*>)?\??|bool\??|int\??|double\??|num\??)\s+)+{e}\s*(?:=[^=>]|;)")),
            regex::Regex::new(&format!(r"(?:^|[^.\w$'\x22]){e}\b(?:[^:\w']|$)")),
        ) else { continue };
        if !text.contains(name.as_str()) { continue; }
        // A field of the State already, or one `search_results` makes (a search's `List<dynamic> algoliaResults = [];`:
        // Legacy, DreamBrush).
        if ["searchResults", "algoliaResults"].contains(&name.as_str()) { continue; }
        // (A flow's own lines aren't fields: a callback's body is printed at its own margin.)
        let field = regex::Regex::new(&format!(r"^  (?:(?:final|late|static|const)\s+)*[A-Za-z_][\w<>?,\[\] ]*\s{e}\s*(?:=|;)")).ok();
        if field.is_some_and(|f| text.lines().any(|l| f.is_match(l) && !flow_lines.contains(l.trim()))) { continue; }
        // The lines of each flow that declares it are its own reads; a read on any other line is from elsewhere (the
        // lines compared trimmed: a callback's flow is printed at its own margin).
        // Counted: another flow may read it on a line the same as one of its own (Cafeza's add-to-cart button repeats the
        // page load's « if (cartItemList is not empty) »).
        let mut own: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for l in flows.iter().filter(|f| f.lines().any(|l| declaration.is_match(l))).flat_map(|f| f.lines()) { *own.entry(l.trim()).or_default() += 1; }
        let mut reads: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for l in text.lines().filter(|l| !declaration.is_match(l) && read.is_match(l)) { *reads.entry(l.trim()).or_default() += 1; }
        if reads.iter().any(|(l, n)| *n > own.get(l).copied().unwrap_or(0)) { promoted.push(name.clone()); }
    }
    if promoted.is_empty() { return text; }
    let mut out = String::with_capacity(text.len() + 32 * promoted.len());
    let declarations: Vec<(regex::Regex, regex::Regex)> = promoted.iter().filter_map(|name| {
        let e = regex::escape(name);
        Some((regex::Regex::new(&format!(r"^(\s*)(?:(?:final|var|late|[A-Z]\w*(?:<[^=;]*>)?\??|bool\??|int\??|double\??|num\??|dynamic)\s+)+({e}\s*=[^=>].*)$")).ok()?,
              regex::Regex::new(&format!(r"^\s*dynamic\s+{e};\s*$")).ok()?))
    }).collect();
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches('\n');
        if declarations.iter().any(|(_, hoisted)| hoisted.is_match(body)) { continue; }
        match declarations.iter().find_map(|(d, _)| d.captures(body)) {
            Some(c) => { out.push_str(&c[1]); out.push_str(&c[2]); if line.ends_with('\n') { out.push('\n'); } }
            None => out.push_str(line),
        }
    }
    let fields: String = promoted.iter().map(|n| format!("  dynamic {n};\n")).collect();
    out.replacen(&marker, &format!("{marker}{fields}"), 1)
}

/// The fields `promote_outputs` gave the State (`  dynamic <name>;`), for the widget code rules: a widget reading one
/// stays in the State's build.
fn promoted_fields(text: &str) -> Vec<String> {
    text.lines().filter_map(|l| l.strip_prefix("  dynamic ").and_then(|r| r.strip_suffix(';')).filter(|n| n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).map(str::to_string)).collect()
}

fn page_file_written(project: &Project, page: &Page, rules: bool) -> CodeFile {
    let mut g = Gen { page: Some(page.id), ..Gen::new(project) };
    g.mark_nodes = rules;
    let n = g.names;
    let class = n.page_class(&page.name);
    let body_start = g.out.len();
    g.node(&page.root, 4);
    let body = g.out.split_off(body_start);
    // The app bar's title as the Text widget it is (crate::editor::property::app_bar_title), written by the same Gen: its imports
    // (GradientText, AutoSizeText) count with the body's.
    let title_code = page.app_bar.as_ref().and_then(|b| b.title_widget.as_deref()).map(|node| {
        // Outside the body, as a slot (`slot_code`): the page's own query is its last result there (DreamBrush's
        // IndividualAlbum title, SoftHouse's AtividadesAgendadas header read `query<id>`, which isn't in scope).
        let _outside = crate::editor::data::variable_sources::OutsideBody::enter();
        let start = g.out.len();
        g.node(node, 5);
        g.out.split_off(start).trim().trim_end_matches(',').to_string()
    });
    // The FAB's Icon, written by the same Gen (crate::editor::left::page_elements); its On Tap is the button's onPressed (the import
    // keeps the button's actions on its child).
    let fab_tap: Vec<Action> = page.fab_options.child.as_ref().map(|c| c.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect()).unwrap_or_default();
    let fab_child = page.fab.as_ref().and(page.fab_options.child.as_ref()).map(|node| {
        let mut node = node.clone();
        node.flows.retain(|f| f.trigger != Trigger::OnTap);
        slot_code(&mut g, &node)
    });
    let fab_pressed = (page.fab.is_some() && !fab_tap.is_empty()).then(|| {
        let _outside = crate::editor::data::variable_sources::OutsideBody::enter();
        let start = g.out.len();
        g.actions(6, &fab_tap);
        g.out.split_off(start)
    });
    // The other slots' widgets (`Page::slots`): the AppBar's Leading, Actions and Bottom, the drawers' content.
    let bar = page.app_bar.as_ref();
    let leading_code = bar.and_then(|b| b.leading.as_deref()).map(|n| slot_code(&mut g, n));
    let action_codes: Vec<String> = bar.map(|b| b.actions.iter().map(|n| slot_code(&mut g, n)).collect()).unwrap_or_default();
    let bottom_code = bar.and_then(|b| b.bottom.as_deref()).map(|n| slot_code(&mut g, n));
    let drawer_codes: Vec<Option<String>> = [(page.drawer, &page.drawer_options), (page.end_drawer, &page.end_drawer_options)].into_iter()
        .map(|(on, o)| o.child.as_ref().filter(|_| on).map(|n| slot_code(&mut g, n))).collect();
    // The page's widgets with its slots', for what is declared once for them all (controllers, imports, classes).
    let all = {
        let mut all = Node::new(Kind::Column);
        all.children = std::iter::once(page.root.clone()).chain(page.slots().into_iter().cloned()).collect();
        all
    };
    let mut t = String::new();
    t.push_str(&n.support_imports());
    t.push_str("import '/app_state.dart';\n");
    t.push_str("import '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\n");
    // Every page may hold a Custom Widget (crate::widget::custom_widget).
    t.push_str(crate::widget::custom_widget::IMPORT);
    t.push_str("\nimport '/actions/action_blocks.dart' as action_blocks;\n");
    t.push_str(&crate::action::export::page_imports(project));
    // requiredImports 0x112d8ec: the files declaring the custom classes the actions use.
    let mut used: Vec<Action> = page.on_load.iter().chain(&page.on_dispose).cloned().chain(block_actions(project, page.id)).collect();
    all.walk(&mut |n| for f in &n.flows { used.extend(f.actions.iter().cloned()); });
    for import in crate::editor::data::custom_classes::imports(project, &[&used]) {
        t.push_str(&format!("{import}\n"));
    }
    // Every component an instance may place (crate::widget::component_ref).
    for c in &project.components {
        t.push_str(&crate::widget::component_ref::import(n, c));
    }
    for other in project.pages.iter().filter(|o| o.id != page.id) {
        t.push_str(&format!("import '/{}';\n", n.page_path(&other.name)));
    }
    // The imports the widgets need, around Material's (crate::widget::support).
    let (before, after) = crate::widget::support::page_imports(n, &all, &g.imports.borrow());
    t.push_str(&before);
    t.push_str("import 'package:flutter/material.dart';\n");
    t.push_str(&after);
    t.push_str("import 'package:flutter/scheduler.dart';\nimport 'package:flutter/semantics.dart';\nimport 'package:flutter/services.dart';\nimport 'package:provider/provider.dart';\n");
    // Page Imports › Add Import: the page's own, after the others (crate::editor::property::page_panel).
    for import in &page.imports { if !t.contains(import.as_str()) { t.push_str(&format!("{import}\n")); } }
    t.push('\n');
    if !page.description.is_empty() {
        // Every line of it a doc comment (a template's page description is a whole brief: TrendVibe's Login_02).
        t.push_str(&format!("/// {}\n", page.description.trim_end().replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\n/// ")));
    }
    let parameter_args = page.params.iter().map(|v| format!(", this.{}", camel(&v.name))).collect::<String>();
    let parameter_fields = page.params.iter().map(|v| {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().into() };
        format!("  final {} {};\n", nullable(&ty), camel(&v.name))
    }).collect::<String>();
    t.push_str(&format!("class {class} extends StatefulWidget {{\n  const {class}({{super.key{parameter_args}}});\n{parameter_fields}\n\n  static String routeName = '{}';\n  static String routePath = '{}';\n\n  @override\n  State<{class}> createState() => _{class}State();\n}}\n\n", pascal(&page.name), page.route));
    t.push_str(&format!("class _{class}State extends State<{class}> {{\n  final scaffoldKey = GlobalKey<ScaffoldState>();\n\n"));
    let mut fields = crate::editor::data::variable_sources::widget_fields(&all, project);
    // On Dispose (FlutterFlow's ON_DISPOSE): its actions start as the page closes, before its own things are let go,
    // as FlutterFlow writes them (`() async { … }();`). The page's context is leaving the tree: the app state is the
    // instance's (`AppState.instance`), not the context's.
    if !page.on_dispose.is_empty() {
        let mut dg = Gen { page: Some(page.id), ..Gen::new(project) };
        dg.actions(3, &page.on_dispose);
        let read = format!("final {} = context.read<{}>();", super::state_access::STATE_LOCAL, n.app_state);
        let code = dg.out.replace(&read, &format!("final {} = {}.instance;", super::state_access::STATE_LOCAL, n.app_state));
        fields = fields.replacen("    super.dispose();\n", &format!("    () async {{\n{code}    }}();\n    super.dispose();\n"), 1);
    }
    t.push_str(&fields);
    for v in &page.state {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
        let init = if v.is_list { list_literal(v.ty, &v.default) } else { literal(v.ty, &v.default) };
        t.push_str(&format!("  {ty} {} = {init};\n", camel(&v.name)));
    }
    if !page.state.is_empty() {
        t.push('\n');
    }
    t.push_str(&block_methods(project, page.id, false));
    {
        let mut lg = Gen { page: Some(page.id), ..Gen::new(project) };
        lg.actions(3, &page.on_load);
        t.push_str(&format!("  @override\n  void initState() {{\n    super.initState();\n    {}.addListener(_variableChanged);\n    for (final node in _focus.values) {{ node.addListener(_variableChanged); }}\n    SchedulerBinding.instance.addPostFrameCallback((_) async {{\n", n.variable_services));
        t.push_str(&lg.out);
        t.push_str("    });\n  }\n\n");
    }
    // The page is rebuilt on the app state values it reads (`context.select`, lot 4b: `select_in_builds`), not on the
    // whole state.
    t.push_str("  @override\n  Widget build(BuildContext context) {\n    return ");
    let opacity = crate::editor::property::opacity::dart_open(&page.opacity, project);
    if let Some(open) = &opacity { t.push_str(open); t.push('\n'); }
    t.push_str("GestureDetector(\n");
    if page.hide_keyboard_on_tap {
        t.push_str("      onTap: () {\n        FocusScope.of(context).unfocus();\n        FocusManager.instance.primaryFocus?.unfocus();\n      },\n");
    }
    if page.exclude_background_dismiss_from_accessibility {
        t.push_str("      excludeFromSemantics: true,\n");
    }
    if page.disable_android_back_button {
        t.push_str("      child: PopScope(\n        canPop: false,\n        child: Scaffold(\n");
    } else {
        t.push_str("      child: Scaffold(\n");
    }
    t.push_str("        key: scaffoldKey,\n");
    // Additional Flutter Properties: the Scaffold's own arguments, as written (crate::editor::property::page_panel::extra_arguments).
    for argument in crate::editor::property::page_panel::extra_arguments(&page.extra_properties) { t.push_str(&format!("        {argument}\n")); }
    if page.disable_resize_to_avoid_bottom_inset {
        t.push_str("        resizeToAvoidBottomInset: false,\n");
    }
    let background = page.bindings.get("background").map(|b| b.dart(project)).unwrap_or_else(|| color(&page.background));
    t.push_str(&format!("        backgroundColor: {background},\n"));
    let mut sliver_bar = None;
    if let Some(ab) = &page.app_bar {
        let back = setting::appbar::BACK.get(project);
        // App Bar › ICON: Default Icon and Icon Size (crate::setting::general::nav_bar_settings).
        let back_icon = if setting::appbar::BACK_ICON.is_set(project) { crate::editor::property::icon_picker::dart(&crate::setting::general::nav_bar_settings::back_icon(project)) }
            else { format!("Icons.{}", if back == "Chevron" {"chevron_left"} else {"arrow_back"}) };
        let icon_size = setting::appbar::ICON_SIZE.str(project).trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0)
            .map(|v| format!(", size: {}", crate::export::codegen::dart_f32(v))).unwrap_or_default();
        let leading = if ab.back_button && back != "Hidden" {
            format!("IconButton(icon: Icon({back_icon}{icon_size}), onPressed: () => context.safePop())")
        } else { "null".into() };
        let button_color = (ab.button_color != ColorRef::None).then(|| color(&ab.button_color));
        let icon_color = setting::appbar::ICON_COLOR.raw(project).map(|_| color(&ColorRef::Custom(crate::setting::visual::color(project, &setting::appbar::ICON_COLOR, "#FFFFFF").to_srgba_unmultiplied()))).unwrap_or_else(|| color(&ab.text_color));
        let icon_color = button_color.unwrap_or(icon_color);
        // round20/code/AppBar.dart: no leading, iconTheme or toolbarHeight on a new bar.
        let has_back = ab.back_button && back != "Hidden";
        // The bar's own Leading widget (several lines: `Parts::leading`), else the default button.
        let leading_lines = if leading_code.is_some() {
            format!("          iconTheme: IconThemeData(color: {icon_color}),\n")
        } else if has_back {
            format!("          leading: {leading},\n          iconTheme: IconThemeData(color: {icon_color}),\n")
        } else { String::new() };
        // The bar's own Leading widget takes the default button's place.
        let has_back = has_back && leading_code.is_none();
        let settings_toolbar = setting::appbar::HEIGHT.is_set(project).then(|| crate::setting::visual::number(project, &setting::appbar::HEIGHT, 56.0, 40.0, 120.0));
        // A walkthrough step on the App Bar's title (crate::setting::general::walkthroughs::app_bar_title_id): its key.
        let title_id = crate::setting::general::walkthroughs::app_bar_title_id(page);
        let (title_key_open, title_key_close) = if crate::action::export::is_walkthrough_target(project, title_id) {
            (format!("KeyedSubtree(key: {}('{title_id}'), child: ", Names::STANDARD.walkthrough_key), ")".to_string())
        } else { (String::new(), String::new()) };
        let title_style = {
            // The title's own theme style (imported bars), else Headline Medium at the App Bar size.
            if ab.title_style.is_empty() {
                // App Bar › TEXT: the theme style chosen (Headline Medium), its family, size and colour.
                let chosen = crate::setting::general::nav_bar_settings::text_style(project);
                let base = if chosen == "Custom" { "headlineMedium".to_string() } else { chosen.clone() };
                let family = match setting::appbar::FONT_FAMILY.str(project) {
                    "" | "Primary Family" => String::new(),
                    "Secondary Family" => format!(", fontFamily: {}", crate::export::codegen::dart_str(&project.theme.body_font)),
                    f => format!(", fontFamily: {}", crate::export::codegen::dart_str(f)),
                };
                let size = match crate::setting::general::nav_bar_settings::title_size(project) { Some(v) => format!(", fontSize: {:.1}", v.clamp(1.0, 400.0)), None => String::new() };
                format!("{}.override(color: {}{size}{family})", style(&base), color(&ab.text_color))
            } else {
                format!("{}.override(color: {})", style(&ab.title_style), color(&ab.text_color))
            }
        };
        let title = match &title_code {
            Some(code) => format!("{title_key_open}{code}{title_key_close}"),
            None => format!("{title_key_open}Text({}, style: {title_style}){title_key_close}", crate::localization::expression(project, &ab.title)),
        };
        // The bar's code, and a collapsible bar's sliver for the body (crate::editor::property::app_bar).
        let parts = crate::editor::property::app_bar::Parts { title: &title, leading_lines: &leading_lines, has_back, settings_toolbar, leading: leading_code.as_deref(), actions: &action_codes, bottom: bottom_code.as_deref() };
        let (code, sliver) = crate::editor::property::app_bar::scaffold_code(project, page, ab, &parts);
        t.push_str(&code);
        sliver_bar = sliver;
    }
    for (i, (on, field, options)) in [(page.drawer, "drawer", &page.drawer_options), (page.end_drawer, "endDrawer", &page.end_drawer_options)].into_iter().enumerate() {
        if let (true, Some(child)) = (on, &drawer_codes[i]) {
            // Its own content (`DrawerOptions::child`).
            let args: String = crate::editor::left::page_elements::drawer_args(options).into_iter().map(|a| format!("{a}, ")).collect();
            let drawer = format!("Drawer({args}child: {child})");
            let opacity = options.opacity.value.value.parse::<f64>().unwrap_or(1.0);
            let drawer = if (opacity - 1.0).abs() > f64::EPSILON { format!("Opacity(opacity: {}, child: {drawer})", crate::render::shaders::dart_double(opacity)) } else { drawer };
            t.push_str(&format!("        {field}: {drawer},\n"));
            continue;
        }
        if on {
            // Its Elevation and Width (crate::editor::left::page_elements::drawer_args); its content the app's pages.
            let args: String = crate::editor::left::page_elements::drawer_args(options).into_iter().map(|a| format!("{a}, ")).collect();
            let opacity = options.opacity.value.value.parse::<f64>().unwrap_or(1.0);
            if (opacity - 1.0).abs() > f64::EPSILON { t.push_str(&format!("        {field}: Opacity(opacity: {}, child: Drawer({args}child: ListView(children: [\n", crate::render::shaders::dart_double(opacity))); }
            else { t.push_str(&format!("        {field}: Drawer({args}child: ListView(children: [\n")); }
            for other in &project.pages {
                t.push_str(&format!(
                    "          ListTile(title: Text({}), onTap: () => context.pushNamed({}.routeName)),\n",
                    crate::localization::expression(project,&other.name),
                    n.page_class(&other.name)
                ));
            }
            let opacity = options.opacity.value.value.parse::<f64>().unwrap_or(1.0);
            t.push_str(if (opacity - 1.0).abs() > f64::EPSILON { "        ]))),\n" } else { "        ])),\n" });
        }
    }
    let fab_icon = |_: &Node| fab_child.clone().unwrap_or_default();
    if let Some(code) = crate::editor::left::page_elements::fab_code(page, &fab_icon, &|c: &ColorRef| color(c), fab_pressed.as_deref()) {
        t.push_str(&format!("        floatingActionButton: {code},\n"));
    }
    // Original ScaffoldCodeGen.generateBodyCode 0x46facc: an independent mask
    // takes precedence over the uniform flag, including an all-false mask.
    // Without a safe area the body is the page's root itself (a Container around it was `avoid_unnecessary_containers`).
    let wrapped = page.safe_area_edges.is_some() || page.safe_area;
    let mut content = String::new();
    if let Some(edges) = page.safe_area_edges {
        content.push_str(&format!("SafeArea(\n          left: {},\n          top: {},\n          right: {},\n          bottom: {},\n          child:\n", edges.left, edges.top, edges.right, edges.bottom));
    } else if wrapped {
        content.push_str("SafeArea(\n          top: true,\n          child:\n");
    }
    content.push_str(&body);
    if wrapped { content.push_str("        ),\n"); }
    match (&sliver_bar, page.app_bar.as_ref()) {
        // A collapsible bar: the body under it in a NestedScrollView, as FlutterFlow writes a SliverAppBar.
        (Some(sliver), Some(ab)) => t.push_str(&format!(
            "        body: NestedScrollView(\n          floatHeaderSlivers: {},\n          headerSliverBuilder: (context, _) => [\n{sliver}          ],\n          body: Builder(\n            builder: (context) {{\n              return {};\n            }},\n          ),\n        ),\n",
            crate::editor::property::app_bar::floats(ab), content.trim().trim_end_matches(','))),
        _ if wrapped => t.push_str(&format!("        body: {content}")),
        _ => t.push_str(&format!("        body:\n{content}")),
    }
    t.push_str("      ),\n");
    if page.disable_android_back_button { t.push_str("      ),\n"); }
    t.push_str("    )");
    if opacity.is_some() { t.push_str(",\n    )"); }
    t.push_str(";\n  }\n}\n");
    let t = struct_imports(project, t);
    CodeFile { path: format!("lib/{}", n.page_path(&page.name)), text: t }
}

/// Tests: the page's file without the widget code rules of lot 4i (no part taken out, no StatelessWidget), the
/// widgets' code as `Gen` writes it.
#[cfg(any(test, feature = "test-support"))]
pub fn widgets_page_file(project: &Project, page: &Page) -> CodeFile {
    let mut file = page_file_inner(project, page, false);
    file.text = selected(project, drop_unused_values(file.text));
    file
}

/// Tests: `widgets_page_file` for a component.
#[cfg(any(test, feature = "test-support"))]
pub fn widgets_component_file(project: &Project, c: &Component) -> CodeFile {
    let mut file = component_file_inner(project, c, false);
    file.text = selected(project, drop_unused_values(file.text));
    file
}

pub fn component_file(project: &Project, c: &Component) -> CodeFile {
    let mut file = component_file_inner(project, c, true);
    file.text = drop_unused_values(file.text);
    let n = &Names::STANDARD;
    file.text = search_results(file.text, &n.component_class(&c.name));
    let mut state: Vec<String> = c.root.inspector.component_state.iter().map(|v| camel(&v.name)).collect();
    state.extend(promoted_fields(&file.text));
    file.text = super::widget_rules::apply(&n.component_class(&c.name), &c.root, &state, file.text);
    file.text = selected(project, file.text);
    file
}

pub fn component_file_inner(project: &Project, c: &Component, rules: bool) -> CodeFile {
    let outer = super::action_code::FLOWS.with(|f| f.replace(Some(vec![])));
    let mut file = super::state_access::with_access(super::state_access::Access::Build, || component_file_written(project, c, rules)).0;
    let flows = super::action_code::FLOWS.with(|f| f.replace(outer)).unwrap_or_default();
    let mut lists: Vec<Vec<Action>> = vec![c.root.inspector.component_on_init.clone(), c.root.inspector.component_on_dispose.clone(), block_actions(project, c.id)];
    c.root.walk(&mut |n| for f in &n.flows { lists.push(f.actions.clone()); });
    let taken: Vec<String> = c.root.inspector.component_state.iter().map(|v| camel(&v.name)).collect();
    file.text = promote_outputs(file.text, &Names::STANDARD.component_class(&c.name), &action_outputs(&lists), &flows, &taken);
    file
}

fn component_file_written(project: &Project, c: &Component, rules: bool) -> CodeFile {
    let mut g = Gen { component: Some(c.id), ..Gen::new(project) };
    g.mark_nodes = rules;
    g.node(&c.root, 2);
    let n = g.names;
    let class = n.component_class(&c.name);
    let text = format!(
        "{support}import '/app_state.dart';\nimport '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\n{custom_widgets}\nimport '/actions/action_blocks.dart' as action_blocks;\nimport 'package:flutter/material.dart';\n{scheduler}import 'package:flutter/services.dart';\n\nclass {class} extends StatefulWidget {{\n  const {class}({{super.key}});\n\n  @override\n  State<{class}> createState() => _{class}State();\n}}\n\nclass _{class}State extends State<{class}> {{\n  @override\n  Widget build(BuildContext context) {{\n    return\n{};\n  }}\n}}\n",
        g.out.trim_end().trim_end_matches(','),
        custom_widgets = crate::widget::custom_widget::IMPORT,
        support = n.support_imports(),
        // On Initialization runs after the first frame (SchedulerBinding).
        scheduler = if c.root.inspector.component_on_init.is_empty() { "" } else { "import 'package:flutter/scheduler.dart';\n" },
    );
    // The imports the widgets need, around Material's (crate::widget::support).
    let (before, after) = crate::widget::support::component_imports(n, &c.root, &g.imports.borrow());
    // The pages its actions open and the components they show (a bottom sheet, a dialog).
    let (mut pages, mut shown) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    let own_blocks = block_actions(project, c.id);
    let flows = std::iter::once(own_blocks.as_slice()).chain(std::iter::once(c.root.inspector.component_on_init.as_slice()));
    let mut lists: Vec<Vec<Action>> = flows.map(|l| l.to_vec()).collect();
    c.root.walk(&mut |node| for f in &node.flows { lists.push(f.actions.clone()); });
    for list in &lists {
        crate::action::walk(list, &mut |a| match a {
            // Any action opening a page (Navigate To, Log Out's page…: ChatMate's LogOut component).
            Action::Do(call) if call.params.get("page").and_then(|p| p.parse::<u64>().ok()).is_some() => { pages.insert(call.get("page").parse::<u64>().unwrap_or(0)); }
            Action::Do(call) if matches!(call.kind.as_str(), "bottom_sheet" | "custom_dialog") => { shown.insert(call.get("component").parse::<u64>().unwrap_or(0)); }
            Action::NavigateTo { page } => { pages.insert(*page); }
            _ => {}
        });
    }
    // And any page its code names (an authentication action's page after it: SoftHouse's ProfileInfo signs out to
    // Login, ChatMate's LogOut to Onboarding).
    let mut others: String = project.pages.iter().filter(|p| pages.contains(&p.id) || text.contains(&format!("{}.route", n.page_class(&p.name)))).map(|p| format!("import '/{}';\n", n.page_path(&p.name))).collect();
    others.extend(project.components.iter().filter(|o| o.id != c.id && shown.contains(&o.id)).map(|o| crate::widget::component_ref::import(n, o)));
    let text = text.replacen("import 'package:flutter/material.dart';\n", &format!("{before}{others}import 'package:flutter/material.dart';\n{after}"), 1);
    let marker = format!("class _{class}State extends State<{class}> {{\n");
    // On Initialization and On Dispose (the component's ON_INIT_STATE / ON_DISPOSE, crate::editor::property::inspector): as a page's On
    // Page Load (after the first frame) and On Dispose (started as it goes).
    let on_init = if c.root.inspector.component_on_init.is_empty() { String::new() } else {
        let mut lg = Gen { component: Some(c.id), ..Gen::new(project) };
        lg.actions(3, &c.root.inspector.component_on_init);
        format!(" SchedulerBinding.instance.addPostFrameCallback((_) async {{\n{}    }});", lg.out)
    };
    let mut fields = crate::editor::data::variable_sources::widget_fields(&c.root, project);
    if !c.root.inspector.component_on_dispose.is_empty() {
        let mut dg = Gen { component: Some(c.id), ..Gen::new(project) };
        dg.actions(3, &c.root.inspector.component_on_dispose);
        let read = format!("final {} = context.read<{}>();", super::state_access::STATE_LOCAL, n.app_state);
        let code = dg.out.replace(&read, &format!("final {} = {}.instance;", super::state_access::STATE_LOCAL, n.app_state));
        fields = fields.replacen("    super.dispose();\n", &format!("    () async {{\n{code}    }}();\n    super.dispose();\n"), 1);
    }
    // A component whose state a page or another component reads (FlutterFlow's child model): its State in the variable
    // services' registry while it is on screen, its changes rebuilding the pages (crate::editor::data::variable_sources).
    let registered = c.root.props.spec.contains_key(crate::editor::data::variable_sources::STATE_READ_OUTSIDE);
    if registered {
        fields = fields.replacen("    super.dispose();\n", &format!("    if ({vs}.components['{id}'] == this) {vs}.components.remove('{id}');\n    super.dispose();\n", vs = n.variable_services, id = c.id), 1);
        fields.push_str(&format!("  @override\n  void setState(VoidCallback fn) {{\n    super.setState(fn);\n    {}.componentChanged();\n  }}\n", n.variable_services));
    }
    let register = if registered { format!(" {}.components['{}'] = this;", n.variable_services, c.id) } else { String::new() };
    let replacement = format!("{marker}{fields}  @override\n  void initState() {{ super.initState();{register} {}.addListener(_variableChanged); for (final node in _focus.values) {{ node.addListener(_variableChanged); }}{on_init} }}\n", n.variable_services);
    let mut text = text.replace(&marker, &replacement);
    let parameters = &c.root.inspector.component_parameters;
    // "Required" parameters are required named arguments (their fields stay nullable).
    let args = parameters.iter().map(|v| format!(", {}this.{}", if v.required { "required " } else { "" }, camel(&v.name))).collect::<String>();
    text = text.replace("({super.key})", &format!("({{super.key{args}}})"));
    // An enum's value is kept by its name, and the custom code gives the enum itself (Aumadi's customSonner passes a
    // SonnerIconType to Sonner's iconType): either is taken.
    let fields = parameters.iter().map(|v| format!("  final {} {};\n", nullable(&if v.ty == VarType::Action { v.action_dart() } else if v.is_list { format!("List<{}>", v.ty.dart()) } else if v.ty == VarType::Enum { "dynamic".into() } else { v.ty.dart().into() }), camel(&v.name))).collect::<String>();
    text = text.replace("  @override\n  State<", &format!("{fields}\n  @override\n  State<"));
    let mut state = c.root.inspector.component_state.iter().map(|v| format!("  {} {} = {};\n", if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().into() }, camel(&v.name), if v.is_list { list_literal(v.ty, &v.default) } else { state_literal(v.ty, &v.default) })).collect::<String>();
    state.push_str(&block_methods(project, c.id, true));
    text = text.replace(&marker, &format!("{marker}{state}"));
    let referenced = crate::widget::support::referenced_components(&c.root);
    let imports = project.components.iter().filter(|other| other.id != c.id && referenced.contains(&other.id))
        .map(|other| crate::widget::component_ref::import(n, other)).collect::<String>();
    text.insert_str(0,&imports);
    let text = struct_imports(project, text);
    CodeFile { path: format!("lib/{}", n.component_path(&c.name)), text }
}

/// The data structs a page or component file builds (`XStruct(…)`, an import's values): their files imported.
fn struct_imports(project: &Project, text: String) -> String {
    let mut imports = String::new();
    for d in &project.data_types {
        let class = format!("{}Struct", crate::export::codegen::pascal(&d.name));
        let line = format!("import '/backend/schema/structs/{}_struct.dart';\n", snake(&d.name));
        let used = text.match_indices(&class).any(|(i, _)| !text[..i].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'));
        if used && !text.contains(line.trim_end()) { imports.push_str(&line); }
    }
    // An enum the code names (`ScheduleEnum.Requested`, an import's condition: Shift Squad's ScheduleDetail).
    let enums = "import '/backend/schema/enums/enums.dart';\n";
    let names_enum = project.enums.iter().map(|e| format!("{}.", crate::export::codegen::pascal(&e.name)))
        .any(|e| text.match_indices(&e).any(|(i, _)| !text[..i].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')));
    if names_enum && !text.contains(enums.trim_end()) { imports.push_str(enums); }
    if imports.is_empty() { text } else { format!("{imports}{text}") }
}

/// A parameter's nullable type: `dynamic` already is (`dynamic?` was an unnecessary_question_mark warning, VocoStar's
/// data-type parameter `output`).
pub fn nullable(ty: &str) -> String {
    if ty == "dynamic" { ty.to_string() } else { format!("{ty}?") }
}

/// The results of a Simple Search or an Algolia search, which the page's lists read (`SIMPLE_SEARCH`,
/// `ALGOLIA_SEARCH`): a field of its State the search sets (FlutterFlow keeps them in the page's model), not a local
/// of the action's flow that the lists couldn't see.
pub fn search_results(text: String, class: &str) -> String {
    let header = format!("class _{class}State extends State<{class}> {{\n");
    let mut text = text;
    for name in ["searchResults", "algoliaResults"] {
        let used = regex::Regex::new(&format!(r"(?:^|[^.\w$]){name}\b")).map(|r| r.is_match(&text)).unwrap_or(false);
        if !used || !text.contains(&header) { continue }
        text = text.replace(&format!("final {name} = "), &format!("{name} = "));
        if !text.contains(&format!("List<dynamic> {name} = ")) {
            text = text.replacen(&header, &format!("{header}  List<dynamic> {name} = [];\n"), 1);
        }
    }
    text
}
