// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_constants.dart';

import 'package:http/http.dart' as http;
import 'dart:convert';

Future<bool> appCheckMaintenance(String bearerAuth) async {
  try {
    final response = await http.get(
      Uri.parse('${FFAppConstants.gatewayUrl}/settings/active'),
      headers: {
        'Authorization': 'Bearer $bearerAuth',
        'Content-Type': 'application/json',
      },
    ).timeout(const Duration(seconds: 15));

    if (response.statusCode == 200) {
      final data = jsonDecode(response.body);
      final bool isMaintenance = data['maintenance'] == true;
      final bool isMainVersion = data['main_version'] == true;

      return isMaintenance && isMainVersion;
    }
    return false;
  } catch (e) {
    return false;
  }
}