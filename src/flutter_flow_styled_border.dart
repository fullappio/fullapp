// A box border that can be solid, dotted, dashed or dash-dotted, for the focus border and the
// Container's Border Style of the exported app, on all sides or some (the original generates
// lib/flutter_flow/flutter_flow_styled_border.dart with the same names). Written for the rebuild.
import 'dart:math' as math;

import 'package:flutter/material.dart';

enum FlutterFlowDashStyle { solid, dotted, dashed, dashDotted }

class FlutterFlowStyledBorder extends BoxBorder {
  const FlutterFlowStyledBorder({
    this.side = const BorderSide(),
    this.style = FlutterFlowDashStyle.solid,
    this.dashLength,
    this.dashGap,
    this.showTop = true,
    this.showRight = true,
    this.showBottom = true,
    this.showLeft = true,
  });

  final BorderSide side;
  final FlutterFlowDashStyle style;
  final double? dashLength;
  final double? dashGap;
  final bool showTop;
  final bool showRight;
  final bool showBottom;
  final bool showLeft;

  bool get _allSides => showTop && showRight && showBottom && showLeft;

  @override
  BorderSide get top => showTop ? side : BorderSide.none;

  @override
  BorderSide get bottom => showBottom ? side : BorderSide.none;

  @override
  bool get isUniform => _allSides;

  @override
  EdgeInsetsGeometry get dimensions => EdgeInsets.fromLTRB(
        showLeft ? side.width : 0,
        showTop ? side.width : 0,
        showRight ? side.width : 0,
        showBottom ? side.width : 0,
      );

  @override
  ShapeBorder scale(double t) => FlutterFlowStyledBorder(
        side: side.scale(t),
        style: style,
        dashLength: dashLength == null ? null : dashLength! * t,
        dashGap: dashGap == null ? null : dashGap! * t,
        showTop: showTop,
        showRight: showRight,
        showBottom: showBottom,
        showLeft: showLeft,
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
    if (!_allSides) {
      // Some sides only: each shown side is a straight line along the box.
      if (showTop) {
        path..moveTo(inner.left, inner.top)..lineTo(inner.right, inner.top);
      }
      if (showRight) {
        path..moveTo(inner.right, inner.top)..lineTo(inner.right, inner.bottom);
      }
      if (showBottom) {
        path..moveTo(inner.right, inner.bottom)..lineTo(inner.left, inner.bottom);
      }
      if (showLeft) {
        path..moveTo(inner.left, inner.bottom)..lineTo(inner.left, inner.top);
      }
    } else if (shape == BoxShape.circle) {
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
