import 'dart:async';
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
export 'dart:ui' show ImageFilter;
export '/auth/auth_stub.dart';
import 'app_theme.dart';
import 'dart:io' show Platform;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/scheduler.dart' show SchedulerBinding;
import 'package:google_mobile_ads/google_mobile_ads.dart';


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

/// A chat's look (ChatPage, GenUI Chat): sample bubbles and the message input. A chat service isn't
/// exported: a message sent here only joins the bubbles on this device.
class FullChat extends StatefulWidget {
  const FullChat({super.key, this.ai = false, required this.hintText, this.bubbleColor, this.height});
  /// A GenUI Chat (its "✦ AI assistant" header), else a ChatPage.
  final bool ai;
  /// Input hint: the message input's hint.
  final String hintText;
  /// Bubble Color: the user's bubbles and the send button.
  final Color? bubbleColor;
  final double? height;

  @override
  State<FullChat> createState() => _FullChatState();
}

class _FullChatState extends State<FullChat> {
  final controller = TextEditingController();
  /// (sent by this user, text).
  final List<(bool, String)> messages = [(false, 'Hi! How can I help?'), (true, 'Show me something nice.')];

  @override
  void dispose() {
    controller.dispose();
    super.dispose();
  }

  void send() {
    final text = controller.text.trim();
    if (text.isEmpty) return;
    setState(() {
      messages.add((true, text));
      controller.clear();
    });
  }

  @override
  Widget build(BuildContext context) {
    final theme = AppThemeNames.of(context);
    final bubble = widget.bubbleColor ?? Colors.transparent;
    return Container(
      height: widget.height,
      decoration: BoxDecoration(color: theme.primaryBackground, borderRadius: BorderRadius.circular(12)),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        if (widget.ai)
          Padding(
            padding: const EdgeInsets.fromLTRB(14, 14, 14, 0),
            child: SizedBox(height: 16, child: Text('✦ AI assistant', style: TextStyle(color: theme.primary, fontSize: 14, fontWeight: FontWeight.bold))),
          ),
        Expanded(
          child: LayoutBuilder(
            builder: (context, box) => ListView(
              padding: const EdgeInsets.fromLTRB(12, 14, 12, 0),
              children: [
                for (final (mine, text) in messages)
                  Padding(
                    padding: const EdgeInsets.only(bottom: 10),
                    child: Align(
                      alignment: mine ? Alignment.centerRight : Alignment.centerLeft,
                      child: Container(
                        constraints: BoxConstraints(maxWidth: box.maxWidth * 0.62 + 24),
                        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                        decoration: BoxDecoration(color: mine ? bubble : theme.secondaryBackground, borderRadius: BorderRadius.circular(14)),
                        child: Text(text, style: TextStyle(color: mine ? Colors.white : theme.primaryText, fontSize: 14)),
                      ),
                    ),
                  ),
              ],
            ),
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(10, 0, 10, 10),
          child: Container(
            height: 44,
            decoration: BoxDecoration(color: theme.secondaryBackground, borderRadius: BorderRadius.circular(22)),
            child: Row(children: [
              const SizedBox(width: 16),
              Expanded(
                child: TextField(
                  controller: controller,
                  onSubmitted: (_) => send(),
                  style: TextStyle(color: theme.primaryText, fontSize: 14),
                  decoration: InputDecoration.collapsed(hintText: widget.hintText, hintStyle: TextStyle(color: theme.secondaryText, fontSize: 14)),
                ),
              ),
              InkWell(
                onTap: send,
                customBorder: const CircleBorder(),
                child: Container(
                  width: 32,
                  height: 32,
                  decoration: BoxDecoration(color: bubble, shape: BoxShape.circle),
                  child: const Icon(Icons.send, color: Colors.white, size: 16),
                ),
              ),
              const SizedBox(width: 6),
            ]),
          ),
        ),
      ]),
    );
  }
}

