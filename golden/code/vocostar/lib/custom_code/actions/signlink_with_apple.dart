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

import 'package:sign_in_with_apple/sign_in_with_apple.dart';
import 'package:http/http.dart' as http;
import 'dart:convert';
import 'dart:io';

Future<String> signlinkWithApple(
  String mode,
  String bearer,
) async {
  final isLink = mode == 'link';
  final isSignin = mode == 'signin';

  if (!isLink && !isSignin)
    return 'Paramètre mode invalide: "$mode" (attendu: link | signin)';
  if (isLink && bearer.isEmpty)
    return 'Non connecté: bearer manquant pour le mode link';

  final tag = isLink ? '[LinkApple]' : '[SignInApple]';

  // ── 0. Vérification plateforme ─────────────────────────────────────────────
  if (!Platform.isIOS && !Platform.isMacOS) {
    return 'Sign in with Apple est disponible uniquement sur iOS';
  }

  // ── 1. Authentification Apple ──────────────────────────────────────────────
  AuthorizationCredentialAppleID credential;
  try {
    credential = await SignInWithApple.getAppleIDCredential(
      scopes: [
        AppleIDAuthorizationScopes.email,
        AppleIDAuthorizationScopes.fullName,
      ],
    );
  } on SignInWithAppleAuthorizationException catch (e) {
    if (e.code == AuthorizationErrorCode.canceled)
      return 'Connexion Apple annulée';
    debugPrint('$tag ❌ AppleAuthError: ${e.code} — ${e.message}');
    return 'Erreur Apple: ${e.message}';
  } catch (e) {
    debugPrint('$tag ❌ Erreur inattendue: $e');
    return 'Erreur inattendue: $e';
  }

  final identityToken = credential.identityToken;
  if (identityToken == null || identityToken.isEmpty) {
    return 'Token Apple non disponible';
  }

  final displayName = [
    credential.givenName,
    credential.familyName,
  ].where((s) => s != null && s.isNotEmpty).join(' ');

  debugPrint('$tag 🔑 identityToken obtenu');

  // ── 2. Appel Auth Gateway ──────────────────────────────────────────────────
  final route = isLink ? '/auth/link/apple' : '/auth/signin/apple';
  final headers = <String, String>{
    'Content-Type': 'application/json',
    if (isLink) 'Authorization': 'Bearer $bearer',
  };

  http.Response response;
  try {
    response = await http
        .post(
          Uri.parse('${FFAppConstants.gatewayUrl}$route'),
          headers: headers,
          body: jsonEncode({
            'token': identityToken,
            if (displayName.isNotEmpty) 'display_name': displayName,
          }),
        )
        .timeout(const Duration(seconds: 15));
  } catch (e) {
    debugPrint('$tag ❌ Erreur réseau: $e');
    return 'Erreur réseau: $e';
  }

  // ── 3. Traitement de la réponse ────────────────────────────────────────────
  if (response.statusCode == 200) {
    final data = jsonDecode(response.body) as Map<String, dynamic>;

    if (isSignin) {
      // Mode signin : mise à jour complète de la session
      FFAppState().authAccessToken = data['access_token'] as String? ?? '';
      FFAppState().authRefreshToken = data['refresh_token'] as String? ?? '';
      FFAppState().authUserId = data['user_id'] as String? ?? '';
      final int expiresIn = (data['expires_in'] as num?)?.toInt() ?? 3600;
      FFAppState().authExpiresIn =
          DateTime.now().add(Duration(seconds: expiresIn));
      // Garantit que les listes sont toujours modifiables après signin
      FFAppState().userVocals = List<String>.from(FFAppState().userVocals);
      FFAppState().userCategories =
          List<String>.from(FFAppState().userCategories);
      debugPrint('$tag ✅ Session restaurée — user: ${FFAppState().authUserId}');
    } else {
      // Mode link : mise à jour de l'email et is_anonymous uniquement
      final appleEmail = data['apple_email'] as String? ?? '';
      final cur = FFAppState().authUserData;
      FFAppState().authUserData = UserStruct(
        userId: cur.userId,
        email: appleEmail.isNotEmpty ? appleEmail : cur.email,
        isAnonymous: false,
        deviceId: cur.deviceId,
        premium: cur.premium,
        subscription: cur.subscription,
        credits: cur.credits,
        language: cur.language,
        operatingSystem: cur.operatingSystem,
        onBoarding: cur.onBoarding,
        fcmToken: cur.fcmToken,
        createdAt: cur.createdAt,
        customVocals: cur.customVocals,
        customCategories: cur.customCategories,
      );
      debugPrint(
          '$tag ✅ Compte lié${appleEmail.isNotEmpty ? " à $appleEmail" : ""}');
    }

    return '';
  }

  // Erreur serveur
  Map<String, dynamic> errBody = {};
  try {
    errBody = jsonDecode(response.body) as Map<String, dynamic>;
  } catch (_) {}

  final msg = errBody['error']?.toString() ?? 'Erreur ${response.statusCode}';
  debugPrint('$tag ❌ $msg');
  return msg;
}