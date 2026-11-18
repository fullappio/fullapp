// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_state.dart';
import '/backend/schema/structs/app_support_messages_struct.dart';

import 'index.dart'; // Imports other custom actions

import 'package:http/http.dart' as http;
import 'dart:convert';

Future<void> supportFetchMessages() async {
  const String _baseUrl = 'https://sup.vocostar.com';
  const String _inboxId = 'KkvaifpxxNKUi12kt3tYz3gX';

  final String contactId = FFAppState().supportContactId ?? '';
  final int convId = FFAppState().supportConversationId ?? 0;

  if (contactId.isEmpty || convId == 0) {
    debugPrint('[Support] ❌ Non initialisé — appeler supportInit() d\'abord.');
    return;
  }

  try {
    final res = await http
        .get(
          Uri.parse(
            '$_baseUrl/public/api/v1/inboxes/$_inboxId'
            '/contacts/$contactId/conversations/$convId/messages',
          ),
        )
        .timeout(const Duration(seconds: 15));

    if (res.statusCode != 200) {
      debugPrint(
          '[Support] ❌ Erreur fetch: ${res.statusCode} — body: ${res.body}');
      return;
    }

    // L'API peut retourner une liste directe OU {"payload": [...]}
    final decoded = jsonDecode(res.body);
    final List<dynamic> rawList = decoded is List
        ? decoded
        : ((decoded as Map<String, dynamic>)['payload'] as List<dynamic>? ??
            []);

    debugPrint('[Support] 📦 Brut API: ${rawList.length} entrée(s)');

    // Filtre : uniquement les vrais messages (type 0=user, 1=agent)
    // type 2 = activity, type 3 = template → ignorés
    final filtered = rawList.where((m) {
      final map = m as Map<String, dynamic>;
      final int mType = (map['message_type'] as int?) ?? 0;
      final String? content = map['content'] as String?;
      return (mType == 0 || mType == 1) &&
          content != null &&
          content.isNotEmpty;
    }).toList();

    debugPrint('[Support] 💬 Après filtre: ${filtered.length} message(s)');

    // Conversion → SupportMessagesStruct + tri chronologique
    final List<AppSupportMessagesStruct> messages = filtered.map((m) {
      final map = m as Map<String, dynamic>;
      final int mType = (map['message_type'] as int?) ?? 0;
      debugPrint('[Support]   → type=$mType content=${map['content']}');
      return AppSupportMessagesStruct(
        id: (map['id'] as num?)?.toInt() ?? 0,
        content: (map['content'] as String?) ?? '',
        authorType: mType == 0 ? 'user' : 'agent',
        createdAt: (map['created_at'] as num?)?.toInt() ?? 0,
      );
    }).toList()
      ..sort((a, b) => (a.createdAt ?? 0).compareTo(b.createdAt ?? 0));

    FFAppState().supportMessages = messages;

    debugPrint('[Support] ✅ ${messages.length} message(s) chargé(s)');
  } catch (e) {
    debugPrint('[Support] ❌ Exception fetch: $e');
  }
}