// FlutterFlow's built-in scroll direction for the exported app (the original generates
// lib/flutter_flow/ff_builtin_enums.dart with the same names). Written for the rebuild.
import 'package:flutter/rendering.dart' show ScrollDirection;

/// The direction a list is scrolling, named after the list's ends.
enum FFScrollDirection { idle, towardStart, towardEnd }

extension FFScrollDirectionFromFlutter on ScrollDirection {
  /// Flutter's [ScrollDirection.forward] heads back to the first item; [ScrollDirection.reverse]
  /// heads on to the last one.
  FFScrollDirection get ffScrollDirection => switch (this) {
        ScrollDirection.idle => FFScrollDirection.idle,
        ScrollDirection.forward => FFScrollDirection.towardStart,
        ScrollDirection.reverse => FFScrollDirection.towardEnd,
      };
}
