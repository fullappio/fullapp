// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

Future<int> userCreditsUpdate(
  int? usercredits,
  int? mediacredits,
) async {
  // Add your function code here!
  if (usercredits != null && mediacredits != null) {
    return usercredits - mediacredits;
  } else {
    return Future.value(null);
  }
}