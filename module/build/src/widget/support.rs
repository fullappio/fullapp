//! What the widgets add to the exported files besides their own code: the imports of a page or component holding
//! them, the files of lib/core/ they need, the body of widgets.dart and the helpers of the widgets
//! a project uses (crate::widget::dart_helpers), with the imports those helpers need.

use crate::export::codegen::{dart_str, CodeFile, Names, FF_CORS_PROXIES};
use crate::core::model::{Kind, Node, Project};
use std::collections::{BTreeSet, HashSet};

fn uses_kind(root: &Node, kind: Kind) -> bool {
    root.any(&|n| n.kind == kind)
}

fn roots(project: &Project) -> impl Iterator<Item = &Node> {
    project.roots().into_iter()
}

/// Imports of the tree under `root` (`declared`: those its code declared, crate::core::dart::Call::imports), one per line:
/// RichText's gestures, the button-style TabBar, the focus border's files, Text's and the styled divider's packages,
/// the shaders, the data table, the page indicator and the badges package.
struct TreeImports {
    rich_text: String,
    tab_bar: String,
    focus: String,
    declared: String,
    shader: String,
    data_table: String,
    page_indicator: String,
    badge: String,
}

fn tree_imports(n: &Names, root: &Node, declared: &BTreeSet<&'static str>) -> TreeImports {
    let when = |on: bool, line: String| if on { line } else { String::new() };
    // The imports are said with tokens («field», crate::export::codegen::Names::apply).
    let import = |path: &str| format!("import '{}';\n", n.apply(path));
    TreeImports {
        rich_text: when(uses_kind(root, Kind::RichText), format!("import '{}';\n", super::rich_text::GESTURES_IMPORT)),
        // TabBarCodeGen.requiredImportsInternal (0x40a5cc), for the button styles (crate::widget::tab_bar).
        tab_bar: when(super::tab_bar::uses_button_tab_bar(root), import(super::tab_bar::BUTTON_TAB_BAR_IMPORT)),
        focus: when(crate::export::codegen::uses_focus_border(root), import("/«support_dir»/«focusable_action_detector_file»") + &import(super::container::STYLED_BORDER_IMPORT)),
        // TextCodeGen.requiredImportsInternal (0x40a73c) and DividerCodeGen.requiredImportsInternal (0x406c60): declared by
        // the code of a Text (crate::widget::text) or of a divider whose line isn't solid (crate::widget::divider).
        declared: [super::text::AUTO_SIZE_IMPORT, super::text::GRADIENT_IMPORT, super::divider::STYLED_IMPORT, super::container::STYLED_BORDER_IMPORT].into_iter()
            // The focus border's imports already hold the styled border's.
            .filter(|import| declared.contains(import) && !(*import == super::container::STYLED_BORDER_IMPORT && crate::export::codegen::uses_focus_border(root)))
            .map(|path| import(path)).collect(),
        // ShaderWrapperCodeGen.requiredImportsInternal (0x40a0dc): crate::widget::shader.
        shader: when(super::shader::uses_shaders(root), format!("import '{}';\n", super::shader::IMPORT)),
        // PaginatedDataTableCodeGen.requiredImportsInternal (0x409aa8).
        data_table: when(uses_kind(root, Kind::PaginatedDataTable), import("/«support_dir»/«data_table_file»")),
        page_indicator: when(super::page_view::uses_page_indicator(root), format!("{}\n", super::page_view::PAGE_INDICATOR_IMPORT)),
        // BadgeCodeGen: the badges package with its prefix (crate::widget::badge).
        badge: when(uses_kind(root, Kind::Badge), format!("{}\n", super::badge::IMPORT)),
    }
}

/// ScrollDirection (On Scroll Direction Changed) comes from the rendering library.
fn scroll_direction_imports(n: &Names, root: &Node) -> String {
    if super::list_view::imports_scroll_direction(root) { n.apply("import 'package:flutter/rendering.dart';\nimport '/«support_dir»/«builtin_enums_file»';\n") } else { String::new() }
}

/// The imports a page's widgets need: those before `package:flutter/material.dart`, then those after it (a TextField's
/// input mask).
pub fn page_imports(n: &Names, root: &Node, declared: &BTreeSet<&'static str>) -> (String, String) {
    let i = tree_imports(n, root, declared);
    let before = [i.rich_text, i.tab_bar, i.focus, i.declared, i.shader, i.data_table, i.page_indicator, i.badge].concat();
    let mut after = scroll_direction_imports(n, root);
    if masked(root) { after.push_str(MASK_IMPORT); }
    (before, after)
}

const MASK_IMPORT: &str = "import 'package:mask_text_input_formatter/mask_text_input_formatter.dart';\n";

/// Whether a TextField under `n` has an input mask (`MaskTextInputFormatter`).
fn masked(n: &Node) -> bool { crate::widget::field::of(&n).get("mask").is_some_and(|i| !i.value.is_empty() && i.value != "custom") || n.children.iter().any(masked) }

/// The imports a component's widgets need, before and after `package:flutter/material.dart` (in the component's order):
/// a TextField's input mask too (Aumadi Shadcn UI's OTP components didn't compile).
pub fn component_imports(n: &Names, root: &Node, declared: &BTreeSet<&'static str>) -> (String, String) {
    let i = tree_imports(n, root, declared);
    let before = [i.rich_text, i.page_indicator, i.badge, i.focus, i.declared, i.shader, i.data_table, i.tab_bar].concat();
    let mut after = scroll_direction_imports(n, root);
    if masked(root) { after.push_str(MASK_IMPORT); }
    (before, after)
}

/// The components the tree under `root` places: its instances' and its lists' Empty List widgets.
pub fn referenced_components(root: &Node) -> HashSet<u64> {
    let mut referenced = HashSet::new();
    root.walk(&mut |node| {
        if node.kind == Kind::ComponentRef { referenced.insert(node.props.component()); }
        if matches!(node.kind, Kind::ListView | Kind::StaggeredView) && node.props.list_view().show_empty { referenced.insert(node.props.list_view().empty_component); }
        // A backend query's loading and empty components (Treads' post comments: `EmptyList2()` wasn't imported).
        if let Some(q) = &node.inspector.backend {
            for w in [&q.loading, &q.empty] { if w.kind == "Component" && w.component != 0 { referenced.insert(w.component); } }
        }
        // The component a custom widget's Widget Builder builds (`{{builder:{"component": …}}}`, crate::editor::code::custom::value_dart).
        if node.kind == Kind::CustomWidget {
            for v in node.props.custom_args().values() {
                if let Some(id) = v.strip_prefix("{{builder:").and_then(|r| r.strip_suffix("}}")).and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok()).and_then(|j| j.get("component")?.as_u64()) {
                    referenced.insert(id);
                }
            }
        }
    });
    referenced
}

/// The files of lib/core/ the project's widgets need: the button-style TabBar, the focus border's, the built-in
/// enums of On Scroll Direction Changed, the data table.
pub fn files(project: &Project) -> Vec<CodeFile> {
    let n = &Names::STANDARD;
    let file = |name: &str, text: &str| CodeFile { path: format!("lib/{}", n.support(name)), text: n.apply(text) };
    let mut v = vec![];
    if roots(project).any(super::tab_bar::uses_button_tab_bar) {
        v.push(file(n.button_tab_bar_file, include_str!("full_button_tab_bar.dart")));
    }
    if roots(project).any(crate::export::codegen::uses_focus_border) {
        v.push(file(n.focusable_action_detector_file, include_str!("full_focus_indicator.dart")));
    }
    if roots(project).any(|root| crate::export::codegen::uses_focus_border(root) || super::container::uses_styled_border(root)) {
        v.push(file(n.styled_border_file, include_str!("full_styled_border.dart")));
    }
    if roots(project).any(super::list_view::imports_scroll_direction) {
        v.push(file(n.builtin_enums_file, include_str!("list_scroll_direction.dart")));
    }
    if roots(project).any(|root| uses_kind(root, Kind::PaginatedDataTable)) {
        v.push(file(n.data_table_file, include_str!("full_data_table.dart")));
    }
    v
}

