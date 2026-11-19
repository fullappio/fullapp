// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_state.dart';

import 'index.dart'; // Imports other custom actions

import 'package:http/http.dart' as http;
import 'dart:convert';
import 'dart:async';
import 'dart:io';

// ─────────────────────────────────────────────────────────────────────────────
// supportInit  v5 — stable conversation across sessions
//
// Root cause of "new conversation on every visit":
//   POST /contacts without source_id → Chatwoot creates a NEW ContactInbox
//   with a new source_id each time → contact mismatch → convId = 0 → new conv
//
// Fix: read DB FIRST, then POST /contacts WITH source_id if we have one.
//      Chatwoot finds the existing ContactInbox and returns the SAME source_id.
// ─────────────────────────────────────────────────────────────────────────────

Completer<void>? _initCompleter;

Future<void> supportInit() async {
  // ── Mutex: prevents concurrent calls from creating duplicates ──────────────
  if (_initCompleter != null) {
    debugPrint('[Support] ⏳ supportInit déjà en cours, attente...');
    await _initCompleter!.future;
    debugPrint('[Support] ✅ Réutilisation du résultat '
        '(contact=${FFAppState().supportContactId}, '
        'conv=${FFAppState().supportConversationId})');
    return;
  }

  _initCompleter = Completer<void>();
  try {
    await _doSupportInit();
    _initCompleter!.complete();
  } catch (e, stack) {
    _initCompleter!.completeError(e, stack);
  } finally {
    _initCompleter = null;
  }
}

