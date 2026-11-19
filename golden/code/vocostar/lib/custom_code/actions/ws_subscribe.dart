// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

import 'dart:async';
import 'dart:convert';
import 'dart:io';

Map<String, WebSocket> vocostarWebSockets = <String, WebSocket>{};

Future<void> wsSubscribe(
  String userId,
  String tableName,
  String apiBaseUrl,
  String bearerToken,
  Future Function() callbackAction,
) async {
  final normalizedUserId = userId.trim();
  final normalizedTable = tableName.trim();
  final normalizedToken = bearerToken.trim();
  final baseUri = Uri.tryParse(apiBaseUrl.trim());
  if (normalizedUserId.isEmpty ||
      normalizedTable.isEmpty ||
      normalizedToken.isEmpty ||
      baseUri == null ||
      !baseUri.hasScheme ||
      baseUri.host.isEmpty ||
      (baseUri.scheme != 'https' && baseUri.scheme != 'http')) {
    debugPrint('[OpenGrow] Realtime subscription configuration is invalid.');
    return;
  }

  final key = '$normalizedTable:$normalizedUserId';
  final existing = vocostarWebSockets.remove(key);
  if (existing != null) {
    try {
      await existing.close(WebSocketStatus.normalClosure, 'reconnect');
    } catch (error) {
      debugPrint('[OpenGrow] Ignored realtime close error: $error');
    }
  }

  final channel = normalizedTable.startsWith('users_')
      ? normalizedTable.substring('users_'.length)
      : normalizedTable;
  final socketUri = baseUri.replace(
    scheme: baseUri.scheme == 'https' ? 'wss' : 'ws',
    path: '/ws/$channel',
    queryParameters: <String, String>{'token': normalizedToken},
    fragment: '',
  );

  try {
    final socket = await WebSocket.connect(socketUri.toString());
    vocostarWebSockets[key] = socket;
    socket.listen(
      (dynamic message) {
        try {
          final payload =
              (jsonDecode(message as String) as Map).cast<String, dynamic>();
          final type = payload['type'];
          if (type == 'snapshot' || type == 'update') {
            runZonedGuarded(
              () async => callbackAction(),
              (Object error, StackTrace stack) => debugPrint(
                '[OpenGrow] Realtime callback failed: $error',
              ),
            );
          }
        } catch (error) {
          debugPrint('[OpenGrow] Realtime message was ignored: $error');
        }
      },
      onError: (Object error) {
        debugPrint('[OpenGrow] Realtime stream failed: $error');
        vocostarWebSockets.remove(key);
      },
      onDone: () => vocostarWebSockets.remove(key),
      cancelOnError: false,
    );
  } catch (error) {
    debugPrint('[OpenGrow] Realtime connection failed: $error');
    vocostarWebSockets.remove(key);
  }
}