/// The packages a Dart file's image and icon code uses, imported after `package:flutter/material.dart`: OctoImage
/// (Blur Hash), CachedNetworkImage, Font Awesome icons.
pub fn package_imports(file: &mut CodeFile) {
    if !file.path.ends_with(".dart") { return; }
    for (used, package, imports) in [
        ("OctoImage(", "package:octo_image/", "import 'package:octo_image/octo_image.dart';\nimport 'package:flutter_blurhash/flutter_blurhash.dart';"),
        ("CachedNetworkImageProvider(", "package:cached_network_image/", "import 'package:cached_network_image/cached_network_image.dart';"),
        ("CachedNetworkImage(", "package:cached_network_image/", "import 'package:cached_network_image/cached_network_image.dart';"),
        ("FontAwesomeIcons.", "package:font_awesome_flutter/", "import 'package:font_awesome_flutter/font_awesome_flutter.dart';"),
        ("SvgPicture.", "package:flutter_svg/", "import 'package:flutter_svg/flutter_svg.dart';"),
    ] {
        if file.text.contains(used) && !file.text.contains(package) {
            file.text = file.text.replacen("import 'package:flutter/material.dart';", &format!("import 'package:flutter/material.dart';\n{imports}"), 1);
        }
    }
}

/// The helpers of the widgets the project uses (`kinds`), added to widgets.dart's body with the imports
/// they need added to its head.
pub fn helpers(project: &Project, kinds: &HashSet<Kind>, head: &mut String, body: &mut String) {
    let n = &Names::STANDARD;
    // The dropdown is FlutterFlow's, on dropdown_button2.
    if kinds.contains(&Kind::DropDown) {
        head.push_str("import 'package:dropdown_button2/dropdown_button2.dart';\n");
    }
    // A DropDown with its DropDown Label Text: the dropdown widget takes the label and its style into its decoration.
    if roots(project).any(|root| root.any(&|w| w.kind == Kind::DropDown && super::drop_down::writes_label(&w.props))) {
        for (from, to) in [
            ("this.menuOffset = Offset.zero, this.textOverflow});", "this.menuOffset = Offset.zero, this.textOverflow, this.labelText, this.labelTextStyle});"),
            ("  final TextOverflow? textOverflow;\n  final List<T> options;", "  final TextOverflow? textOverflow;\n  final String? labelText;\n  final TextStyle? labelTextStyle;\n  final List<T> options;"),
            ("          border: widget.hidesUnderline ? InputBorder.none : const UnderlineInputBorder(),\n", "          labelText: widget.labelText == null || widget.labelText!.isEmpty ? null : widget.labelText,\n          labelStyle: widget.labelTextStyle,\n          border: widget.hidesUnderline ? InputBorder.none : const UnderlineInputBorder(),\n"),
        ] {
            *body = body.replacen(from, to, 1);
        }
    }
    if kinds.contains(&Kind::VideoPlayer) || kinds.contains(&Kind::MediaDisplay) {
        head.push_str("import 'package:video_player/video_player.dart';\nimport 'package:chewie/chewie.dart';\n");
        body.push_str(&n.apply(super::dart_helpers::VIDEO_HELPER));
    }
    if kinds.contains(&Kind::AudioPlayer) {
        head.push_str("import 'package:assets_audio_player/assets_audio_player.dart';\n");
        body.push_str(&n.apply(super::dart_helpers::AUDIO_HELPER));
    }
    if kinds.contains(&Kind::YoutubePlayer) {
        head.push_str("import 'package:youtube_player_iframe/youtube_player_iframe.dart';\n");
        body.push_str(&n.apply(super::dart_helpers::YOUTUBE_HELPER));
    }
    if kinds.contains(&Kind::WebView) || kinds.contains(&Kind::GoogleMap) {
        // kIsWeb: the WebView's proxy only (the map's helper doesn't read it).
        head.push_str(if kinds.contains(&Kind::WebView) { "import 'package:flutter/foundation.dart' show Factory, kIsWeb;\nimport 'package:flutter/gestures.dart';\n" } else { "import 'package:flutter/foundation.dart' show Factory;\nimport 'package:flutter/gestures.dart';\n" });
    }
    // The Language Selector's flags (crate::widget::language_selector).
    if kinds.contains(&Kind::LanguageSelector) {
        body.push_str(&n.apply(include_str!("language_flags.dart")));
    }
    if kinds.contains(&Kind::WebView) {
        head.push_str("import 'package:webview_flutter/webview_flutter.dart';\n");
        body.push_str(&n.apply(super::dart_helpers::WEBVIEW_HELPER));
    }
    if kinds.contains(&Kind::LottieAnimation) {
        head.push_str("import 'package:lottie/lottie.dart' show LottieComposition;\n");
        body.push_str(&n.apply(super::dart_helpers::LOTTIE_HELPER));
    }
    if kinds.contains(&Kind::Tooltip) {
        head.push_str("import 'package:aligned_tooltip/aligned_tooltip.dart';\n");
        body.push_str(&n.apply(super::dart_helpers::TOOLTIP_FOCUS_HELPER));
    }
    if kinds.contains(&Kind::GoogleMap) {
        head.push_str(&n.apply("import 'package:google_maps_flutter/google_maps_flutter.dart' as gm;\nexport 'package:google_maps_flutter/google_maps_flutter.dart' show MapType, BitmapDescriptor;\nimport '/«support_dir»/lat_lng.dart';\n"));
        let helper = n.apply(super::dart_helpers::GOOGLE_MAP_HELPER);
        if crate::run::local_backend::demo_maps(project) {
            // The local backend: a demonstration map on the platforms without a Google Maps API key.
            let key = |k: &crate::core::project_setting::Key| !k.is_blank(project);
            head.push_str("import 'dart:math' as demo_math;\nimport 'package:flutter/foundation.dart' as map_platform;\n");
            body.push_str(&helper.replacen(super::dart_helpers::GOOGLE_MAP_BUILD, super::dart_helpers::GOOGLE_MAP_DEMO_BUILD, 1));
            body.push_str(&n.apply(&super::dart_helpers::GOOGLE_MAP_DEMO
                .replace("WEB_KEY", &key(&crate::core::project_setting::maps::WEB).to_string()).replace("ANDROID_KEY", &key(&crate::core::project_setting::maps::ANDROID).to_string()).replace("IOS_KEY", &key(&crate::core::project_setting::maps::IOS).to_string())));
        } else {
            body.push_str(&helper);
        }
    }
    if kinds.contains(&Kind::PlacePicker) {
        head.push_str("import 'package:flutter/foundation.dart' show kIsWeb, defaultTargetPlatform, TargetPlatform;\n");
        if !kinds.contains(&Kind::GoogleMap) { head.push_str(&n.apply("import '/«support_dir»/lat_lng.dart';\n")); }
        body.push_str(&n.apply(&super::dart_helpers::PLACE_PICKER_HELPER.replace("«button»(onPressed: _pick", "_PlacePickerButton(onPressed: _pick")));
        body.push_str(&place_picker_button(n));
    }
    if kinds.contains(&Kind::PdfViewer) {
        head.push_str("import 'package:flutter/foundation.dart' show kIsWeb;\nimport 'package:pdfx/pdfx.dart';\nimport 'package:internet_file/internet_file.dart';\n");
        let proxies: Vec<String> = FF_CORS_PROXIES.iter().map(|(_, url)| dart_str(url)).collect();
        body.push_str(&n.apply(super::dart_helpers::PDF_HELPER).replace("/*FF_CORS_PROXIES*/", &proxies.join(", ")));
    }
    // ChatPage and GenUI Chat (FullChat), a ChatPreview's time from a DateTime variable (chatTime), AdBanner
    // (FlutterFlowAdBanner and ffAdMobInitialize): crate::widget::chat, crate::widget::embed.
    if kinds.contains(&Kind::ChatPage) {
        head.push_str(&n.apply("import '«theme_file»';\n"));
        body.push_str(&n.apply(super::dart_helpers::CHAT_HELPER));
    }
    // GenUI Chat and MuxBroadcast: their looks and local behaviour (crate::widget::genui_chat, mux_panel).
    if kinds.contains(&Kind::GenUIChat) {
        body.push_str(&n.apply(super::genui_chat::HELPER));
    }
    if kinds.contains(&Kind::MuxBroadcast) {
        body.push_str(&n.apply(super::mux_panel::HELPER));
    }
    if super::chat::uses_date_time(project) {
        head.push_str("import 'package:intl/intl.dart' show DateFormat;\n");
        body.push_str(&n.apply(super::dart_helpers::CHAT_TIME_HELPER));
    }
    if kinds.contains(&Kind::AdBanner) {
        head.push_str("import 'dart:io' show Platform;\nimport 'package:flutter/foundation.dart' show kIsWeb;\nimport 'package:flutter/scheduler.dart' show SchedulerBinding;\nimport 'package:google_mobile_ads/google_mobile_ads.dart';\n");
        body.push_str(&n.apply(super::dart_helpers::AD_BANNER_HELPER));
    }
}

