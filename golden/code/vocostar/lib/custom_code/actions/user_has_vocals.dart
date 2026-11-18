// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_constants.dart';

// DO NOT REMOVE OR MODIFY THE CODE ABOVE!i

import 'index.dart'; // Imports other custom actions

import 'package:http/http.dart' as http;
import 'dart:convert';

Future<bool> userHasVocals(String bearerToken) async {
  if (bearerToken.isEmpty) {
    debugPrint('[VOCALS] ❌ Bearer token vide');
    return false;
  }

  try {
    // On met limit=1 car on veut juste savoir s'il y a au moins un vocal (plus rapide pour le serveur)
    final response = await http.get(
      Uri.parse('${FFAppConstants.gatewayUrl}/users/vocals?limit=1'),
      headers: {
        'Authorization': 'Bearer $bearerToken',
        'Content-Type': 'application/json',
      },
    ).timeout(const Duration(seconds: 15));

    if (response.statusCode == 200) {
      final List<dynamic> data = jsonDecode(response.body);
      final bool hasVocals = data.isNotEmpty;

      debugPrint(
          '[VOCALS] ✅ Vérification terminée. L\'utilisateur a des vocals : $hasVocals');
      return hasVocals;
    }

    debugPrint(
        '[VOCALS] ❌ Erreur API ${response.statusCode}: ${response.body}');
    return false;
  } catch (e) {
    debugPrint('[VOCALS] ❌ Erreur réseau: $e');
    return false;
  }
}