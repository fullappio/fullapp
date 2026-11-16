import 'package:flutter/material.dart';

// Flutter's own tab heights (tabs.dart keeps them private).
const double _kTabHeight = 46.0;
const double _kTextAndIconTabHeight = 72.0;

/// Tabs drawn as buttons: the "Button" and "Toggle Button" Tab Bar styles. It takes the
/// same arguments as the tab bar FlutterFlow exports, written for this export.
class FlutterFlowButtonTabBar extends StatefulWidget
    implements PreferredSizeWidget {
  const FlutterFlowButtonTabBar({
    super.key,
    required this.tabs,
    this.controller,
    this.isScrollable = false,
    this.useToggleButtonStyle = false,
    this.onTap,
    this.backgroundColor,
    this.unselectedBackgroundColor,
    this.labelStyle,
    this.unselectedLabelStyle,
    this.labelColor,
    this.unselectedLabelColor,
    this.borderWidth = 0,
    this.borderColor = Colors.transparent,
    this.unselectedBorderColor = Colors.transparent,
    this.labelPadding = const EdgeInsets.symmetric(horizontal: 4),
    this.buttonMargin = const EdgeInsets.all(4),
    this.padding = EdgeInsets.zero,
    this.borderRadius = 8.0,
    this.elevation = 0,
  });

  final List<Widget> tabs;
  final TabController? controller;
  final bool isScrollable;
  final bool useToggleButtonStyle;
  final void Function(int)? onTap;
  final Color? backgroundColor;
  final Color? unselectedBackgroundColor;
  final TextStyle? labelStyle;
  final TextStyle? unselectedLabelStyle;
  final Color? labelColor;
  final Color? unselectedLabelColor;
  final double borderWidth;
  final Color borderColor;
  final Color unselectedBorderColor;
  final EdgeInsetsGeometry labelPadding;
  final EdgeInsetsGeometry buttonMargin;
  final EdgeInsetsGeometry padding;
  final double borderRadius;
  final double elevation;

  /// A tab showing an icon above its label needs the taller bar, like Flutter's TabBar.
  bool get _tall => tabs.whereType<Tab>().any((t) => t.icon != null && (t.text != null || t.child != null));

  @override
  Size get preferredSize => Size.fromHeight(
      (_tall ? _kTextAndIconTabHeight : _kTabHeight) + padding.vertical);

  @override
  State<FlutterFlowButtonTabBar> createState() => _FlutterFlowButtonTabBarState();
}

class _FlutterFlowButtonTabBarState extends State<FlutterFlowButtonTabBar> {
  TabController? _controller;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _attach();
  }

  @override
  void didUpdateWidget(covariant FlutterFlowButtonTabBar oldWidget) {
    super.didUpdateWidget(oldWidget);
    _attach();
  }

  void _attach() {
    final next = widget.controller ?? DefaultTabController.maybeOf(context);
    if (identical(next, _controller)) return;
    _controller?.removeListener(_changed);
    _controller = next;
    _controller?.addListener(_changed);
  }

  void _changed() {
    if (mounted) setState(() {});
  }

  @override
  void dispose() {
    _controller?.removeListener(_changed);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final selected = _controller?.index ?? 0;
    final count = widget.tabs.length;
    final buttons = [
      for (var i = 0; i < count; i++) _button(i, i == selected, count),
    ];
    final row = widget.isScrollable
        ? SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(children: buttons),
          )
        : Row(children: [for (final b in buttons) Expanded(child: b)]);
    return Padding(
      padding: widget.padding,
      child: SizedBox(
        height: widget._tall ? _kTextAndIconTabHeight : _kTabHeight,
        child: row,
      ),
    );
  }

  Widget _button(int index, bool selected, int count) {
    final toggle = widget.useToggleButtonStyle;
    final radius = Radius.circular(widget.borderRadius);
    final shape = toggle
        ? BorderRadius.horizontal(
            left: index == 0 ? radius : Radius.zero,
            right: index == count - 1 ? radius : Radius.zero,
          )
        : BorderRadius.all(radius);
    final color = selected ? widget.labelColor : widget.unselectedLabelColor;
    final base = selected
        ? widget.labelStyle
        : (widget.unselectedLabelStyle ?? widget.labelStyle);
    final style = (base ?? const TextStyle()).copyWith(color: color);
    return Padding(
      padding: toggle ? EdgeInsets.zero : widget.buttonMargin,
      child: Material(
        elevation: toggle ? 0 : widget.elevation,
        color: selected
            ? widget.backgroundColor
            : widget.unselectedBackgroundColor,
        clipBehavior: Clip.antiAlias,
        shape: RoundedRectangleBorder(
          borderRadius: shape,
          side: widget.borderWidth > 0
              ? BorderSide(
                  color: selected
                      ? widget.borderColor
                      : widget.unselectedBorderColor,
                  width: widget.borderWidth,
                )
              : BorderSide.none,
        ),
        child: InkWell(
          onTap: () {
            _controller?.animateTo(index);
            widget.onTap?.call(index);
          },
          child: Padding(
            padding: widget.labelPadding,
            child: Center(
              child: IconTheme.merge(
                data: IconThemeData(color: color),
                child: DefaultTextStyle.merge(
                  style: style,
                  child: widget.tabs[index],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
