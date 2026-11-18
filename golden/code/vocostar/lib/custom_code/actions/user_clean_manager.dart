// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_constants.dart';

import 'dart:convert';
import 'package:http/http.dart' as http;

Future<bool> userCleanManager(
  String bearer,
  String type,
  String id,
) async {
  // Validation du type
  const validTypes = ['medias', 'vocals', 'user'];
  if (!validTypes.contains(type)) {
    debugPrint(
        '[userClean] ❌ type invalide: $type (attendu: medias, vocals, user)');
    return false;
  }

  if (bearer.isEmpty) {
    debugPrint('[userClean] ❌ bearer token manquant');
    return false;
  }

  if (id.isEmpty) {
    debugPrint('[userClean] ❌ id manquant');
    return false;
  }

  try {
    final uri = Uri.parse('${FFAppConstants.gatewayUrl}/clean/$type');

    final response = await http
        .delete(
          uri,
          headers: {
            'Authorization': 'Bearer $bearer',
            'Content-Type': 'application/json',
          },
          body: jsonEncode({'id': id}),
        )
        .timeout(const Duration(seconds: 30));

    if (response.statusCode == 200) {
      final data = jsonDecode(response.body) as Map<String, dynamic>;
      debugPrint('[userClean] ✅ type=$type id=$id → ${response.body}');

      // Logs détaillés selon le type
      if (type == 'user') {
        final medias = data['mediasDeleted'] ?? 0;
        final vocals = data['vocalsDeleted'] ?? 0;
        final r2 = data['r2FilesDeleted'] ?? 0;
        debugPrint(
            '[userClean] 🗑️  user nettoyé: $medias médias, $vocals vocaux, $r2 fichiers R2');
      }

      return true;
    } else {
      final errorBody = response.body;
      debugPrint('[userClean] ❌ HTTP ${response.statusCode}: $errorBody');
      return false;
    }
  } catch (e) {
    debugPrint('[userClean] ❌ Exception: $e');
    return false;
  }
}