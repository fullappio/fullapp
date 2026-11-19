// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_state.dart';
import '/app_constants.dart';
import '/backend/schema/structs/user_struct.dart';

import 'package:http/http.dart' as http;
import 'dart:convert';

Future<bool> userCreditsCheck(
  String bearer,
  int requiredCredits,
) async {
  if (bearer.isEmpty) {
    debugPrint('[CREDITS] ❌ Bearer token vide');
    return false;
  }

  List<String> extractList(dynamic raw) {
    if (raw is List) {
      return raw
          .map((e) => e.toString())
          .where((s) => s.isNotEmpty)
          .toSet()
          .toList();
    }
    if (raw is String && raw.isNotEmpty) {
      try {
        final parsed = jsonDecode(raw);
        if (parsed is List) {
          return (parsed as List)
              .map((e) => e.toString())
              .where((s) => s.isNotEmpty)
              .toSet()
              .toList();
        }
      } catch (_) {}
    }
    return <String>[];
  }

  String safeStr(dynamic v) => v?.toString() ?? '';
  int safeInt(dynamic v) =>
      v is int ? v : (int.tryParse(v?.toString() ?? '') ?? 0);
  bool safeBool(dynamic v) => v == true || v == 1 || v == 'true';

  try {
    debugPrint(
        '[CREDITS] 🔍 Vérification serveur (requis: $requiredCredits)...');

    // ── Appel serveur (le calcul est fait côté serveur) ───────────────────
    final response = await http
        .post(
          Uri.parse('${FFAppConstants.gatewayUrl}/users/credits-check'),
          headers: {
            'Content-Type': 'application/json',
            'Authorization': 'Bearer $bearer',
          },
          body: jsonEncode({'required_credits': requiredCredits}),
        )
        .timeout(const Duration(seconds: 15));

    if (response.statusCode == 200) {
      final data = jsonDecode(response.body) as Map<String, dynamic>;
      final creditsDisponible = data['creditsDisponible'] == true;
      final currentCredits = data['credits'] as int? ?? 0;

      debugPrint(
        '[CREDITS] ${creditsDisponible ? "✅" : "❌"} '
        'Crédits DB: $currentCredits / requis: $requiredCredits '
        '→ creditsDisponible: $creditsDisponible',
      );

      // Met à jour GET /users/me pour avoir le UserStruct complet
      final userRes = await http.get(
        Uri.parse('${FFAppConstants.gatewayUrl}/users/me'),
        headers: {
          'Content-Type': 'application/json',
          'Authorization': 'Bearer $bearer',
        },
      ).timeout(const Duration(seconds: 15));

      if (userRes.statusCode == 200) {
        final userData = jsonDecode(userRes.body) as Map<String, dynamic>;

        final userStruct = UserStruct(
          userId: safeStr(userData['userId']),
          email: safeStr(userData['email']),
          isAnonymous: safeBool(userData['isAnonymous']),
          deviceId: safeStr(userData['deviceId']),
          premium: safeBool(userData['premium']),
          subscription: safeBool(userData['subscription']),
          credits: safeInt(userData['credits']),
          language: safeStr(userData['language']),
          operatingSystem: safeStr(userData['operatingSystem']),
          onBoarding: safeBool(userData['onBoarding']),
          fcmToken: safeStr(userData['fcmToken']),
          createdAt: safeStr(userData['createdAt']),
          customVocals: extractList(userData['customVocals']),
          customCategories: extractList(userData['customCategories']),
        );

        FFAppState().authUserData = userStruct;
        FFAppState().userVocals = extractList(userData['customVocals']);
        FFAppState().userCategories = extractList(userData['customCategories']);
      }

      return creditsDisponible;
    }

    debugPrint('[CREDITS] ❌ Erreur ${response.statusCode}: ${response.body}');
    return false;
  } catch (e) {
    debugPrint('[CREDITS] ❌ Erreur réseau: $e');
    return false;
  }
}