// Automatic FullApp imports
import '/custom_code/actions/index.dart'; // Imports other custom actions
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

import 'dart:io';

Future<void> wsUnsubscribe(String tableName) async {
  final List<String> keysToRemove = vocostarWebSockets.keys
      .where((String key) => key.startsWith('$tableName:'))
      .toList();

  for (final String key in keysToRemove) {
    try {
      await vocostarWebSockets[key]?.close(
        WebSocketStatus.normalClosure,
        'wsUnsubscribe',
      );
    } catch (_) {}
    vocostarWebSockets.remove(key);
  }
}