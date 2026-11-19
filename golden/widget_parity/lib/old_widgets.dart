import 'package:flutter/material.dart';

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

class FullButton extends StatefulWidget {
  const FullButton({super.key, required this.text, required this.onPressed, this.icon, required this.options, this.showLoadingIndicator = true});
  final String text;
  final Future Function()? onPressed;
  final Widget? icon;
  final FullButtonOptions options;
  final bool showLoadingIndicator;

  @override
  State<FullButton> createState() => _FullButtonState();
}

class _FullButtonState extends State<FullButton> {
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

class ToggleIcon extends StatelessWidget {
  const ToggleIcon({super.key, required this.value, required this.onPressed, required this.onIcon, required this.offIcon});
  final bool value;
  final Function() onPressed;
  final Widget onIcon;
  final Widget offIcon;

  @override
  Widget build(BuildContext context) => IconButton(onPressed: onPressed, icon: value ? onIcon : offIcon);
}

