import 'package:flutter/material.dart';

/// An ElevatedButton that shows a spinner instead of its child while its onPressed runs (Show Loading Indicator).
class NewFullButton extends StatefulWidget {
  const NewFullButton({super.key, required this.onPressed, required this.style, required this.child, this.icon, this.iconAlignment = IconAlignment.start, this.loadingColor, this.showLoadingIndicator = true});
  final Future Function()? onPressed;
  final ButtonStyle style;
  final Widget child;
  final Widget? icon;
  final IconAlignment iconAlignment;
  final Color? loadingColor;
  final bool showLoadingIndicator;

  @override
  State<NewFullButton> createState() => _NewFullButtonState();
}

class _NewFullButtonState extends State<NewFullButton> {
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