/// The start of widgets.dart's body: the helpers every project gets (the Calendar's too). The button is
/// `«button»` (the ElevatedButton with a spinner, PLAN_CODE_PROPRE.md lot 4e), the RadioButton keeps its radios in a
/// `RadioGroup` (lot 4i); the Place Picker has its own button (`place_picker_button`).
pub fn body(n: &Names) -> String {
    let mut body = n.apply(WIDGETS_BODY);
    body.push_str(&n.apply(super::dart_helpers::CALENDAR_HELPER));
    body
}

/// The Place Picker's button (`PLACE_PICKER_BUTTON`) as a private widget of the Place Picker's file.
pub(crate) fn place_picker_button(n: &Names) -> String {
    // A private widget: no key, and the spinner is always on (the Place Picker gives neither).
    let text = PLACE_PICKER_BUTTON.replace("_«button»State", "_PlacePickerButtonState").replace("«button»", "_PlacePickerButton")
        .replace("{super.key, required this.text", "{required this.text").replace(", this.showLoadingIndicator = true});", "});")
        .replace("  final bool showLoadingIndicator;\n", "  final bool showLoadingIndicator = true;\n");
    n.apply(&text)
}

/// The Place Picker's button: a button with its options (`«button_options»`, which the Place Picker's code passes),
/// written as a private widget of the Place Picker's file (`place_picker_button`).
const PLACE_PICKER_BUTTON: &str = r#"class «button_options» {
  const «button_options»({this.width, this.height, this.padding, this.color, this.textStyle, this.elevation, this.borderSide, this.borderRadius, this.iconColor, this.iconPadding, this.iconAlignment, this.disabledColor, this.disabledTextColor, this.hoverColor, this.hoverTextColor, this.hoverBorderSide, this.hoverElevation, this.maxLines, this.textAlign, this.textOverflow});
  final BorderSide? hoverBorderSide;
  final double? hoverElevation;
  final Color? iconColor;
  final EdgeInsetsGeometry? iconPadding;
  final IconAlignment? iconAlignment;
  final Color? disabledColor;
  final Color? disabledTextColor;
  final Color? hoverColor;
  final Color? hoverTextColor;
  final double? width;
  final double? height;
  final EdgeInsetsGeometry? padding;
  final Color? color;
  final TextStyle? textStyle;
  final double? elevation;
  final BorderSide? borderSide;
  final BorderRadius? borderRadius;
  final int? maxLines;
  final TextAlign? textAlign;
  final TextOverflow? textOverflow;
}

class «button» extends StatefulWidget {
  const «button»({super.key, required this.text, required this.onPressed, this.icon, required this.options, this.showLoadingIndicator = true});
  final String text;
  final Future Function()? onPressed;
  final Widget? icon;
  final «button_options» options;
  final bool showLoadingIndicator;

  @override
  State<«button»> createState() => _«button»State();
}

class _«button»State extends State<«button»> {
  bool loading = false;

