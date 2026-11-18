//! A page's file (`lib/pages/<page>/<page>_widget.dart`) and a component's (`lib/components/<component>_widget.dart`):
//! imports, the State class with its fields and state, the Scaffold, and the widget tree written by `Gen`.

use super::*;

pub fn page_file(project: &Project, page: &Page) -> CodeFile {
    CURRENT_PAGE.with(|c| c.set(Some(page.id)));
    let mut file = page_file_inner(project, page);
    CURRENT_PAGE.with(|c| c.set(None));
    file.text = drop_unused_values(file.text);
    file
}

/// A page or component whose widgets and actions keep no value leaves out `_ffValues` (an unused field), and one whose
/// actions start no shader animation `_ffShaderAnimRunning`.
pub(super) fn drop_unused_values(mut text: String) -> String {
    for (name, declaration) in [("_ffValues", "  final Map<String, dynamic> _ffValues = {"), ("_ffShaderAnimRunning", "  final Map<String, bool> _ffShaderAnimRunning = {")] {
        if text.matches(name).count() != 1 {
            continue;
        }
        let Some(start) = text.find(declaration) else { continue };
        let Some(len) = text[start..].find(";\n") else { continue };
        text = format!("{}{}", &text[..start], &text[start + len + 2..]);
    }
    text
}

