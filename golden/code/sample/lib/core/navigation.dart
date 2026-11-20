import 'package:flutter/material.dart';

class TransitionInfo {
  const TransitionInfo({required this.hasTransition, this.transitionType = PageTransitionType.fade, this.duration = const Duration(milliseconds: 300)});
  final bool hasTransition;
  final PageTransitionType transitionType;
  final Duration duration;
}

enum PageTransitionType { fade, rightToLeft, leftToRight, topToBottom, bottomToTop, scale }

/// What a navigation gives the page it opens: its parameters' values by name, and its transition.
class RouteArguments {
  const RouteArguments(this.values, [this.transition]);
  final Map<String, dynamic> values;
  final TransitionInfo? transition;

  /// The value given to the page's parameter `name` (null when none was).
  static dynamic value(BuildContext context, String name) {
    final arguments = ModalRoute.of(context)?.settings.arguments;
    return arguments is RouteArguments ? arguments.values[name] : null;
  }
}

/// The route of a page (`routes[settings.name]`), with the transition its navigation asked for.
Route<dynamic> pageRoute(RouteSettings settings, Map<String, WidgetBuilder> routes) {
  final builder = routes[settings.name] ?? routes['/']!;
  final arguments = settings.arguments;
  final transition = arguments is RouteArguments ? arguments.transition : null;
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