  Future<void> _press() async {
    if (widget.onPressed == null) return;
    if (widget.showLoadingIndicator) setState(() => loading = true);
    try {
      await widget.onPressed!();
    } finally {
      if (mounted && widget.showLoadingIndicator) setState(() => loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final options = widget.options;
    final style = ElevatedButton.styleFrom(
      backgroundColor: options.color,
      foregroundColor: options.textStyle?.color,
      disabledBackgroundColor: options.disabledColor,
      disabledForegroundColor: options.disabledTextColor,
      elevation: options.elevation,
      padding: options.padding,
      shape: RoundedRectangleBorder(borderRadius: options.borderRadius ?? BorderRadius.circular(8), side: options.borderSide ?? BorderSide.none),
    ).copyWith(
      overlayColor: options.hoverColor == null ? null : WidgetStatePropertyAll(options.hoverColor),
      side: options.hoverBorderSide == null ? null : WidgetStateProperty.resolveWith((states) =>
          states.contains(WidgetState.hovered) ? options.hoverBorderSide : options.borderSide),
      elevation: options.hoverElevation == null ? null : WidgetStateProperty.resolveWith((states) =>
          states.contains(WidgetState.hovered) ? options.hoverElevation : options.elevation),
      foregroundColor: options.hoverTextColor == null ? null : WidgetStateProperty.resolveWith((states) =>
          states.contains(WidgetState.hovered) ? options.hoverTextColor : options.textStyle?.color),
    );
    final Widget label = loading
        ? SizedBox(width: 23, height: 23, child: CircularProgressIndicator(strokeWidth: 2, color: options.textStyle?.color))
        : Text(widget.text, style: options.textStyle, maxLines: options.maxLines, textAlign: options.textAlign, overflow: options.textOverflow);
    Widget? icon = widget.icon;
    if (icon != null && options.iconColor != null) icon = IconTheme.merge(data: IconThemeData(color: options.iconColor), child: icon);
    if (icon != null && options.iconPadding != null) icon = Padding(padding: options.iconPadding!, child: icon);
    return SizedBox(
      width: options.width,
      height: options.height,
      child: icon == null || loading
          ? ElevatedButton(onPressed: loading ? null : _press, style: style, child: label)
          : ElevatedButton.icon(onPressed: _press, style: style, icon: icon, label: label, iconAlignment: options.iconAlignment ?? IconAlignment.start),
    );
  }
}

"#;



pub(crate) const WIDGETS_BODY: &str = r#"

class «api_response» {
  const «api_response»(this.jsonBody, this.statusCode);
  final dynamic jsonBody;
  final int statusCode;
  // Whether we received a 2xx status (which generally marks success).
  bool get succeeded => statusCode >= 200 && statusCode < 300;
}

class TransitionInfo {
  const TransitionInfo({required this.hasTransition, this.transitionType = PageTransitionType.fade, this.duration = const Duration(milliseconds: 300)});
  final bool hasTransition;
  final PageTransitionType transitionType;
  final Duration duration;
}

enum PageTransitionType { fade, rightToLeft, leftToRight, topToBottom, bottomToTop, scale }

/// What a navigation gives the page it opens: its parameters' values by name, and its transition. A link's query
/// (`/DetailPage?id=3&tag=a&tag=b`) gives text (a list when a name repeats), converted to each parameter's type by
/// the helpers below.
class RouteArguments {
  const RouteArguments(this.values, [this.transition, this.fromLink = false]);
  final Map<String, dynamic> values;
  final TransitionInfo? transition;

  /// The values are a link's text, not a navigation's values.
  final bool fromLink;

  static RouteArguments? _of(BuildContext context) {
    final arguments = ModalRoute.of(context)?.settings.arguments;
    return arguments is RouteArguments ? arguments : null;
  }

  /// The value given to the page's parameter `name` (null when none was).
  static dynamic value(BuildContext context, String name) => _of(context)?.values[name];

  /// A value only a navigation can give (a widget, an action, a record): null from a link.
  static dynamic passed(BuildContext context, String name) {
    final arguments = _of(context);
    return arguments == null || arguments.fromLink ? null : arguments.values[name];
  }

  static String? string(BuildContext context, String name) => parseString(value(context, name));
  static String? parseString(dynamic value) => value == null ? null : value is List ? (value.isEmpty ? null : '${value.first}') : '$value';

  static int? integer(BuildContext context, String name) => parseInteger(value(context, name));
  static int? parseInteger(dynamic value) => value is int ? value : value is num ? value.toInt() : int.tryParse(parseString(value)?.trim() ?? '');

  static double? decimal(BuildContext context, String name) => parseDecimal(value(context, name));
  static double? parseDecimal(dynamic value) => value is num ? value.toDouble() : double.tryParse(parseString(value)?.trim() ?? '');

  static bool? boolean(BuildContext context, String name) => parseBoolean(value(context, name));
  static bool? parseBoolean(dynamic value) {
    if (value is bool) return value;
    switch (parseString(value)?.trim().toLowerCase()) {
      case 'true' || '1' || 'yes':
        return true;
      case 'false' || '0' || 'no':
        return false;
    }
    return null;
  }

  /// A date: ISO 8601 (`2026-11-21`, `2026-11-21T10:30:00Z`) or milliseconds since 1970.
  static DateTime? dateTime(BuildContext context, String name) => parseDateTime(value(context, name));
  static DateTime? parseDateTime(dynamic value) {
    if (value is DateTime) return value;
    final text = parseString(value)?.trim() ?? '';
    final millis = int.tryParse(text);
    return millis != null ? DateTime.fromMillisecondsSinceEpoch(millis) : DateTime.tryParse(text);
  }

  /// A colour: `#RRGGBB`, `#AARRGGBB` (the `#` optional).
  static Color? color(BuildContext context, String name) => parseColor(value(context, name));
  static Color? parseColor(dynamic value) {
    if (value is Color) return value;
    var hex = (parseString(value)?.trim() ?? '').replaceFirst('#', '');
    if (hex.length == 6) hex = 'FF$hex';
    final argb = hex.length == 8 ? int.tryParse(hex, radix: 16) : null;
    return argb == null ? null : Color(argb);
  }

  /// A list: the values given, or each text of the link converted by `parse` (those it can't convert left out).
  static List<T>? list<T>(BuildContext context, String name, T? Function(dynamic value) parse) {
    final given = value(context, name);
    if (given == null) return null;
    if (given is List<T>) return given;
    final items = given is List ? given : [given];
    return items.map(parse).whereType<T>().toList();
  }

  /// The page a route's name asks for, and the values of its link: `/DetailPage?id=3` is `DetailPage` with
  /// `{'id': '3'}` (a navigation's own values are kept).
  static RouteSettings settingsOf(RouteSettings settings, Map<String, WidgetBuilder> routes) {
    final name = settings.name ?? '/';
    if (routes.containsKey(name)) return settings;
    final uri = Uri.tryParse(name);
    if (uri == null) return settings;
    var path = uri.path.isEmpty ? '/' : Uri.decodeComponent(uri.path);
    if (!routes.containsKey(path) && path.startsWith('/') && routes.containsKey(path.substring(1))) path = path.substring(1);
    if (!routes.containsKey(path)) return settings;
    final values = <String, dynamic>{
      for (final entry in uri.queryParametersAll.entries) entry.key: entry.value.length == 1 ? entry.value.first : entry.value,
    };
    return RouteSettings(name: path, arguments: settings.arguments ?? RouteArguments(values, null, true));
  }
}

/// The route of a page (`routes[settings.name]`, a link's path and query read by RouteArguments.settingsOf), with the
/// transition its navigation asked for, else the app's.
Route<dynamic> pageRoute(RouteSettings settings, Map<String, WidgetBuilder> routes, [TransitionInfo? defaultTransition]) {
  settings = RouteArguments.settingsOf(settings, routes);
  final builder = routes[settings.name] ?? routes['/']!;
  final arguments = settings.arguments;
  final transition = (arguments is RouteArguments ? arguments.transition : null) ?? defaultTransition;
  if (transition == null || !transition.hasTransition) {
    return MaterialPageRoute(settings: settings, builder: builder);
  }
  Widget slide(Animation<double> animation, Offset from, Widget child) => SlideTransition(position: Tween(begin: from, end: Offset.zero).animate(animation), child: child);
  return PageRouteBuilder(
    settings: settings,
    transitionDuration: transition.duration,
    reverseTransitionDuration: transition.duration,
    pageBuilder: (context, animation, secondaryAnimation) => builder(context),
    transitionsBuilder: (context, animation, secondaryAnimation, child) => switch (transition.transitionType) {
      PageTransitionType.fade => FadeTransition(opacity: animation, child: child),
      PageTransitionType.scale => ScaleTransition(scale: animation, child: child),
      PageTransitionType.rightToLeft => slide(animation, const Offset(1, 0), child),
      PageTransitionType.leftToRight => slide(animation, const Offset(-1, 0), child),
      PageTransitionType.topToBottom => slide(animation, const Offset(0, -1), child),
      PageTransitionType.bottomToTop => slide(animation, const Offset(0, 1), child),
    },
  );
}

/// The routes the app opens on: the page asked (a deep link's path, `/Page` or `Page`, with its query's values),
/// else the entry page; with the entry page under it when pages are subroutes of the root page.
List<Route<dynamic>> initialRoutes(String name, Map<String, WidgetBuilder> routes, {required String root, bool rootBehind = false, TransitionInfo? defaultTransition}) {
  final asked = RouteArguments.settingsOf(RouteSettings(name: name), routes);
  final page = routes.containsKey(asked.name) ? asked : RouteSettings(name: root);
  return [
    if (rootBehind && page.name != root && page.name != '/') pageRoute(RouteSettings(name: root), routes, defaultTransition),
    pageRoute(page, routes, defaultTransition),
  ];
}

/// Stand-in for media and online widgets (video, maps, web views, chat): shows what it is and opens its link.
class «embed» extends StatelessWidget {
  const «embed»({super.key, required this.kind, this.url = '', this.width, this.height = 200});
  final String kind;
  final String url;
  final double? width;
  final double? height;

  @override
  Widget build(BuildContext context) => Container(
        width: width,
        height: height,
        decoration: BoxDecoration(color: Colors.black87, borderRadius: BorderRadius.circular(8)),
        child: Center(
          child: Column(mainAxisSize: MainAxisSize.min, children: [
            Text(kind, style: const TextStyle(color: Colors.white, fontSize: 16)),
            if (url.isNotEmpty)
              TextButton(onPressed: () => launchUrl(Uri.parse(url)), child: const Text('Open')),
          ]),
        ),
      );
}

class «swipeable_stack» extends StatefulWidget {
  const «swipeable_stack»({super.key, required this.children, this.height = 280, this.loop = false, this.direction = 'All', this.displayCount = 3, this.nextCardScale = 0.9, this.maxAngle = 30, this.threshold = 0.5, this.backCardOffset = const Offset(0, 40), this.cardPadding = EdgeInsets.zero, this.controller});
  final List<Widget> children;
  /// Card Padding, around each card.
  final EdgeInsetsGeometry cardPadding;
  final «swipeable_stack_controller»? controller;
  final double height;
  final bool loop;
  final String direction;
  final int displayCount;
  final double nextCardScale;
  final double maxAngle;
  final double threshold;
  final Offset backCardOffset;

  @override
  State<«swipeable_stack»> createState() => _«swipeable_stack»State();
}

/// The Swipeable Stack actions (a swipe in each direction, Undo) and Reset Swipeable Stack on an «swipeable_stack».
class «swipeable_stack_controller» {
  _«swipeable_stack»State? _state;
  void swipeLeft() => _state?._next();
  void swipeRight() => _state?._next();
  void swipeUp() => _state?._next();
  void swipeDown() => _state?._next();
  void undo() => _state?._undo();
  void reset() => _state?._reset();
}

class _«swipeable_stack»State extends State<«swipeable_stack»> {
  int top = 0;
  Offset drag = Offset.zero;
  final List<int> history = [];

  @override
  void initState() {
    super.initState();
    widget.controller?._state = this;
  }

  @override
  void didUpdateWidget(«swipeable_stack» old) {
    super.didUpdateWidget(old);
    if (old.controller != widget.controller) {
      if (old.controller?._state == this) old.controller?._state = null;
      widget.controller?._state = this;
    }
  }

  @override
  void dispose() {
    if (widget.controller?._state == this) widget.controller?._state = null;
    super.dispose();
  }

  void _next() {
    final n = widget.children.length;
    if (n == 0 || (!widget.loop && top >= n)) return;
    setState(() {
      history.add(top);
      top = widget.loop ? (top + 1) % n : top + 1;
      drag = Offset.zero;
    });
  }

  void _undo() {
    if (history.isEmpty) return;
    setState(() => top = history.removeLast());
  }

  void _reset() => setState(() {
        top = 0;
        history.clear();
      });

  Widget card(int index) => Padding(padding: widget.cardPadding, child: widget.children[index]);

  // The drag the Allowed Swipe Direction lets through: an axis (Horizontal, Vertical), one way (Left, Right, Up, Down)
  // or any (All).
  Offset _allowed(Offset o) {
    final dir = widget.direction;
    var dx = (dir == 'Vertical' || dir == 'Up' || dir == 'Down') ? 0.0 : o.dx;
    var dy = (dir == 'Horizontal' || dir == 'Left' || dir == 'Right') ? 0.0 : o.dy;
    if ((dir == 'Left' && dx > 0) || (dir == 'Right' && dx < 0)) dx = 0;
    if ((dir == 'Up' && dy > 0) || (dir == 'Down' && dy < 0)) dy = 0;
    return Offset(dx, dy);
  }

  @override
  Widget build(BuildContext context) {
    final n = widget.children.length;
    if (n == 0 || (!widget.loop && top >= n)) return SizedBox(height: widget.height);
    final remaining = widget.loop ? n : n - top;
    final shown = remaining < widget.displayCount ? remaining : widget.displayCount;
    return SizedBox(
      height: widget.height,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 25),
        child: LayoutBuilder(builder: (context, c) {
          final w = c.maxWidth;
          return Stack(children: [
            for (var k = shown - 1; k >= 0; k--)
              Positioned.fill(
                child: k > 0
                    ? Transform.translate(
                        offset: widget.backCardOffset * k.toDouble(),
                        child: Transform.scale(scale: math.pow(widget.nextCardScale, k).toDouble(), child: card((top + k) % n)),
                      )
                    : GestureDetector(
                        onPanUpdate: (d) => setState(() => drag = _allowed(drag + d.delta)),
                        onPanEnd: (_) => drag.distance > w * widget.threshold ? _next() : setState(() => drag = Offset.zero),
                        child: Transform.translate(
                          offset: drag,
                          child: Transform.rotate(angle: (drag.dx / w).clamp(-1.0, 1.0) * widget.maxAngle * math.pi / 180, child: card(top % n)),
                        ),
                      ),
              ),
          ]);
        }),
      ),
    );
  }
}

