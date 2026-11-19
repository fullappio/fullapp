// Automatic FullApp imports
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_state.dart';
import '/app_constants.dart';
import '/backend/schema/structs/app_paywall_struct.dart';

import 'package:http/http.dart' as http;
import 'dart:convert';

Future<AppPaywallStruct?> appGetPaywall(String bearerAuth) async {
  try {
    final response = await http.get(
      Uri.parse('${AppConstants.gatewayUrl}/settings/active'),
      headers: {
        'Authorization': 'Bearer $bearerAuth',
        'Content-Type': 'application/json',
      },
    ).timeout(const Duration(seconds: 15));

    if (response.statusCode == 200) {
      final settingsJson = jsonDecode(response.body);
      final paywallJson = settingsJson['paywall_json'];
      if (paywallJson == null) return null;

      // Create the struct using the JSON map
      final struct = AppPaywallStruct(
        appWall: paywallJson['app_wall'] is int
            ? paywallJson['app_wall']
            : int.tryParse(paywallJson['app_wall'].toString()) ?? 0,
        appStoreWeeklyId: paywallJson['app_store_weekly_id']?.toString() ?? '',
        appStoreMonthlyId:
            paywallJson['app_store_monthly_id']?.toString() ?? '',
        appStoreYearlyId: paywallJson['app_store_yearly_id']?.toString() ?? '',
        playStoreWeeklyId:
            paywallJson['play_store_weekly_id']?.toString() ?? '',
        playStoreMonthlyId:
            paywallJson['play_store_monthly_id']?.toString() ?? '',
        playStoreYearlyId:
            paywallJson['play_store_yearly_id']?.toString() ?? '',
      );

      // Assign to AppState (if appWall state exists)
      try {
        AppState.instance.appWall = struct.appWall;
      } catch (_) {}

      return struct;
    }
    return null;
  } catch (e) {
    return null;
  }
}