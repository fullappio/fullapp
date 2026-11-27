//! The fixed files of `lib/core/`: util.dart and widgets.dart (the helpers the
//! widgets need come from crate::widgets::support).

use super::*;

/// FlutterFlow's regional CORS proxies (FFProxyRegion), each a prefix for the encoded file URL.
pub const FF_CORS_PROXIES: [(&str, &str); 3] = [
    ("americas", "https://us-central1-flutterflowcors.cloudfunctions.net/corsAmericas?url="),
    ("emea", "https://europe-west1-flutterflowcors.cloudfunctions.net/corsEMEA?url="),
    ("asia", "https://asia-southeast1-flutterflowcors.cloudfunctions.net/corsAsia?url="),
];

pub fn util_file(project: &Project) -> CodeFile {
    let n = &Names::STANDARD;
    let mut file = CodeFile {
        path: format!("lib/{}", n.support(n.util_file)),
        text: n.apply("import 'dart:async';\nimport 'package:flutter/foundation.dart';\nimport 'package:flutter/material.dart';\nimport 'package:url_launcher/url_launcher.dart';\nexport 'package:url_launcher/url_launcher.dart' show launchUrl;\n\n// Local Run passes --dart-define=«brightness_define»=light|dark.
const _brightness = String.fromEnvironment('«brightness_define»');\n\nfinal themeModeNotifier = ValueNotifier<ThemeMode>(_brightness == 'dark' ? ThemeMode.dark : _brightness == 'light' ? ThemeMode.light : ThemeMode.system);\n\nvoid setDarkModeSetting(BuildContext context, ThemeMode mode) => themeModeNotifier.value = mode;\n\nFuture launchURL(String url) async {\n  var uri = Uri.parse(url);\n  try {\n    await launchUrl(uri);\n  } catch (e) {\n    throw 'Could not launch $uri: $e';\n  }\n}\n\nDateTime get getCurrentTimestamp => DateTime.now();\n\nbool get isiOS => !kIsWeb && defaultTargetPlatform == TargetPlatform.iOS;\n\n/// A periodic timer that can also fire once right away (Start Periodic Action).\nclass InstantTimer implements Timer {\n  InstantTimer._(this._inner, this._firedEarly);\n\n  static InstantTimer periodic({required Duration duration, required void Function(Timer timer) callback, bool startImmediately = true}) {\n    final inner = Timer.periodic(duration, callback);\n    final timer = InstantTimer._(inner, startImmediately);\n    if (startImmediately) {\n      scheduleMicrotask(() => callback(timer));\n    }\n    return timer;\n  }\n\n  final Timer _inner;\n  final bool _firedEarly;\n\n  @override\n  void cancel() => _inner.cancel();\n\n  @override\n  bool get isActive => _inner.isActive;\n\n  @override\n  int get tick => _inner.tick + (_firedEarly ? 1 : 0);\n}\n\nfinal Map<String, Timer> «periodic_timers» = {};\n\n/// Keeps a page's state while another tab or page is shown (Keep Tab State Alive).\nclass KeepAliveWidgetWrapper extends StatefulWidget {\n  const KeepAliveWidgetWrapper({super.key, required this.builder});\n\n  final WidgetBuilder builder;\n\n  @override\n  State<KeepAliveWidgetWrapper> createState() => _KeepAliveWidgetWrapperState();\n}\n\nclass _KeepAliveWidgetWrapperState extends State<KeepAliveWidgetWrapper> with AutomaticKeepAliveClientMixin {\n  @override\n  bool get wantKeepAlive => true;\n\n  @override\n  Widget build(BuildContext context) {\n    super.build(context);\n    return widget.builder(context);\n  }\n}\n\ndynamic soundPlayer;\n\n/// The named players of Play Sound (Stop Sound stops one by its name).\nfinal Map<String, dynamic> soundPlayers = {};\n\nvoid showSnackbar(BuildContext context, String message, {int duration = 4}) {\n  ScaffoldMessenger.of(context).hideCurrentSnackBar();\n  ScaffoldMessenger.of(context).showSnackBar(\n    SnackBar(content: Text(message), duration: Duration(seconds: duration)),\n  );\n}\n\nextension StatefulWidgetExtensions on State<StatefulWidget> {\n  void safeSetState(VoidCallback fn) {\n    if (mounted) {\n      // ignore: invalid_use_of_protected_member\n      setState(fn);\n    }\n  }\n}\n\nextension NavigationExtensions on BuildContext {\n  void safePop() {\n    // If there is only one route on the stack, go to the initial page instead of popping.\n    if (Navigator.of(this).canPop()) {\n      Navigator.of(this).pop();\n    } else {\n      Navigator.of(this).pushNamedAndRemoveUntil('/', (_) => false);\n    }\n  }\n\n  Future pushNamed(String name, {TransitionInfo? transition, Map<String, dynamic> arguments = const {}}) => Navigator.of(this).pushNamed(name, arguments: RouteArguments(arguments, transition));

  Future goNamed(String name, {TransitionInfo? transition, Map<String, dynamic> arguments = const {}}) => Navigator.of(this).pushNamedAndRemoveUntil(name, (_) => false, arguments: RouteArguments(arguments, transition));\n\n  Future replaceNamed(String name, {TransitionInfo? transition, Map<String, dynamic> arguments = const {}}) => Navigator.of(this).pushReplacementNamed(name, arguments: RouteArguments(arguments, transition));\n}\n\nextension ListDivideExt<T extends Widget> on Iterable<T> {\n  List<Widget> divide(Widget t) => isEmpty ? [] : (enumerate.map((e) => [e.value, t]).expand((i) => i).toList()..removeLast());\n  List<Widget> addToStart(Widget t) => [t, ...this];\n  List<Widget> addToEnd(Widget t) => [...this, t];\n  Iterable<MapEntry<int, T>> get enumerate => toList().asMap().entries;\n}\n"),
    };
    file.text.push_str(&crate::export::responsive::dart_helpers(project.theme.breakpoints));
    file
}

