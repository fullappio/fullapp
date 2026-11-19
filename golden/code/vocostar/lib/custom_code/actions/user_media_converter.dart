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

Future<String?> userMediaConverter(
  String bearer,
  String vocalId,
  String mediaType,
  String vocalType,
  dynamic input,
  int credits,
) async {
  if (bearer.isEmpty) {
    debugPrint('[CONVERTER] ❌ Bearer token vide');
    return null;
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
        '[CONVERTER] 🚀 Lancement — vocal: $vocalId | type: $mediaType | coût: $credits crédit(s)');

    // ── 1. Créer le média + déduire les crédits (atomique côté serveur) ──────
    final mediaRes = await http
        .post(
          Uri.parse('${FFAppConstants.gatewayUrl}/users/medias'),
          headers: {
            'Content-Type': 'application/json',
            'Authorization': 'Bearer $bearer',
          },
          body: jsonEncode({
            'vocal_id': vocalId,
            'media_type': mediaType,
            'vocal_type': vocalType,
            'input': input,
            'credits': credits,
          }),
        )
        .timeout(const Duration(seconds: 20));

    // 402 = crédits insuffisants
    if (mediaRes.statusCode == 402) {
      debugPrint('[CONVERTER] ⚠️ Crédits insuffisants');
      return '';
    }

    if (mediaRes.statusCode != 201) {
      debugPrint(
          '[CONVERTER] ❌ Erreur ${mediaRes.statusCode}: ${mediaRes.body}');
      return null;
    }

    final mediaData = jsonDecode(mediaRes.body) as Map<String, dynamic>;
    final mediaId = mediaData['id'] as String? ?? '';
    debugPrint('[CONVERTER] ✅ Média créé — id: $mediaId');

    // ── 2. Récupère le user complet pour mettre à jour l'AppState ────────────
    final userRes = await http.get(
      Uri.parse('${FFAppConstants.gatewayUrl}/users/me'),
      headers: {
        'Content-Type': 'application/json',
        'Authorization': 'Bearer $bearer',
      },
    ).timeout(const Duration(seconds: 15));

    if (userRes.statusCode == 200) {
      final data = jsonDecode(userRes.body) as Map<String, dynamic>;

      // ── 3. Reconstruit le UserStruct complet (pattern obligatoire FF) ─────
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

      debugPrint('[CONVERTER] 💳 Crédits restants: ${userStruct.credits}');
    }

    return mediaId;
  } catch (e) {
    debugPrint('[CONVERTER] ❌ Erreur réseau: $e');
    return null;
  }
}