/// GenUI Chat's look: the header, the welcome message, the starter prompts, the conversation and the input. Its
/// agent (Firebase AI Logic) isn't exported: a message sent joins the conversation, the Thinking Message answers.
class FullGenUIChat extends StatefulWidget {
  const FullGenUIChat({
    super.key,
    this.height,
    this.model = 'gemini-3-flash-preview',
    this.systemPrompt = '',
    this.thinkingMessage = 'Thinking...',
    this.buildingMessage = 'Putting it together...',
    this.backgroundColor = const Color(0xFFF5F5F5),
    this.borderRadius = 12,
    this.padding = const EdgeInsets.all(16),
    this.maxMessageWidth,
    this.messageSpacing = 8,
    this.userBubbleColor,
    this.userTextColor,
    this.userBubbleRadius = 16,
    this.aiBubbleColor,
    this.aiTextColor,
    this.aiBubbleRadius = 16,
    this.sendIconColor,
    this.sendButtonColor,
    this.inputColor = Colors.white,
    this.inputRadius = 24,
    this.inputPadding = EdgeInsets.zero,
    this.placeholderText = 'Type a message...',
    this.showWelcome = true,
    this.welcomeTitle = 'Start a conversation',
    this.welcomeSubtitle = 'Type a message below to begin.',
    this.showWelcomeIcon = true,
    this.welcomeIcon = Icons.chat_bubble_outline,
    this.welcomeIconColor,
    this.starterPrompts = const [],
    this.suggestFollowUps = false,
    this.showHeader = true,
    this.headerTitle = 'Chat Assistant',
    this.headerColor,
    this.headerTextColor,
    this.showHeaderIcon = true,
    this.headerIcon = Icons.smart_toy,
    this.showAvatars = true,
    this.avatarSize = 32,
    this.userAvatar = '',
    this.aiAvatar = '',
    this.autoScroll = true,
    this.scrollDuration = 300,
  });

  /// The chat's height; 400 while unset.
  final double? height;
  /// AI Model, Custom System Prompt, Building Message, Suggest Follow-ups: the agent's, online.
  final String model;
  final String systemPrompt;
  final String thinkingMessage;
  final String buildingMessage;
  final Color? backgroundColor;
  final double borderRadius;
  final EdgeInsetsGeometry padding;
  final double? maxMessageWidth;
  final double messageSpacing;
  final Color? userBubbleColor;
  final Color? userTextColor;
  final double userBubbleRadius;
  final Color? aiBubbleColor;
  final Color? aiTextColor;
  final double aiBubbleRadius;
  final Color? sendIconColor;
  final Color? sendButtonColor;
  final Color? inputColor;
  final double inputRadius;
  final EdgeInsetsGeometry inputPadding;
  final String placeholderText;
  final bool showWelcome;
  final String welcomeTitle;
  final String welcomeSubtitle;
  final bool showWelcomeIcon;
  final IconData welcomeIcon;
  final Color? welcomeIconColor;
  final List<String> starterPrompts;
  final bool suggestFollowUps;
  final bool showHeader;
  final String headerTitle;
  final Color? headerColor;
  final Color? headerTextColor;
  final bool showHeaderIcon;
  final IconData headerIcon;
  final bool showAvatars;
  final double avatarSize;
  final String userAvatar;
  final String aiAvatar;
  final bool autoScroll;
  final double scrollDuration;

  @override
  State<FullGenUIChat> createState() => _FullGenUIChatState();
}

class _FullGenUIChatState extends State<FullGenUIChat> {
  static const accent = Color(0xFF3C88ED);
  final controller = TextEditingController();
  final scroll = ScrollController();
  /// (sent by this user, text).
  final List<(bool, String)> messages = [];

  @override
  void dispose() {
    controller.dispose();
    scroll.dispose();
    super.dispose();
  }