pub fn widgets_file(project: &Project) -> CodeFile {
    let pkgs = used_packages(project);
    let (kinds, acts) = usage(project);
    // The API Call helper; http also for the Place Picker (Google's Places API).
    let api = acts.contains("api_call") || !project.api_calls.is_empty();
    let http = pkgs.iter().any(|p| p.name == "http");
    let mut head = String::from("import 'dart:async';\nimport 'dart:math' as math;\nimport 'package:flutter/material.dart';\nimport 'package:url_launcher/url_launcher.dart';\nexport 'dart:ui' show ImageFilter;\n");
    for p in &pkgs {
        if !p.export.is_empty() {
            head.push_str(p.export);
            head.push('\n');
        }
    }
    if pkgs.iter().any(|p| p.name == "permission_handler") {
        head.push_str("export 'package:flutter/foundation.dart' show kIsWeb, defaultTargetPlatform, TargetPlatform;\n");
    }
    // What the actions calling online services use (crate::online_actions).
    head.push_str(&crate::action::online::widget_exports(project));
    head.push_str(&crate::action::export::widget_exports(project));
    if http {
        head.push_str("import 'dart:convert';\nimport 'package:http/http.dart' as http;\n");
    }
    let mut body = crate::widget::support::body(&Names::STANDARD);
    if api {
        body.push_str(&Names::STANDARD.apply(API_HELPER));
    }
    // Helpers of the widgets the project uses, with their imports.
    crate::widget::support::helpers(project, &kinds, &mut head, &mut body);
    // Several helpers import the same thing (kIsWeb for the PDF viewer and the ad banner): written twice, it was a
    // duplicate_import warning.
    let mut seen = std::collections::HashSet::new();
    let head: String = head.lines().filter(|l| !l.starts_with("import ") || seen.insert(*l)).map(|l| format!("{l}\n")).collect();
    let n = &Names::STANDARD;
    CodeFile { path: format!("lib/{}", n.support(n.widgets_file)), text: head + &body }
}

pub(super) const API_HELPER: &str = r#"
/// API Call action: sends the request and returns status code and decoded JSON body.
class «api» {
  static Future<«api_response»> call(String method, String url, {String body = ''}) async {
    final uri = Uri.parse(url);
    final headers = {'Content-Type': 'application/json'};
    late http.Response r;
    switch (method) {
      case 'POST':
        r = await http.post(uri, headers: headers, body: body);
        break;
      case 'PUT':
        r = await http.put(uri, headers: headers, body: body);
        break;
      case 'PATCH':
        r = await http.patch(uri, headers: headers, body: body);
        break;
      case 'DELETE':
        r = await http.delete(uri, headers: headers);
        break;
      default:
        r = await http.get(uri, headers: headers);
    }
    dynamic json;
    try {
      json = jsonDecode(r.body);
    } catch (_) {
      json = null;
    }
    return «api_response»(json, r.statusCode);
  }
}
"#;
