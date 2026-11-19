// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_state.dart';
import '/app_constants.dart';

import 'dart:convert';
import 'package:http/http.dart' as http;

Future<String?> userMediaRemove(
  String mediaId,
  String mediaType,
  String? mediaOutput,
  String? mediaInput,
) async {
  // ── 1. JWT ─────────────────────────────────────────────────────────────────
  final String jwt = FFAppState().authAccessToken;
  if (jwt.isEmpty) return null;

  final Map<String, String> headers = {
    'Content-Type': 'application/json',
    'Authorization': 'Bearer $jwt',
  };

  // ── 2. Chemins R2 à supprimer ──────────────────────────────────────────────
  const String base = 'https://file.vocostar.com/';
  final List<String> paths = [];

  void addPath(String? url) {
    if (url == null || url.isEmpty) return;
    if (url.startsWith(base)) paths.add(url.substring(base.length));
  }

  // Output (résultat traité) — source principale
  if (mediaOutput != null && mediaOutput.isNotEmpty) {
    try {
      final Map<String, dynamic> out =
          Map<String, dynamic>.from(jsonDecode(mediaOutput) as Map);
      for (final v in out.values) {
        if (v is String) addPath(v);
      }
    } catch (_) {}
  }

  // Input (fichier source original)
  if (mediaInput != null && mediaInput.isNotEmpty) {
    try {
      final Map<String, dynamic> inp =
          Map<String, dynamic>.from(jsonDecode(mediaInput) as Map);
      switch (mediaType) {
        case 'video':
          addPath(inp['video_src'] as String?);
          break;
        case 'audio':
          addPath(inp['audio_src'] as String?);
          break;
      }
    } catch (_) {}
  }

  // ── 3. Suppression fichiers R2 ─────────────────────────────────────────────
  if (paths.isNotEmpty) {
    try {
      final r2 = await http.delete(
        Uri.parse('https://api-mobile-delete.vocostar.workers.dev/'),
        headers: headers,
        body: jsonEncode({'paths': paths}),
      );
      if (r2.statusCode != 200) return null;
    } catch (_) {
      return null;
    }
  }

  // ── 4. Suppression row D1 via gateway ──────────────────────────────────────
  try {
    final db = await http.delete(
      Uri.parse('${FFAppConstants.gatewayUrl}/users/medias/$mediaId'),
      headers: headers,
    );
    if (db.statusCode != 200) return null;
    return 'ok';
  } catch (_) {
    return null;
  }
}