  void send(String text) {
    text = text.trim();
    if (text.isEmpty) return;
    setState(() {
      messages.add((true, text));
      // The agent isn't exported: its Thinking Message answers.
      messages.add((false, widget.thinkingMessage));
      controller.clear();
    });
    if (widget.autoScroll) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!scroll.hasClients) return;
        scroll.animateTo(scroll.position.maxScrollExtent, duration: Duration(milliseconds: widget.scrollDuration.round()), curve: Curves.easeOut);
      });
    }
  }

  Widget avatar(bool mine) {
    final path = mine ? widget.userAvatar : widget.aiAvatar;
    final image = path.isEmpty ? null : (path.startsWith('http') ? NetworkImage(path) : AssetImage(path)) as ImageProvider;
    return CircleAvatar(
      radius: widget.avatarSize / 2,
      backgroundColor: mine ? accent : const Color(0xFF9E9E9E),
      backgroundImage: image,
      child: image == null ? Icon(mine ? Icons.person : Icons.smart_toy, size: widget.avatarSize * 0.6, color: Colors.white) : null,
    );
  }

  Widget bubble(BuildContext context, bool mine, String text) {
    final maxWidth = widget.maxMessageWidth ?? MediaQuery.sizeOf(context).width * 0.75;
    final body = Flexible(
      child: Container(
        constraints: BoxConstraints(maxWidth: maxWidth),
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
        decoration: BoxDecoration(
          color: mine ? (widget.userBubbleColor ?? accent) : (widget.aiBubbleColor ?? Colors.white),
          borderRadius: BorderRadius.circular(mine ? widget.userBubbleRadius : widget.aiBubbleRadius),
        ),
        child: Text(text, style: TextStyle(color: mine ? (widget.userTextColor ?? Colors.white) : (widget.aiTextColor ?? Colors.black87), fontSize: 14)),
      ),
    );
    return Row(
      mainAxisAlignment: mine ? MainAxisAlignment.end : MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        if (widget.showAvatars && !mine) ...[avatar(false), const SizedBox(width: 8)],
        body,
        if (widget.showAvatars && mine) ...[const SizedBox(width: 8), avatar(true)],
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final headerInk = widget.headerTextColor ?? accent;
    return Container(
      height: widget.height ?? 400,
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(color: widget.backgroundColor, borderRadius: BorderRadius.circular(widget.borderRadius)),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        if (widget.showHeader)
          Container(
            height: 56,
            color: widget.headerColor ?? const Color(0xFFDFE9F4),
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Row(children: [
              if (widget.showHeaderIcon) ...[Icon(widget.headerIcon, size: 24, color: headerInk), const SizedBox(width: 8)],
              Flexible(child: Text(widget.headerTitle, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: headerInk, fontSize: 16, fontWeight: FontWeight.w600))),
            ]),
          ),
        Expanded(
          child: messages.isNotEmpty
              ? ListView.separated(
                  controller: scroll,
                  padding: widget.padding,
                  itemCount: messages.length,
                  separatorBuilder: (_, __) => SizedBox(height: widget.messageSpacing),
                  itemBuilder: (context, i) => bubble(context, messages[i].$1, messages[i].$2),
                )
              : !widget.showWelcome
                  ? const SizedBox.shrink()
                  : Center(
                      child: SingleChildScrollView(
                        padding: widget.padding,
                        child: Column(mainAxisSize: MainAxisSize.min, children: [
                          if (widget.showWelcomeIcon) ...[Icon(widget.welcomeIcon, size: 64, color: widget.welcomeIconColor ?? accent), const SizedBox(height: 16)],
                          Text(widget.welcomeTitle, textAlign: TextAlign.center, style: const TextStyle(color: Color(0xFF1E1E1E), fontSize: 20, fontWeight: FontWeight.bold)),
                          const SizedBox(height: 8),
                          Text(widget.welcomeSubtitle, textAlign: TextAlign.center, style: const TextStyle(color: Color(0xFF616161), fontSize: 14)),
                        ]),
                      ),
                    ),
        ),
        if (messages.isEmpty && widget.starterPrompts.isNotEmpty)
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 0, 12, 8),
            child: Wrap(spacing: 8, runSpacing: 8, children: [
              for (final prompt in widget.starterPrompts) ActionChip(label: Text(prompt), onPressed: () => send(prompt)),
            ]),
          ),
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 12, 12),
          child: Container(
            height: 50,
            padding: widget.inputPadding,
            decoration: BoxDecoration(color: widget.inputColor, borderRadius: BorderRadius.circular(widget.inputRadius)),
            child: Row(children: [
              const SizedBox(width: 16),
              Expanded(
                child: TextField(
                  controller: controller,
                  onSubmitted: send,
                  style: const TextStyle(fontSize: 16),
                  decoration: InputDecoration.collapsed(hintText: widget.placeholderText, hintStyle: const TextStyle(color: Color(0xFF757575), fontSize: 16)),
                ),
              ),
              InkWell(
                onTap: () => send(controller.text),
                customBorder: const CircleBorder(),
                child: Container(
                  width: 32,
                  height: 32,
                  decoration: BoxDecoration(color: widget.sendButtonColor ?? const Color(0xFF1F1F1F), shape: BoxShape.circle),
                  child: Icon(Icons.arrow_upward, size: 18, color: widget.sendIconColor ?? Colors.white),
                ),
              ),
              const SizedBox(width: 8),
            ]),
          ),
        ),
      ]),
    );
  }
}

