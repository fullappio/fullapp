// A box border that can be solid, dotted, dashed or dash-dotted, for the focus border of the
// exported app (the original generates lib/flutter_flow/flutter_flow_styled_border.dart with the
// same names). Written for the rebuild.
import 'dart:math' as math;

import 'package:flutter/material.dart';

enum FlutterFlowDashStyle { solid, dotted, dashed, dashDotted }

class FlutterFlowStyledBorder extends BoxBorder {
  const FlutterFlowStyledBorder({
    this.side = const BorderSide(),
    this.style = FlutterFlowDashStyle.solid,
    this.dashLength,
    this.dashGap,
  });

  final BorderSide side;
  final FlutterFlowDashStyle style;
  final double? dashLength;
  final double? dashGap;

  @override
  BorderSide get top => side;

  @override
  BorderSide get bottom => side;

  @override
  bool get isUniform => true;

  @override
  EdgeInsetsGeometry get dimensions => EdgeInsets.all(side.width);

  @override
  ShapeBorder scale(double t) => FlutterFlowStyledBorder(
        side: side.scale(t),
        style: style,
        dashLength: dashLength == null ? null : dashLength! * t,
        dashGap: dashGap == null ? null : dashGap! * t,
      );

  @override
  void paint(
    Canvas canvas,
    Rect rect, {
    TextDirection? textDirection,
    BoxShape shape = BoxShape.rectangle,
    BorderRadius? borderRadius,
  }) {
    if (side.style == BorderStyle.none || side.width <= 0) {
      return;
    }
    final paint = side.toPaint();
    final inner = rect.deflate(side.width / 2);
    final path = Path();
    if (shape == BoxShape.circle) {
      path.addOval(Rect.fromCircle(center: inner.center, radius: inner.shortestSide / 2));
    } else if (borderRadius != null) {
      path.addRRect(borderRadius.toRRect(inner));
    } else {
      path.addRect(inner);
    }
    if (style == FlutterFlowDashStyle.solid) {
      canvas.drawPath(path, paint);
      return;
    }
    // Dots are as long as the line is thick; dashes use their length; dash-dot alternates.
    final dot = side.width;
    final dash = dashLength ?? side.width * 3;
    final gap = dashGap ?? side.width * 2;
    final pattern = switch (style) {
      FlutterFlowDashStyle.dotted => [dot, gap],
      FlutterFlowDashStyle.dashed => [dash, gap],
      _ => [dash, gap, dot, gap],
    };
    for (final metric in path.computeMetrics()) {
      var distance = 0.0;
      var i = 0;
      while (distance < metric.length) {
        final length = pattern[i % pattern.length];
        if (i.isEven) {
          canvas.drawPath(metric.extractPath(distance, math.min(distance + length, metric.length)), paint);
        }
        distance += length;
        i++;
      }
    }
  }
}
