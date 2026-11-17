// Lays out the cases of a cases JSON with Flutter's TextPainter (what Text / RenderParagraph does) and dumps the
// metrics compared by src/text_engine/tests.rs. Inter comes from the editor's assets (the google_fonts 6.3.3 files).
//
// Case fields: id, text, size, weight, maxWidth (null = unbounded), letterSpacing, height (null = none), even
// (leadingDistribution), maxLines, ellipsis, align; optional: minWidth, italic, wordSpacing, textScale, strut
// {family, fontSize, height, leading, forceHeight}, heightBehavior [applyHeightToFirstAscent, applyHeightToLastDescent],
// spans [{text, size?, weight?, letterSpacing?, height?}] (children of the root span), relayoutFirst (a width, or
// "inf", the painter is laid out at first, to exercise TextPainter's layout cache).
import 'dart:convert';
import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/painting.dart';
import 'package:flutter/services.dart';

Future<void> load(String fonts, String family, List<String> files) async {
  final loader = FontLoader(family);
  for (final f in files) {
    final bytes = File('$fonts/$f').readAsBytesSync();
    loader.addFont(Future.value(ByteData.view(bytes.buffer)));
  }
  await loader.load();
}

FontWeight weight(int w) => FontWeight.values.firstWhere((x) => x.value == w);

TextAlign align(String a) => switch (a) {
      'center' => TextAlign.center,
      'right' => TextAlign.right,
      'justify' => TextAlign.justify,
      _ => TextAlign.left,
    };

double? d(Object? v) => (v as num?)?.toDouble();

/// Loads Inter from [fontsDir], lays out every case of [casesPath] and returns the metrics as JSON.
Future<String> dumpAll(String casesPath, String fontsDir) async {
  await load(fontsDir, 'Inter', ['Inter-Regular.ttf', 'Inter-SemiBold.ttf', 'Inter-Bold.ttf']);
  final cases = jsonDecode(File(casesPath).readAsStringSync()) as List;
  final out = <Map<String, Object?>>[];
  for (final c in cases.cast<Map<String, dynamic>>()) {
    final style = TextStyle(
      fontFamily: 'Inter',
      fontSize: d(c['size']),
      fontWeight: weight(c['weight'] as int),
      fontStyle: c['italic'] == true ? FontStyle.italic : null,
      letterSpacing: d(c['letterSpacing']),
      wordSpacing: d(c['wordSpacing']),
      height: d(c['height']),
      leadingDistribution: c['even'] == true ? TextLeadingDistribution.even : TextLeadingDistribution.proportional,
    );
    final spans = (c['spans'] as List?)?.cast<Map<String, dynamic>>();
    final text = c['text'] as String;
    final span = TextSpan(
      text: text,
      style: style,
      children: spans == null
          ? null
          : [
              for (final s in spans)
                TextSpan(
                  text: s['text'] as String,
                  style: TextStyle(
                    fontSize: d(s['size']),
                    fontWeight: s['weight'] == null ? null : weight(s['weight'] as int),
                    letterSpacing: d(s['letterSpacing']),
                    height: d(s['height']),
                  ),
                ),
            ],
    );
    final fullText = span.toPlainText();
    final minWidth = d(c['minWidth']) ?? 0.0;
    final maxWidth = d(c['maxWidth']) ?? double.infinity;
    final maxLines = c['maxLines'] as int?;
    final ellipsis = c['ellipsis'] == true ? '…' : null;
    final ta = align(c['align'] as String);
    final scaler = TextScaler.linear(d(c['textScale']) ?? 1.0);
    final s = c['strut'] as Map<String, dynamic>?;
    final strut = s == null
        ? null
        : StrutStyle(
            fontFamily: s['family'] as String?,
            fontSize: d(s['fontSize']),
            height: d(s['height']),
            leading: d(s['leading']),
            forceStrutHeight: s['forceHeight'] as bool?,
          );
    final hb = (c['heightBehavior'] as List?)?.cast<bool>();
    final heightBehavior =
        hb == null ? null : TextHeightBehavior(applyHeightToFirstAscent: hb[0], applyHeightToLastDescent: hb[1]);
    final painter = TextPainter(
      text: span,
      textDirection: TextDirection.ltr,
      textAlign: ta,
      maxLines: maxLines,
      ellipsis: ellipsis,
      textScaler: scaler,
      strutStyle: strut,
      textHeightBehavior: heightBehavior,
    );
    final first = c['relayoutFirst'];
    if (first != null) painter.layout(maxWidth: first == 'inf' ? double.infinity : (first as num).toDouble());
    painter.layout(minWidth: minWidth, maxWidth: maxWidth);
    // The same paragraph built by hand (as TextPainter._createParagraph does), for line starts and boxes.
    final builder = ui.ParagraphBuilder(style.getParagraphStyle(
      textAlign: ta,
      textDirection: TextDirection.ltr,
      textScaler: scaler,
      maxLines: maxLines,
      ellipsis: ellipsis,
      strutStyle: strut,
      textHeightBehavior: heightBehavior,
    ));
    span.build(builder, textScaler: scaler);
    final para = builder.build();
    final layoutWidth = (maxWidth.isFinite || ta == TextAlign.left) ? maxWidth : painter.maxIntrinsicWidth;
    para.layout(ui.ParagraphConstraints(width: layoutWidth));
    final starts = <int>[];
    var last = -1;
    for (var i = 0; i < fullText.length; i++) {
      final n = para.getLineNumberAt(i);
      if (n != null && n != last) {
        starts.add(i);
        last = n;
      }
    }
    final lines = painter.computeLineMetrics();
    out.add({
      'id': c['id'],
      'width': painter.width,
      'height': painter.height,
      'paraHeight': para.height,
      'longestLine': para.longestLine,
      'minIntrinsicWidth': painter.minIntrinsicWidth,
      'maxIntrinsicWidth': painter.maxIntrinsicWidth,
      'alphabeticBaseline': para.alphabeticBaseline,
      'didExceedMaxLines': painter.didExceedMaxLines,
      'lineCount': lines.length,
      'lineStarts': starts,
      'lines': [
        for (final l in lines)
          {
            'width': l.width,
            'left': l.left,
            'baseline': l.baseline,
            'ascent': l.ascent,
            'descent': l.descent,
            'height': l.height,
            'hardBreak': l.hardBreak,
          }
      ],
      'boxes': [
        for (final b in para.getBoxesForRange(0, fullText.length)) [b.left, b.top, b.right, b.bottom]
      ],
    });
    painter.dispose();
    para.dispose();
  }
  return const JsonEncoder.withIndent(' ').convert(out);
}
