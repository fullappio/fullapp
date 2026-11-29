import 'package:flutter/material.dart';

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
