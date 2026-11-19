// Runtime support for configured Set from Variable bindings.
import 'dart:convert';
export 'dart:convert' show jsonDecode;
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'package:intl/intl.dart';
export 'package:flutter/foundation.dart' show kIsWeb, kDebugMode, defaultTargetPlatform, TargetPlatform;

final _random = math.Random();
int «random_int»(num min, num max) {
  final low = min.ceil(); final high = max.floor();
  if (high < low) throw ArgumentError('Min must be <= Max');
  return _random.nextInt(high - low + 1) + low;
}
double «random_double»(num min, num max) {
  if (max < min) throw ArgumentError('Min must be <= Max');
  return min + _random.nextDouble() * (max - min);
}
String «random_string»(int min, int max, bool lower, bool upper, bool digits) {
  final chars = '${lower ? 'abcdefghijklmnopqrstuvwxyz' : ''}${upper ? 'ABCDEFGHIJKLMNOPQRSTUVWXYZ' : ''}${digits ? '0123456789' : ''}';
  if (chars.isEmpty || min < 0 || max < min || max > 10000) throw ArgumentError('Invalid random string parameters');
  return List.generate(«random_int»(min, max), (_) => chars[_random.nextInt(chars.length)]).join();
}
// Original RandomDataModule.contribute, 0x1058014 (7.2.41).
const _ffFirstNames = /*FF_FIRST_NAMES*/;
const _ffLastNames = /*FF_LAST_NAMES*/;
String «random_name»(String type) => [
  if (type != 'Last Name') _ffFirstNames[_random.nextInt(_ffFirstNames.length)],
  if (type != 'First Name') _ffLastNames[_random.nextInt(_ffLastNames.length)],
].join(' ');
String «random_image»(int width, int height) => 'https://picsum.photos/seed/${_random.nextInt(1000)}/$width/$height';
Color «random_color»() => Color.fromARGB(255, _random.nextInt(255), _random.nextInt(255), _random.nextInt(255));
DateTime «random_date»([DateTime? start, DateTime? end]) {
  if (start == null || end == null) return DateTime.fromMillisecondsSinceEpoch(«random_int»(0, 1735689600) * 1000);
  // Compatibility for previously saved local date-range bindings.
  return DateTime.fromMillisecondsSinceEpoch(start.millisecondsSinceEpoch +
      (_random.nextDouble() * (end.millisecondsSinceEpoch - start.millisecondsSinceEpoch + 1)).floor());
}
String «format_date»(DateTime date, String pattern) => DateFormat(pattern).format(date);
dynamic «list_item»(dynamic value, int index) {
  if (value is! List || value.isEmpty) return null;
  final position = index == -1 ? value.length - 1 : index;
  return position >= 0 && position < value.length ? value[position] : null;
}
dynamic «json_field»(dynamic value, String path) {
  final parts = path.replaceFirst(RegExp(r'^\$\.?'), '').replaceAll('[', '.').replaceAll(']', '').split('.').where((part) => part.isNotEmpty);
  for (final part in parts) {
    if (value is Map) { value = value[part]; }
    else if (value is List) { value = «list_item»(value, int.tryParse(part) ?? -2); }
    else { return null; }
  }
  return value;
}

class «variable_route_observer» extends NavigatorObserver {
  final _stack = <Route<dynamic>>[];
  List<String> get routes => _stack.map((r) => r.settings.name ?? '/').toList();
  @override
  void didPush(Route<dynamic> route, Route<dynamic>? previousRoute) { _stack.add(route); }
  @override
  void didPop(Route<dynamic> route, Route<dynamic>? previousRoute) { _stack.remove(route); }
  @override
  void didRemove(Route<dynamic> route, Route<dynamic>? previousRoute) { _stack.remove(route); }
  @override
  void didReplace({Route<dynamic>? newRoute, Route<dynamic>? oldRoute}) {
    final index = _stack.indexOf(oldRoute!);
    if (index >= 0) { if (newRoute == null) { _stack.removeAt(index); } else { _stack[index] = newRoute; } }
  }
}
final «route_observer» = «variable_route_observer»();
