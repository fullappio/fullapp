import 'dart:math';

import 'package:firebase_analytics/firebase_analytics.dart';

const kMaxEventNameLength = 40;
const kMaxParameterLength = 100;

/// The original's logFirebaseEvent (lib/backend/firebase_analytics/analytics.dart).
void logFirebaseEvent(String eventName, {Map<String?, dynamic>? parameters}) {
  // https://firebase.google.com/docs/reference/cpp/group/event-names
  assert(eventName.length <= kMaxEventNameLength);

  parameters ??= {};
  // Firebase Analytics only accepts strings and numbers, at most 100 characters.
  final params = <String, Object>{};
  parameters.forEach((key, value) {
    if (key == null || value == null) return;
    final v = value is num ? value : value.toString();
    params[key] = v is String ? v.substring(0, min(v.length, kMaxParameterLength)) : v;
  });
  FirebaseAnalytics.instance.logEvent(name: eventName, parameters: params);
}
