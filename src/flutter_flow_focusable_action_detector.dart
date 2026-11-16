// Keyboard focus for a tappable widget with a visible border while it has focus, for the exported
// app (the original generates FFFocusIndicator in
// lib/flutter_flow/flutter_flow_focusable_action_detector.dart). Written for the rebuild.
import 'package:flutter/material.dart';

class FFFocusIndicator extends StatefulWidget {
  const FFFocusIndicator({
    super.key,
    this.onTap,
    this.onDoubleTap,
    this.onLongPress,
    this.border,
    this.borderRadius,
    this.padding,
    this.child,
    this.builder,
  }) : assert(child != null || builder != null);

  final VoidCallback? onTap;
  final VoidCallback? onDoubleTap;
  final VoidCallback? onLongPress;
  final BoxBorder? border;
  final BorderRadius? borderRadius;
  final EdgeInsetsGeometry? padding;
  final Widget? child;

  /// Used instead of [child] when the child needs the focus node itself.
  final Widget Function(FocusNode focusNode)? builder;

  @override
  State<FFFocusIndicator> createState() => _FFFocusIndicatorState();
}

class _FFFocusIndicatorState extends State<FFFocusIndicator> {
  final FocusNode _focusNode = FocusNode();
  bool _showBorder = false;

  @override
  void dispose() {
    _focusNode.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final content = widget.builder?.call(_focusNode) ?? widget.child!;
    // Without callbacks the child (a button) takes focus itself; the border follows it.
    if (widget.onTap == null && widget.onDoubleTap == null && widget.onLongPress == null && widget.builder == null) {
      return Focus(
        canRequestFocus: false,
        skipTraversal: true,
        onFocusChange: (focused) => setState(() => _showBorder = focused),
        child: Container(
          padding: widget.padding,
          foregroundDecoration: _showBorder && widget.border != null
              ? BoxDecoration(border: widget.border, borderRadius: widget.borderRadius)
              : null,
          child: content,
        ),
      );
    }
    return FocusableActionDetector(
      focusNode: _focusNode,
      onShowFocusHighlight: (show) => setState(() => _showBorder = show),
      actions: {
        ActivateIntent: CallbackAction<ActivateIntent>(onInvoke: (_) {
          widget.onTap?.call();
          return null;
        }),
      },
      child: GestureDetector(
        onTap: widget.onTap,
        onDoubleTap: widget.onDoubleTap,
        onLongPress: widget.onLongPress,
        child: Container(
          padding: widget.padding,
          foregroundDecoration: _showBorder && widget.border != null
              ? BoxDecoration(border: widget.border, borderRadius: widget.borderRadius)
              : null,
          child: content,
        ),
      ),
    );
  }
}
