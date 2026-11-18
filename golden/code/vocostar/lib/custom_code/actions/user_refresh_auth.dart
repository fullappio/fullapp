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

Future<bool> userRefreshAuth() async {
  // ── 1. Le token est-il encore valide ? ─────────────────────────────────────
  final expires = FFAppState().authExpiresIn;
  final now = DateTime.now();

  // Si authExpiresIn est null → considérer comme expiré
  // Marge de 30 secondes pour éviter une expiration pendant l'appel réseau
  final expiresAt =
      expires?.subtract(const Duration(seconds: 30)) ?? DateTime(0);
  if (now.isBefore(expiresAt)) {
    debugPrint('[TOKEN] ✅ Token encore valide — pas de refresh nécessaire');
    return false; // Pas de refresh effectué
  }

  // ── 2. Token expiré — on tente le refresh ──────────────────────────────────
  final refreshToken = FFAppState().authRefreshToken;

  if (refreshToken.isEmpty) {
    debugPrint('[TOKEN] ❌ Pas de refresh_token en App State');
    return false;
  }

  try {
    debugPrint('[TOKEN] 🔄 Token expiré — refresh en cours...');

    final response = await http
        .post(
          Uri.parse('${FFAppConstants.gatewayUrl}/auth/refresh'),
          headers: {'Content-Type': 'application/json'},
          body: jsonEncode({'refresh_token': refreshToken}),
        )
        .timeout(const Duration(seconds: 15));

    if (response.statusCode == 200) {
      final data = jsonDecode(response.body) as Map<String, dynamic>;
      final int expiresIn = (data['expires_in'] as num?)?.toInt() ?? 3600;

      // ── Met à jour les tokens dans FFAppState ─────────────────────────────
      FFAppState().authAccessToken = data['access_token'] as String? ?? '';
      FFAppState().authRefreshToken = data['refresh_token'] as String? ?? '';
      FFAppState().authExpiresIn =
          DateTime.now().add(Duration(seconds: expiresIn));
      FFAppState().authUserId = data['user_id'] as String? ?? '';

      // ── Désérialise le bloc user dans UserStruct (comme authenticateAnonymousUser) ──
      final Map<String, dynamic> userData =
          (data['user'] as Map<String, dynamic>?) ?? {};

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

      debugPrint('[TOKEN] ✅ Refresh OK — user: ${FFAppState().authUserId}');
      return true; // Refresh effectué avec succès
    }

    // 401 / 403 = refresh token expiré → re-auth complète nécessaire
    debugPrint(
        '[TOKEN] ❌ Refresh échoué (${response.statusCode}) — vide les tokens');
    FFAppState().authAccessToken = '';
    FFAppState().authRefreshToken = '';
    FFAppState().authUserId = '';
    return false;
  } catch (e) {
    debugPrint('[TOKEN] ❌ Erreur réseau : $e');
    return false;
  }
}