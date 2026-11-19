// Automatic FullApp imports
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_state.dart';

import 'package:http/http.dart' as http;
import 'dart:convert';

// ─────────────────────────────────────────────────────────────────────────────

Future<bool> supportSendMessage(String message) async {
  const String _baseUrl = 'https://sup.vocostar.com';
  const String _inboxId = 'KkvaifpxxNKUi12kt3tYz3gX';

  final String trimmed = message.trim();
  if (trimmed.isEmpty) {
    debugPrint('[Support] Message vide, ignoré.');
    return false;
  }

  final String contactId = AppState.instance.supportContactId ?? '';
  final int convId = AppState.instance.supportConversationId ?? 0;

  if (contactId.isEmpty || convId == 0) {
    debugPrint('[Support] ❌ Non initialisé — appeler supportInit() d\'abord.');
    return false;
  }

  try {
    final res = await http
        .post(
          Uri.parse(
            '$_baseUrl/public/api/v1/inboxes/$_inboxId'
            '/contacts/$contactId/conversations/$convId/messages',
          ),
          headers: {'Content-Type': 'application/json'},
          body: jsonEncode({'content': trimmed}),
        )
        .timeout(const Duration(seconds: 15));

    if (res.statusCode == 200 || res.statusCode == 201) {
      debugPrint('[Support] ✅ Message envoyé');
      return true;
    }

    debugPrint('[Support] ❌ Erreur envoi: ${res.statusCode} ${res.body}');
    return false;
  } catch (e) {
    debugPrint('[Support] ❌ Exception envoi: $e');
    return false;
  }
}