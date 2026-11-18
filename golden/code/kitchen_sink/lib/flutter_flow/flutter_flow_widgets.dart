import 'dart:async';
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
export 'dart:ui' show ImageFilter;
export 'package:permission_handler/permission_handler.dart' show Permission, PermissionActions;
export 'package:flutter_rating_bar/flutter_rating_bar.dart';
export 'package:percent_indicator/percent_indicator.dart';
export 'package:pin_code_fields/pin_code_fields.dart';
export 'package:carousel_slider/carousel_slider.dart';
export 'package:flutter_staggered_grid_view/flutter_staggered_grid_view.dart';
export 'package:flip_card/flip_card.dart';
export 'package:flip_card/flip_card_controller.dart';
export 'package:expandable/expandable.dart';
export 'package:sticky_headers/sticky_headers.dart';
export 'package:flutter_markdown/flutter_markdown.dart';
export 'package:barcode_widget/barcode_widget.dart';
export 'package:lottie/lottie.dart' show Lottie, FrameRate;
export 'package:rive/rive.dart' show RiveAnimation, RiveAnimationController, SimpleAnimation, OneShotAnimation;
export 'package:scrollable_positioned_list/scrollable_positioned_list.dart';
export 'package:flutter_slidable/flutter_slidable.dart';
export 'package:signature/signature.dart';
export 'package:share_plus/share_plus.dart' show Share;
export 'package:flutter_barcode_scanner/flutter_barcode_scanner.dart';
export 'package:local_auth/local_auth.dart' show LocalAuthentication, AuthenticationOptions;
export 'package:just_audio/just_audio.dart' show AudioPlayer;
export 'package:fl_chart/fl_chart.dart';
export 'package:aligned_tooltip/aligned_tooltip.dart' show AlignedTooltip;
export 'package:flutter/foundation.dart' show kIsWeb, defaultTargetPlatform, TargetPlatform;
export '/flutter_flow/action_utils.dart';
export 'package:record/record.dart' show AudioRecorder;
export 'package:flutter_app_badger/flutter_app_badger.dart' show FlutterAppBadger;
export 'package:flutterflow_colorpicker/flutterflow_colorpicker.dart' show showFFColorPicker;
import 'dart:convert';
import 'package:http/http.dart' as http;
import 'package:video_player/video_player.dart';
import 'package:chewie/chewie.dart';
import 'package:assets_audio_player/assets_audio_player.dart';
import 'package:youtube_player_iframe/youtube_player_iframe.dart';
import 'package:flutter/foundation.dart' show Factory, kIsWeb;
import 'package:flutter/gestures.dart';
import 'package:webview_flutter/webview_flutter.dart';
import 'package:lottie/lottie.dart' show LottieComposition;
import 'package:aligned_tooltip/aligned_tooltip.dart';
import 'package:google_maps_flutter/google_maps_flutter.dart' as gm;
export 'package:google_maps_flutter/google_maps_flutter.dart' show MapType, BitmapDescriptor;
import '/flutter_flow/lat_lng.dart';
import 'package:flutter/foundation.dart' show kIsWeb, defaultTargetPlatform, TargetPlatform;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:pdfx/pdfx.dart';
import 'package:internet_file/internet_file.dart';
import 'flutter_flow_theme.dart';
import 'dart:io' show Platform;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/scheduler.dart' show SchedulerBinding;
import 'package:google_mobile_ads/google_mobile_ads.dart';


class FFApiResponse {
  const FFApiResponse(this.jsonBody, this.statusCode);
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

/// Stand-in for media and online widgets (video, maps, web views, chat): shows what it is and opens its link.
class FFEmbed extends StatelessWidget {
  const FFEmbed({super.key, required this.kind, this.url = '', this.width, this.height = 200});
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

class FFSwipeableStack extends StatefulWidget {
  const FFSwipeableStack({super.key, required this.children, this.height = 280, this.loop = false, this.direction = 'All', this.displayCount = 3, this.nextCardScale = 0.9, this.maxAngle = 30, this.threshold = 0.5, this.backCardOffset = const Offset(0, 40), this.cardPadding = EdgeInsets.zero, this.controller});
  final List<Widget> children;
  /// Card Padding, around each card.
  final EdgeInsetsGeometry cardPadding;
  final FFSwipeableStackController? controller;
  final double height;
  final bool loop;
  final String direction;
  final int displayCount;
  final double nextCardScale;
  final double maxAngle;
  final double threshold;
  final Offset backCardOffset;

  @override
  State<FFSwipeableStack> createState() => _FFSwipeableStackState();
}

/// The Swipeable Stack actions (a swipe in each direction, Undo) and Reset Swipeable Stack on an FFSwipeableStack.
class FFSwipeableStackController {
  _FFSwipeableStackState? _state;
  void swipeLeft() => _state?._next();
  void swipeRight() => _state?._next();
  void swipeUp() => _state?._next();
  void swipeDown() => _state?._next();
  void undo() => _state?._undo();
  void reset() => _state?._reset();
}

class _FFSwipeableStackState extends State<FFSwipeableStack> {
  int top = 0;
  Offset drag = Offset.zero;
  final List<int> history = [];

  @override
  void initState() {
    super.initState();
    widget.controller?._state = this;
  }