/// MuxBroadcast's look: the camera's place, its start, flip camera and stop buttons, « Live » and the time on
/// air. Mux's live streaming isn't exported: nothing is sent anywhere.
class FullMuxBroadcast extends StatefulWidget {
  const FullMuxBroadcast({
    super.key,
    this.height,
    this.borderRadius = 0,
    this.latency = 'standard',
    this.audioChannel = 'stereo',
    this.startWidth = 160,
    this.startHeight = 50,
    required this.startColor,
    this.startElevation = 0,
    this.startBorderColor = Colors.transparent,
    this.startBorderWidth = 1,
    this.startRadius = 40,
    this.startText = 'Start Stream',
    this.startTextStyle,
    this.startIcon = Icons.play_arrow_rounded,
    this.startIconSize = 24,
    this.startIconColor = Colors.white,
    this.stopIcon = Icons.stop_rounded,
    this.stopIconSize = 30,
    this.stopIconColor = Colors.white,
    this.stopColor = const Color(0xFFE15334),
    this.flipIcon = Icons.flip_camera_android,
    this.flipIconSize = 24,
    this.flipIconColor = Colors.white,
    this.flipColor = Colors.black54,
    this.liveTextStyle,
    this.liveColor = Colors.black54,
    this.liveDotColor = const Color(0xFFE15334),
    this.durationTextStyle,
    this.durationColor = Colors.black54,
  });

  /// The broadcast's height; unset, the camera's place is 9:16 under the top.
  final double? height;
  final double borderRadius;
  /// Broadcast Latency ('standard', 'reduced', 'low') and Broadcast Audio Channel ('mono', 'stereo'): Mux's, online.
  final String latency;
  final String audioChannel;
  final double? startWidth;
  final double? startHeight;
  final Color startColor;
  final double startElevation;
  final Color startBorderColor;
  final double startBorderWidth;
  final double startRadius;
  final String startText;
  final TextStyle? startTextStyle;
  final IconData? startIcon;
  final double startIconSize;
  final Color startIconColor;
  final IconData? stopIcon;
  final double stopIconSize;
  final Color stopIconColor;
  final Color stopColor;
  final IconData? flipIcon;
  final double flipIconSize;
  final Color flipIconColor;
  final Color flipColor;
  final TextStyle? liveTextStyle;
  final Color liveColor;
  final Color liveDotColor;
  final TextStyle? durationTextStyle;
  final Color durationColor;

  @override
  State<FullMuxBroadcast> createState() => _FullMuxBroadcastState();
}

class _FullMuxBroadcastState extends State<FullMuxBroadcast> {
  static const red = Color(0xFFE15334);
  Timer? timer;
  int seconds = 0;
  bool streaming = false;
  bool front = false;

  @override
  void dispose() {
    timer?.cancel();
    super.dispose();
  }

  void start() {
    timer?.cancel();
    setState(() {
      streaming = true;
      seconds = 0;
    });
    timer = Timer.periodic(const Duration(seconds: 1), (_) => setState(() => seconds++));
  }

  void stop() {
    timer?.cancel();
    setState(() => streaming = false);
  }

  /// The time on air, hh:mm:ss.
  String get onAir {
    String two(int v) => v.toString().padLeft(2, '0');
    return '${two(seconds ~/ 3600)}:${two(seconds ~/ 60 % 60)}:${two(seconds % 60)}';
  }

  Widget tag(Color color, Widget child) => Container(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
        decoration: BoxDecoration(color: color, borderRadius: BorderRadius.circular(8)),
        child: child,
      );

  Widget round(double size, Color color, IconData? icon, double iconSize, Color iconColor, VoidCallback onTap) => InkWell(
        onTap: onTap,
        customBorder: const CircleBorder(),
        child: Container(
          width: size,
          height: size,
          decoration: BoxDecoration(color: color, shape: BoxShape.circle),
          child: icon == null ? null : Icon(icon, size: iconSize, color: iconColor),
        ),
      );

