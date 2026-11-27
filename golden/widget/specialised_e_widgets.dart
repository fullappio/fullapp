import 'dart:async';
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
export 'dart:ui' show ImageFilter;
export '/auth/auth_stub.dart';
import 'dart:convert';
import 'package:http/http.dart' as http;
import 'package:flutter/foundation.dart' show Factory;
import 'package:flutter/gestures.dart';
import 'package:google_maps_flutter/google_maps_flutter.dart' as gm;
export 'package:google_maps_flutter/google_maps_flutter.dart' show MapType, BitmapDescriptor;
import '/core/lat_lng.dart';
import 'package:flutter/foundation.dart' show kIsWeb, defaultTargetPlatform, TargetPlatform;


class ApiResponse {
  const ApiResponse(this.jsonBody, this.statusCode);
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
class FullEmbed extends StatelessWidget {
  const FullEmbed({super.key, required this.kind, this.url = '', this.width, this.height = 200});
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

class FullSwipeableStack extends StatefulWidget {
  const FullSwipeableStack({super.key, required this.children, this.height = 280, this.loop = false, this.direction = 'All', this.displayCount = 3, this.nextCardScale = 0.9, this.maxAngle = 30, this.threshold = 0.5, this.backCardOffset = const Offset(0, 40), this.cardPadding = EdgeInsets.zero, this.controller});
  final List<Widget> children;
  /// Card Padding, around each card.
  final EdgeInsetsGeometry cardPadding;
  final FullSwipeableStackController? controller;
  final double height;
  final bool loop;
  final String direction;
  final int displayCount;
  final double nextCardScale;
  final double maxAngle;
  final double threshold;
  final Offset backCardOffset;

  @override
  State<FullSwipeableStack> createState() => _FullSwipeableStackState();
}

/// The Swipeable Stack actions (a swipe in each direction, Undo) and Reset Swipeable Stack on an FullSwipeableStack.
class FullSwipeableStackController {
  _FullSwipeableStackState? _state;
  void swipeLeft() => _state?._next();
  void swipeRight() => _state?._next();
  void swipeUp() => _state?._next();
  void swipeDown() => _state?._next();
  void undo() => _state?._undo();
  void reset() => _state?._reset();
}

class _FullSwipeableStackState extends State<FullSwipeableStack> {
  int top = 0;
  Offset drag = Offset.zero;
  final List<int> history = [];

  @override
  void initState() {
    super.initState();
    widget.controller?._state = this;
  }

