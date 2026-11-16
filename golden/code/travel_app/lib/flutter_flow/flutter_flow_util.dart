export '/app_events/app_events.dart';
export 'internationalization.dart';
export '/environment_values.dart';
export 'variable_sources.dart';
export 'inspector_runtime.dart';
export 'lat_lng.dart';
import 'dart:async';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
import 'flutter_flow_widgets.dart';
export 'package:url_launcher/url_launcher.dart' show launchUrl;

// Local Run passes --dart-define=FF_BRIGHTNESS=light|dark.
const _ffBrightness = String.fromEnvironment('FF_BRIGHTNESS');

final themeModeNotifier = ValueNotifier<ThemeMode>(_ffBrightness == 'dark' ? ThemeMode.dark : _ffBrightness == 'light' ? ThemeMode.light : ThemeMode.system);

void setDarkModeSetting(BuildContext context, ThemeMode mode) => themeModeNotifier.value = mode;

Future launchURL(String url) async {
  var uri = Uri.parse(url);
  try {
    await launchUrl(uri);
  } catch (e) {
    throw 'Could not launch $uri: $e';
  }
}

DateTime get getCurrentTimestamp => DateTime.now();

bool get isiOS => !kIsWeb && defaultTargetPlatform == TargetPlatform.iOS;

/// A periodic timer that can also fire once right away (Start Periodic Action).
class InstantTimer implements Timer {
  InstantTimer._(this._inner, this._firedEarly);

  static InstantTimer periodic({required Duration duration, required void Function(Timer timer) callback, bool startImmediately = true}) {
    final inner = Timer.periodic(duration, callback);
    final timer = InstantTimer._(inner, startImmediately);
    if (startImmediately) {
      scheduleMicrotask(() => callback(timer));
    }
    return timer;
  }

  final Timer _inner;
  final bool _firedEarly;

  @override
  void cancel() => _inner.cancel();

  @override
  bool get isActive => _inner.isActive;

  @override
  int get tick => _inner.tick + (_firedEarly ? 1 : 0);
}

final Map<String, Timer> ffPeriodicTimers = {};

/// Keeps a page's state while another tab or page is shown (Keep Tab State Alive).
class KeepAliveWidgetWrapper extends StatefulWidget {
  const KeepAliveWidgetWrapper({super.key, required this.builder});

  final WidgetBuilder builder;

  @override
  State<KeepAliveWidgetWrapper> createState() => _KeepAliveWidgetWrapperState();
}

class _KeepAliveWidgetWrapperState extends State<KeepAliveWidgetWrapper> with AutomaticKeepAliveClientMixin {
  @override
  bool get wantKeepAlive => true;

  @override
  Widget build(BuildContext context) {
    super.build(context);
    return widget.builder(context);
  }
}

dynamic soundPlayer;

void showSnackbar(BuildContext context, String message, {int duration = 4}) {
  ScaffoldMessenger.of(context).hideCurrentSnackBar();
  ScaffoldMessenger.of(context).showSnackBar(
    SnackBar(content: Text(message), duration: Duration(seconds: duration)),
  );
}

extension StatefulWidgetExtensions on State<StatefulWidget> {
  void safeSetState(VoidCallback fn) {
    if (mounted) {
      // ignore: invalid_use_of_protected_member
      setState(fn);
    }
  }
}

extension NavigationExtensions on BuildContext {
  void safePop() {
    // If there is only one route on the stack, go to the initial page instead of popping.
    if (Navigator.of(this).canPop()) {
      Navigator.of(this).pop();
    } else {
      Navigator.of(this).pushNamedAndRemoveUntil('/', (_) => false);
    }
  }

  Future pushNamed(String name, {TransitionInfo? transition}) => Navigator.of(this).pushNamed(name);

  Future goNamed(String name, {TransitionInfo? transition}) => Navigator.of(this).pushNamedAndRemoveUntil(name, (_) => false);
}

extension ListDivideExt<T extends Widget> on Iterable<T> {
  List<Widget> divide(Widget t) => isEmpty ? [] : (enumerate.map((e) => [e.value, t]).expand((i) => i).toList()..removeLast());
  List<Widget> addToStart(Widget t) => [t, ...this];
  List<Widget> addToEnd(Widget t) => [...this, t];
  Iterable<MapEntry<int, T>> get enumerate => toList().asMap().entries;
}

const kBreakpointSmall = 600.0;
const kBreakpointMedium = 900.0;
const kBreakpointLarge = 1200.0;
bool isMobileWidth(BuildContext context) =>
    MediaQuery.sizeOf(context).width < kBreakpointSmall;
bool responsiveVisibility({
  required BuildContext context,
  bool phone = true,
  bool tablet = true,
  bool tabletLandscape = true,
  bool desktop = true,
}) {
  final width = MediaQuery.sizeOf(context).width;
  if (width < kBreakpointSmall) {
    return phone;
  } else if (width < kBreakpointMedium) {
    return tablet;
  } else if (width < kBreakpointLarge) {
    return tabletLandscape;
  } else {
    return desktop;
  }
}