  @override
  Widget build(BuildContext context) {
    const camera = [Color(0xFF4F7D92), Color(0xFFC8CED1), Color(0xFF1C262B), Color(0xFF1A242A)];
    final w = widget;
    final liveStyle = const TextStyle(color: red, fontSize: 16, fontWeight: FontWeight.w500).merge(w.liveTextStyle);
    final durationStyle = const TextStyle(color: red, fontSize: 16, fontWeight: FontWeight.w500).merge(w.durationTextStyle);
    final startStyle = const TextStyle(color: Colors.white, fontSize: 16, fontWeight: FontWeight.w600).merge(w.startTextStyle);
    final view = Stack(fit: StackFit.expand, children: [
      DecoratedBox(
        decoration: BoxDecoration(
          gradient: LinearGradient(
            begin: front ? Alignment.bottomCenter : Alignment.topCenter,
            end: front ? Alignment.topCenter : Alignment.bottomCenter,
            colors: camera,
            stops: const [0.0, 0.42, 0.6, 1.0],
          ),
        ),
      ),
      if (streaming) ...[
        Positioned(
          left: 16,
          top: 16,
          child: tag(w.liveColor, Row(mainAxisSize: MainAxisSize.min, children: [
            Container(width: 10, height: 10, decoration: BoxDecoration(color: w.liveDotColor, shape: BoxShape.circle)),
            const SizedBox(width: 8),
            Text('Live', style: liveStyle),
          ])),
        ),
        Positioned(
          right: 16,
          top: 16,
          child: tag(w.durationColor, Text(onAir, style: durationStyle)),
        ),
        Positioned(left: 0, right: 0, bottom: 16, child: Center(child: round(64, w.stopColor, w.stopIcon, w.stopIconSize, w.stopIconColor, stop))),
      ] else ...[
        Positioned(left: 16, bottom: 16, child: round(48, w.flipColor, w.flipIcon, w.flipIconSize, w.flipIconColor, () => setState(() => front = !front))),
        Positioned(
          right: 16,
          bottom: 16,
          child: SizedBox(
            width: w.startWidth,
            height: w.startHeight,
            child: Material(
              color: w.startColor,
              elevation: w.startElevation,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(w.startRadius),
                side: w.startBorderWidth > 0 ? BorderSide(color: w.startBorderColor, width: w.startBorderWidth) : BorderSide.none,
              ),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                onTap: start,
                child: Center(
                  child: Row(mainAxisSize: MainAxisSize.min, children: [
                    if (w.startIcon != null) ...[Icon(w.startIcon, size: w.startIconSize, color: w.startIconColor), const SizedBox(width: 8)],
                    Text(w.startText, maxLines: 1, style: startStyle),
                  ]),
                ),
              ),
            ),
          ),
        ),
      ],
    ]);
    final clipped = ClipRRect(borderRadius: BorderRadius.circular(w.borderRadius), child: view);
    if (w.height != null) {
      return SizedBox(height: w.height, child: clipped);
    }
    return Align(alignment: Alignment.topCenter, child: AspectRatio(aspectRatio: 9 / 16, child: clipped));
  }
}

/// Where AdMob runs: Android and iOS.
bool get adMobSupported => !kIsWeb && (Platform.isAndroid || Platform.isIOS);

/// Starts the Mobile Ads SDK with the project's AdMob settings (Child-directed setting, Users under the age of
/// consent, Ad content filtering, the GDPR consent dialog at launch); nothing where AdMob doesn't run.
void adMobInitialize({bool childDirected = false, bool underAgeOfConsent = false, String? maxAdContentRating, bool showConsentAtLaunch = false}) {
  if (!adMobSupported) return;
  MobileAds.instance.updateRequestConfiguration(RequestConfiguration(
    tagForChildDirectedTreatment: childDirected ? TagForChildDirectedTreatment.yes : null,
    tagForUnderAgeOfConsent: underAgeOfConsent ? TagForUnderAgeOfConsent.yes : null,
    maxAdContentRating: maxAdContentRating,
  ));
  if (showConsentAtLaunch) {
    // Google's consent form (UMP), shown to the users it applies to (the EU).
    ConsentInformation.instance.requestConsentInfoUpdate(
      ConsentRequestParameters(),
      () => ConsentForm.loadAndShowConsentFormIfRequired((error) {}),
      (error) {},
    );
  }
  MobileAds.instance.initialize();
}

/// AdBanner: an AdMob banner (Google's test banner while showsTestAd).
class FullAdBanner extends StatefulWidget {
  const FullAdBanner({
    super.key,
    this.width,
    this.height,
    required this.showsTestAd,
    this.iOSAdUnitID,
    this.androidAdUnitID,
  });