Future<void> _doSupportInit() async {
  const String baseUrl = 'https://sup.vocostar.com';
  const String inboxId = 'KkvaifpxxNKUi12kt3tYz3gX';

  final String userId = FFAppState().authUserId;
  final String userEmail = '';
  final String userName = userId.isNotEmpty
      ? (userId.length >= 8 ? userId.substring(0, 8) : userId)
      : 'user';

  // ── 1. Fast path: AppState fully initialised ──────────────────────────────
  final String cachedContact = FFAppState().supportContactId;
  final int cachedConv = FFAppState().supportConversationId;
  final String cachedToken = FFAppState().supportPubsubToken;

  if (cachedContact.isNotEmpty && cachedConv > 0 && cachedToken.isNotEmpty) {
    debugPrint('[Support] ✅ Cache AppState valide (conv=$cachedConv)');
    return;
  }

  // ── 2. Read DB FIRST (before POSTing to Chatwoot) ────────────────────────
  // Critical: we need the stored source_id to pass back to Chatwoot,
  // so it returns the SAME ContactInbox instead of creating a new one.
  String storedContactId = '';
  int storedConvId = 0;

  try {
    // Lecture depuis le gateway au lieu de Supabase
    final gatewayRes = await http.get(
      Uri.parse('https://api.vocostar.com/users/me'),
      headers: {'Authorization': 'Bearer ${FFAppState().authAccessToken}'},
    ).timeout(const Duration(seconds: 10));
    if (gatewayRes.statusCode == 200) {
      final dbRow = jsonDecode(gatewayRes.body) as Map<String, dynamic>;
      storedContactId = (dbRow['support_contact_id'] as String?) ?? '';
      storedConvId = (dbRow['support_conversation_id'] as int?) ?? 0;
      debugPrint('[Support] DB → contact=$storedContactId, conv=$storedConvId');
    }
  } catch (e) {
    debugPrint('[Support] ⚠️ Lecture DB échouée: $e');
  }

  // ── 3. POST contact — include source_id if we have one ───────────────────
  // Passing source_id → Chatwoot finds the existing ContactInbox and returns
  // the same source_id. Without it, Chatwoot creates a NEW ContactInbox each time.
  debugPrint(
      '[Support] POST contact (source_id=${storedContactId.isNotEmpty ? storedContactId : "nouveau"})');

  final Map<String, dynamic> contactPayload = {
    'name': userName,
    'email': userEmail,
    'identifier': userId,
    'custom_attributes': {
      'supabase_id': userId,
      'platform': Platform.isIOS ? 'iOS' : 'Android',
    },
  };
  if (storedContactId.isNotEmpty) {
    contactPayload['source_id'] = storedContactId;
  }

  final contactRes = await http
      .post(
        Uri.parse('$baseUrl/public/api/v1/inboxes/$inboxId/contacts'),
        headers: {'Content-Type': 'application/json'},
        body: jsonEncode(contactPayload),
      )
      .timeout(const Duration(seconds: 15));

  if (contactRes.statusCode != 200 && contactRes.statusCode != 201) {
    debugPrint(
        '[Support] ❌ Erreur contact: ${contactRes.statusCode} ${contactRes.body}');
    return;
  }

  final contactData = jsonDecode(contactRes.body) as Map<String, dynamic>;
  final String contactId = (contactData['source_id'] as String?) ?? '';
  final String pubsubToken = (contactData['pubsub_token'] as String?) ?? '';

  if (contactId.isEmpty) {
    debugPrint('[Support] ❌ source_id manquant dans la réponse');
    return;
  }
  debugPrint(
      '[Support] Contact OK: $contactId | token: ${pubsubToken.isNotEmpty ? "✅" : "❌"}');

  // ── 4. Determine the conversation ID ─────────────────────────────────────
  int convId = storedConvId;

  // If the contact changed (deleted & recreated in Chatwoot), old conv belongs
  // to the old contact — force creation of a new conversation.
  if (storedContactId.isNotEmpty && contactId != storedContactId) {
    debugPrint(
        '[Support] ⚠️ Contact changé ($storedContactId → $contactId) → nouvelle conversation');
    convId = 0;
  }

  // ── 5. Validate existing conversation ────────────────────────────────────
  if (convId > 0) {
    try {
      final validateUrl = Uri.parse(
        '$baseUrl/public/api/v1/inboxes/$inboxId'
        '/contacts/$contactId/conversations/$convId/messages',
      );
      final validateRes =
          await http.get(validateUrl).timeout(const Duration(seconds: 10));

      if (validateRes.statusCode == 200) {
        debugPrint('[Support] Conv $convId validée ✅');
      } else {
        debugPrint(
            '[Support] ⚠️ Conv $convId invalide (${validateRes.statusCode}) → nouvelle conversation');
        convId = 0;
      }
    } catch (_) {
      debugPrint(
          '[Support] ⚠️ Validation réseau échouée, conservation conv=$convId');
    }
  }

  // ── 6. Create new conversation if needed ──────────────────────────────────
  if (convId == 0) {
    debugPrint('[Support] Création nouvelle conversation...');
    final convRes = await http.post(
      Uri.parse(
        '$baseUrl/public/api/v1/inboxes/$inboxId'
        '/contacts/$contactId/conversations',
      ),
      headers: {'Content-Type': 'application/json'},
    ).timeout(const Duration(seconds: 15));

    if (convRes.statusCode == 200 || convRes.statusCode == 201) {
      final convData = jsonDecode(convRes.body) as Map<String, dynamic>;
      // Use display_id (used in API URLs) when available, fallback to id
      convId =
          (convData['display_id'] as int?) ?? (convData['id'] as int?) ?? 0;
      debugPrint('[Support] ✅ Nouvelle conversation créée: $convId');
    } else {
      debugPrint(
          '[Support] ❌ Erreur création conv: ${convRes.statusCode} ${convRes.body}');
      return;
    }
  }

  // ── 7. Persist via gateway ────────────────────────────────────────────────
  try {
    await http
        .patch(
          Uri.parse('https://api.vocostar.com/users/me'),
          headers: {
            'Content-Type': 'application/json',
            'Authorization': 'Bearer ${FFAppState().authAccessToken}',
          },
          body: jsonEncode({
            'support_contact_id': contactId,
            'support_conversation_id': convId,
          }),
        )
        .timeout(const Duration(seconds: 10));
  } catch (e) {
    debugPrint('[Support] ⚠️ Sauvegarde DB échouée: $e');
  }

  // ── 8. Update AppState ────────────────────────────────────────────────────
  FFAppState().supportContactId = contactId;
  FFAppState().supportConversationId = convId;
  FFAppState().supportPubsubToken = pubsubToken;
  FFAppState().notifyListeners();

  debugPrint(
      '[Support] ✅ Init terminé (contact=$contactId, conv=$convId, ws=${pubsubToken.isNotEmpty ? "✅" : "❌"})');
}