pub(super) fn page_file_inner(project: &Project, page: &Page) -> CodeFile {
    let mut g = Gen::new(project);
    let class = pascal(&page.name);
    let body_start = g.out.len();
    g.node(&page.root, 4);
    let body = g.out.split_off(body_start);
    let mut t = String::new();
    t.push_str("import '/flutter_flow/flutter_flow_theme.dart';\n");
    t.push_str("import '/flutter_flow/flutter_flow_util.dart';\n");
    t.push_str("import '/flutter_flow/flutter_flow_widgets.dart';\n");
    t.push_str("import '/app_state.dart';\n");
    t.push_str("import '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\n");
    // Every page may hold a Custom Widget (crate::widgets::custom_widget).
    t.push_str(crate::widgets::custom_widget::IMPORT);
    t.push_str("\nimport '/actions/action_blocks.dart' as action_blocks;\n");
    t.push_str(&crate::action_exports::page_imports(project));
    // requiredImports 0x112d8ec: the files declaring the custom classes the actions use.
    let mut used: Vec<Action> = page.on_load.clone();
    page.root.walk(&mut |n| for f in &n.flows { used.extend(f.actions.iter().cloned()); });
    for import in crate::custom_classes::imports(project, &[&used]) {
        t.push_str(&format!("{import}\n"));
    }
    // Every component an instance may place (crate::widgets::component_ref).
    for c in &project.components {
        t.push_str(&crate::widgets::component_ref::import(c));
    }
    for other in project.pages.iter().filter(|o| o.id != page.id) {
        t.push_str(&format!("import '/pages/{s}/{s}_widget.dart';\n", s = snake(&other.name)));
    }
    // The imports the widgets need, around Material's (crate::widgets::support).
    let (before, after) = crate::widgets::support::page_imports(&page.root, &g.imports.borrow());
    t.push_str(&before);
    t.push_str("import 'package:flutter/material.dart';\n");
    t.push_str(&after);
    t.push_str("import 'package:flutter/scheduler.dart';\nimport 'package:flutter/semantics.dart';\nimport 'package:flutter/services.dart';\nimport 'package:provider/provider.dart';\n\n");
    if !page.description.is_empty() {
        t.push_str(&format!("/// {}\n", page.description));
    }
    let parameter_args = page.params.iter().map(|v| format!(", this.{}", camel(&v.name))).collect::<String>();
    let parameter_fields = page.params.iter().map(|v| {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().into() };
        format!("  final {} {};\n", nullable(&ty), camel(&v.name))
    }).collect::<String>();
    t.push_str(&format!("class {class}Widget extends StatefulWidget {{\n  const {class}Widget({{super.key{parameter_args}}});\n{parameter_fields}\n\n  static String routeName = '{class}';\n  static String routePath = '{}';\n\n  @override\n  State<{class}Widget> createState() => _{class}WidgetState();\n}}\n\n", page.route));
    t.push_str(&format!("class _{class}WidgetState extends State<{class}Widget> {{\n  final scaffoldKey = GlobalKey<ScaffoldState>();\n\n"));
    t.push_str(&crate::variable_sources::widget_fields(&page.root, project));
    for v in &page.state {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
        let init = if v.is_list { list_literal(v.ty, &v.default) } else { literal(v.ty, &v.default) };
        t.push_str(&format!("  {ty} {} = {init};\n", camel(&v.name)));
    }
    if !page.state.is_empty() {
        t.push('\n');
    }
    {
        let mut lg = Gen::new(project);
        lg.actions(3, &page.on_load);
        t.push_str("  @override\n  void initState() {\n    super.initState();\n    ffVariableServices.addListener(_ffVariableChanged);\n    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }\n    SchedulerBinding.instance.addPostFrameCallback((_) async {\n");
        t.push_str(&lg.out);
        t.push_str("    });\n  }\n\n");
    }
    t.push_str("  @override\n  Widget build(BuildContext context) {\n    context.watch<FFAppState>();\n\n    return ");
    let opacity = crate::opacity::dart_open(&page.opacity, project);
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
    if page.disable_resize_to_avoid_bottom_inset {
        t.push_str("        resizeToAvoidBottomInset: false,\n");
    }
    let background = page.bindings.get("background").map(|b| b.dart(project)).unwrap_or_else(|| color(&page.background));
    t.push_str(&format!("        backgroundColor: {background},\n"));
    if let Some(ab) = &page.app_bar {
        let back = crate::settings::get(project, "appbar.back", "Arrow");
        let leading = if ab.back_button && back != "Hidden" {
            format!("IconButton(icon: Icon(Icons.{}), onPressed: () => context.safePop())", if back == "Chevron" {"chevron_left"} else {"arrow_back"})
        } else { "null".into() };
        let button_color = (ab.button_color != ColorRef::None).then(|| color(&ab.button_color));
        let icon_color = project.settings.get("appbar.icon_color").map(|_| color(&ColorRef::Custom(crate::settings_visual::color(project,"appbar.icon_color","#FFFFFF").to_srgba_unmultiplied()))).unwrap_or_else(|| color(&ab.text_color));
        let icon_color = button_color.unwrap_or(icon_color);
        // round20/code/AppBar.dart: no leading, iconTheme or toolbarHeight on a new bar.
        let has_back = ab.back_button && back != "Hidden";
        let leading_lines = if has_back {
            format!("          leading: {leading},\n          iconTheme: IconThemeData(color: {icon_color}),\n")
        } else { String::new() };
        let height = ab.toolbar_height.or_else(|| project.settings.contains_key("appbar.height").then(|| crate::settings_visual::number(project, "appbar.height", 56.0, 40.0, 120.0)));
        let height_line = height.map(|h| format!("          toolbarHeight: {h:.1},\n")).unwrap_or_default();
        t.push_str(&format!(
            "        appBar: AppBar(\n          backgroundColor: {},\n          automaticallyImplyLeading: {},\n{leading_lines}          title: Text({}, style: {}),\n          actions: [],\n          centerTitle: {},\n          elevation: {:.1},\n{height_line}        ),\n",
            color(&ab.fill),
            has_back,
            crate::localization::expression(project, &ab.title),
            // The title's own theme style (imported bars), else Headline Medium at the App Bar size.
            if ab.title_style.is_empty() {
                format!("FlutterFlowTheme.of(context).headlineMedium.override(color: {}, fontSize: {:.1})", color(&ab.text_color), crate::settings_visual::number(project, "appbar.title_size", 22.0, 10.0, 48.0))
            } else {
                format!("{}.override(color: {})", style(&ab.title_style), color(&ab.text_color))
            },
            ab.center_title,
            ab.elevation,
        ));
        // AppBar Height: the bar inside a PreferredSize of that height.
        if let Some(height) = ab.appbar_height {
            let start = t.rfind("        appBar: AppBar(").unwrap();
            t.replace_range(start..start + "        appBar: AppBar(".len(), &format!("        appBar: PreferredSize(preferredSize: Size.fromHeight({height:.1}), child: AppBar("));
            let end = t.rfind("        ),\n").unwrap();
            t.replace_range(end..end + "        ),\n".len(), "        )),\n");
        }
    }
    for (on, field) in [(page.drawer, "drawer"), (page.end_drawer, "endDrawer")] {
        if on {
            t.push_str(&format!("        {field}: Drawer(child: ListView(children: [\n"));
            for other in &project.pages {
                t.push_str(&format!(
                    "          ListTile(title: Text({}), onTap: () => context.pushNamed({}Widget.routeName)),\n",
                    crate::localization::expression(project,&other.name),
                    pascal(&other.name)
                ));
            }
            t.push_str("        ])),\n");
        }
    }
    if let Some(icon) = &page.fab {
        t.push_str(&format!("        floatingActionButton: FloatingActionButton(onPressed: () {{}}, backgroundColor: FlutterFlowTheme.of(context).primary, child: Icon(Icons.{icon})),\n"));
    }
    // Original ScaffoldCodeGen.generateBodyCode 0x46facc: an independent mask
    // takes precedence over the uniform flag, including an all-false mask.
    if let Some(edges) = page.safe_area_edges {
        t.push_str(&format!("        body: SafeArea(\n          left: {},\n          top: {},\n          right: {},\n          bottom: {},\n          child:\n", edges.left, edges.top, edges.right, edges.bottom));
    } else {
        t.push_str(if page.safe_area { "        body: SafeArea(\n          top: true,\n          child:\n" } else { "        body: Container(\n          child:\n" });
    }
    t.push_str(&body);
    t.push_str("        ),\n      ),\n");
    if page.disable_android_back_button { t.push_str("      ),\n"); }
    t.push_str("    )");
    if opacity.is_some() { t.push_str(",\n    )"); }
    t.push_str(";\n  }\n}\n");
    CodeFile { path: format!("lib/pages/{}/{}_widget.dart", snake(&page.name), snake(&page.name)), text: t }
}