class «table_source» extends DataTableSource {
  «table_source»({required this.rows, required this.cells, this.rowColor, this.alternateRowColor});
  final int rows;
  final List<Widget> Function(int index) cells;
  final Color? rowColor;
  final Color? alternateRowColor;

  @override
  DataRow? getRow(int i) => DataRow(
        color: WidgetStatePropertyAll(i.isOdd && alternateRowColor != null ? alternateRowColor : rowColor),
        cells: cells(i).map(DataCell.new).toList(),
      );
  @override
  bool get isRowCountApproximate => false;
  @override
  int get rowCount => rows;
  @override
  int get selectedRowCount => 0;
}

class «checkbox_group» extends StatefulWidget {
  const «checkbox_group»({super.key, required this.options, this.initiallySelected = const [], this.disabled = false, this.activeColor, this.checkColor, this.checkboxBorderColor, this.borderRadius = 4, this.itemPadding = EdgeInsets.zero, this.labelPadding = EdgeInsets.zero, this.textStyle, this.uncheckedTextStyle, this.onChanged});
  final TextStyle? uncheckedTextStyle;
  final List<String> options;
  final List<String> initiallySelected;
  final bool disabled;
  final Color? activeColor;
  final Color? checkColor;
  final Color? checkboxBorderColor;
  final double borderRadius;
  final EdgeInsetsGeometry itemPadding;
  final EdgeInsetsGeometry labelPadding;
  final TextStyle? textStyle;
  final void Function(List<String>)? onChanged;

  @override
  State<«checkbox_group»> createState() => _«checkbox_group»State();
}

class _«checkbox_group»State extends State<«checkbox_group»> {
  late final selected = <String>{...widget.initiallySelected};

  // As wide as its parent, a compact shrink-wrapped Checkbox a row (rows of 32).
  @override
  Widget build(BuildContext context) => SizedBox(width: double.infinity, child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [
        for (final o in widget.options)
          Padding(
            padding: widget.itemPadding,
            child: Row(mainAxisSize: MainAxisSize.min, children: [
              Checkbox(
                visualDensity: VisualDensity.compact,
                materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                value: selected.contains(o),
                activeColor: widget.activeColor,
                checkColor: widget.checkColor,
                side: widget.checkboxBorderColor == null ? null : BorderSide(width: 2, color: widget.checkboxBorderColor!),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(widget.borderRadius)),
                onChanged: widget.disabled
                    ? null
                    : (v) {
                        setState(() => v == true ? selected.add(o) : selected.remove(o));
                        widget.onChanged?.call(selected.toList());
                      },
              ),
              Padding(padding: widget.labelPadding, child: Text(o, style: selected.contains(o) || widget.uncheckedTextStyle == null ? widget.textStyle : widget.uncheckedTextStyle)),
            ]),
          ),
      ]));
}

class «credit_card_form» extends StatelessWidget {
  const «credit_card_form»({super.key, this.obscureNumber = true, this.obscureCvv = false, this.spacing = 12, this.textStyle, this.textAlign = TextAlign.start, this.borderType = 'Outline', this.filled = true, this.borderColor, this.fillColor, this.borderWidth = 1, this.borderRadius = 8, this.contentPadding, this.dense = false});
  final bool obscureNumber;
  final bool obscureCvv;
  final double spacing;
  final TextStyle? textStyle;
  final TextAlign textAlign;
  final String borderType;
  final bool filled;
  final Color? borderColor;
  final Color? fillColor;
  final double borderWidth;
  final double borderRadius;
  final EdgeInsetsGeometry? contentPadding;
  final bool dense;

  InputDecoration _decoration(String label) {
    final side = BorderSide(color: borderColor ?? Colors.grey, width: borderWidth);
    final InputBorder border = borderType == 'None' ? InputBorder.none : borderType == 'Underline' ? UnderlineInputBorder(borderSide: side) : OutlineInputBorder(borderSide: side, borderRadius: BorderRadius.circular(borderRadius));
    return InputDecoration(labelText: label, filled: filled, fillColor: fillColor, border: border, enabledBorder: border, contentPadding: contentPadding, isDense: dense);
  }

  @override
  Widget build(BuildContext context) => Column(mainAxisSize: MainAxisSize.min, children: [
        TextFormField(obscureText: obscureNumber, style: textStyle, textAlign: textAlign, keyboardType: TextInputType.number, decoration: _decoration('Card number')),
        SizedBox(height: spacing),
        Row(children: [
          Expanded(child: TextFormField(style: textStyle, textAlign: textAlign, keyboardType: TextInputType.datetime, decoration: _decoration('MM/YY'))),
          SizedBox(width: spacing),
          Expanded(child: TextFormField(obscureText: obscureCvv, style: textStyle, textAlign: textAlign, keyboardType: TextInputType.number, decoration: _decoration('CVV'))),
        ]),
      ]);
}

