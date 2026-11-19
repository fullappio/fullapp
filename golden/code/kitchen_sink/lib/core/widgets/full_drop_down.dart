import 'package:flutter/material.dart';

class FullDropDown<T> extends StatefulWidget {
  const FullDropDown({super.key, required this.options, this.onChanged, this.width, this.hintText, this.fillColor, this.borderColor, this.borderRadius = 8, this.initialOption, this.disabled = false, this.multiSelect = false, this.onMultiChanged, this.searchable = false, this.searchHintText, this.maxHeight, this.elevation = 2, this.textStyle, this.borderWidth = 2, this.margin, this.hidesUnderline = false, this.isOverButton = true, this.icon, this.optionLabels, this.focusBorderColor, this.menuOffset = Offset.zero, this.textOverflow});
  final double borderWidth;
  final EdgeInsetsGeometry? margin;
  // The box is outlined, so there is no underline to hide; kept for the settings it's given.
  final bool hidesUnderline;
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

class _FullDropDownState<T> extends State<FullDropDown<T>> {
  late T? value = widget.initialOption;
  final selected = <T>[];

  String _label(int i) => widget.optionLabels != null && i < widget.optionLabels!.length ? widget.optionLabels![i] : '${widget.options[i]}';

  InputDecoration get _decoration => InputDecoration(
        filled: true,
        fillColor: widget.fillColor,
        contentPadding: widget.margin,
        enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: widget.borderColor ?? Colors.grey, width: widget.borderWidth), borderRadius: BorderRadius.circular(widget.borderRadius)),
        focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: widget.focusBorderColor ?? widget.borderColor ?? Colors.grey, width: widget.borderWidth.clamp(1, 100).toDouble()), borderRadius: BorderRadius.circular(widget.borderRadius)),
      );

  @override
  Widget build(BuildContext context) {
    if (widget.multiSelect) {
      return SizedBox(
        width: widget.width,
        child: MenuAnchor(
          alignmentOffset: widget.menuOffset,
          menuChildren: [
            for (final o in widget.options)
              CheckboxMenuButton(
                value: selected.contains(o),
                onChanged: widget.disabled
                    ? null
                    : (v) {
                        setState(() => v == true ? selected.add(o) : selected.remove(o));
                        widget.onMultiChanged?.call(List.of(selected));
                      },
                child: Text(_label(widget.options.indexOf(o)), style: widget.textStyle, overflow: widget.textOverflow),
              ),
          ],
          builder: (context, controller, child) => InkWell(
            onTap: widget.disabled ? null : () => controller.isOpen ? controller.close() : controller.open(),
            child: InputDecorator(decoration: _decoration, child: Text(selected.isEmpty ? (widget.hintText ?? '') : selected.join(', '), style: widget.textStyle, overflow: widget.textOverflow)),
          ),
        ),
      );
    }
    if (widget.searchable) {
      return DropdownMenu<T>(
        width: widget.width,
        enabled: !widget.disabled,
        enableFilter: true,
        enableSearch: true,
        hintText: widget.searchHintText ?? widget.hintText,
        initialSelection: value,
        menuHeight: widget.maxHeight,
        textStyle: widget.textStyle,
        dropdownMenuEntries: [for (var i = 0; i < widget.options.length; i++) DropdownMenuEntry<T>(value: widget.options[i], label: _label(i))],
        onSelected: (v) {
          setState(() => value = v);
          widget.onChanged?.call(v);
        },
      );
    }
    return SizedBox(
      width: widget.width,
      child: DropdownButtonFormField<T>(
        initialValue: value,
        hint: widget.hintText == null ? null : Text(widget.hintText!),
        style: widget.textStyle,
        elevation: widget.elevation.round(),
        menuMaxHeight: widget.maxHeight,
        icon: widget.icon,
        items: [for (var i = 0; i < widget.options.length; i++) DropdownMenuItem<T>(value: widget.options[i], child: Text(_label(i), overflow: widget.textOverflow))],
        onChanged: widget.disabled
            ? null
            : (v) {
                setState(() => value = v);
                widget.onChanged?.call(v);
              },
        decoration: _decoration,
      ),
    );
  }
}
