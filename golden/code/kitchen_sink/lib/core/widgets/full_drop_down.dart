import 'package:dropdown_button2/dropdown_button2.dart';
import 'package:flutter/material.dart';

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