/// An ElevatedButton that shows a spinner instead of its child while its onPressed runs (Show Loading Indicator).
class «button» extends StatefulWidget {
  const «button»({super.key, required this.onPressed, required this.style, required this.child, this.icon, this.iconAlignment = IconAlignment.start, this.loadingColor, this.showLoadingIndicator = true});
  final Future Function()? onPressed;
  final ButtonStyle style;
  final Widget child;
  final Widget? icon;
  final IconAlignment iconAlignment;
  final Color? loadingColor;
  final bool showLoadingIndicator;

  @override
  State<«button»> createState() => _«button»State();
}

class _«button»State extends State<«button»> {
  bool loading = false;

  Future<void> _press() async {
    if (widget.showLoadingIndicator) setState(() => loading = true);
    try {
      await widget.onPressed!();
    } finally {
      if (mounted && widget.showLoadingIndicator) setState(() => loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    if (loading) {
      return ElevatedButton(onPressed: null, style: widget.style, child: SizedBox(width: 23, height: 23, child: CircularProgressIndicator(strokeWidth: 2, color: widget.loadingColor)));
    }
    final onPressed = widget.onPressed == null ? null : _press;
    final icon = widget.icon;
    return icon == null
        ? ElevatedButton(onPressed: onPressed, style: widget.style, child: widget.child)
        : ElevatedButton.icon(onPressed: onPressed, style: widget.style, icon: icon, label: widget.child, iconAlignment: widget.iconAlignment);
  }
}

class «icon_button» extends StatefulWidget {
  const «icon_button»({super.key, required this.icon, this.onPressed, this.borderRadius = 20, this.buttonSize = 40, this.fillColor, this.borderColor, this.borderWidth, this.disabled = false, this.disabledColor, this.disabledIconColor, this.hoverColor, this.hoverIconColor, this.showLoadingIndicator = false});
  final Widget icon;
  final Future Function()? onPressed;
  final double borderRadius;
  final double buttonSize;
  final Color? fillColor;
  final Color? borderColor;
  final double? borderWidth;
  final bool disabled;
  final Color? disabledColor;
  final Color? disabledIconColor;
  final Color? hoverColor;
  final Color? hoverIconColor;
  final bool showLoadingIndicator;

  @override
  State<«icon_button»> createState() => _«icon_button»State();
}

class _«icon_button»State extends State<«icon_button»> {
  bool loading = false;
  bool hovered = false;

  @override
  Widget build(BuildContext context) {
    final fill = widget.disabled ? (widget.disabledColor ?? widget.fillColor) : (hovered && widget.hoverColor != null ? widget.hoverColor : widget.fillColor);
    final iconColor = widget.disabled ? widget.disabledIconColor : (hovered ? widget.hoverIconColor : null);
    Widget icon = widget.icon;
    if (iconColor != null) icon = IconTheme.merge(data: IconThemeData(color: iconColor), child: icon);
    if (loading) icon = SizedBox(width: 20, height: 20, child: CircularProgressIndicator(strokeWidth: 2, color: iconColor ?? Theme.of(context).colorScheme.onPrimary));
    return Material(
      color: fill ?? Colors.transparent,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(widget.borderRadius), side: widget.borderColor == null ? BorderSide.none : BorderSide(color: widget.borderColor!, width: widget.borderWidth ?? 1)),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onHover: (v) => setState(() => hovered = v),
        onTap: widget.disabled || loading ? null : () async {
          if (widget.showLoadingIndicator) setState(() => loading = true);
          try {
            await widget.onPressed?.call();
          } finally {
            if (mounted && widget.showLoadingIndicator) setState(() => loading = false);
          }
        },
        child: SizedBox(width: widget.buttonSize, height: widget.buttonSize, child: Center(child: icon)),
      ),
    );
  }
}

class «drop_down»<T> extends StatefulWidget {
  const «drop_down»({super.key, required this.options, this.onChanged, this.width, this.hintText, this.fillColor, this.borderColor, this.borderRadius = 8, this.initialOption, this.disabled = false, this.multiSelect = false, this.onMultiChanged, this.searchable = false, this.searchHintText, this.maxHeight, this.elevation = 2, this.textStyle, this.borderWidth = 2, this.margin, this.hidesUnderline = false, this.isOverButton = true, this.icon, this.optionLabels, this.focusBorderColor, this.menuOffset = Offset.zero, this.textOverflow});
  final double borderWidth;
  final EdgeInsetsGeometry? margin;
  final bool hidesUnderline;
  /// The menu opens over the field (Fix Position off), else under it.
  final bool isOverButton;
  final Widget? icon;
  final List<String>? optionLabels;
  final Color? focusBorderColor;
  final Offset menuOffset;
  final TextOverflow? textOverflow;
  final List<T> options;
  final void Function(T?)? onChanged;
  final double? width;
  final String? hintText;
  final Color? fillColor;
  final Color? borderColor;
  final double borderRadius;
  final T? initialOption;
  final bool disabled;
  final bool multiSelect;
  final void Function(List<T>)? onMultiChanged;
  final bool searchable;
  final String? searchHintText;
  final double? maxHeight;
  final double elevation;
  final TextStyle? textStyle;

  @override
  State<«drop_down»<T>> createState() => _«drop_down»State<T>();
}

/// The dropdown: DropdownButton2 (the dropdown_button2 package) for several choices, a search, a menu under the
/// field or a height limit; Flutter's DropdownButtonFormField for a menu over it.
class _«drop_down»State<T> extends State<«drop_down»<T>> {
  late T? value = widget.initialOption;
  final selected = <T>[];
  final _search = TextEditingController();
  bool _focused = false;

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  String _label(T? option) {
    if (option == null) return '';
    final i = widget.options.indexOf(option);
    return widget.optionLabels != null && i >= 0 && i < widget.optionLabels!.length ? widget.optionLabels![i] : '$option';
  }

  T? get _current => widget.options.contains(value) ? value : null;

  bool get _dropdown2 => widget.multiSelect || widget.searchable || !widget.isOverButton || widget.maxHeight != null;

  EdgeInsetsGeometry get _margin => widget.margin ?? EdgeInsets.zero;

  EdgeInsetsGeometry get _horizontalMargin => _margin.clamp(EdgeInsetsDirectional.zero, const EdgeInsetsDirectional.symmetric(horizontal: double.infinity));

  Text? get _hint => widget.hintText == null ? null : Text(widget.hintText!, style: widget.textStyle);

  void _changed(T? v) {
    setState(() => value = v);
    widget.onChanged?.call(v);
  }

  List<DropdownMenuItem<T>> _items() => [
        for (final option in widget.options)
          DropdownMenuItem<T>(
            value: option,
            child: Padding(
              padding: _dropdown2 ? _horizontalMargin : EdgeInsets.zero,
              child: Text(_label(option), style: widget.textStyle, overflow: widget.textOverflow),
            ),
          ),
      ];

  // Several choices: each option checks itself and the menu stays open.
  List<DropdownMenuItem<T>> _multiItems() => [
        for (final option in widget.options)
          DropdownMenuItem<T>(
            value: option,
            enabled: false,
            child: StatefulBuilder(
              builder: (context, menuSetState) {
                final isSelected = selected.contains(option);
                return InkWell(
                  onTap: () {
                    isSelected ? selected.remove(option) : selected.add(option);
                    setState(() {});
                    menuSetState(() {});
                    widget.onMultiChanged?.call(List.of(selected));
                  },
                  child: Container(
                    height: double.infinity,
                    padding: _horizontalMargin,
                    child: Row(
                      children: [
                        Icon(isSelected ? Icons.check_box_outlined : Icons.check_box_outline_blank),
                        const SizedBox(width: 16),
                        Expanded(child: Text(_label(option), style: widget.textStyle, overflow: widget.textOverflow)),
                      ],
                    ),
                  ),
                );
              },
            ),
          ),
      ];

