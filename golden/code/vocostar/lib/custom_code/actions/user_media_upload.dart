// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_state.dart';
import '/app_constants.dart';

import 'dart:io';
import 'package:http/http.dart' as http;
import 'dart:convert';
import 'package:mime/mime.dart';

Future<String?> userMediaUpload(
  String? userMediaPath,
  String? userId,
  String? bearerToken,
) async {
  if (userMediaPath == null || userMediaPath.isEmpty) return null;
  if (userId == null || userId.isEmpty) return null;
  if (bearerToken == null || bearerToken.isEmpty) {
    debugPrint('[Upload] ❌ Bearer token manquant');
    return null;
  }

  final String kPresignBaseUrl = '${FFAppConstants.gatewayUrl}/upload/media';
  const String kPublicBaseUrl = 'https://file.vocostar.com/';
  const Duration kWorkerTimeout = Duration(seconds: 10);
  const Duration kUploadTimeout = Duration(minutes: 5);
  const int kMaxRetries = 3;
  const int kMinFileSize = 1024; // 1 KB

  void setProgress(double v) {
    try {
      FFAppState().uploadProgress = v.clamp(0.0, 1.0);
      FFAppState().notifyListeners();
    } catch (_) {}
  }

  try {
    setProgress(0.0);

    // ── 0. Vérification fichier ─────────────────────────────────────────────
    final File file = File(userMediaPath);
    if (!await file.exists()) {
      debugPrint('[Upload] ❌ Fichier introuvable : $userMediaPath');
      return null;
    }

    final int fileSize = await file.length();
    if (fileSize < kMinFileSize) {
      debugPrint('[Upload] ❌ Fichier trop petit : ${fileSize}B');
      return null;
    }

    final String? contentType = lookupMimeType(userMediaPath);
    debugPrint(
      '[Upload] ${userMediaPath.split('/').last}'
      ' — ${(fileSize / 1024 / 1024).toStringAsFixed(2)} MB'
      ' — ${contentType ?? 'unknown'}',
    );

    // ── 1. Chemin R2 ────────────────────────────────────────────────────────
    final String storagePath =
        'users/$userId/uploads/${userMediaPath.split('/').last}';
    final String presignUrl = '$kPresignBaseUrl?file=$storagePath';

    // ── 2. URL pré-signée (3 tentatives) ────────────────────────────────────
    String? uploadUrl;

    for (int attempt = 1; attempt <= kMaxRetries; attempt++) {
      try {
        debugPrint('[Upload] Presign $attempt/$kMaxRetries…');
        final http.Response res = await http.get(
          Uri.parse(presignUrl),
          headers: {'Authorization': 'Bearer $bearerToken'},
        ).timeout(kWorkerTimeout);

        if (res.statusCode == 200) {
          final data = jsonDecode(res.body) as Map<String, dynamic>;
          uploadUrl = data['uploadUrl'] as String?;
          if (uploadUrl != null && uploadUrl.isNotEmpty) break;
        }
        debugPrint('[Upload] Presign HTTP ${res.statusCode}: ${res.body}');
      } catch (e) {
        debugPrint('[Upload] Presign attempt $attempt: $e');
      }
      if (attempt < kMaxRetries)
        await Future.delayed(Duration(seconds: attempt * 2));
    }

    if (uploadUrl == null || uploadUrl.isEmpty) {
      debugPrint('[Upload] ❌ Pas d\'URL pré-signée');
      return null;
    }

    setProgress(0.15);

    // ── 3. Upload streamé vers R2 ────────────────────────────────────────────
    bool uploaded = false;

    for (int attempt = 1; attempt <= kMaxRetries; attempt++) {
      debugPrint('[Upload] PUT $attempt/$kMaxRetries…');
      final http.Client client = http.Client();
      try {
        final req = http.StreamedRequest('PUT', Uri.parse(uploadUrl));
        req.headers['Content-Type'] = contentType ?? 'application/octet-stream';
        req.headers['Content-Length'] = fileSize.toString();

        int bytesSent = 0;
        file.openRead().listen(
              (List<int> chunk) {
                req.sink.add(chunk);
                bytesSent += chunk.length;
                setProgress(0.15 + (bytesSent / fileSize) * 0.85);
              },
              onDone: () => req.sink.close(),
              onError: (Object e) {
                debugPrint('[Upload] Stream error: $e');
                req.sink.addError(e);
              },
              cancelOnError: true,
            );

        final res = await client.send(req).timeout(kUploadTimeout);
        await res.stream.drain<void>();

        if (res.statusCode == 200 || res.statusCode == 204) {
          uploaded = true;
          break;
        }
        debugPrint('[Upload] PUT HTTP ${res.statusCode}');
      } catch (e) {
        debugPrint('[Upload] PUT attempt $attempt: $e');
      } finally {
        client.close();
      }
      if (attempt < kMaxRetries)
        await Future.delayed(Duration(seconds: attempt * 2));
    }

    if (!uploaded) {
      debugPrint('[Upload] ❌ Échec après $kMaxRetries tentatives');
      return null;
    }

    setProgress(1.0);
    final String publicUrl = '$kPublicBaseUrl$storagePath';
    debugPrint('[Upload] ✅ $publicUrl');
    return publicUrl;
  } catch (e, stack) {
    debugPrint('[Upload] ❌ Fatal: $e\n$stack');
    return null;
  }
}