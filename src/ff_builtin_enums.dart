// FlutterFlow's built-in scroll direction for the exported app (the original generates
// lib/«support_dir»/«builtin_enums_file» with the same names). Written for the rebuild.
import 'package:flutter/rendering.dart' show ScrollDirection;

/// The direction a list is scrolling, named after the list's ends.
enum «scroll_direction» { idle, towardStart, towardEnd }

extension «scroll_direction_from_flutter» on ScrollDirection {
  /// Flutter's [ScrollDirection.forward] heads back to the first item; [ScrollDirection.reverse]
  /// heads on to the last one.
  «scroll_direction» get «scroll_direction_getter» => switch (this) {
        ScrollDirection.idle => «scroll_direction».idle,
        ScrollDirection.forward => «scroll_direction».towardStart,
        ScrollDirection.reverse => «scroll_direction».towardEnd,
      };
}