thread_local! {
    /// The component being generated (Execute Callback calls its Action parameters).
    static CURRENT_COMPONENT: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// The component whose code is being generated, if any.
pub fn current_component() -> Option<u64> { CURRENT_COMPONENT.with(|c| c.get()) }

thread_local! {
    /// The page being generated (the form actions reach the fields of their page).
    static CURRENT_PAGE: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// The root of the page or component whose code is being generated.
pub fn current_root(project: &Project) -> Option<&Node> {
    CURRENT_PAGE.with(|c| c.get()).and_then(|id| project.page(id)).map(|p| &p.root)
        .or_else(|| current_component().and_then(|id| project.component(id)).map(|c| &c.root))
}

pub fn component_file(project: &Project, c: &Component) -> CodeFile {
    let mut file = component_file_inner(project, c);
    file.text = drop_unused_values(file.text);
    file
}

pub(super) fn component_file_inner(project: &Project, c: &Component) -> CodeFile {
    let mut g = Gen::new(project);
    CURRENT_COMPONENT.with(|cell| cell.set(Some(c.id)));
    g.node(&c.root, 2);
    CURRENT_COMPONENT.with(|cell| cell.set(None));
    let class = pascal(&c.name);
    let text = format!(
        "import '/flutter_flow/flutter_flow_theme.dart';\nimport '/flutter_flow/flutter_flow_util.dart';\nimport '/flutter_flow/flutter_flow_widgets.dart';\nimport '/app_state.dart';\nimport '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\n{custom_widgets}\nimport '/actions/action_blocks.dart' as action_blocks;\nimport 'package:flutter/material.dart';\nimport 'package:flutter/services.dart';\n\nclass {class}Widget extends StatefulWidget {{\n  const {class}Widget({{super.key}});\n\n  @override\n  State<{class}Widget> createState() => _{class}WidgetState();\n}}\n\nclass _{class}WidgetState extends State<{class}Widget> {{\n  @override\n  Widget build(BuildContext context) {{\n    return\n{};\n  }}\n}}\n",
        g.out.trim_end().trim_end_matches(','),
        custom_widgets = crate::widgets::custom_widget::IMPORT
    );
    // The imports the widgets need, around Material's (crate::widgets::support).
    let (before, after) = crate::widgets::support::component_imports(&c.root, &g.imports.borrow());
    let text = text.replacen("import 'package:flutter/material.dart';\n", &format!("{before}import 'package:flutter/material.dart';\n{after}"), 1);
    let marker = format!("class _{class}WidgetState extends State<{class}Widget> {{\n");
    let replacement = format!("{marker}{}  @override\n  void initState() {{ super.initState(); ffVariableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) {{ node.addListener(_ffVariableChanged); }} }}\n", crate::variable_sources::widget_fields(&c.root, project));
    let mut text = text.replace(&marker, &replacement);
    let parameters = &c.root.inspector.component_parameters;
    // "Required" parameters are required named arguments (their fields stay nullable).
    let args = parameters.iter().map(|v| format!(", {}this.{}", if v.required { "required " } else { "" }, camel(&v.name))).collect::<String>();
    text = text.replace("({super.key})", &format!("({{super.key{args}}})"));
    let fields = parameters.iter().map(|v| format!("  final {} {};\n", nullable(&if v.ty == VarType::Action { v.action_dart() } else if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().into() }), camel(&v.name))).collect::<String>();
    text = text.replace("  @override\n  State<", &format!("{fields}\n  @override\n  State<"));
    let state = c.root.inspector.component_state.iter().map(|v| format!("  {} {} = {};\n", if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().into() }, camel(&v.name), if v.is_list { list_literal(v.ty, &v.default) } else { state_literal(v.ty, &v.default) })).collect::<String>();
    text = text.replace(&marker, &format!("{marker}{state}"));
    let referenced = crate::widgets::support::referenced_components(&c.root);
    let imports = project.components.iter().filter(|other| other.id != c.id && referenced.contains(&other.id))
        .map(crate::widgets::component_ref::import).collect::<String>();
    text.insert_str(0,&imports);
    CodeFile { path: format!("lib/components/{}_widget.dart", snake(&c.name)), text }
}

/// A parameter's nullable type: `dynamic` already is (`dynamic?` was an unnecessary_question_mark warning, VocoStar's
/// data-type parameter `output`).
pub(crate) fn nullable(ty: &str) -> String {
    if ty == "dynamic" { ty.to_string() } else { format!("{ty}?") }
}