  Widget _legacy() => DropdownButtonFormField<T>(
        initialValue: _current,
        hint: _hint,
        style: widget.textStyle,
        items: _items(),
        elevation: widget.elevation.round(),
        onChanged: widget.disabled ? null : _changed,
        icon: widget.icon,
        isExpanded: true,
        dropdownColor: widget.fillColor,
        focusColor: Colors.transparent,
        decoration: InputDecoration(
          border: widget.hidesUnderline ? InputBorder.none : const UnderlineInputBorder(),
        ),
      );

  Widget _dropdown() {
    final overlayColor = WidgetStateProperty.resolveWith<Color?>((states) => states.contains(WidgetState.focused) ? Colors.transparent : null);
    final multi = widget.multiSelect;
    return DropdownButton2<T>(
      value: multi ? (selected.isEmpty ? null : selected.first) : _current,
      hint: _hint,
      items: multi ? _multiItems() : _items(),
      iconStyleData: widget.icon != null ? IconStyleData(icon: widget.icon!) : const IconStyleData(),
      buttonStyleData: ButtonStyleData(elevation: widget.elevation.round(), overlayColor: overlayColor, padding: _margin),
      menuItemStyleData: MenuItemStyleData(overlayColor: overlayColor, padding: EdgeInsets.zero),
      dropdownStyleData: DropdownStyleData(
        elevation: widget.elevation.round(),
        decoration: BoxDecoration(borderRadius: BorderRadius.circular(4), color: widget.fillColor),
        isOverButton: widget.isOverButton,
        offset: widget.menuOffset,
        maxHeight: widget.maxHeight,
        padding: EdgeInsets.zero,
      ),
      onChanged: widget.disabled ? null : (multi ? (_) {} : _changed),
      isExpanded: true,
      selectedItemBuilder: (context) => [
        for (final option in widget.options)
          Align(
            alignment: AlignmentDirectional.centerStart,
            child: Text(multi ? selected.map(_label).join(', ') : _label(option), style: widget.textStyle, maxLines: 1, overflow: widget.textOverflow),
          ),
      ],
      dropdownSearchData: widget.searchable
          ? DropdownSearchData<T>(
              searchController: _search,
              searchInnerWidgetHeight: 50,
              searchInnerWidget: Container(
                height: 50,
                padding: const EdgeInsets.only(top: 8, bottom: 4, right: 8, left: 8),
                child: TextFormField(
                  expands: true,
                  maxLines: null,
                  controller: _search,
                  style: widget.textStyle,
                  decoration: InputDecoration(
                    isDense: true,
                    contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                    hintText: widget.searchHintText,
                    border: OutlineInputBorder(borderRadius: BorderRadius.circular(8)),
                  ),
                ),
              ),
              searchMatchFn: (item, search) => _label(item.value).toLowerCase().contains(search.toLowerCase()),
            )
          : null,
      // The search is cleared when the menu closes.
      onMenuStateChange: widget.searchable ? (open) { if (!open) _search.clear(); } : null,
    );
  }

  @override
  Widget build(BuildContext context) {
    final dropdown = _dropdown2 ? _dropdown() : _legacy();
    final border = _focused && widget.focusBorderColor != null ? widget.focusBorderColor! : widget.borderColor ?? Colors.grey;
    return SizedBox(
      width: widget.width,
      child: Focus(
        canRequestFocus: false,
        skipTraversal: true,
        onFocusChange: (focused) => setState(() => _focused = focused),
        child: DecoratedBox(
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(widget.borderRadius),
            border: Border.all(color: border, width: widget.borderWidth),
            color: widget.fillColor,
          ),
          child: Padding(
            padding: _dropdown2 ? EdgeInsets.zero : _margin,
            child: widget.hidesUnderline ? DropdownButtonHideUnderline(child: dropdown) : dropdown,
          ),
        ),
      ),
    );
  }
}

class «radio_button» extends StatefulWidget {
  const «radio_button»({super.key, required this.options, this.onChanged, this.radioButtonColor, this.direction = Axis.vertical, this.focusBorder, this.focusBorderRadius, this.focusBorderPadding, this.showBorderAroundRadioButtonAndText = true, this.initialValue, this.textStyle, this.selectedTextStyle, this.inactiveRadioButtonColor, this.optionHeight, this.optionWidth, this.spacing = 0, this.margin = EdgeInsets.zero, this.alignment = WrapAlignment.start, this.buttonOnRight = false, this.toggleable = false, this.isDisabled = false});
  final bool toggleable;
  final bool isDisabled;
  final String? initialValue;
  final TextStyle? textStyle;
  final TextStyle? selectedTextStyle;
  final Color? inactiveRadioButtonColor;
  final double? optionHeight;
  final double? optionWidth;
  final double spacing;
  final EdgeInsetsGeometry margin;
  final WrapAlignment alignment;
  final bool buttonOnRight;
  final List<String> options;
  final void Function(String?)? onChanged;
  final Color? radioButtonColor;
  final Axis direction;
  /// Drawn around a focused option (or only its radio) while it has keyboard focus.
  final BoxBorder? focusBorder;
  final BorderRadius? focusBorderRadius;
  final EdgeInsetsGeometry? focusBorderPadding;
  final bool showBorderAroundRadioButtonAndText;

  @override
  State<«radio_button»> createState() => _«radio_button»State();
}

class _«radio_button»State extends State<«radio_button»> {
  late String? value = widget.initialValue;

  @override
  Widget build(BuildContext context) => RadioGroup<String>(
        groupValue: value,
        onChanged: (v) {
          setState(() => value = v);
          widget.onChanged?.call(v);
        },
        child: Padding(
        padding: widget.margin,
        child: Wrap(
          direction: widget.direction,
          alignment: widget.alignment,
          spacing: widget.spacing,
          runSpacing: widget.spacing,
          children: widget.options.map((o) {
            Widget radio = Radio<String>(
              value: o,
              enabled: !widget.isDisabled,
              activeColor: widget.radioButtonColor,
              fillColor: widget.inactiveRadioButtonColor == null ? null : WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.selected) ? widget.radioButtonColor : widget.inactiveRadioButtonColor),
              toggleable: widget.toggleable,
            );
            final label = Text(o, style: o == value && widget.selectedTextStyle != null ? widget.selectedTextStyle : widget.textStyle);
            Widget row(Widget r) => SizedBox(
                  height: widget.optionHeight,
                  width: widget.optionWidth,
                  child: Row(mainAxisSize: MainAxisSize.min, children: widget.buttonOnRight ? [label, r] : [r, label]),
                );
            if (widget.focusBorder == null) return row(radio);
            Widget outline(Widget child) => _RadioFocusOutline(border: widget.focusBorder!, borderRadius: widget.focusBorderRadius, padding: widget.focusBorderPadding, child: child);
            return widget.showBorderAroundRadioButtonAndText ? outline(row(radio)) : row(outline(radio));
          }).toList(),
        ),
        ),
      );
}

/// Shows the focus border while the radio inside has keyboard focus.
class _RadioFocusOutline extends StatefulWidget {
  const _RadioFocusOutline({required this.border, this.borderRadius, this.padding, required this.child});
  final BoxBorder border;
  final BorderRadius? borderRadius;
  final EdgeInsetsGeometry? padding;
  final Widget child;

  @override
  State<_RadioFocusOutline> createState() => _RadioFocusOutlineState();
}

class _RadioFocusOutlineState extends State<_RadioFocusOutline> {
  bool _focused = false;

  @override
  Widget build(BuildContext context) => Focus(
        canRequestFocus: false,
        skipTraversal: true,
        onFocusChange: (focused) => setState(() => _focused = focused),
        child: Container(
          padding: widget.padding,
          foregroundDecoration: _focused ? BoxDecoration(border: widget.border, borderRadius: widget.borderRadius) : null,
          child: widget.child,
        ),
      );
}

class «chip_data» {
  const «chip_data»(this.label, [this.iconData]);
  final String label;
  final IconData? iconData;
}

