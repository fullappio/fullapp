// Automatic FullApp imports
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_constants.dart';

import 'package:http/http.dart' as http;
import 'dart:convert';

Future<bool> appCheckUpdate(String bearerAuth) async {
  try {
    final response = await http.get(
      Uri.parse('${AppConstants.gatewayUrl}/settings/active'),
      headers: {
        'Authorization': 'Bearer $bearerAuth',
        'Content-Type': 'application/json',
      },
    ).timeout(const Duration(seconds: 15));

    if (response.statusCode == 200) {
      final data = jsonDecode(response.body);
      final bool forceUpdate = data['force_update'] == true;
      final bool isMainVersion = data['main_version'] == true;

      return forceUpdate && isMainVersion;
    }
    return false;
  } catch (e) {
    return false;
  }
}