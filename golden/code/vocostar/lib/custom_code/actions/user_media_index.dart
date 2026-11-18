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

Future<int> userMediaIndex(
  String mediaId,
  String bearerAuth,
) async {
  if (mediaId.isEmpty || bearerAuth.isEmpty) {
    debugPrint('[MEDIA_IDX] ❌ mediaId ou bearerAuth vide');
    return -1;
  }

  try {
    debugPrint('[MEDIA_IDX] 🔍 Recherche position du média $mediaId...');

    final uri = Uri.parse(
      '${FFAppConstants.gatewayUrl}/users/medias',
    );

    final response = await http.get(
      uri,
      headers: {
        'Authorization': 'Bearer $bearerAuth',
      },
    ).timeout(const Duration(seconds: 15));

    if (response.statusCode != 200) {
      debugPrint('[MEDIA_IDX] ❌ Erreur HTTP ${response.statusCode}');
      return -1;
    }

    final dynamic raw = jsonDecode(response.body);

    // Le gateway retourne soit une List directement, soit un objet avec une clé
    List<dynamic> items = [];
    if (raw is List) {
      items = raw;
    } else if (raw is Map && raw.containsKey('data')) {
      final data = raw['data'];
      if (data is List) items = data;
    } else {
      debugPrint(
          '[MEDIA_IDX] ❌ Format de réponse inattendu: ${raw.runtimeType}');
      return -1;
    }

    // On cherche l'index du mediaId dans la liste (ordre serveur conservé).
    for (int i = 0; i < items.length; i++) {
      final item = items[i];
      if (item is Map && item['id']?.toString() == mediaId) {
        debugPrint(
            '[MEDIA_IDX] ✅ Trouvé à l\'index $i (sur ${items.length} médias)');
        return i;
      }
    }

    debugPrint(
        '[MEDIA_IDX] ⚠️ Média $mediaId non trouvé dans ${items.length} résultats');
    return -1;
  } catch (e) {
    debugPrint('[MEDIA_IDX] ❌ Erreur: $e');
    return -1;
  }
}