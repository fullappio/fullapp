// Lot 4i (PLAN_CODE_PROPRE.md) : le RadioButton avant (chaque Radio avec groupValue / onChanged, dépréciés) et après
// (les Radio dans un RadioGroup), copiés de lib/core/widgets/full_radio_button.dart du style standard.
import 'package:flutter/material.dart';

class OldRadioButton extends StatefulWidget {
  const OldRadioButton({super.key, required this.options, this.onChanged, this.radioButtonColor, this.direction = Axis.vertical, this.focusBorder, this.focusBorderRadius, this.focusBorderPadding, this.showBorderAroundRadioButtonAndText = true, this.initialValue, this.textStyle, this.selectedTextStyle, this.inactiveRadioButtonColor, this.optionHeight, this.optionWidth, this.spacing = 0, this.margin = EdgeInsets.zero, this.alignment = WrapAlignment.start, this.buttonOnRight = false, this.toggleable = false, this.isDisabled = false});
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
  State<OldRadioButton> createState() => _OldRadioButtonState();
}

class _OldRadioButtonState extends State<OldRadioButton> {
  late String? value = widget.initialValue;

  @override
  Widget build(BuildContext context) => Padding(
        padding: widget.margin,
        child: Wrap(
          direction: widget.direction,
          alignment: widget.alignment,
          spacing: widget.spacing,
          runSpacing: widget.spacing,
          children: widget.options.map((o) {
            Widget radio = Radio<String>(
              value: o,
              groupValue: value,
              activeColor: widget.radioButtonColor,
              fillColor: widget.inactiveRadioButtonColor == null ? null : WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.selected) ? widget.radioButtonColor : widget.inactiveRadioButtonColor),
              toggleable: widget.toggleable,
              onChanged: widget.isDisabled ? null : (v) {
                setState(() => value = v);
                widget.onChanged?.call(v);
              },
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
      );
}

class NewRadioButton extends StatefulWidget {
  const NewRadioButton({super.key, required this.options, this.onChanged, this.radioButtonColor, this.direction = Axis.vertical, this.focusBorder, this.focusBorderRadius, this.focusBorderPadding, this.showBorderAroundRadioButtonAndText = true, this.initialValue, this.textStyle, this.selectedTextStyle, this.inactiveRadioButtonColor, this.optionHeight, this.optionWidth, this.spacing = 0, this.margin = EdgeInsets.zero, this.alignment = WrapAlignment.start, this.buttonOnRight = false, this.toggleable = false, this.isDisabled = false});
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
  State<NewRadioButton> createState() => _NewRadioButtonState();
}

class _NewRadioButtonState extends State<NewRadioButton> {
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
