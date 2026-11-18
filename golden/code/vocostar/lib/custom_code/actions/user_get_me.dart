// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_state.dart';
import '/app_constants.dart';
import '/backend/schema/structs/user_struct.dart';

import 'package:http/http.dart' as http;
import 'dart:convert';
import 'dart:collection';

Future<bool> userGetMe(String? bearerToken) async {
  final token = bearerToken ?? '';
  if (token.isEmpty) {
    debugPrint('[GetMe] ❌ bearerToken vide');
    return false;
  }

  try {
    final response = await http.get(
      Uri.parse('${FFAppConstants.gatewayUrl}/users/me'),
      headers: {
        'Authorization': 'Bearer $token',
        'Content-Type': 'application/json',
      },
    ).timeout(const Duration(seconds: 15));

    if (response.statusCode == 200) {
      final data = jsonDecode(response.body) as Map<String, dynamic>;

      List<String> extractList(dynamic raw) {
        if (raw is List) {
          final items = raw.map((e) => e.toString()).where((s) => s.isNotEmpty);
          return List<String>.from(LinkedHashSet<String>.from(items));
        }
        if (raw is String && raw.isNotEmpty) {
          try {
            final parsed = jsonDecode(raw);
            if (parsed is List) {
              final items =
                  parsed.map((e) => e.toString()).where((s) => s.isNotEmpty);
              return List<String>.from(LinkedHashSet<String>.from(items));
            }
          } catch (_) {}
        }
        return <String>[];
      }

      String safeStr(dynamic v) => v?.toString() ?? '';
      int safeInt(dynamic v) =>
          v is int ? v : (int.tryParse(v?.toString() ?? '') ?? 0);
      bool safeBool(dynamic v) => v == true || v == 1 || v == 'true';

      final userStruct = UserStruct(
        userId: safeStr(data['userId']),
        email: safeStr(data['email']),
        isAnonymous: safeBool(data['isAnonymous']),
        deviceId: safeStr(data['deviceId']),
        premium: safeBool(data['premium']),
        subscription: safeBool(data['subscription']),
        credits: safeInt(data['credits']),
        language: safeStr(data['language']),
        operatingSystem: safeStr(data['operatingSystem']),
        onBoarding: safeBool(data['onBoarding']),
        fcmToken: safeStr(data['fcmToken']),
        createdAt: safeStr(data['createdAt']),
        customVocals: extractList(data['customVocals']),
        customCategories: extractList(data['customCategories']),
      );

      FFAppState().authUserData = userStruct;
      FFAppState().userVocals = extractList(data['customVocals']);
      FFAppState().userCategories = extractList(data['customCategories']);
      FFAppState().userCredits = safeInt(data['credits']);
      FFAppState().userPremium = safeBool(data['premium']);

      debugPrint(
        '[GetMe] ✅ userId=${safeStr(data['userId'])} '
        'vocals=${FFAppState().userVocals.length} '
        'credits=${safeInt(data['credits'])}',
      );
      return true;
    }

    debugPrint('[GetMe] ❌ Erreur ${response.statusCode}: ${response.body}');
    return false;
  } catch (e) {
    debugPrint('[GetMe] ❌ Erreur réseau: $e');
    return false;
  }
}
