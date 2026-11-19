import 'package:flutter/material.dart';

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
