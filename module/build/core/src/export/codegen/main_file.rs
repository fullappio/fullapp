//! `lib/main.dart`: the app, its routes, theme mode, localisation and navigation bar.

use super::*;
use crate::core::project_setting as setting;

/// App Details "Enable Text Selection" (projectHasAppWideTextSelection 0x41d0a4).
pub fn app_text_selection(project: &Project) -> bool {
    setting::app::TEXT_SELECTION.on(project)
}

pub fn main_file(project: &Project) -> CodeFile {
    let n = &Names::STANDARD;
    let Names { app_state, variable_services, .. } = *n;
    let util = n.support(n.util_file);
    let mut t = format!("import 'package:flutter/material.dart';\nimport 'package:provider/provider.dart';\nimport 'app_state.dart';\nimport '{}';\nimport '{util}';\n", n.support(n.theme_file));
    for p in &project.pages {
        t.push_str(&format!("import '{}';\n", n.page_path(&p.name)));
    }
    // The Custom Nav Bar Component the nav bar shows.
    if let Some(component) = crate::setting::general::nav_bar_component::nav_bar_component(project) {
        t.push_str(&format!("import '{}';\n", n.component_path(&component.name)));
    }
    t.push_str(&format!("import 'package:flutter_localizations/flutter_localizations.dart';\nimport '{}';\n", n.support("internationalization.dart")));
    if setting::supabase::ENABLED.on(project) {t.push_str("import 'backend/supabase/supabase.dart';\n");}
    let initial_name = project.page(project.initial_page).or(project.pages.first()).map(|p| p.name.as_str()).unwrap_or("HomePage");
    let initial = n.page_class(initial_name);
    let initial_name = pascal(initial_name);
    // The one AppState, provided at the top of the app (PLAN_CODE_PROPRE.md lot 4b).
    let new_state = format!("  await {app_state}.instance.initializePersistedState();");
    t.push_str(&format!("\nvoid main() async {{\n  WidgetsFlutterBinding.ensureInitialized();\n{new_state}\n  runApp(\n    MultiProvider(\n      providers: [ChangeNotifierProvider.value(value: {app_state}.instance)],\n      child: MyApp(),\n    ),\n  );\n}}\n\n"));
    // Platforms › Advanced Web Settings › URL Strategy (Path: FlutterFlow's `usePathUrlStrategy()`), and Advanced
    // Android Settings › Use Edge to Edge, after the binding (before what the other settings put right after it) (crate::setting::platform_settings).
    if let Some((import, call)) = crate::setting::platform_settings::url_strategy_code(project) {
        t = t.replacen("import 'package:flutter/material.dart';\n", &format!("import 'package:flutter/material.dart';\n{import}\n"), 1);
        t = t.replacen("  WidgetsFlutterBinding.ensureInitialized();\n", &format!("  WidgetsFlutterBinding.ensureInitialized();\n  {call}\n"), 1);
    }
    if crate::setting::platform_settings::edge_to_edge(project) {
        t = t.replacen("import 'package:flutter/material.dart';\n", "import 'package:flutter/material.dart';\nimport 'package:flutter/services.dart';\n", 1);
        t = t.replacen("  WidgetsFlutterBinding.ensureInitialized();\n", "  WidgetsFlutterBinding.ensureInitialized();\n  SystemChrome.setEnabledSystemUIMode(SystemUiMode.edgeToEdge);\n", 1);
    }
    let init_localizations = "  await AppLanguage.initialize();".to_string();
    t = t.replace(&new_state, &format!("{init_localizations}\n  await {variable_services}.initialize();\n{new_state}"));
    // Trigger Push Notification: the device's token is kept for the signed-in user (crate::action::export).
    if let Some(users) = crate::action::export::push_users_collection(project) {
        t = t.replace("import 'app_state.dart';\n", "import 'app_state.dart';\nimport 'backend/push_notifications/push_notifications_util.dart';\n")
            .replace(&new_state, &format!("  registerPushNotificationToken({});\n{new_state}", dart_str(&users)));
    }
    if setting::supabase::ENABLED.on(project) {t=t.replace(&init_localizations,&format!("  await SupaFlow.initialize();\n{init_localizations}"));}
    // INTEGRATIONS: what each needs at launch (SQLiteManager.initialize(), …), after the binding.
    for (import, call) in crate::setting::integration::main_init(project) {
        t = t.replacen("import 'app_state.dart';\n", &format!("import 'app_state.dart';\n{import}\n"), 1);
        t = t.replace(&init_localizations, &format!("  {call}\n{init_localizations}"));
    }
    // An AdBanner starts the Mobile Ads SDK (crate::widget::embed::admob_initialize).
    if let Some(init) = crate::widget::embed::admob_initialize(project) {
        t = t.replacen(&format!("import '{util}';\n"), &format!("import '{util}';\nimport '{}' show {};\n", n.support(n.widgets_file), n.ad_mob_initialize), 1);
        t = t.replacen("  WidgetsFlutterBinding.ensureInitialized();\n", &format!("  WidgetsFlutterBinding.ensureInitialized();\n  {init};\n"), 1);
    }
    // MyApp keeps no state: a StatelessWidget with a constant constructor and a key (lot 4i,
    // `use_key_in_widget_constructors`).
    t.push_str(&n.apply("class MyApp extends StatelessWidget {\n  const MyApp({super.key});\n\n  @override\n  Widget build(BuildContext context) {\n    return ValueListenableBuilder<ThemeMode>(\n      valueListenable: themeModeNotifier,\n      builder: (context, mode, _) => ValueListenableBuilder<Locale?>(\n      valueListenable: AppLanguage.localeNotifier,\n      builder: (context, locale, _) => MaterialApp(\n      locale: locale,\n      navigatorObservers: [«route_observer»],\n      supportedLocales: AppLanguage.supportedLocales,\n      localeResolutionCallback: (device, supported) => AppLanguage.parseLocale(AppLanguage.resolveCode(device)),\n      localizationsDelegates: [«localizations».delegate, «material_delegate»(), «cupertino_delegate»(), «widgets_delegate»()],\n"));
    // Update Text Scaling Factor: the factor the action set scales the app's text (crate::action::export), within App
    // Details' Min and Max Text Scaling Factor (the original's MediaQuery textScaler clamp, pp+0x1b960).
    let clamp = crate::setting::general::app_details::text_scale_clamp(project);
    if crate::action::export::uses_text_scale(project) {
        t = t.replace("import 'app_state.dart';\n", &format!("import 'app_state.dart';\nimport '{}';\n", n.support("action_utils.dart")));
        if setting::display::PERSIST_TEXT_SCALE.on(project) {
            t = t.replacen("  WidgetsFlutterBinding.ensureInitialized();\n", "  WidgetsFlutterBinding.ensureInitialized();\n  await initializeTextScaleFactor();\n", 1);
        }
        match &clamp {
            None => t.push_str("      builder: (context, child) => ValueListenableBuilder<double?>(valueListenable: textScaleFactorNotifier, builder: (context, factor, _) => factor == null ? child! : MediaQuery(data: MediaQuery.of(context).copyWith(textScaler: TextScaler.linear(factor)), child: child!)),\n"),
            Some(clamp) => t.push_str(&format!("      builder: (context, child) => ValueListenableBuilder<double?>(valueListenable: textScaleFactorNotifier, builder: (context, factor, _) => MediaQuery(data: MediaQuery.of(context).copyWith(textScaler: (factor == null ? MediaQuery.of(context).textScaler : TextScaler.linear(factor)){clamp}), child: child!)),\n")),
        }
    } else if let Some(clamp) = &clamp {
        t.push_str(&format!("      builder: (context, child) => MediaQuery(data: MediaQuery.of(context).copyWith(textScaler: MediaQuery.of(context).textScaler{clamp}), child: child!),\n"));
    }
    // Enable Route Observers: the route observer and the custom navigator observers the custom code declares.
    let observers = setting::routing::OBSERVERS.on(project);
    if observers {
        t = t.replace(&n.apply("navigatorObservers: [«route_observer»],"), "navigatorObservers: appNavigatorObservers,");
    }
    // Settings › Google Analytics › On Page Load: a screen_view for each page shown, from the navigator.
    if crate::setting::integration::analytics::exported(project) && setting::ga::PAGE_VIEW.on(project) {
        t = t.replacen("import 'package:flutter/material.dart';\n", "import 'package:flutter/material.dart';\nimport 'package:firebase_analytics/firebase_analytics.dart';\n", 1);
        t = t.replace(&n.apply("navigatorObservers: [«route_observer»],"), &n.apply("navigatorObservers: [«route_observer», FirebaseAnalyticsObserver(analytics: FirebaseAnalytics.instance)],"));
        t = t.replace("navigatorObservers: appNavigatorObservers,", "navigatorObservers: [...appNavigatorObservers, FirebaseAnalyticsObserver(analytics: FirebaseAnalytics.instance)],");
    }
    t.push_str(&format!("      title: '{}',\n", esc(&project.name)));
    t.push_str(&format!("      themeMode: {},\n", if project.theme.dark_mode_supported { "mode" } else { "ThemeMode.light" }));
    // The themes of lib/core/app_theme.dart (codegen::theme, lot 4c), with the project's colours and styles.
    t.push_str(&format!("      theme: {theme}.light,\n      darkTheme: {theme}.dark,\n", theme = n.theme));
    // Each page's route, with the transition and the parameters' values its navigation gives (RouteArguments), and
    // App Details' default transition (Override Default Transition); the app opens on the route asked (a deep link's
    // page, else the entry page), over the entry page when « Pages Are Subroutes of Root Page » is on.
    let transition = crate::setting::general::app_details::default_transition_dart(project);
    let root_behind = setting::routing::SUBROUTES_ROOT.on(project);
    t.push_str(&format!("      initialRoute: {initial}.routeName,\n      onGenerateRoute: (settings) => pageRoute(settings, routes{}),\n      onGenerateInitialRoutes: (name) => initialRoutes(name, routes, root: {initial}.routeName{}{}),\n",
        transition.as_ref().map(|t| format!(", {t}")).unwrap_or_default(),
        if root_behind { ", rootBehind: true" } else { "" },
        transition.as_ref().map(|t| format!(", defaultTransition: {t}")).unwrap_or_default()));
    let routes_start = t.len();
    t.push_str("    final routes = <String, WidgetBuilder>{\n");
    let nav = crate::setting::visual::nav_pages(project);
    let uses_nav = project.show_nav_bar && nav.len() >= 2;
    let home_uses_nav = uses_nav && project.page(project.initial_page).map(|p| p.nav_item.is_some()).unwrap_or(false);
    if home_uses_nav {
        let resize = if project.page(project.initial_page).is_some_and(|p| p.disable_resize_to_avoid_bottom_inset) { ", disableResizeToAvoidBottomInset: true" } else { "" };
        t.push_str(&format!("        '/': (context) => NavBarPage(initialPage: '{initial_name}'{resize}),\n"));
    } else if app_text_selection(project) {
        // _wrapPageInSelectionAreaCode (0xf81834).
        t.push_str(&format!("        '/': (context) => SelectionArea(child: {initial}()),\n"));
    } else {
        t.push_str(&format!("        '/': (context) => {initial}(),\n"));
    }
    for p in &project.pages {
        let (name, c) = (pascal(&p.name), n.page_class(&p.name));
        if uses_nav && p.nav_item.is_some() {
            let resize = if p.disable_resize_to_avoid_bottom_inset { ", disableResizeToAvoidBottomInset: true" } else { "" };
            t.push_str(&format!("        {c}.routeName: (context) => NavBarPage(initialPage: '{name}'{resize}),\n"));
        } else {
            // The page's parameters get the values its navigation gave.
            let args = p.params.iter().map(|v| format!("{}: {}", camel(&v.name), route_argument(v))).collect::<Vec<_>>().join(", ");
            if app_text_selection(project) {
                t.push_str(&format!("        {c}.routeName: (context) => SelectionArea(child: {c}({args})),\n"));
            } else {
                t.push_str(&format!("        {c}.routeName: (context) => {c}({args}),\n"));
            }
        }
    }
    t.push_str("    };\n");
    // The map is the build's first statement, before the app it routes.
    let routes: String = t.split_off(routes_start).lines().map(|l| format!("{}\n", l.strip_prefix("  ").filter(|_| l.starts_with("        ")).unwrap_or(l))).collect();
    let at = t.rfind("    return ValueListenableBuilder<ThemeMode>(").expect("the app's build");
    t.insert_str(at, &routes);
    // App Assets › Splash: shown over whatever route the app opens on, for its minimum duration
    // (crate::setting::general::app_assets::splash_class), through the app's builder.
    let splash = crate::setting::general::app_assets::splash_class(project);
    if splash.is_some() {
        match t.find("      builder: (context, child) => ") {
            Some(start) => {
                let from = start + "      builder: (context, child) => ".len();
                let end = from + t[from..].find(",\n").unwrap_or(0);
                let inner = t[from..end].to_string();
                t.replace_range(from..end, &format!("SplashScreen(child: {inner})"));
            }
            None => { let at = t.find("      title: ").unwrap_or(t.len()); t.insert_str(at, "      builder: (context, child) => SplashScreen(child: child!),\n"); }
        }
    }
    t.push_str("      ),\n      ),\n    );\n  }\n}\n");
    if let Some(class) = splash { t.push_str(&class); }
    if observers {
        let found = crate::setting::general::app_details::navigator_observers(project);
        for (_, path) in &found {
            let import = format!("import '{}';\n", path.trim_start_matches("lib/"));
            if !t.contains(&import) { t = t.replacen("import 'app_state.dart';\n", &format!("import 'app_state.dart';\n{import}"), 1); }
        }
        t.push_str(&n.apply("\n/// Observers notified of navigation on this app's navigator, in order.\nfinal List<NavigatorObserver> appNavigatorObservers = <NavigatorObserver>[\n  «route_observer»,\n"));
        for (name, _) in &found { t.push_str(&format!("  {name}(),\n")); }
        t.push_str("];\n");
    }
    if uses_nav {
        t.push_str("\nclass NavBarPage extends StatefulWidget {\n  const NavBarPage({super.key, this.initialPage, this.disableResizeToAvoidBottomInset = false});\n  final String? initialPage;\n  final bool disableResizeToAvoidBottomInset;\n\n  @override\n  State<NavBarPage> createState() => _NavBarPageState();\n}\n\n");
        t.push_str("class _NavBarPageState extends State<NavBarPage> {\n  late String _currentPageName = widget.initialPage ?? '");
        t.push_str(&pascal(&nav[0].name));
        t.push_str("';\n\n  @override\n  Widget build(BuildContext context) {\n    final tabs = {\n");
        for p in &nav {
            t.push_str(&format!("      '{}': {}(),\n", pascal(&p.name), n.page_class(&p.name)));
        }
        // A custom nav bar component floats over the page body (extendBody).
        let extend = if crate::setting::general::nav_bar_component::nav_bar_component(project).is_some() { "\n      extendBody: true," } else { "" };
        t.push_str(&format!("    }};\n    return Scaffold(\n      resizeToAvoidBottomInset: !widget.disableResizeToAvoidBottomInset,{extend}\n      body: tabs[_currentPageName],\n      bottomNavigationBar: "));
        let bar = match crate::setting::general::nav_bar_component::nav_bar_component(project) {
            // The original's custom nav bar template: the component in a Container, given the
            // current tab's index and a bounds-checked callback that switches tabs.
            Some(component) => {
                // CONTAINER STYLING: margin, padding, background and radius around the component.
                let sides = |key: &setting::Key| crate::setting::general::nav_bar_component::nav_component_sides(project, key);
                let background = setting::navbar::COMPONENT_BACKGROUND.get(project);
                let background = if background.trim().is_empty() { "null".to_string() } else { color(&ColorRef::Custom(crate::setting::visual::color(project, &setting::navbar::COMPONENT_BACKGROUND, "").to_srgba_unmultiplied())) };
                let radius = setting::navbar::COMPONENT_RADIUS.str(project).trim().parse::<f32>().ok().filter(|r| r.is_finite() && *r > 0.0);
                let radius = radius.map(|r| format!(", borderRadius: BorderRadius.circular({r:.1})")).unwrap_or_default();
                format!("Container(margin: {}, padding: {}, decoration: BoxDecoration(color: {background}{radius}), child: {}(selectedIndex: tabs.keys.toList().indexOf(_currentPageName), onItemTapped: (i) async {{ if (i < 0 || i >= tabs.length) return; safeSetState(() {{ _currentPageName = tabs.keys.toList()[i]; }}); }}))",
                    edge(&sides(&setting::navbar::COMPONENT_MARGIN)), edge(&sides(&setting::navbar::COMPONENT_PADDING)), n.component_class(&component.name))
            }
            None => navigation_bar_code(project, &nav),
        };
        // A bar that is always shown is written as is: `true ? bar : null` is dead code for the analyzer.
        let shown = crate::setting::general::nav_bar_settings::nav_visibility(project).dart();
        if shown.trim() == "true" { t.push_str(&bar); } else { t.push_str(&format!("{shown} ? {bar} : null")); }
        t.push_str(",\n    );\n  }\n}\n");
    }
    // IN APP PURCHASES > Stripe: its publishable key and merchant set before the app starts (crate::setting::integration::payment::model).
    if let Some((imports, body)) = crate::setting::integration::payment::model::main_init(project) {
        t = t.replacen("  WidgetsFlutterBinding.ensureInitialized();\n", &format!("  WidgetsFlutterBinding.ensureInitialized();\n{body}"), 1);
        t = t.replacen("import 'app_state.dart';\n", &format!("import 'app_state.dart';\n{imports}"), 1);
    }
    // PROJECT SETUP > Firebase: Firebase with the project's options, App Check, Crashlytics, Performance.
    if let Some((imports, body)) = crate::setting::project_setup::firebase::export::main_init(project) {
        t = t.replacen("  WidgetsFlutterBinding.ensureInitialized();\n", &format!("  WidgetsFlutterBinding.ensureInitialized();\n{body}"), 1);
        let missing: String = imports.lines().filter(|l| !t.contains(*l)).map(|l| format!("{l}\n")).collect();
        t.insert_str(0, &missing);
    }
    CodeFile { path: "lib/main.dart".into(), text: crate::editor::code::file_editor::decorate_main(project, crate::setting::app_setting::auth::main_dart(project, t)) }
}