class «chip_style» {
  const «chip_style»({this.backgroundColor, this.iconColor, this.iconSize, this.elevation, this.borderColor, this.borderWidth, this.borderRadius, this.labelPadding, this.textStyle});
  final TextStyle? textStyle;
  final Color? backgroundColor;
  final Color? iconColor;
  final double? iconSize;
  final double? elevation;
  final Color? borderColor;
  final double? borderWidth;
  final BorderRadius? borderRadius;
  final EdgeInsetsGeometry? labelPadding;
}

class «choice_chips» extends StatefulWidget {
  const «choice_chips»({super.key, required this.options, this.onChanged, this.chipSpacing = 8, this.rowSpacing = 8, this.multiselect = false, this.requireSelection = false, this.initiallySelected, this.alignment = WrapAlignment.start, this.selectedChipStyle = const «chip_style»(), this.unselectedChipStyle = const «chip_style»()});
  final List<«chip_data»> options;
  final void Function(List<String>?)? onChanged;
  final double chipSpacing;
  final double rowSpacing;
  final bool multiselect;
  final bool requireSelection;
  final List<String>? initiallySelected;
  final WrapAlignment alignment;
  final «chip_style» selectedChipStyle;
  final «chip_style» unselectedChipStyle;

  @override
  State<«choice_chips»> createState() => _«choice_chips»State();
}

class _«choice_chips»State extends State<«choice_chips»> {
  late List<String> selected = List.of(widget.initiallySelected ?? const []);

  void _toggle(String label) {
    setState(() {
      if (selected.contains(label)) {
        if (!widget.requireSelection || selected.length > 1) selected.remove(label);
      } else if (widget.multiselect) {
        selected.add(label);
      } else {
        selected = [label];
      }
    });
    widget.onChanged?.call(List.of(selected));
  }

  ChoiceChip _chip(«chip_data» c) {
    final on = selected.contains(c.label);
    final style = on ? widget.selectedChipStyle : widget.unselectedChipStyle;
    final side = style.borderColor == null ? BorderSide.none : BorderSide(color: style.borderColor!, width: style.borderWidth ?? 1);
    return ChoiceChip(
      avatar: c.iconData == null ? null : Icon(c.iconData, color: style.iconColor, size: style.iconSize),
      label: Text(c.label, style: style.textStyle),
      selected: on,
      showCheckmark: false,
      elevation: style.elevation,
      labelPadding: style.labelPadding,
      shape: RoundedRectangleBorder(borderRadius: style.borderRadius ?? BorderRadius.circular(8), side: side),
      selectedColor: widget.selectedChipStyle.backgroundColor,
      backgroundColor: widget.unselectedChipStyle.backgroundColor,
      onSelected: widget.onChanged == null ? null : (_) => _toggle(c.label),
    );
  }

  @override
  Widget build(BuildContext context) => Wrap(
        spacing: widget.chipSpacing,
        runSpacing: widget.rowSpacing,
        alignment: widget.alignment,
        children: widget.options.map(_chip).toList(),
      );
}

class «count_controller» extends StatefulWidget {
  const «count_controller»({super.key, required this.count, required this.updateCount, this.stepSize = 1, this.minimum, this.maximum, this.decrementIcon = Icons.remove_rounded, this.incrementIcon = Icons.add_rounded, this.iconSize = 24, this.incrementIconSize, this.decrementColor, this.incrementColor, this.disabledColor, this.textStyle, this.textAlign, this.overflow, this.contentPadding = const EdgeInsets.symmetric(horizontal: 12.0)});
  final int count;
  final void Function(int) updateCount;
  final int stepSize;
  final int? minimum;
  final int? maximum;
  final IconData decrementIcon;
  final IconData incrementIcon;
  final double iconSize;
  final double? incrementIconSize;
  final Color? decrementColor;
  final Color? incrementColor;
  final Color? disabledColor;
  final TextStyle? textStyle;
  final TextAlign? textAlign;
  final TextOverflow? overflow;
  final EdgeInsetsGeometry contentPadding;

  @override
  State<«count_controller»> createState() => _«count_controller»State();
}

class _«count_controller»State extends State<«count_controller»> {
  late int count = widget.count;

  bool get canDecrement => widget.minimum == null || count - widget.stepSize >= widget.minimum!;
  bool get canIncrement => widget.maximum == null || count + widget.stepSize <= widget.maximum!;

  void _set(int v) {
    setState(() => count = v);
    widget.updateCount(v);
  }

  // The icons as they are, the count in its padding, spread evenly across the box.
  @override
  Widget build(BuildContext context) => Row(mainAxisAlignment: MainAxisAlignment.spaceEvenly, children: [
        InkWell(onTap: canDecrement ? () => _set(count - widget.stepSize) : null, child: Icon(widget.decrementIcon, size: widget.iconSize, color: canDecrement ? widget.decrementColor : widget.disabledColor)),
        Padding(padding: widget.contentPadding, child: Text('$count', style: widget.textStyle, textAlign: widget.textAlign, overflow: widget.overflow)),
        InkWell(onTap: canIncrement ? () => _set(count + widget.stepSize) : null, child: Icon(widget.incrementIcon, size: widget.incrementIconSize ?? widget.iconSize, color: canIncrement ? widget.incrementColor : widget.disabledColor)),
      ]);
}

class «timer» extends StatefulWidget {
  const «timer»({super.key, required this.initialTime, this.style, this.countUp = false, this.format = 'mm:ss', this.updateInterval = 1000, this.textAlign, this.overflow, this.controller, this.onEnded});
  final «timer_controller»? controller;
  /// On Timer End: a countdown reaching zero.
  final Future Function()? onEnded;
  final int initialTime;
  final TextStyle? style;
  final TextAlign? textAlign;
  final TextOverflow? overflow;
  final bool countUp;
  final String format;
  final int updateInterval;

  @override
  State<«timer»> createState() => _«timer»State();
}

/// The Timer actions on a «timer»: Start, Pause, Reset (to its initial time) and Stop (paused and reset).
class «timer_controller» {
  _«timer»State? _state;
  void start() => _state?._start();
  void pause() => _state?._pause();
  void reset() => _state?._reset();
  void stop() {
    _state?._pause();
    _state?._reset();
  }
}

class _«timer»State extends State<«timer»> {
  late int ms = widget.initialTime;
  Timer? timer;

  @override
  void initState() {
    super.initState();
    widget.controller?._state = this;
  }

  @override
  void didUpdateWidget(«timer» old) {
    super.didUpdateWidget(old);
    if (old.controller != widget.controller) {
      if (old.controller?._state == this) old.controller?._state = null;
      widget.controller?._state = this;
    }
  }

  @override
  void dispose() {
    if (widget.controller?._state == this) widget.controller?._state = null;
    timer?.cancel();
    super.dispose();
  }

  void _start() {
    if (timer?.isActive ?? false) return;
    setState(() => timer = Timer.periodic(Duration(milliseconds: widget.updateInterval), (_) {
          setState(() {
            ms = widget.countUp ? ms + widget.updateInterval : (ms > widget.updateInterval ? ms - widget.updateInterval : 0);
          });
          if (!widget.countUp && ms == 0) {
            timer?.cancel();
            widget.onEnded?.call();
          }
        }));
  }

  void _pause() => setState(() => timer?.cancel());

  void _reset() => setState(() => ms = widget.initialTime);

  String _text() {
    final s = ms ~/ 1000;
    String two(int v) => v.toString().padLeft(2, '0');
    final hundredths = widget.format.endsWith('.SS') ? '.${two((ms % 1000) ~/ 10)}' : '';
    switch (widget.format.replaceAll('.SS', '')) {
      case 'HH:mm:ss':
        return '${two(s ~/ 3600)}:${two((s ~/ 60) % 60)}:${two(s % 60)}$hundredths';
      case 'ss':
        return '$s$hundredths';
      default:
        return '${two(s ~/ 60)}:${two(s % 60)}$hundredths';
    }
  }

  @override
  Widget build(BuildContext context) => GestureDetector(
        onTap: () => (timer?.isActive ?? false) ? _pause() : _start(),
        child: Text(_text(), style: widget.style, textAlign: widget.textAlign, overflow: widget.overflow),
      );
}

"#;