  @override
  void didUpdateWidget(FullSwipeableStack old) {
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

class FullDataTableSource extends DataTableSource {
  FullDataTableSource({required this.rows, required this.cells, this.rowColor, this.alternateRowColor});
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

class FullCheckboxGroup extends StatefulWidget {
  const FullCheckboxGroup({super.key, required this.options, this.initiallySelected = const [], this.disabled = false, this.activeColor, this.checkColor, this.checkboxBorderColor, this.borderRadius = 4, this.itemPadding = EdgeInsets.zero, this.labelPadding = EdgeInsets.zero, this.textStyle, this.uncheckedTextStyle, this.onChanged});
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
  State<FullCheckboxGroup> createState() => _FullCheckboxGroupState();
}

class _FullCheckboxGroupState extends State<FullCheckboxGroup> {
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

class FullCreditCardForm extends StatelessWidget {
  const FullCreditCardForm({super.key, this.obscureNumber = true, this.obscureCvv = false, this.spacing = 12, this.textStyle, this.textAlign = TextAlign.start, this.borderType = 'Outline', this.filled = true, this.borderColor, this.fillColor, this.borderWidth = 1, this.borderRadius = 8, this.contentPadding, this.dense = false});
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
class FullButton extends StatefulWidget {
  const FullButton({super.key, required this.onPressed, required this.style, required this.child, this.icon, this.iconAlignment = IconAlignment.start, this.loadingColor, this.showLoadingIndicator = true});
  final Future Function()? onPressed;
  final ButtonStyle style;
  final Widget child;
  final Widget? icon;
  final IconAlignment iconAlignment;
  final Color? loadingColor;
  final bool showLoadingIndicator;

  @override
  State<FullButton> createState() => _FullButtonState();
}

class _FullButtonState extends State<FullButton> {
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

class FullIconButton extends StatefulWidget {
  const FullIconButton({super.key, required this.icon, this.onPressed, this.borderRadius = 20, this.buttonSize = 40, this.fillColor, this.borderColor, this.borderWidth, this.disabled = false, this.disabledColor, this.disabledIconColor, this.hoverColor, this.hoverIconColor, this.showLoadingIndicator = false});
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
  State<FullIconButton> createState() => _FullIconButtonState();
}

class _FullIconButtonState extends State<FullIconButton> {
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

class FullDropDown<T> extends StatefulWidget {
  const FullDropDown({super.key, required this.options, this.onChanged, this.width, this.hintText, this.fillColor, this.borderColor, this.borderRadius = 8, this.initialOption, this.disabled = false, this.multiSelect = false, this.onMultiChanged, this.searchable = false, this.searchHintText, this.maxHeight, this.elevation = 2, this.textStyle, this.borderWidth = 2, this.margin, this.hidesUnderline = false, this.isOverButton = true, this.icon, this.optionLabels, this.focusBorderColor, this.menuOffset = Offset.zero, this.textOverflow});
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
  State<FullDropDown<T>> createState() => _FullDropDownState<T>();
}

/// The dropdown: DropdownButton2 (the dropdown_button2 package) for several choices, a search, a menu under the
/// field or a height limit; Flutter's DropdownButtonFormField for a menu over it.
class _FullDropDownState<T> extends State<FullDropDown<T>> {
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

class FullRadioButton extends StatefulWidget {
  const FullRadioButton({super.key, required this.options, this.onChanged, this.radioButtonColor, this.direction = Axis.vertical, this.focusBorder, this.focusBorderRadius, this.focusBorderPadding, this.showBorderAroundRadioButtonAndText = true, this.initialValue, this.textStyle, this.selectedTextStyle, this.inactiveRadioButtonColor, this.optionHeight, this.optionWidth, this.spacing = 0, this.margin = EdgeInsets.zero, this.alignment = WrapAlignment.start, this.buttonOnRight = false, this.toggleable = false, this.isDisabled = false});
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
  State<FullRadioButton> createState() => _FullRadioButtonState();
}

class _FullRadioButtonState extends State<FullRadioButton> {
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

class FullChipData {
  const FullChipData(this.label, [this.iconData]);
  final String label;
  final IconData? iconData;
}

class FullChipStyle {
  const FullChipStyle({this.backgroundColor, this.iconColor, this.iconSize, this.elevation, this.borderColor, this.borderWidth, this.borderRadius, this.labelPadding, this.textStyle});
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

class FullChoiceChips extends StatefulWidget {
  const FullChoiceChips({super.key, required this.options, this.onChanged, this.chipSpacing = 8, this.rowSpacing = 8, this.multiselect = false, this.requireSelection = false, this.initiallySelected, this.alignment = WrapAlignment.start, this.selectedChipStyle = const FullChipStyle(), this.unselectedChipStyle = const FullChipStyle()});
  final List<FullChipData> options;
  final void Function(List<String>?)? onChanged;
  final double chipSpacing;
  final double rowSpacing;
  final bool multiselect;
  final bool requireSelection;
  final List<String>? initiallySelected;
  final WrapAlignment alignment;
  final FullChipStyle selectedChipStyle;
  final FullChipStyle unselectedChipStyle;

  @override
  State<FullChoiceChips> createState() => _FullChoiceChipsState();
}

class _FullChoiceChipsState extends State<FullChoiceChips> {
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

  ChoiceChip _chip(FullChipData c) {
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

class FullCountController extends StatefulWidget {
  const FullCountController({super.key, required this.count, required this.updateCount, this.stepSize = 1, this.minimum, this.maximum, this.decrementIcon = Icons.remove_rounded, this.incrementIcon = Icons.add_rounded, this.iconSize = 24, this.incrementIconSize, this.decrementColor, this.incrementColor, this.disabledColor, this.textStyle, this.textAlign, this.overflow, this.contentPadding = const EdgeInsets.symmetric(horizontal: 12.0)});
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
  State<FullCountController> createState() => _FullCountControllerState();
}

class _FullCountControllerState extends State<FullCountController> {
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

class FullTimer extends StatefulWidget {
  const FullTimer({super.key, required this.initialTime, this.style, this.countUp = false, this.format = 'mm:ss', this.updateInterval = 1000, this.textAlign, this.overflow, this.controller, this.onEnded});
  final FullTimerController? controller;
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
  State<FullTimer> createState() => _FullTimerState();
}

/// The Timer actions on a FullTimer: Start, Pause, Reset (to its initial time) and Stop (paused and reset).
class FullTimerController {
  _FullTimerState? _state;
  void start() => _state?._start();
  void pause() => _state?._pause();
  void reset() => _state?._reset();
  void stop() {
    _state?._pause();
    _state?._reset();
  }
}

class _FullTimerState extends State<FullTimer> {
  late int ms = widget.initialTime;
  Timer? timer;

  @override
  void initState() {
    super.initState();
    widget.controller?._state = this;
  }

  @override
  void didUpdateWidget(FullTimer old) {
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


class FullCalendar extends StatefulWidget {
  const FullCalendar({super.key, this.color, this.iconColor, this.rangeSelection = false, this.weekView = false, this.startOnMonday = false, this.rowHeight = 40, this.showHeader = true, this.monthsShown = 1, this.cellRadius = 8, this.showOutsideDays = true, this.fixedWeeks = false, this.showNavigation = true, this.showWeekNumbers = false, this.bookedDates = const [], this.initialDate, this.titleStyle, this.dayOfWeekStyle, this.dateStyle, this.selectedDateStyle, this.todayDateStyle, this.bookedDateStyle, this.inactiveDateStyle, this.onChange, this.classic = false});
  final bool classic;
  final Color? color;
  final Color? iconColor;
  final bool rangeSelection;
  final bool weekView;
  final bool startOnMonday;
  final double rowHeight;
  final bool showHeader;
  final int monthsShown;
  final double cellRadius;
  final bool showOutsideDays;
  final bool fixedWeeks;
  final bool showNavigation;
  final bool showWeekNumbers;
  final List<DateTime> bookedDates;
  final DateTime? initialDate;
  final TextStyle? titleStyle;
  final TextStyle? dayOfWeekStyle;
  final TextStyle? dateStyle;
  final TextStyle? selectedDateStyle;
  final TextStyle? todayDateStyle;
  final TextStyle? bookedDateStyle;
  final TextStyle? inactiveDateStyle;
  final void Function(List<DateTime>)? onChange;

  @override
  State<FullCalendar> createState() => _FullCalendarState();
}

class _FullCalendarState extends State<FullCalendar> {
  static const months = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
  static const days = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa'];
  late DateTime focused = widget.initialDate ?? DateTime.now();
  DateTime? start;
  DateTime? end;

  bool _same(DateTime a, DateTime? b) => b != null && a.year == b.year && a.month == b.month && a.day == b.day;

  bool _selected(DateTime d) {
    if (_same(d, start) || _same(d, end)) return true;
    return start != null && end != null && d.isAfter(start!) && d.isBefore(end!);
  }

  bool _booked(DateTime d) => widget.bookedDates.any((b) => _same(d, b));

  /// ISO 8601 week number, on UTC days (a local date's daylight saving hour would cut a day off `inDays`).
  int _week(DateTime d) {
    final day = DateTime.utc(d.year, d.month, d.day);
    final thursday = day.add(Duration(days: 4 - day.weekday));
    final firstThursday = DateTime.utc(thursday.year, 1, 4);
    return 1 + thursday.difference(firstThursday.add(Duration(days: 4 - firstThursday.weekday))).inDays ~/ 7;
  }

  void _tap(DateTime d) {
    if (_booked(d)) return;
    setState(() {
      if (!widget.rangeSelection || start == null || end != null) {
        start = d;
        end = null;
      } else if (d.isBefore(start!)) {
        start = d;
      } else {
        end = d;
      }
      focused = d;
    });
    widget.onChange?.call([if (start != null) start!, if (end != null) end!]);
  }

  Widget _month(DateTime month, bool first) {
    final firstDay = DateTime(month.year, month.month, 1);
    final count = DateTime(month.year, month.month + 1, 0).day;
    final offset = widget.startOnMonday ? (firstDay.weekday + 6) % 7 : firstDay.weekday % 7;
    var weeks = ((offset + count) / 7).ceil();
    if (widget.fixedWeeks) weeks = 6;
    var startCell = 0;
    if (widget.weekView) {
      startCell = ((focused.day - 1 + offset) ~/ 7) * 7;
      weeks = 1;
    }
    final labels = widget.startOnMonday ? [...days.sublist(1), days.first] : days;
    return Column(mainAxisSize: MainAxisSize.min, children: [
      if (widget.showHeader)
        Row(children: [
          if (widget.showNavigation && first) IconButton(icon: Icon(Icons.chevron_left, color: widget.iconColor), onPressed: () => setState(() => focused = DateTime(focused.year, focused.month - 1, 1))),
          Expanded(child: Text('${months[month.month - 1]} ${month.year}', textAlign: TextAlign.center, style: widget.titleStyle)),
          if (widget.showNavigation && first) IconButton(icon: Icon(Icons.chevron_right, color: widget.iconColor), onPressed: () => setState(() => focused = DateTime(focused.year, focused.month + 1, 1))),
        ]),
      Row(children: [
        if (widget.showWeekNumbers) const SizedBox(width: 28),
        for (final l in labels) Expanded(child: Center(child: Text(l, style: widget.dayOfWeekStyle))),
      ]),
      for (var w = 0; w < weeks; w++)
        Row(children: [
          if (widget.showWeekNumbers)
            SizedBox(width: 28, child: Center(child: Text('${_week(DateTime(month.year, month.month, 1 + startCell + w * 7 - offset + 3))}', style: widget.dayOfWeekStyle))),
          for (var i = 0; i < 7; i++)
            Expanded(child: Builder(builder: (context) {
              final day = DateTime(month.year, month.month, 1 + startCell + w * 7 + i - offset);
              final inMonth = day.month == month.month;
              if (!inMonth && !widget.showOutsideDays) return SizedBox(height: widget.rowHeight);
              final selected = _selected(day);
              // A range's ends are filled; the days between it on a lighter band.
              final edge = _same(day, start) || _same(day, end);
              final today = _same(day, DateTime.now());
              final booked = _booked(day);
              return GestureDetector(
                onTap: () => _tap(day),
                child: Container(
                  height: widget.rowHeight,
                  margin: const EdgeInsets.all(2),
                  // Classic: round marks and today in a lighter one; Modern: the Cell Radius.
                  decoration: BoxDecoration(
                    color: edge ? widget.color : (selected ? (widget.color ?? Colors.blue).withAlpha(64) : (today ? (widget.color ?? Colors.blue).withAlpha(widget.classic ? 115 : 51) : null)),
                    shape: widget.classic ? BoxShape.circle : BoxShape.rectangle,
                    borderRadius: widget.classic ? null : BorderRadius.circular(widget.cellRadius),
                  ),
                  child: Center(child: booked ? Text('${day.day}', style: widget.bookedDateStyle ?? (widget.dateStyle ?? const TextStyle()).copyWith(decoration: TextDecoration.lineThrough, color: Colors.grey)) : Text('${day.day}', style: edge ? widget.selectedDateStyle : (!inMonth ? (widget.inactiveDateStyle ?? widget.dateStyle?.copyWith(color: Colors.grey)) : (_same(day, DateTime.now()) ? (widget.todayDateStyle ?? widget.dateStyle) : widget.dateStyle)))),
                ),
              );
            })),
        ]),
    ]);
  }

  @override
  Widget build(BuildContext context) => Column(mainAxisSize: MainAxisSize.min, children: [
        for (var m = 0; m < widget.monthsShown; m++) _month(DateTime(focused.year, focused.month + m, 1), m == 0),
      ]);
}
/// The language names and flags of the language selector,
/// under its licence:
/*
 * Copyright (c) 2019 gomgom. https://www.gomgom.net
 *
 * Source code has been modified by FlutterFlow, Inc. and the below license 
 * applies only to this file. Adapted from "language_picker" pub.dev package.
 * 
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in
 * all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
 * THE SOFTWARE.
 */
const Map<String, Object> languageFlags = {
  "aa": "dj",
  "af": "za",
  "ak": "gh",
  "sq": "al",
  "am": "et",
  "ar": {
    "proposed_iso_3166": "aa",
    "flag":
        "https://upload.wikimedia.org/wikipedia/commons/thumb/2/2b/Flag_of_the_Arab_League.svg/400px-Flag_of_the_Arab_League.svg.png",
    "name": "Arab League"
  },
  "hy": "am",
  "ay": {
    "proposed_iso_3166": "wh",
    "flag":
        "https://upload.wikimedia.org/wikipedia/commons/thumb/b/b7/Banner_of_the_Qulla_Suyu.svg/1920px-Banner_of_the_Qulla_Suyu.svg.png",
    "name": "Wiphala"
  },
  "az": "az",
  "bm": "ml",
  "be": "by",
  "bn": "bd",
  "bi": "vu",
  "bs": "ba",
  "bg": "bg",
  "my": "mm",
  "ca": "ad",
  "zh": "cn",
  "hr": "hr",
  "cs": "cz",
  "da": "dk",
  "dv": "mv",
  "nl": "nl",
  "dz": "bt",
  "en": "gb",
  "et": "ee",
  "ee": {
    "proposed_iso_3166": "ew",
    "flag":
        "https://upload.wikimedia.org/wikipedia/commons/thumb/b/b8/Flag_of_the_Ewe_people.svg/2880px-Flag_of_the_Ewe_people.svg.png",
    "name": "Ewe"
  },
  "fj": "fj",
  "fil": "ph",
  "fi": "fi",
  "fr": "fr",
  "gaa": "gh",
  "ka": "ge",
  "kl": "gl",
  "de": "de",
  "el": "gr",
  "gu": "in",
  "ht": "ht",
  "he": "il",
  "hi": "in",
  "ho": "pg",
  "hu": "hu",
  "is": "is",
  "ig": "ng",
  "id": "id",
  "ga": "ie",
  "it": "it",
  "ja": "jp",
  "kr": "ne",
  "kk": "kz",
  "km": "kh",
  "kmb": "ao",
  "rw": "rw",
  "kg": "cg",
  "ko": "kr",
  "kj": "ao",
  "ku": "iq",
  "ky": "kg",
  "lo": "la",
  "la": "va",
  "lv": "lv",
  "ln": "cg",
  "lt": "lt",
  "lu": "cd",
  "lb": "lu",
  "mk": "mk",
  "mg": "mg",
  "ms": "my",
  "mt": "mt",
  "mi": "nz",
  "mh": "mh",
  "mn": "mn",
  "mos": "bf",
  "ne": "np",
  "nd": "zw",
  "nso": "za",
  "no": "no",
  "nb": "no",
  "nn": "no",
  "ny": "mw",
  "pap": "aw",
  "ps": "af",
  "fa": "ir",
  "pl": "pl",
  "pt": "pt",
  "pa": "in",
  "qu": "wh",
  "ro": "ro",
  "rm": "ch",
  "rn": "bi",
  "ru": "ru",
  "sg": "cf",
  "sr": "rs",
  "srr": "sn",
  "sn": "zw",
  "si": "lk",
  "sk": "sk",
  "sl": "si",
  "so": "so",
  "snk": "sn",
  "nr": "za",
  "st": "ls",
  "es": "es",
  "sw": {
    "proposed_iso_3166": "sw",
    "flag":
        "https://upload.wikimedia.org/wikipedia/commons/d/de/Flag_of_Swahili.gif",
    "name": "Swahili"
  },
  "ss": "sz",
  "sv": "se",
  "tl": "ph",
  "tg": "tj",
  "ta": "lk",
  "te": "in",
  "tet": "tl",
  "th": "th",
  "ti": "er",
  "tpi": "pg",
  "ts": "za",
  "tn": "bw",
  "tr": "tr",
  "tk": "tm",
  "uk": "ua",
  "umb": "ao",
  "ur": "pk",
  "uz": "uz",
  "ve": "za",
  "vi": "vn",
  "cy": "gb",
  "wo": "sn",
  "xh": "za",
  "yo": {
    "proposed_iso_3166": "yo",
    "flag":
        "https://upload.wikimedia.org/wikipedia/commons/0/04/Flag_of_the_Yoruba_people.svg",
    "name": "Yoruba"
  },
  "zu": "za",
  // Custom
  "zh_Hans": "cn",
  "zh_Hant": "cn",
  "fo": "fo",
  "bo": "bo",
  "to": "to",
};

/// The flag of a language, as the language selector shows it (a
/// language's country, whose flag emoji emoji_flag_converter makes, or a picture for a language without one); the
/// locale's own country when the table has none.
Widget? languageFlag(Locale locale, double size) {
  final info = languageFlags[locale.toString()] ?? languageFlags[locale.languageCode] ?? locale.countryCode?.toLowerCase();
  if (info is String && info.length == 2) {
    final region = info.toUpperCase();
    return Text(String.fromCharCodes(region.codeUnits.map((c) => c + 127397)), style: TextStyle(fontSize: size));
  }
  if (info is Map) return Image.network(info['flag'] as String, width: size, height: size * 20 / 24);
  return null;
}

const Map<String, String> languageNames = {
  "aa": "Afaraf",
  "af": "Afrikaans",
  "ak": "Akan",
  "am": "አማርኛ",
  "ar": "العربية",
  "as": "অসমীয়া",
  "ay": "aymar",
  "az": "azərbaycan",
  "ba": "башҡорт теле",
  "be": "беларуская мова",
  "bg": "български език",
  "bh": "भोजपुरी",
  "bi": "Bislama",
  "bm": "bamanankan",
  "bn": "বাংলা",
  "bo": "བོད་ཡིག",
  "br": "brezhoneg",
  "bs": "bosanski jezik",
  "ca": "català",
  "ce": "нохчийн мотт",
  "ch": "Chamoru",
  "cr": "ᓀᐦᐃᔭᐍᐏᐣ",
  "cs": "čeština",
  "cv": "чӑваш чӗлхи",
  "cy": "Cymraeg",
  "da": "dansk",
  "de": "Deutsch",
  "dv": "ދިވެހި",
  "dz": "རྫོང་ཁ",
  "ee": "Eʋegbe",
  "el": "ελληνικά",
  "en": "English",
  "eo": "Esperanto",
  "es": "Español",
  "et": "eesti",
  "eu": "euskara, euskera",
  "fa": "فارسی",
  "ff": "Fulfulde",
  "fi": "suomi",
  "fj": "vosa Vakaviti",
  "fo": "føroyskt",
  "fr": "français",
  "fy": "Frysk",
  "ga": "Gaeilge",
  "gd": "Gàidhlig",
  "gl": "galego",
  "gn": "Avañe'ẽ",
  "gu": "ગુજરાતી",
  "gv": "Gaelg, Gailck",
  "ha": "هَوُسَ",
  "he": "עברית",
  "hi": "हिन्दी, हिंदी",
  "ho": "Hiri Motu",
  "hr": "hrvatski jezik",
  "ht": "Kreyòl ayisyen",
  "hu": "magyar",
  "hy": "Հայերեն",
  "hz": "Otjiherero",
  "ia": "Interlingua",
  "id": "Bahasa Indonesia",
  "ie": "Interlingue",
  "ig": "Asụsụ Igbo",
  "ii": "ꆈꌠ꒿ Nuosuhxop",
  "ik": "Iñupiaq",
  "io": "Ido",
  "is": "Íslenska",
  "it": "Italiano",
  "iu": "ᐃᓄᒃᑎᑐᑦ",
  "ja": "日本語 (にほんご)",
  "jv": "ꦧꦱꦗꦮ",
  "ka": "ქართული",
  "kg": "Kikongo",
  "ki": "Gĩkũyũ",
  "kj": "Kuanyama",
  "kk": "қазақ тілі",
  "kl": "kalaallisut",
  "km": "ភាសាខ្មែរ",
  "kn": "ಕನ್ನಡ",
  "ko": "한국어",
  "kr": "Kanuri",
  "ks": "कश्मीरी",
  "ku": "Kurdî",
  "kv": "коми кыв",
  "ky": "Кыргызча",
  "la": "latine",
  "lb": "Lëtzebuergesch",
  "lg": "Luganda",
  "li": "Limburgs",
  "ln": "Lingála",
  "lo": "ພາສາລາວ",
  "lt": "lietuvių kalba",
  "lu": "Tshiluba",
  "lv": "latviešu valoda",
  "mg": "fiteny malagasy",
  "mh": "Kajin M̧ajeļ",
  "mi": "te reo Māori",
  "mk": "македонски јазик",
  "ml": "മലയാളം",
  "mn": "Монгол хэл",
  "mr": "मराठी",
  "ms": "bahasa Melayu",
  "mt": "Malti",
  "my": "ဗမာစာ",
  "na": "Dorerin Naoero",
  "nb": "Norsk bokmål",
  "nd": "Ndebele (Southern)",
  "ne": "नेपाली",
  "ng": "Owambo",
  "nl": "Nederlands",
  "nn": "Norsk nynorsk",
  "no": "Norsk",
  "nr": "Ndebele (Northern)",
  "nv": "Diné bizaad",
  "ny": "chiCheŵa",
  "oc": "occitan",
  "oj": "ᐊᓂᔑᓈᐯᒧᐎᓐ",
  "om": "Afaan Oromoo",
  "or": "ଓଡ଼ିଆ",
  "os": "ирон æвзаг",
  "pa": "ਪੰਜਾਬੀ",
  "pi": "पाऴि",
  "pl": "Polski",
  "ps": "پښتو",
  "pt": "Português",
  "qu": "Runa Simi, Kichwa",
  "rm": "rumantsch grischun",
  "rn": "Ikirundi",
  "ro": "Română",
  "ru": "Русский",
  "rw": "Ikinyarwanda",
  "sa": "संस्कृतम्",
  "sc": "sardu",
  "sd": "सिन्धी",
  "se": "Davvisámegiella",
  "sg": "yângâ tî sängö",
  "si": "සිංහල",
  "sk": "slovenský jazyk",
  "sl": "slovenščina",
  "sm": "gagana fa'a Samoa",
  "sn": "chiShona",
  "so": "Soomaaliga",
  "sq": "Shqip",
  "sr": "српски језик",
  "ss": "SiSwati",
  "st": "Sesotho",
  "su": "Basa Sunda",
  "sv": "svenska",
  "sw": "Kiswahili",
  "ta": "தமிழ்",
  "te": "తెలుగు",
  "tg": "тоҷикӣ",
  "th": "ไทย",
  "ti": "ትግርኛ",
  "tk": "Түркмен",
  "tl": "Tagalog",
  "tn": "Setswana",
  "to": "faka Tonga",
  "tr": "Türkçe",
  "ts": "Xitsonga",
  "tt": "татар теле",
  "tw": "Twi",
  "ty": "Reo Tahiti",
  "ug": "ئۇيغۇرچە",
  "uk": "Українська",
  "ur": "اردو",
  "uz": "Oʻzbek",
  "ve": "Tshivenḓa",
  "vi": "Tiếng Việt",
  "vo": "Volapük",
  "wa": "walon",
  "wo": "Wollof",
  "xh": "Xhosa",
  "yi": "ייִדיש",
  "yo": "Yorùbá",
  "za": "Saɯ cueŋƅ",
  "zh_Hans": "中文 (简体)",
  "zh_Hant": "中文 (繁體)",
  "zu": "Zulu",
};

/// A language's name as the language selector shows it (« français »), its
/// code when the list has none.
String languageName(Locale locale) => languageNames[locale.toString()] ?? languageNames[locale.languageCode] ?? locale.toString();

/// Google Map (right/googlemap): google_maps_flutter with the panel's settings; the map styles
/// are the original's (Silver, Retro, Dark, Night, Aubergine).
/// The controllers of the maps the Google Map action moves, by widget id.
final Map<String, gm.GoogleMapController> googleMapControllers = {};

/// Google Map action: the map's camera moves to the place (the original's animateCamera(CameraUpdate.newLatLng…)).
Future<void> moveGoogleMap(String id, LatLng location, {double? zoom}) async {
  final target = gm.LatLng(location.latitude, location.longitude);
  await googleMapControllers[id]?.animateCamera(zoom == null ? gm.CameraUpdate.newLatLng(target) : gm.CameraUpdate.newLatLngZoom(target, zoom));
}

class FullGoogleMap extends StatefulWidget {
  const FullGoogleMap({super.key, required this.lat, required this.lng, this.zoom = 14.0, this.mapType = gm.MapType.normal, this.style, this.width, this.height, this.interactive = true, this.zooming = true, this.zoomButtons = true, this.gesturePreference = false, this.myLocation = false, this.compass = false, this.toolbar = false, this.traffic = false, this.markers = const <LatLng>[], this.markerHue = gm.BitmapDescriptor.hueViolet, this.markerImage, this.centerOnMarkerTap = true, this.onCameraIdle, this.onMarkerTap, this.mapId});
  /// Set when the Google Map action moves this map: its controller is kept under this id.
  final String? mapId;
  final double lat;
  final double lng;
  final double zoom;
  final gm.MapType mapType;
  final String? style;
  final double? width;
  final double? height;
  final bool interactive;
  final bool zooming;
  final bool zoomButtons;
  final bool gesturePreference;
  final bool myLocation;
  final bool compass;
  final bool toolbar;
  final bool traffic;
  final List<LatLng> markers;
  final double markerHue;
  /// Marker Icon "Asset": the markers' picture (an asset of the app); the hue's default marker until it is loaded.
  final String? markerImage;
  final bool centerOnMarkerTap;
  final VoidCallback? onCameraIdle;
  /// On Marker Tap (an import's): the tapped marker's position.
  final Future<void> Function(LatLng)? onMarkerTap;

  @override
  State<FullGoogleMap> createState() => _FullGoogleMapState();
}

class _FullGoogleMapState extends State<FullGoogleMap> {
  gm.GoogleMapController? _controller;
  gm.BitmapDescriptor? _markerImage;

  @override
  void initState() {
    super.initState();
    _loadMarkerImage();
  }

  @override
  void didUpdateWidget(FullGoogleMap oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.markerImage != widget.markerImage) _loadMarkerImage();
  }

  void _loadMarkerImage() {
    final image = widget.markerImage;
    _markerImage = null;
    if (image == null) return;
    gm.BitmapDescriptor.asset(const ImageConfiguration(size: Size.square(48)), image).then((icon) {
      if (mounted && widget.markerImage == image) setState(() => _markerImage = icon);
    });
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: gm.GoogleMap(
          onMapCreated: (controller) { _controller = controller; if (widget.mapId != null) googleMapControllers[widget.mapId!] = controller; },
          initialCameraPosition: gm.CameraPosition(target: gm.LatLng(widget.lat, widget.lng), zoom: widget.zoom),
          mapType: widget.mapType,
          style: widget.style == null ? null : kFFMapStyles[widget.style],
          markers: {
            for (var i = 0; i < widget.markers.length; i++)
              gm.Marker(
                markerId: gm.MarkerId('marker_$i'),
                position: gm.LatLng(widget.markers[i].latitude, widget.markers[i].longitude),
                icon: _markerImage ?? gm.BitmapDescriptor.defaultMarkerWithHue(widget.markerHue),
                onTap: () {
                  if (widget.centerOnMarkerTap) _controller?.animateCamera(gm.CameraUpdate.newLatLng(gm.LatLng(widget.markers[i].latitude, widget.markers[i].longitude)));
                  widget.onMarkerTap?.call(widget.markers[i]);
                },
              ),
          },
          scrollGesturesEnabled: widget.interactive,
          rotateGesturesEnabled: widget.interactive,
          tiltGesturesEnabled: widget.interactive,
          zoomGesturesEnabled: widget.interactive && widget.zooming,
          zoomControlsEnabled: widget.zoomButtons,
          myLocationEnabled: widget.myLocation,
          myLocationButtonEnabled: widget.myLocation,
          compassEnabled: widget.compass,
          mapToolbarEnabled: widget.toolbar,
          trafficEnabled: widget.traffic,
          onCameraIdle: widget.onCameraIdle,
          gestureRecognizers: widget.gesturePreference
              ? <Factory<OneSequenceGestureRecognizer>>{Factory<OneSequenceGestureRecognizer>(() => EagerGestureRecognizer())}
              : const <Factory<OneSequenceGestureRecognizer>>{},
        ),
      );
}

const Map<String, String> kFFMapStyles = {
  'Silver': r'''[{"elementType":"geometry","stylers":[{"color":"#f5f5f5"}]},{"elementType":"labels.icon","stylers":[{"visibility":"off"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#616161"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#f5f5f5"}]},{"featureType":"administrative.land_parcel","elementType":"labels.text.fill","stylers":[{"color":"#bdbdbd"}]},{"featureType":"poi","elementType":"geometry","stylers":[{"color":"#eeeeee"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"featureType":"poi.park","elementType":"geometry","stylers":[{"color":"#e5e5e5"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#9e9e9e"}]},{"featureType":"road","elementType":"geometry","stylers":[{"color":"#ffffff"}]},{"featureType":"road.arterial","elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#dadada"}]},{"featureType":"road.highway","elementType":"labels.text.fill","stylers":[{"color":"#616161"}]},{"featureType":"road.local","elementType":"labels.text.fill","stylers":[{"color":"#9e9e9e"}]},{"featureType":"transit.line","elementType":"geometry","stylers":[{"color":"#e5e5e5"}]},{"featureType":"transit.station","elementType":"geometry","stylers":[{"color":"#eeeeee"}]},{"featureType":"water","elementType":"geometry","stylers":[{"color":"#c9c9c9"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#9e9e9e"}]}]''',
  'Retro': r'''[{"elementType":"geometry","stylers":[{"color":"#ebe3cd"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#523735"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#f5f1e6"}]},{"featureType":"administrative","elementType":"geometry.stroke","stylers":[{"color":"#c9b2a6"}]},{"featureType":"administrative.land_parcel","elementType":"geometry.stroke","stylers":[{"color":"#dcd2be"}]},{"featureType":"administrative.land_parcel","elementType":"labels.text.fill","stylers":[{"color":"#ae9e90"}]},{"featureType":"landscape.natural","elementType":"geometry","stylers":[{"color":"#dfd2ae"}]},{"featureType":"poi","elementType":"geometry","stylers":[{"color":"#dfd2ae"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#93817c"}]},{"featureType":"poi.park","elementType":"geometry.fill","stylers":[{"color":"#a5b076"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#447530"}]},{"featureType":"road","elementType":"geometry","stylers":[{"color":"#f5f1e6"}]},{"featureType":"road.arterial","elementType":"geometry","stylers":[{"color":"#fdfcf8"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#f8c967"}]},{"featureType":"road.highway","elementType":"geometry.stroke","stylers":[{"color":"#e9bc62"}]},{"featureType":"road.highway.controlled_access","elementType":"geometry","stylers":[{"color":"#e98d58"}]},{"featureType":"road.highway.controlled_access","elementType":"geometry.stroke","stylers":[{"color":"#db8555"}]},{"featureType":"road.local","elementType":"labels.text.fill","stylers":[{"color":"#806b63"}]},{"featureType":"transit.line","elementType":"geometry","stylers":[{"color":"#dfd2ae"}]},{"featureType":"transit.line","elementType":"labels.text.fill","stylers":[{"color":"#8f7d77"}]},{"featureType":"transit.line","elementType":"labels.text.stroke","stylers":[{"color":"#ebe3cd"}]},{"featureType":"transit.station","elementType":"geometry","stylers":[{"color":"#dfd2ae"}]},{"featureType":"water","elementType":"geometry.fill","stylers":[{"color":"#b9d3c2"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#92998d"}]}]''',
  'Night': r'''[{"elementType":"geometry","stylers":[{"color":"#242f3e"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#746855"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#242f3e"}]},{"featureType":"administrative.locality","elementType":"labels.text.fill","stylers":[{"color":"#d59563"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#d59563"}]},{"featureType":"poi.park","elementType":"geometry","stylers":[{"color":"#263c3f"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#6b9a76"}]},{"featureType":"road","elementType":"geometry","stylers":[{"color":"#38414e"}]},{"featureType":"road","elementType":"geometry.stroke","stylers":[{"color":"#212a37"}]},{"featureType":"road","elementType":"labels.text.fill","stylers":[{"color":"#9ca5b3"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#746855"}]},{"featureType":"road.highway","elementType":"geometry.stroke","stylers":[{"color":"#1f2835"}]},{"featureType":"road.highway","elementType":"labels.text.fill","stylers":[{"color":"#f3d19c"}]},{"featureType":"transit","elementType":"geometry","stylers":[{"color":"#2f3948"}]},{"featureType":"transit.station","elementType":"labels.text.fill","stylers":[{"color":"#d59563"}]},{"featureType":"water","elementType":"geometry","stylers":[{"color":"#17263c"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#515c6d"}]},{"featureType":"water","elementType":"labels.text.stroke","stylers":[{"color":"#17263c"}]}]''',
  'Dark': r'''[{"elementType":"geometry","stylers":[{"color":"#212121"}]},{"elementType":"labels.icon","stylers":[{"visibility":"off"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#212121"}]},{"featureType":"administrative","elementType":"geometry","stylers":[{"color":"#757575"}]},{"featureType":"administrative.country","elementType":"labels.text.fill","stylers":[{"color":"#9e9e9e"}]},{"featureType":"administrative.land_parcel","stylers":[{"visibility":"off"}]},{"featureType":"administrative.locality","elementType":"labels.text.fill","stylers":[{"color":"#bdbdbd"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"featureType":"poi.park","elementType":"geometry","stylers":[{"color":"#181818"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#616161"}]},{"featureType":"poi.park","elementType":"labels.text.stroke","stylers":[{"color":"#1b1b1b"}]},{"featureType":"road","elementType":"geometry.fill","stylers":[{"color":"#2c2c2c"}]},{"featureType":"road","elementType":"labels.text.fill","stylers":[{"color":"#8a8a8a"}]},{"featureType":"road.arterial","elementType":"geometry","stylers":[{"color":"#373737"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#3c3c3c"}]},{"featureType":"road.highway.controlled_access","elementType":"geometry","stylers":[{"color":"#4e4e4e"}]},{"featureType":"road.local","elementType":"labels.text.fill","stylers":[{"color":"#616161"}]},{"featureType":"transit","elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"featureType":"water","elementType":"geometry","stylers":[{"color":"#000000"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#3d3d3d"}]}]''',
  'Aubergine': r'''[{"elementType":"geometry","stylers":[{"color":"#1d2c4d"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#8ec3b9"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#1a3646"}]},{"featureType":"administrative.country","elementType":"geometry.stroke","stylers":[{"color":"#4b6878"}]},{"featureType":"administrative.land_parcel","elementType":"labels.text.fill","stylers":[{"color":"#64779e"}]},{"featureType":"administrative.province","elementType":"geometry.stroke","stylers":[{"color":"#4b6878"}]},{"featureType":"landscape.man_made","elementType":"geometry.stroke","stylers":[{"color":"#334e87"}]},{"featureType":"landscape.natural","elementType":"geometry","stylers":[{"color":"#023e58"}]},{"featureType":"poi","elementType":"geometry","stylers":[{"color":"#283d6a"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#6f9ba5"}]},{"featureType":"poi","elementType":"labels.text.stroke","stylers":[{"color":"#1d2c4d"}]},{"featureType":"poi.park","elementType":"geometry.fill","stylers":[{"color":"#023e58"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#3C7680"}]},{"featureType":"road","elementType":"geometry","stylers":[{"color":"#304a7d"}]},{"featureType":"road","elementType":"labels.text.fill","stylers":[{"color":"#98a5be"}]},{"featureType":"road","elementType":"labels.text.stroke","stylers":[{"color":"#1d2c4d"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#2c6675"}]},{"featureType":"road.highway","elementType":"geometry.stroke","stylers":[{"color":"#255763"}]},{"featureType":"road.highway","elementType":"labels.text.fill","stylers":[{"color":"#b0d5ce"}]},{"featureType":"road.highway","elementType":"labels.text.stroke","stylers":[{"color":"#023e58"}]},{"featureType":"transit","elementType":"labels.text.fill","stylers":[{"color":"#98a5be"}]},{"featureType":"transit","elementType":"labels.text.stroke","stylers":[{"color":"#1d2c4d"}]},{"featureType":"transit.line","elementType":"geometry.fill","stylers":[{"color":"#283d6a"}]},{"featureType":"transit.station","elementType":"geometry","stylers":[{"color":"#3a4762"}]},{"featureType":"water","elementType":"geometry","stylers":[{"color":"#0e1626"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#4e6d70"}]}]'''
};

/// A place chosen with a Place Picker: its point, name and address.
class Place {
  const Place({this.latLng = const LatLng(0.0, 0.0), this.name = '', this.address = '', this.city = '', this.state = '', this.country = '', this.zipCode = ''});
  final LatLng latLng;
  final String name;
  final String address;
  final String city;
  final String state;
  final String country;
  final String zipCode;

  @override
  String toString() => name;
}

/// Place Picker (right/placepicker): its button searches Google's Places API (New) with the project's Google Maps
/// API key of the platform; the place chosen is given to onSelect and its name becomes the button's text.
class FullPlacePicker extends StatefulWidget {
  const FullPlacePicker({super.key, required this.iOSGoogleMapsApiKey, required this.androidGoogleMapsApiKey, required this.webGoogleMapsApiKey, required this.onSelect, required this.defaultText, this.icon, required this.buttonOptions});
  final String iOSGoogleMapsApiKey;
  final String androidGoogleMapsApiKey;
  final String webGoogleMapsApiKey;
  final Future Function(Place place) onSelect;
  final String defaultText;
  final Widget? icon;
  final FullButtonOptions buttonOptions;

  @override
  State<FullPlacePicker> createState() => _FullPlacePickerState();
}

class _FullPlacePickerState extends State<FullPlacePicker> {
  String? _selected;

  String get _apiKey {
    if (kIsWeb) return widget.webGoogleMapsApiKey;
    switch (defaultTargetPlatform) {
      case TargetPlatform.iOS:
        return widget.iOSGoogleMapsApiKey;
      case TargetPlatform.android:
        return widget.androidGoogleMapsApiKey;
      default:
        return widget.webGoogleMapsApiKey;
    }
  }

  Future _pick() async {
    final key = _apiKey.trim();
    if (key.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Place Picker: this platform has no Google Maps API key (Settings › Google Maps).')));
      return;
    }
    final place = await showModalBottomSheet<Place>(context: context, isScrollControlled: true, builder: (context) => _PlaceSearch(apiKey: key));
    if (place == null || !mounted) return;
    setState(() => _selected = place.name);
    await widget.onSelect(place);
  }

  @override
  Widget build(BuildContext context) => _PlacePickerButton(onPressed: _pick, text: _selected ?? widget.defaultText, icon: widget.icon, options: widget.buttonOptions);
}

class _PlaceSearch extends StatefulWidget {
  const _PlaceSearch({required this.apiKey});
  final String apiKey;

  @override
  State<_PlaceSearch> createState() => _PlaceSearchState();
}

class _PlaceSearchState extends State<_PlaceSearch> {
  List<Map> _suggestions = const [];
  String? _error;
  Timer? _debounce;
  int _request = 0;

  @override
  void dispose() {
    _debounce?.cancel();
    super.dispose();
  }

  void _search(String input) {
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 300), () => _autocomplete(input.trim()));
  }

  Future<void> _autocomplete(String input) async {
    final request = ++_request;
    if (input.isEmpty) {
      setState(() => _suggestions = const []);
      return;
    }
    try {
      final response = await http.post(Uri.https('places.googleapis.com', '/v1/places:autocomplete'),
          headers: {'Content-Type': 'application/json', 'X-Goog-Api-Key': widget.apiKey}, body: jsonEncode({'input': input}));
      final body = jsonDecode(response.body);
      if (!mounted || request != _request) return;
      if (response.statusCode != 200) {
        setState(() => _error = placesError(body, response.statusCode));
        return;
      }
      final suggestions = (body is Map ? body['suggestions'] as List? ?? const [] : const []).map((s) => s is Map ? s['placePrediction'] : null).whereType<Map>().toList();
      setState(() {
        _suggestions = suggestions;
        _error = null;
      });
    } catch (error) {
      if (mounted && request == _request) setState(() => _error = 'Google Places search failed: $error');
    }
  }

  Future<void> _choose(Map prediction) async {
    try {
      final response = await http.get(Uri.https('places.googleapis.com', '/v1/places/${prediction['placeId']}'),
          headers: {'X-Goog-Api-Key': widget.apiKey, 'X-Goog-FieldMask': 'displayName,formattedAddress,location,addressComponents'});
      final body = jsonDecode(response.body);
      if (!mounted) return;
      if (response.statusCode != 200 || body is! Map) {
        setState(() => _error = placesError(body, response.statusCode));
        return;
      }
      Navigator.of(context).pop(placeOf(body));
    } catch (error) {
      if (mounted) setState(() => _error = 'Google Places details failed: $error');
    }
  }

  @override
  Widget build(BuildContext context) => Padding(
        padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
        child: SizedBox(
          height: MediaQuery.sizeOf(context).height * 0.6,
          child: Column(children: [
            Padding(
              padding: const EdgeInsets.all(16),
              child: TextField(autofocus: true, onChanged: _search, decoration: const InputDecoration(hintText: 'Search places', prefixIcon: Icon(Icons.search))),
            ),
            if (_error != null)
              Padding(padding: const EdgeInsets.symmetric(horizontal: 16), child: Text(_error!, style: TextStyle(color: Theme.of(context).colorScheme.error))),
            Expanded(
              child: ListView(children: [
                for (final p in _suggestions)
                  ListTile(
                    leading: const Icon(Icons.place),
                    title: Text('${(p['structuredFormat'] as Map?)?['mainText']?['text'] ?? (p['text'] as Map?)?['text'] ?? ''}'),
                    subtitle: Text('${(p['structuredFormat'] as Map?)?['secondaryText']?['text'] ?? ''}'),
                    onTap: () => _choose(p),
                  ),
              ]),
            ),
          ]),
        ),
      );
}

/// Google Places' error message, with its HTTP status.
String placesError(dynamic body, int status) {
  final error = body is Map ? body['error'] : null;
  final message = error is Map ? error['message'] : null;
  return 'Google Places returned HTTP $status${message == null ? '' : ': $message'}';
}

/// An Place from a Place of Google's Places API (New).
Place placeOf(Map place) {
  String part(String type) {
    for (final c in place['addressComponents'] as List? ?? const []) {
      if (c is Map && (c['types'] as List? ?? const []).contains(type)) return '${c['longText'] ?? ''}';
    }
    return '';
  }
  final location = place['location'] is Map ? place['location'] as Map : const {};
  final lat = location['latitude'];
  final lng = location['longitude'];
  return Place(
    latLng: LatLng(lat is num ? lat.toDouble() : 0.0, lng is num ? lng.toDouble() : 0.0),
    name: '${(place['displayName'] as Map?)?['text'] ?? ''}',
    address: '${place['formattedAddress'] ?? ''}',
    city: part('locality'),
    state: part('administrative_area_level_1'),
    country: part('country'),
    zipCode: part('postal_code'),
  );
}
class FullButtonOptions {
  const FullButtonOptions({this.width, this.height, this.padding, this.color, this.textStyle, this.elevation, this.borderSide, this.borderRadius, this.iconColor, this.iconPadding, this.iconAlignment, this.disabledColor, this.disabledTextColor, this.hoverColor, this.hoverTextColor, this.hoverBorderSide, this.hoverElevation, this.maxLines, this.textAlign, this.textOverflow});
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

class _PlacePickerButton extends StatefulWidget {
  const _PlacePickerButton({required this.text, required this.onPressed, this.icon, required this.options});
  final String text;
  final Future Function()? onPressed;
  final Widget? icon;
  final FullButtonOptions options;
  final bool showLoadingIndicator = true;

  @override
  State<_PlacePickerButton> createState() => _PlacePickerButtonState();
}

class _PlacePickerButtonState extends State<_PlacePickerButton> {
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