/// A page parameter's value in its route's builder: what the navigation gave, or a link's text converted to the
/// parameter's type (`/DetailPage?count=3` → `count: 3`); a type a link can't give (a widget, an action, a record)
/// only from a navigation.
pub(crate) fn route_argument(v: &crate::core::model::Variable) -> String {
    let name = dart_str(&v.name);
    let parse = match v.ty.dart() {
        "String" => Some(("string", "RouteArguments.parseString")),
        "int" => Some(("integer", "RouteArguments.parseInteger")),
        "double" => Some(("decimal", "RouteArguments.parseDecimal")),
        "bool" => Some(("boolean", "RouteArguments.parseBoolean")),
        "DateTime" => Some(("dateTime", "RouteArguments.parseDateTime")),
        "Color" => Some(("color", "RouteArguments.parseColor")),
        "dynamic" => None,
        _ => return format!("RouteArguments.passed(context, {name})"),
    };
    match (parse, v.is_list) {
        (None, _) => format!("RouteArguments.value(context, {name})"),
        (Some((one, _)), false) => format!("RouteArguments.{one}(context, {name})"),
        (Some((_, each)), true) => format!("RouteArguments.list<{}>(context, {name}, {each})", v.ty.dart()),
    }
}

pub(super) fn navigation_bar_code(project: &Project, pages: &[&Page]) -> String {
    use crate::setting::visual::{color as c, number};
    let dart_color = |key: &setting::Key, default: &str| color(&ColorRef::Custom(c(project, key, default).to_srgba_unmultiplied()));
    let style = setting::navbar::STYLE.get(project);
    let labels = setting::navbar::LABELS.on(project);
    let floating = matches!(style.as_str(), "Floating" | "Floating Nav Bar");
    let background = dart_color(&setting::navbar::BACKGROUND, "Primary Background");
    let selected = dart_color(&setting::navbar::SELECTED, "Primary");
    let unselected = dart_color(&setting::navbar::UNSELECTED, "Secondary Text");
    let indicator = dart_color(&setting::navbar::INDICATOR, "#E8E4FF");
    let border = dart_color(&setting::navbar::BORDER, "#EEEEEE");
    let height = number(project, &setting::navbar::HEIGHT, 60.0,48.0,120.0);
    let icon_size = number(project, &setting::navbar::ICON_SIZE, 24.0,10.0,48.0);
    let font_size = number(project, &setting::navbar::LABEL_SIZE, 12.0,8.0,24.0);
    let elevation = number(project, &setting::navbar::ELEVATION, 0.0,0.0,24.0);
    // A custom nav bar whose component is missing or breaks the contract falls back to the default bar.
    if matches!(style.as_str(), "Flutter Default Nav Bar" | "Custom Nav Bar Component") {
        let selected_labels = setting::navbar::LABELS_SELECTED.or(project, if labels { "true" } else { "false" });
        let unselected_labels = setting::navbar::LABELS_UNSELECTED.or(project, if labels { "true" } else { "false" });
        let names = pages.iter().map(|p| format!("'{}'", esc(&pascal(&p.name)))).collect::<Vec<_>>().join(", ");
        let items = pages.iter().map(|p| {
            let item = p.nav_item.as_ref().unwrap();
            // The page's own Icon Size and Different Active Icon (Pages card, crate::setting::general::nav_bar_settings).
            let size = p.nav_style.icon_size.filter(|v| v.is_finite() && *v > 0.0).map(|v| format!(", size: {v:.1}")).unwrap_or_default();
            let active = if p.nav_style.different_active_icon && !p.nav_style.active_icon.is_empty() {
                let s = p.nav_style.active_icon_size.filter(|v| v.is_finite() && *v > 0.0).map(|v| format!(", size: {v:.1}")).unwrap_or_default();
                format!(", activeIcon: Icon({}{s})", crate::editor::property::icon_picker::dart(&p.nav_style.active_icon))
            } else { String::new() };
            format!("BottomNavigationBarItem(icon: Icon({}{size}){active}, label: {})", crate::editor::property::icon_picker::dart(&item.icon), crate::localization::expression(project, &item.label))
        }).collect::<Vec<_>>().join(", ");
        return format!("BottomNavigationBar(type: BottomNavigationBarType.fixed, currentIndex: [{names}].indexOf(_currentPageName).clamp(0, {}), onTap: (index) => safeSetState(() => _currentPageName = [{names}][index]), backgroundColor: {background}, selectedItemColor: {selected}, unselectedItemColor: {unselected}, showSelectedLabels: {selected_labels}, showUnselectedLabels: {unselected_labels}, iconSize: {icon_size:.1}, selectedFontSize: {font_size:.1}, unselectedFontSize: {font_size:.1}, elevation: {elevation:.1}, items: [{items}])", pages.len() - 1);
    }
    let google = style == "Google Nav Bar";
    let radius = if floating { number(project, &setting::navbar::RADIUS, 22.0, 0.0, 100.0) } else { 0.0 };
    let button_radius = number(project, &setting::navbar::BUTTON_RADIUS, if google { 10.0 } else { 16.0 }, 0.0, 100.0);
    // Nav Button Margin / Padding: one value or « left,top,right,bottom » (crate::setting::general::nav_bar_settings::sides).
    let edge_insets = |key: &setting::Key, default: f32| match crate::setting::general::nav_bar_settings::sides(project, key) {
        Some([l, t, r, b]) if l == t && t == r && r == b => format!("EdgeInsets.all({:.1})", l.clamp(0.0, 200.0)),
        Some([l, t, r, b]) => format!("EdgeInsets.fromLTRB({:.1}, {:.1}, {:.1}, {:.1})", l.clamp(0.0, 200.0), t.clamp(0.0, 200.0), r.clamp(0.0, 200.0), b.clamp(0.0, 200.0)),
        None => format!("EdgeInsets.all({default:.1})"),
    };
    let padding = edge_insets(&setting::navbar::BUTTON_PADDING, if google { 8.0 } else { 0.0 });
    let margin = edge_insets(&setting::navbar::BUTTON_MARGIN, 5.0);
    let gap = number(project, &setting::navbar::GAP, 8.0, 0.0, 32.0);
    let duration = number(project, &setting::navbar::ANIMATION_MS, 50.0, 0.0, 5000.0) as u32;
    let feedback = setting::navbar::HAPTIC.on(project);
    let border_width = number(project, &setting::navbar::BORDER_WIDTH, 2.0, 0.0, 8.0);
    let alignment = match setting::navbar::ALIGNMENT.str(project) {
        "Start" => "start", "End" => "end", "Center" => "center", "Space Around" => "spaceAround", "Space Evenly" => "spaceEvenly", _ => "spaceBetween",
    };
    // Width: points, « inf » (∞) or a share of the screen (%).
    let width = if setting::navbar::WIDTH_UNIT.str(project) == "%" {
        setting::navbar::WIDTH_PCT.str(project).parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0)
            .map(|v| format!("width: MediaQuery.sizeOf(context).width * {}, ", crate::export::codegen::dart_f32(v / 100.0))).unwrap_or_default()
    } else if setting::navbar::WIDTH.str(project).trim() == "inf" { "width: double.infinity, ".to_string() } else {
        setting::navbar::WIDTH.str(project).parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0)
            .map(|v| format!("width: {v:.1}, ")).unwrap_or_default()
    };
    // The floating bar's margin (« navbar.margin », x,y, as the canvas draws it: settings_visual): it was 12 × 5 whatever
    // the setting, and VocoStar's bar across the width (0,0) left its pages 10 dp shorter in the app than on the canvas.
    let margin_xy: Vec<f32> = setting::navbar::MARGIN.str(project).split(',').filter_map(|v| v.trim().parse().ok()).filter(|v: &f32| v.is_finite()).collect();
    let (margin_x, margin_y) = if floating { (margin_xy.first().copied().unwrap_or(12.0).max(0.0), margin_xy.get(1).copied().unwrap_or(5.0).max(0.0)) } else { (0.0, 0.0) };
    // Google Nav Bar › Safe Area off: the bar runs under the system's bottom inset.
    let safe = !(google && setting::navbar::SAFE_AREA.str(project) == "false");
    let mut text = format!("{}Container(\n        {width}height: {height:.1},\n        margin: EdgeInsets.symmetric(horizontal: {}, vertical: {}),\n        decoration: BoxDecoration(color: {background}, borderRadius: BorderRadius.circular({radius:.1}), border: Border.all(color: {border}), boxShadow: [BoxShadow(color: Colors.black.withValues(alpha: 0.18), blurRadius: {:.1}, offset: Offset(0, -{elevation:.1}))]),\n        child: Row(mainAxisAlignment: MainAxisAlignment.{alignment}, children: [\n", if safe { "SafeArea(top: false, child: " } else { "" }, crate::export::codegen::dart_f32(margin_x).trim_end_matches(".0"), crate::export::codegen::dart_f32(margin_y).trim_end_matches(".0"), elevation * 3.0);
    for page in pages {
        let item = page.nav_item.as_ref().unwrap();
        let name = pascal(&page.name);
        let active = format!("_currentPageName == '{}'", esc(&name));
        let tint = format!("({active} ? {selected} : {unselected})");
        let fill = if matches!(style.as_str(), "Cupertino" | "Material 3") { "Colors.transparent".into() }
            else { format!("({active} ? {indicator} : Colors.transparent)") };
        let icon_fill = if style == "Material 3" { format!("({active} ? {indicator} : Colors.transparent)") } else { "Colors.transparent".into() };
        let border_visible = setting::navbar::UNSELECTED_BORDER.on(project);
        let border_color = if border_visible { border.clone() } else { format!("({active} ? {border} : Colors.transparent)") };
        let border_decoration = if google { format!(", border: Border.all(color: {border_color}, width: {border_width:.1})") } else { String::new() };
        text.push_str(&format!("Expanded(child: InkWell(enableFeedback: {feedback}, onTap: () => safeSetState(() => _currentPageName = '{}'), child: AnimatedContainer(duration: Duration(milliseconds: {duration}), margin: {margin}, padding: {padding}, decoration: BoxDecoration(color: {fill}, borderRadius: BorderRadius.circular({button_radius:.1}){border_decoration}), child: {}(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: EdgeInsets.symmetric(horizontal: {}, vertical: 2), decoration: BoxDecoration(color: {icon_fill}, borderRadius: BorderRadius.circular(16)), child: Icon({}, size: {icon_size:.1}, color: {tint})),", esc(&name), if google { "Row" } else { "Column" }, if google { 0 } else { 16 },
            // The page's Different Active Icon while it is the current one (EmailTemplate's floating bar ignored it).
            if page.nav_style.different_active_icon && !page.nav_style.active_icon.is_empty() {
                format!("({active} ? {} : {})", crate::editor::property::icon_picker::dart(&page.nav_style.active_icon), crate::editor::property::icon_picker::dart(&item.icon))
            } else { crate::editor::property::icon_picker::dart(&item.icon) }));
        if labels || google {
            let label = crate::localization::expression(project, &item.label);
            let widget = format!("Text({label}, overflow: TextOverflow.ellipsis, style: TextStyle(color: {tint}, fontSize: {font_size:.1}))");
            if google { text.push_str(&format!("if ({active}) SizedBox(width: {gap:.1}), if ({active}) Flexible(child: {widget}),")); }
            else { text.push_str(&format!("{widget},")); }
        }
        text.push_str("]))),),\n");
    }
    text.push_str(if safe { "        ]),\n      ))" } else { "        ]),\n      )" });
    text
}