  final double? width;
  final double? height;
  final bool showsTestAd;
  final String? iOSAdUnitID;
  final String? androidAdUnitID;

  @override
  State<FullAdBanner> createState() => _FullAdBannerState();
}

class _FullAdBannerState extends State<FullAdBanner> {
  static const AdRequest request = AdRequest();

  BannerAd? _anchoredBanner;
  AdWidget? adWidget;

  /// This platform's ad unit: Google's test banner while showsTestAd, else the widget's (null while unset).
  String? get adUnitId {
    final isAndroid = Platform.isAndroid;
    if (widget.showsTestAd) {
      return isAndroid ? 'ca-app-pub-3940256099942544/6300978111' : 'ca-app-pub-3940256099942544/2934735716';
    }
    final id = isAndroid ? widget.androidAdUnitID : widget.iOSAdUnitID;
    return id == null || id.isEmpty ? null : id;
  }

  @override
  void initState() {
    super.initState();
    if (!adMobSupported || adUnitId == null) return;
    SchedulerBinding.instance.addPostFrameCallback((_) {
      _createAnchoredBanner(context);
    });
  }

  @override
  void dispose() {
    super.dispose();
    _anchoredBanner?.dispose();
  }

  @override
  Widget build(BuildContext context) {
    if (!adMobSupported) {
      return SizedBox(width: widget.width, height: widget.height);
    }
    var loadingText = 'Ad Loading... \n\n';
    if (adUnitId == null) {
      loadingText = 'Set the ${Platform.isAndroid ? 'Android' : 'iOS'} Ad Unit ID of this AdBanner, or turn on Show Test Ads in Settings > AdMob.';
    } else if (widget.showsTestAd) {
      loadingText +=
          'If this takes a long time, you may have to check whether the ad is '
          'being covered from a parent widget. For example, a larger width than '
          'the device screen size or a large border radius encompassing the ad banner '
          'may stop ads from loading.\n\n'
          'If a full-width banner is desired for your app, leave the width and '
          'height of the AdBanner widget empty. AdBanner will automatically '
          'match the size of the banner to the device screen.';
    }

    return SizedBox(
      width: widget.width,
      height: widget.height,
      child: _anchoredBanner != null && adWidget != null
          ? Container(
              alignment: Alignment.center,
              width: _anchoredBanner!.size.width.toDouble(),
              height: _anchoredBanner!.size.height.toDouble(),
              child: adWidget,
            )
          : Container(
              color: Colors.black,
              alignment: Alignment.center,
              child: Padding(
                padding: const EdgeInsets.all(8.0),
                child: Text(
                  loadingText,
                  style: const TextStyle(
                    fontSize: 10.0,
                    color: Colors.white,
                  ),
                ),
              ),
            ),
    );
  }

  Future _createAnchoredBanner(BuildContext context) async {
    // A side the widget doesn't fix (unset, or across the room: infinite) is the adaptive banner's.
    final width = widget.width != null && widget.width!.isFinite ? widget.width : null;
    final height = widget.height != null && widget.height!.isFinite ? widget.height : null;
    final AdSize? size = width != null && height != null
        ? AdSize(
            height: height.toInt(),
            width: width.toInt(),
          )
        : await AdSize.getLargeAnchoredAdaptiveBannerAdSizeWithOrientation(
            Orientation.portrait,
            (width ?? MediaQuery.sizeOf(context).width).truncate(),
          );

    if (size == null) {
      debugPrint('Unable to get size of anchored banner.');
      return;
    }

    final BannerAd banner = BannerAd(
      size: size,
      request: request,
      adUnitId: adUnitId!,
      listener: BannerAdListener(
        onAdLoaded: (ad) {
          debugPrint('$BannerAd loaded.');
          if (mounted) {
            setState(() => _anchoredBanner = ad as BannerAd);
          }
        },
        onAdFailedToLoad: (ad, error) {
          debugPrint('$BannerAd failedToLoad: $error');
          ad.dispose();
        },
        onAdOpened: (Ad ad) => debugPrint('$BannerAd onAdOpened.'),
        onAdClosed: (Ad ad) => debugPrint('$BannerAd onAdClosed.'),
      ),
    );
    await banner.load();

    adWidget = AdWidget(ad: banner);
    if (mounted) {
      setState(() {});
    }
    return;
  }
}