  @override
  void didUpdateWidget(FFSwipeableStack old) {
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

  @override
  Widget build(BuildContext context) {
    final n = widget.children.length;
    if (n == 0 || (!widget.loop && top >= n)) return SizedBox(height: widget.height);
    final remaining = widget.loop ? n : n - top;
    final shown = remaining < widget.displayCount ? remaining : widget.displayCount;
    final horizontal = widget.direction != 'Vertical';
    final vertical = widget.direction != 'Horizontal';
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
                        onPanUpdate: (d) => setState(() => drag += Offset(horizontal ? d.delta.dx : 0, vertical ? d.delta.dy : 0)),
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

class FFTableSource extends DataTableSource {
  FFTableSource({required this.rows, required this.cells, this.rowColor, this.alternateRowColor});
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

class FFCheckboxGroup extends StatefulWidget {
  const FFCheckboxGroup({super.key, required this.options, this.initiallySelected = const [], this.disabled = false, this.activeColor, this.checkColor, this.checkboxBorderColor, this.borderRadius = 4, this.itemPadding = EdgeInsets.zero, this.labelPadding = EdgeInsets.zero, this.textStyle, this.uncheckedTextStyle, this.onChanged});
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
  State<FFCheckboxGroup> createState() => _FFCheckboxGroupState();
}

class _FFCheckboxGroupState extends State<FFCheckboxGroup> {
  late final selected = <String>{...widget.initiallySelected};

  @override
  Widget build(BuildContext context) => Column(mainAxisSize: MainAxisSize.min, children: [
        for (final o in widget.options)
          Padding(
            padding: widget.itemPadding,
            child: Row(mainAxisSize: MainAxisSize.min, children: [
              Checkbox(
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
      ]);
}

class FFCreditCardForm extends StatelessWidget {
  const FFCreditCardForm({super.key, this.obscureNumber = true, this.obscureCvv = false, this.spacing = 12, this.textStyle, this.textAlign = TextAlign.start, this.borderType = 'Outline', this.filled = true, this.borderColor, this.fillColor, this.borderWidth = 1, this.borderRadius = 8, this.contentPadding, this.dense = false});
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

class FFButtonOptions {
  const FFButtonOptions({this.width, this.height, this.padding, this.color, this.textStyle, this.elevation, this.borderSide, this.borderRadius, this.iconColor, this.iconPadding, this.iconAlignment, this.disabledColor, this.disabledTextColor, this.hoverColor, this.hoverTextColor, this.hoverBorderSide, this.hoverElevation, this.maxLines, this.textAlign, this.textOverflow});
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

class FFButtonWidget extends StatefulWidget {
  const FFButtonWidget({super.key, required this.text, required this.onPressed, this.icon, required this.options, this.showLoadingIndicator = true});
  final String text;
  final Future Function()? onPressed;
  final Widget? icon;
  final FFButtonOptions options;
  final bool showLoadingIndicator;

  @override
  State<FFButtonWidget> createState() => _FFButtonWidgetState();
}

class _FFButtonWidgetState extends State<FFButtonWidget> {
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

class FlutterFlowIconButton extends StatefulWidget {
  const FlutterFlowIconButton({super.key, required this.icon, this.onPressed, this.borderRadius = 20, this.buttonSize = 40, this.fillColor, this.borderColor, this.borderWidth, this.disabled = false, this.disabledColor, this.disabledIconColor, this.hoverColor, this.hoverIconColor, this.showLoadingIndicator = false});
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
  State<FlutterFlowIconButton> createState() => _FlutterFlowIconButtonState();
}

class _FlutterFlowIconButtonState extends State<FlutterFlowIconButton> {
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

class FlutterFlowDropDown<T> extends StatefulWidget {
  const FlutterFlowDropDown({super.key, required this.options, this.onChanged, this.width, this.hintText, this.fillColor, this.borderColor, this.borderRadius = 8, this.initialOption, this.disabled = false, this.multiSelect = false, this.onMultiChanged, this.searchable = false, this.searchHintText, this.maxHeight, this.elevation = 2, this.textStyle, this.borderWidth = 2, this.margin, this.hidesUnderline = false, this.isOverButton = true, this.icon, this.optionLabels, this.focusBorderColor, this.menuOffset = Offset.zero, this.textOverflow});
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
  State<FlutterFlowDropDown<T>> createState() => _FlutterFlowDropDownState<T>();
}

class _FlutterFlowDropDownState<T> extends State<FlutterFlowDropDown<T>> {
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

class FlutterFlowRadioButton extends StatefulWidget {
  const FlutterFlowRadioButton({super.key, required this.options, this.onChanged, this.radioButtonColor, this.direction = Axis.vertical, this.focusBorder, this.focusBorderRadius, this.focusBorderPadding, this.showBorderAroundRadioButtonAndText = true, this.initialValue, this.textStyle, this.selectedTextStyle, this.inactiveRadioButtonColor, this.optionHeight, this.optionWidth, this.spacing = 0, this.margin = EdgeInsets.zero, this.alignment = WrapAlignment.start, this.buttonOnRight = false, this.toggleable = false, this.isDisabled = false});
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
  State<FlutterFlowRadioButton> createState() => _FlutterFlowRadioButtonState();
}

class _FlutterFlowRadioButtonState extends State<FlutterFlowRadioButton> {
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

class ChipData {
  const ChipData(this.label, [this.iconData]);
  final String label;
  final IconData? iconData;
}

class ChipStyle {
  const ChipStyle({this.backgroundColor, this.iconColor, this.iconSize, this.elevation, this.borderColor, this.borderWidth, this.borderRadius, this.labelPadding, this.textStyle});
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

class FlutterFlowChoiceChips extends StatefulWidget {
  const FlutterFlowChoiceChips({super.key, required this.options, this.onChanged, this.chipSpacing = 8, this.rowSpacing = 8, this.multiselect = false, this.requireSelection = false, this.initiallySelected, this.alignment = WrapAlignment.start, this.selectedChipStyle = const ChipStyle(), this.unselectedChipStyle = const ChipStyle()});
  final List<ChipData> options;
  final void Function(List<String>?)? onChanged;
  final double chipSpacing;
  final double rowSpacing;
  final bool multiselect;
  final bool requireSelection;
  final List<String>? initiallySelected;
  final WrapAlignment alignment;
  final ChipStyle selectedChipStyle;
  final ChipStyle unselectedChipStyle;

  @override
  State<FlutterFlowChoiceChips> createState() => _FlutterFlowChoiceChipsState();
}

class _FlutterFlowChoiceChipsState extends State<FlutterFlowChoiceChips> {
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

  ChoiceChip _chip(ChipData c) {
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

class FlutterFlowCountController extends StatefulWidget {
  const FlutterFlowCountController({super.key, required this.count, required this.updateCount, this.stepSize = 1, this.minimum, this.maximum, this.decrementIcon = Icons.remove_rounded, this.incrementIcon = Icons.add_rounded, this.iconSize = 24, this.decrementColor, this.incrementColor, this.disabledColor, this.textStyle, this.textAlign, this.overflow, this.contentPadding = const EdgeInsets.symmetric(horizontal: 12.0)});
  final int count;
  final void Function(int) updateCount;
  final int stepSize;
  final int? minimum;
  final int? maximum;
  final IconData decrementIcon;
  final IconData incrementIcon;
  final double iconSize;
  final Color? decrementColor;
  final Color? incrementColor;
  final Color? disabledColor;
  final TextStyle? textStyle;
  final TextAlign? textAlign;
  final TextOverflow? overflow;
  final EdgeInsetsGeometry contentPadding;

  @override
  State<FlutterFlowCountController> createState() => _FlutterFlowCountControllerState();
}

class _FlutterFlowCountControllerState extends State<FlutterFlowCountController> {
  late int count = widget.count;

  bool get canDecrement => widget.minimum == null || count - widget.stepSize >= widget.minimum!;
  bool get canIncrement => widget.maximum == null || count + widget.stepSize <= widget.maximum!;

  void _set(int v) {
    setState(() => count = v);
    widget.updateCount(v);
  }

  @override
  Widget build(BuildContext context) => Padding(
        padding: widget.contentPadding,
        child: Row(mainAxisSize: MainAxisSize.min, children: [
          IconButton(icon: Icon(widget.decrementIcon, size: widget.iconSize, color: canDecrement ? widget.decrementColor : widget.disabledColor), onPressed: canDecrement ? () => _set(count - widget.stepSize) : null),
          Text('$count', style: widget.textStyle, textAlign: widget.textAlign, overflow: widget.overflow),
          IconButton(icon: Icon(widget.incrementIcon, size: widget.iconSize, color: canIncrement ? widget.incrementColor : widget.disabledColor), onPressed: canIncrement ? () => _set(count + widget.stepSize) : null),
        ]),
      );
}

class FlutterFlowTimer extends StatefulWidget {
  const FlutterFlowTimer({super.key, required this.initialTime, this.style, this.countUp = false, this.format = 'mm:ss', this.updateInterval = 1000, this.textAlign, this.overflow, this.controller});
  final FlutterFlowTimerController? controller;
  final int initialTime;
  final TextStyle? style;
  final TextAlign? textAlign;
  final TextOverflow? overflow;
  final bool countUp;
  final String format;
  final int updateInterval;

  @override
  State<FlutterFlowTimer> createState() => _FlutterFlowTimerState();
}

/// The Timer actions on a FlutterFlowTimer: Start, Pause, Reset (to its initial time) and Stop (paused and reset).
class FlutterFlowTimerController {
  _FlutterFlowTimerState? _state;
  void start() => _state?._start();
  void pause() => _state?._pause();
  void reset() => _state?._reset();
  void stop() {
    _state?._pause();
    _state?._reset();
  }
}

class _FlutterFlowTimerState extends State<FlutterFlowTimer> {
  late int ms = widget.initialTime;
  Timer? timer;

  @override
  void initState() {
    super.initState();
    widget.controller?._state = this;
  }

  @override
  void didUpdateWidget(FlutterFlowTimer old) {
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
    setState(() => timer = Timer.periodic(Duration(milliseconds: widget.updateInterval), (_) => setState(() {
          ms = widget.countUp ? ms + widget.updateInterval : (ms > widget.updateInterval ? ms - widget.updateInterval : 0);
        })));
  }

  void _pause() => setState(() => timer?.cancel());

  void _reset() => setState(() => ms = widget.initialTime);

  String _text() {
    final s = ms ~/ 1000;
    String two(int v) => v.toString().padLeft(2, '0');
    switch (widget.format) {
      case 'HH:mm:ss':
        return '${two(s ~/ 3600)}:${two((s ~/ 60) % 60)}:${two(s % 60)}';
      case 'ss':
        return '$s';
      default:
        return '${two(s ~/ 60)}:${two(s % 60)}';
    }
  }

  @override
  Widget build(BuildContext context) => GestureDetector(
        onTap: () => (timer?.isActive ?? false) ? _pause() : _start(),
        child: Text(_text(), style: widget.style, textAlign: widget.textAlign, overflow: widget.overflow),
      );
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

class FFCalendar extends StatefulWidget {
  const FFCalendar({super.key, this.color, this.iconColor, this.rangeSelection = false, this.weekView = false, this.startOnMonday = false, this.rowHeight = 40, this.showHeader = true, this.monthsShown = 1, this.cellRadius = 8, this.showOutsideDays = true, this.fixedWeeks = false, this.showNavigation = true, this.showWeekNumbers = false, this.bookedDates = const [], this.initialDate, this.titleStyle, this.dayOfWeekStyle, this.dateStyle, this.selectedDateStyle, this.todayDateStyle, this.bookedDateStyle, this.inactiveDateStyle, this.onChange, this.classic = false});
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
  State<FFCalendar> createState() => _FFCalendarState();
}

class _FFCalendarState extends State<FFCalendar> {
  static const months = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
  static const days = ['S', 'M', 'T', 'W', 'T', 'F', 'S'];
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
                    color: edge ? widget.color : (selected ? (widget.color ?? Colors.blue).withOpacity(0.25) : (widget.classic && today ? (widget.color ?? Colors.blue).withOpacity(0.45) : null)),
                    border: !widget.classic && today && !selected ? Border.all(color: widget.color ?? Colors.blue) : null,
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

/// API Call action: sends the request and returns status code and decoded JSON body.
class FFApi {
  static Future<FFApiResponse> call(String method, String url, {String body = ''}) async {
    final uri = Uri.parse(url);
    final headers = {'Content-Type': 'application/json'};
    late http.Response r;
    switch (method) {
      case 'POST':
        r = await http.post(uri, headers: headers, body: body);
        break;
      case 'PUT':
        r = await http.put(uri, headers: headers, body: body);
        break;
      case 'PATCH':
        r = await http.patch(uri, headers: headers, body: body);
        break;
      case 'DELETE':
        r = await http.delete(uri, headers: headers);
        break;
      default:
        r = await http.get(uri, headers: headers);
    }
    dynamic json;
    try {
      json = jsonDecode(r.body);
    } catch (_) {
      json = null;
    }
    return FFApiResponse(json, r.statusCode);
  }
}

/// Video Player (right/videoplayer): video_player with chewie's controls.
class FFVideoPlayer extends StatefulWidget {
  const FFVideoPlayer({super.key, required this.path, this.isAsset = false, this.width, this.height, this.aspectRatio, this.autoPlay = false, this.looping = true, this.showControls = true, this.allowFullScreen = true, this.allowPlaybackSpeedChanging = false, this.pauseOnNavigate = true, this.lazyLoad = false});
  final String path;
  final bool isAsset;
  final double? width;
  final double? height;
  final double? aspectRatio;
  final bool autoPlay;
  final bool looping;
  final bool showControls;
  final bool allowFullScreen;
  final bool allowPlaybackSpeedChanging;
  /// Pause on Forward Navigation: pauses when a page opens over this one.
  final bool pauseOnNavigate;
  /// Load on Page Load off: the video loads (and plays) when its play button is pressed.
  final bool lazyLoad;

  @override
  State<FFVideoPlayer> createState() => _FFVideoPlayerState();
}

class _FFVideoPlayerState extends State<FFVideoPlayer> {
  late final VideoPlayerController video = widget.isAsset ? VideoPlayerController.asset(widget.path) : VideoPlayerController.networkUrl(Uri.parse(widget.path));
  ChewieController? chewie;
  bool loading = false;
  Animation<double>? covered;

  @override
  void initState() {
    super.initState();
    if (!widget.lazyLoad) load(widget.autoPlay);
  }

  void load(bool autoPlay) {
    loading = true;
    video.initialize().then((_) {
      if (!mounted) return;
      setState(() => chewie = ChewieController(
            videoPlayerController: video,
            autoPlay: autoPlay,
            looping: widget.looping,
            showControls: widget.showControls,
            allowFullScreen: widget.allowFullScreen,
            allowPlaybackSpeedChanging: widget.allowPlaybackSpeedChanging,
            aspectRatio: widget.aspectRatio ?? video.value.aspectRatio,
          ));
    });
  }

  // A page opening over this one runs the route's secondary animation forward.
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final route = ModalRoute.of(context)?.secondaryAnimation;
    if (route != covered) {
      covered?.removeStatusListener(coveredChanged);
      covered = route?..addStatusListener(coveredChanged);
    }
  }

  void coveredChanged(AnimationStatus status) {
    if (widget.pauseOnNavigate && status == AnimationStatus.forward && video.value.isInitialized) video.pause();
  }

  @override
  void dispose() {
    covered?.removeStatusListener(coveredChanged);
    chewie?.dispose();
    video.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: chewie != null
            ? Chewie(controller: chewie!)
            : loading
                ? const Center(child: CircularProgressIndicator())
                : Center(child: IconButton(iconSize: 56, icon: const Icon(Icons.play_circle_fill), onPressed: () => setState(() => load(true)))),
      );
}

/// Audio Player (right/audioplayer): assets_audio_player with a play button and a seek bar.
class FFAudioPlayer extends StatefulWidget {
  const FFAudioPlayer({super.key, required this.url, this.isAsset = false, this.title = '', this.titleStyle, this.fillColor, this.playbackButtonColor, this.activeTrackColor, this.inactiveTrackColor, this.elevation = 0, this.durationTextStyle, this.titleAlign, this.titleOverflow, this.pauseOnNavigate = true, this.playInBackground = 'disabledRestoreOnForeground'});
  final TextStyle? durationTextStyle;
  final TextAlign? titleAlign;
  final TextOverflow? titleOverflow;
  /// Pause on Forward Navigation: pauses when a page opens over this one.
  final bool pauseOnNavigate;
  /// Play in Background: a PlayInBackground's name (enabled, disabled, disabledRestoreOnForeground).
  final String playInBackground;
  final String url;
  final bool isAsset;
  final String title;
  final TextStyle? titleStyle;
  final Color? fillColor;
  final Color? playbackButtonColor;
  final Color? activeTrackColor;
  final Color? inactiveTrackColor;
  final double elevation;

  @override
  State<FFAudioPlayer> createState() => _FFAudioPlayerState();
}

class _FFAudioPlayerState extends State<FFAudioPlayer> {
  final player = AssetsAudioPlayer.newPlayer();
  Animation<double>? covered;

  @override
  void initState() {
    super.initState();
    final background = PlayInBackground.values.firstWhere((v) => v.name == widget.playInBackground, orElse: () => PlayInBackground.disabledRestoreOnForeground);
    player.open(widget.isAsset ? Audio(widget.url) : Audio.network(widget.url), autoStart: false, showNotification: false, playInBackground: background).catchError((_) => null);
  }

  // A page opening over this one runs the route's secondary animation forward.
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final route = ModalRoute.of(context)?.secondaryAnimation;
    if (route != covered) {
      covered?.removeStatusListener(coveredChanged);
      covered = route?..addStatusListener(coveredChanged);
    }
  }

  void coveredChanged(AnimationStatus status) {
    if (widget.pauseOnNavigate && status == AnimationStatus.forward) player.pause();
  }

  @override
  void dispose() {
    covered?.removeStatusListener(coveredChanged);
    player.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Material(
        color: widget.fillColor,
        elevation: widget.elevation,
        borderRadius: BorderRadius.circular(8),
        child: Padding(
          padding: const EdgeInsets.all(12),
          child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [
            if (widget.title.isNotEmpty) Text(widget.title, style: widget.titleStyle, textAlign: widget.titleAlign, overflow: widget.titleOverflow),
            Row(children: [
              StreamBuilder<bool>(
                stream: player.isPlaying,
                builder: (context, state) {
                  final playing = state.data ?? false;
                  return IconButton(
                    iconSize: 40,
                    icon: Icon(playing ? Icons.pause_circle_filled : Icons.play_circle_fill, color: widget.playbackButtonColor),
                    onPressed: player.playOrPause,
                  );
                },
              ),
              Expanded(
                child: StreamBuilder<Duration>(
                  stream: player.currentPosition,
                  builder: (context, position) {
                    final total = player.current.valueOrNull?.audio.duration ?? Duration.zero;
                    final max = total.inMilliseconds == 0 ? 1.0 : total.inMilliseconds.toDouble();
                    final value = (position.data ?? Duration.zero).inMilliseconds.toDouble().clamp(0.0, max);
                    String fmt(Duration d) => '${d.inMinutes.remainder(60).toString().padLeft(2, '0')}:${d.inSeconds.remainder(60).toString().padLeft(2, '0')}';
                    return Row(children: [
                      Expanded(child: Slider(value: value, max: max, activeColor: widget.activeTrackColor, inactiveColor: widget.inactiveTrackColor, onChanged: (v) => player.seek(Duration(milliseconds: v.round())))),
                      Text('${fmt(position.data ?? Duration.zero)} / ${fmt(total)}', style: widget.durationTextStyle),
                    ]);
                  },
                ),
              ),
            ]),
          ]),
        ),
      );
}

/// YouTube Player (right/youtubeplayer): youtube_player_iframe.
class FFYoutubePlayer extends StatefulWidget {
  const FFYoutubePlayer({super.key, required this.url, this.width, this.height, this.mute = false, this.showControls = true, this.showFullScreen = true, this.strictRelatedVideos = true, this.pauseOnNavigate = true});
  final String url;
  final double? width;
  final double? height;
  final bool mute;
  final bool showControls;
  final bool showFullScreen;
  final bool strictRelatedVideos;
  /// Pause on Forward Navigation: pauses when a page opens over this one.
  final bool pauseOnNavigate;

  @override
  State<FFYoutubePlayer> createState() => _FFYoutubePlayerState();
}

class _FFYoutubePlayerState extends State<FFYoutubePlayer> {
  late final YoutubePlayerController controller = YoutubePlayerController.fromVideoId(
    videoId: YoutubePlayerController.convertUrlToId(widget.url) ?? '',
    params: YoutubePlayerParams(mute: widget.mute, showControls: widget.showControls, showFullscreenButton: widget.showFullScreen, strictRelatedVideos: widget.strictRelatedVideos),
  );

  Animation<double>? covered;

  // A page opening over this one runs the route's secondary animation forward.
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final route = ModalRoute.of(context)?.secondaryAnimation;
    if (route != covered) {
      covered?.removeStatusListener(coveredChanged);
      covered = route?..addStatusListener(coveredChanged);
    }
  }

  void coveredChanged(AnimationStatus status) {
    if (widget.pauseOnNavigate && status == AnimationStatus.forward) controller.pauseVideo();
  }

  @override
  void dispose() {
    covered?.removeStatusListener(coveredChanged);
    controller.close();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => SizedBox(width: widget.width, height: widget.height, child: YoutubePlayer(controller: controller, aspectRatio: 16 / 9));
}
/// The language names and flags of FlutterFlow's language selector (flutterflow_ui 0.3.1, lib/src/widgets/flutter_flow_language_selector.dart),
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
const Map<String, Object> ffLanguageFlags = {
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

/// The flag of a language, as FlutterFlow's language selector shows it (flutterflow_ui's languageToCountryInfo: a
/// language's country, whose flag emoji emoji_flag_converter makes, or a picture for a language without one); the
/// locale's own country when the table has none.
Widget? ffLanguageFlag(Locale locale, double size) {
  final info = ffLanguageFlags[locale.toString()] ?? ffLanguageFlags[locale.languageCode] ?? locale.countryCode?.toLowerCase();
  if (info is String && info.length == 2) {
    final region = info.toUpperCase();
    return Text(String.fromCharCodes(region.codeUnits.map((c) => c + 127397)), style: TextStyle(fontSize: size));
  }
  if (info is Map) return Image.network(info['flag'] as String, width: size, height: size * 20 / 24);
  return null;
}

const Map<String, String> ffLanguageNames = {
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

/// A language's name as FlutterFlow's language selector shows it (flutterflow_ui's language list: « français »), its
/// code when the list has none.
String ffLanguageName(Locale locale) => ffLanguageNames[locale.toString()] ?? ffLanguageNames[locale.languageCode] ?? locale.toString();

/// WebView (right/webview): webview_flutter, a URL or HTML, optional forced scrolling.
class FFWebView extends StatefulWidget {
  const FFWebView({super.key, required this.url, this.html, this.width, this.height, this.verticalScroll = false, this.horizontalScroll = false, this.bypass = false});
  final String url;
  /// Bypass Domain Restrictions: on the web, the page comes through a CORS proxy (a page that refuses to be framed
  /// shows all the same), as webviewx_plus's urlBypass.
  final bool bypass;
  final String? html;
  final double? width;
  final double? height;
  final bool verticalScroll;
  final bool horizontalScroll;

  @override
  State<FFWebView> createState() => _FFWebViewState();
}

class _FFWebViewState extends State<FFWebView> {
  late final WebViewController controller = WebViewController()..setJavaScriptMode(JavaScriptMode.unrestricted);

  @override
  void initState() {
    super.initState();
    final html = widget.html;
    if (html != null && html.isNotEmpty) {
      controller.loadHtmlString(html);
    } else {
      controller.loadRequest(Uri.parse(kIsWeb && widget.bypass ? 'https://api.codetabs.com/v1/proxy/?quest=${Uri.encodeComponent(widget.url)}' : widget.url));
    }
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: WebViewWidget(controller: controller, gestureRecognizers: {
          if (widget.verticalScroll) Factory<VerticalDragGestureRecognizer>(() => VerticalDragGestureRecognizer()),
          if (widget.horizontalScroll) Factory<HorizontalDragGestureRecognizer>(() => HorizontalDragGestureRecognizer()),
        }),
      );
}

/// The Lottie Animation actions on a Lottie: Play (looping or once, as its Animation Type), Pause, Stop (back to the start).
class FFLottieController {
  AnimationController? _animation;
  bool _repeat = true;
  void play() {
    final animation = _animation;
    if (animation == null || animation.duration == null) return;
    _repeat ? animation.repeat() : animation.forward();
  }

  void pause() => _animation?.stop();
  void stop() {
    _animation?.stop();
    _animation?.reset();
  }
}

/// A Lottie (`builder`) played by its controller: Auto Animate plays it once loaded.
class FFLottieAnimation extends StatefulWidget {
  const FFLottieAnimation({super.key, required this.controller, required this.builder, this.animate = true, this.repeat = true});
  final FFLottieController controller;
  final Widget Function(AnimationController animation, void Function(LottieComposition composition) onLoaded) builder;
  final bool animate;
  final bool repeat;

  @override
  State<FFLottieAnimation> createState() => _FFLottieAnimationState();
}

class _FFLottieAnimationState extends State<FFLottieAnimation> with SingleTickerProviderStateMixin {
  late final AnimationController animation = AnimationController(vsync: this);

  @override
  void initState() {
    super.initState();
    widget.controller._animation = animation;
    widget.controller._repeat = widget.repeat;
  }

  void loaded(LottieComposition composition) {
    animation.duration = composition.duration;
    if (widget.animate) widget.controller.play();
  }

  @override
  void dispose() {
    if (widget.controller._animation == animation) widget.controller._animation = null;
    animation.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.builder(animation, loaded);
}

/// Show Tooltip on Focus: an AlignedTooltipController shown while the tooltip's child has focus.
class FFTooltipOnFocus extends StatefulWidget {
  const FFTooltipOnFocus({super.key, required this.builder});
  final Widget Function(AlignedTooltipController controller) builder;

  @override
  State<FFTooltipOnFocus> createState() => _FFTooltipOnFocusState();
}

class _FFTooltipOnFocusState extends State<FFTooltipOnFocus> {
  final _controller = AlignedTooltipController();

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Focus(
        canRequestFocus: false,
        skipTraversal: true,
        onFocusChange: (focused) => focused ? _controller.showTooltip() : _controller.hideTooltip(),
        child: widget.builder(_controller),
      );
}

/// Google Map (right/googlemap): google_maps_flutter with the panel's settings; the map styles
/// are the original's (Silver, Retro, Dark, Night, Aubergine).
/// The controllers of the maps the Google Map action moves, by widget id.
final Map<String, gm.GoogleMapController> ffGoogleMapControllers = {};

/// Google Map action: the map's camera moves to the place (the original's animateCamera(CameraUpdate.newLatLng…)).
Future<void> ffMoveGoogleMap(String id, LatLng location, {double? zoom}) async {
  final target = gm.LatLng(location.latitude, location.longitude);
  await ffGoogleMapControllers[id]?.animateCamera(zoom == null ? gm.CameraUpdate.newLatLng(target) : gm.CameraUpdate.newLatLngZoom(target, zoom));
}

class FFGoogleMap extends StatefulWidget {
  const FFGoogleMap({super.key, required this.lat, required this.lng, this.zoom = 14.0, this.mapType = gm.MapType.normal, this.style, this.width, this.height, this.interactive = true, this.zooming = true, this.zoomButtons = true, this.gesturePreference = false, this.myLocation = false, this.compass = false, this.toolbar = false, this.traffic = false, this.markers = const <LatLng>[], this.markerHue = gm.BitmapDescriptor.hueViolet, this.markerImage, this.centerOnMarkerTap = true, this.onCameraIdle, this.mapId});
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

  @override
  State<FFGoogleMap> createState() => _FFGoogleMapState();
}

class _FFGoogleMapState extends State<FFGoogleMap> {
  gm.GoogleMapController? _controller;
  gm.BitmapDescriptor? _markerImage;

  @override
  void initState() {
    super.initState();
    _loadMarkerImage();
  }

  @override
  void didUpdateWidget(FFGoogleMap oldWidget) {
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
          onMapCreated: (controller) { _controller = controller; if (widget.mapId != null) ffGoogleMapControllers[widget.mapId!] = controller; },
          initialCameraPosition: gm.CameraPosition(target: gm.LatLng(widget.lat, widget.lng), zoom: widget.zoom),
          mapType: widget.mapType,
          style: widget.style == null ? null : kFFMapStyles[widget.style],
          markers: {
            for (var i = 0; i < widget.markers.length; i++)
              gm.Marker(
                markerId: gm.MarkerId('marker_$i'),
                position: gm.LatLng(widget.markers[i].latitude, widget.markers[i].longitude),
                icon: _markerImage ?? gm.BitmapDescriptor.defaultMarkerWithHue(widget.markerHue),
                onTap: widget.centerOnMarkerTap ? () => _controller?.animateCamera(gm.CameraUpdate.newLatLng(gm.LatLng(widget.markers[i].latitude, widget.markers[i].longitude))) : null,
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
class FFPlace {
  const FFPlace({this.latLng = const LatLng(0.0, 0.0), this.name = '', this.address = '', this.city = '', this.state = '', this.country = '', this.zipCode = ''});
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
class FFPlacePicker extends StatefulWidget {
  const FFPlacePicker({super.key, required this.iOSGoogleMapsApiKey, required this.androidGoogleMapsApiKey, required this.webGoogleMapsApiKey, required this.onSelect, required this.defaultText, this.icon, required this.buttonOptions});
  final String iOSGoogleMapsApiKey;
  final String androidGoogleMapsApiKey;
  final String webGoogleMapsApiKey;
  final Future Function(FFPlace place) onSelect;
  final String defaultText;
  final Widget? icon;
  final FFButtonOptions buttonOptions;

  @override
  State<FFPlacePicker> createState() => _FFPlacePickerState();
}

class _FFPlacePickerState extends State<FFPlacePicker> {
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
    final place = await showModalBottomSheet<FFPlace>(context: context, isScrollControlled: true, builder: (context) => _FFPlaceSearch(apiKey: key));
    if (place == null || !mounted) return;
    setState(() => _selected = place.name);
    await widget.onSelect(place);
  }

  @override
  Widget build(BuildContext context) => FFButtonWidget(onPressed: _pick, text: _selected ?? widget.defaultText, icon: widget.icon, options: widget.buttonOptions);
}

class _FFPlaceSearch extends StatefulWidget {
  const _FFPlaceSearch({required this.apiKey});
  final String apiKey;

  @override
  State<_FFPlaceSearch> createState() => _FFPlaceSearchState();
}

class _FFPlaceSearchState extends State<_FFPlaceSearch> {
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
        setState(() => _error = ffPlacesError(body, response.statusCode));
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
        setState(() => _error = ffPlacesError(body, response.statusCode));
        return;
      }
      Navigator.of(context).pop(ffPlaceOf(body));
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
String ffPlacesError(dynamic body, int status) {
  final error = body is Map ? body['error'] : null;
  final message = error is Map ? error['message'] : null;
  return 'Google Places returned HTTP $status${message == null ? '' : ': $message'}';
}

/// An FFPlace from a Place of Google's Places API (New).
FFPlace ffPlaceOf(Map place) {
  String part(String type) {
    for (final c in place['addressComponents'] as List? ?? const []) {
      if (c is Map && (c['types'] as List? ?? const []).contains(type)) return '${c['longText'] ?? ''}';
    }
    return '';
  }
  final location = place['location'] is Map ? place['location'] as Map : const {};
  final lat = location['latitude'];
  final lng = location['longitude'];
  return FFPlace(
    latLng: LatLng(lat is num ? lat.toDouble() : 0.0, lng is num ? lng.toDouble() : 0.0),
    name: '${(place['displayName'] as Map?)?['text'] ?? ''}',
    address: '${place['formattedAddress'] ?? ''}',
    city: part('locality'),
    state: part('administrative_area_level_1'),
    country: part('country'),
    zipCode: part('postal_code'),
  );
}

/// PDF Viewer (right/pdfviewer): pdfx's PdfViewPinch on the network file (internet_file) or the
/// asset; Horizontal Scroll turns the pages sideways. On the web, with Use Proxy, the file's URL
/// goes after a proxy: the custom one, else FlutterFlow's proxy of the app user's region (from the
/// device's time zone offset: the Americas, Asia and Oceania, the rest EMEA).
class FFPdfViewer extends StatefulWidget {
  const FFPdfViewer({super.key, required this.path, this.isAsset = false, this.width, this.height, this.horizontal = false, this.useProxy = true, this.proxyUrl});
  final String path;
  final bool isAsset;
  final double? width;
  final double? height;
  final bool horizontal;
  final bool useProxy;
  final String? proxyUrl;

  @override
  State<FFPdfViewer> createState() => _FFPdfViewerState();
}

class _FFPdfViewerState extends State<FFPdfViewer> {
  static const regionalProxies = ['https://us-central1-flutterflowcors.cloudfunctions.net/corsAmericas?url=', 'https://europe-west1-flutterflowcors.cloudfunctions.net/corsEMEA?url=', 'https://asia-southeast1-flutterflowcors.cloudfunctions.net/corsAsia?url='];

  String get proxy {
    final custom = widget.proxyUrl ?? '';
    if (custom.isNotEmpty) return custom;
    final hours = DateTime.now().timeZoneOffset.inHours;
    return regionalProxies[hours <= -3 ? 0 : hours >= 5 ? 2 : 1];
  }

  late final PdfControllerPinch controller = PdfControllerPinch(
    document: widget.isAsset
        ? PdfDocument.openAsset(widget.path)
        : PdfDocument.openData(InternetFile.get(kIsWeb && widget.useProxy ? '$proxy${Uri.encodeComponent(widget.path)}' : widget.path)),
  );

  @override
  void dispose() {
    controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: PdfViewPinch(controller: controller, scrollDirection: widget.horizontal ? Axis.horizontal : Axis.vertical),
      );
}

/// A chat's look (ChatPage, GenUI Chat): sample bubbles and the message input. FlutterFlow's chat service isn't
/// exported: a message sent here only joins the bubbles on this device.
class FFChat extends StatefulWidget {
  const FFChat({super.key, this.ai = false, required this.hintText, this.bubbleColor, this.height});
  /// A GenUI Chat (its "✦ AI assistant" header), else a ChatPage.
  final bool ai;
  /// Input hint: the message input's hint.
  final String hintText;
  /// Bubble Color: the user's bubbles and the send button.
  final Color? bubbleColor;
  final double? height;

  @override
  State<FFChat> createState() => _FFChatState();
}

class _FFChatState extends State<FFChat> {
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
    final theme = FlutterFlowTheme.of(context);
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

/// Where AdMob runs: Android and iOS.
bool get ffAdMobSupported => !kIsWeb && (Platform.isAndroid || Platform.isIOS);

/// Starts the Mobile Ads SDK with the project's AdMob settings (Child-directed setting, Users under the age of
/// consent, Ad content filtering); nothing where AdMob doesn't run.
void ffAdMobInitialize({bool childDirected = false, bool underAgeOfConsent = false, String? maxAdContentRating}) {
  if (!ffAdMobSupported) return;
  MobileAds.instance.updateRequestConfiguration(RequestConfiguration(
    tagForChildDirectedTreatment: childDirected ? TagForChildDirectedTreatment.yes : null,
    tagForUnderAgeOfConsent: underAgeOfConsent ? TagForUnderAgeOfConsent.yes : null,
    maxAdContentRating: maxAdContentRating,
  ));
  MobileAds.instance.initialize();
}

/// AdBanner: an AdMob banner (Google's test banner while showsTestAd).
class FlutterFlowAdBanner extends StatefulWidget {
  const FlutterFlowAdBanner({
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
  State<FlutterFlowAdBanner> createState() => _FlutterFlowAdBannerState();
}

class _FlutterFlowAdBannerState extends State<FlutterFlowAdBanner> {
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
    if (!ffAdMobSupported || adUnitId == null) return;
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
    if (!ffAdMobSupported) {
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
        : await AdSize.getAnchoredAdaptiveBannerAdSize(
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
