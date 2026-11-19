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
import 'dart:collection';

// ===========================================================================

Future<bool> userUpdateMe(
  String bearerToken,
  String? fcmToken,
  String? language,
  String? operatingSystem,
  bool? onBoarding,
  List<String>? customVocals,
  List<String>? customCategories,
) async {
  if (bearerToken.isEmpty) {
    debugPrint('[UserMe] ❌ bearerToken vide');
    return false;
  }

  // ── Construit le body JSON partiel (seulement les champs non-null) ─────────
  final body = <String, dynamic>{};
  if (fcmToken != null) body['fcm_token'] = fcmToken;
  if (language != null) body['language'] = language;
  if (operatingSystem != null) body['operating_system'] = operatingSystem;
  if (onBoarding != null) body['on_boarding'] = onBoarding;
  if (customVocals != null) body['custom_vocals'] = customVocals;
  if (customCategories != null) body['custom_categories'] = customCategories;

  if (body.isEmpty) {
    debugPrint('[UserMe] ⚠️ Aucun champ à mettre à jour');
    return true;
  }

  debugPrint('[UserMe] PATCH /users/me — champs: ${body.keys.join(', ')}');

  try {
    final response = await http
        .patch(
          Uri.parse('${FFAppConstants.gatewayUrl}/users/me'),
          headers: {
            'Authorization': 'Bearer $bearerToken',
            'Content-Type': 'application/json',
          },
          body: jsonEncode(body),
        )
        .timeout(const Duration(seconds: 15));

    if (response.statusCode == 200) {
      final data = jsonDecode(response.body) as Map<String, dynamic>;

      // ── Helpers de désérialisation ────────────────────────────────────────
      List<String> extractList(dynamic raw) {
        if (raw is List) {
          final items = raw.map((e) => e.toString()).where((s) => s.isNotEmpty);
          return List<String>.from(LinkedHashSet<String>.from(items));
        }
        if (raw is String && raw.isNotEmpty) {
          try {
            final parsed = jsonDecode(raw);
            if (parsed is List) {
              final items =
                  parsed.map((e) => e.toString()).where((s) => s.isNotEmpty);
              return List<String>.from(LinkedHashSet<String>.from(items));
            }
          } catch (_) {}
        }
        return <String>[];
      }

      String safeStr(dynamic v) => v?.toString() ?? '';
      int safeInt(dynamic v) =>
          v is int ? v : (int.tryParse(v?.toString() ?? '') ?? 0);
      bool safeBool(dynamic v) => v == true || v == 1 || v == 'true';

      // ── Met à jour le UserStruct complet dans FFAppState ──────────────────
      final userStruct = UserStruct(
        userId: safeStr(data['userId']),
        email: safeStr(data['email']),
        isAnonymous: safeBool(data['isAnonymous']),
        deviceId: safeStr(data['deviceId']),
        premium: safeBool(data['premium']),
        subscription: safeBool(data['subscription']),
        credits: safeInt(data['credits']),
        language: safeStr(data['language']),
        operatingSystem: safeStr(data['operatingSystem']),
        onBoarding: safeBool(data['onBoarding']),
        fcmToken: safeStr(data['fcmToken']),
        createdAt: safeStr(data['createdAt']),
        customVocals: extractList(data['customVocals']),
        customCategories: extractList(data['customCategories']),
      );

      FFAppState().authUserData = userStruct;
      FFAppState().userVocals = extractList(data['customVocals']);
      FFAppState().userCategories = extractList(data['customCategories']);

      debugPrint('[UserMe] ✅ Mis à jour — ${body.keys.join(', ')}');
      return true;
    }

    debugPrint('[UserMe] ❌ Erreur ${response.statusCode}: ${response.body}');
    return false;
  } catch (e) {
    debugPrint('[UserMe] ❌ Erreur réseau: $e');
    return false;
  }
}