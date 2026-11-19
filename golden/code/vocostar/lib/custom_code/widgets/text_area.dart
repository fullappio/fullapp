// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/widgets/index.dart'; // Imports other custom widgets
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom widget code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

class TextArea extends StatefulWidget {
  const TextArea({
    super.key,
    this.width,
    this.height,
    this.minLines,
    this.maxLines,
    this.maxLength,
    this.initialValue,
    this.fontSize,
    this.fontColor,
    this.fillColor,
    this.borderColor,
    this.borderWidth,
    this.borderRadius,
    this.onChange,
    this.onCountChange,
  });

  final double? width;
  final double? height;
  final int? minLines;
  final int? maxLines;
  final int? maxLength;
  final String? initialValue;
  final double? fontSize;
  final Color? fontColor;
  final Color? fillColor;
  final Color? borderColor;
  final double? borderWidth;
  final double? borderRadius;
  final Future Function(String? value)? onChange;
  final Future Function(int? count)? onCountChange;

  @override
  State<TextArea> createState() => _TextAreaState();
}

class _TextAreaState extends State<TextArea> {
  late TextEditingController _controller;

  @override
  void initState() {
    super.initState();
    _controller = TextEditingController();
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    int currentLength = _controller.text.length;
    int maxLength = widget.maxLength ?? 500;

    // Récupération du style de corps de texte par défaut de ton thème FF
    // Cela garantit que la famille de police ET le lissage sont identiques.
    TextStyle baseStyle = FlutterFlowTheme.of(context).bodyMedium.override(
          fontFamily: FlutterFlowTheme.of(context).bodyMediumFamily,
          color: widget.fontColor ?? FlutterFlowTheme.of(context).primaryText,
          fontSize: widget.fontSize,
          useGoogleFonts:
              true, // Force le chargement correct si tu utilises Google Fonts
        );

    final OutlineInputBorder commonBorder = OutlineInputBorder(
      borderRadius: BorderRadius.circular(widget.borderRadius ?? 8.0),
      borderSide: BorderSide(
        color: widget.borderColor ?? Colors.grey,
        width: widget.borderWidth ?? 1.0,
      ),
    );

    return SizedBox(
      width: widget.width,
      height: widget.height,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.end,
        children: [
          Expanded(
            child: TextField(
              controller: _controller,
              minLines: widget.minLines ?? 3,
              maxLines: widget.maxLines ?? 5,
              maxLength: widget.maxLength,
              style: baseStyle, // Utilisation du style hérité de FF
              decoration: InputDecoration(
                hintText: widget.initialValue,
                hintStyle: baseStyle.copyWith(
                  color: baseStyle.color?.withOpacity(0.4),
                ),
                fillColor: widget.fillColor ?? Colors.transparent,
                filled: true,
                counterText: "",
                enabledBorder: commonBorder,
                focusedBorder: commonBorder,
                contentPadding: const EdgeInsets.all(12.0),
              ),
              onChanged: (value) async {
                setState(() {});
                if (widget.onChange != null) {
                  await widget.onChange!(value);
                }
                if (widget.onCountChange != null) {
                  await widget.onCountChange!(value.length);
                }
              },
            ),
          ),
          Padding(
            padding: const EdgeInsets.only(top: 6.0, right: 4.0),
            child: Text(
              '$currentLength / $maxLength',
              style: baseStyle.copyWith(
                fontSize: 12.0,
                fontWeight: FontWeight.w500,
                color: currentLength >= maxLength
                    ? Colors.red
                    : baseStyle.color?.withOpacity(0.6),
              ),
            ),
          ),
        ],
      ),
    );
  }
}