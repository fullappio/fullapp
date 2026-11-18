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

import 'package:google_sign_in/google_sign_in.dart';
import 'package:http/http.dart' as http;
import 'dart:convert';

const String _googleServerClientId =
    '1070077172350-r9legn34b4ue4ahndu364h7i6fhgi1s0.apps.googleusercontent.com';

Future<String> signlinkWithGoogle(
  String mode,
  String bearer,
) async {
  final isLink = mode == 'link';
  final isSignin = mode == 'signin';

  if (!isLink && !isSignin)
    return 'Paramètre mode invalide: "$mode" (attendu: link | signin)';
  if (isLink && bearer.isEmpty)
    return 'Non connecté: bearer manquant pour le mode link';

  final tag = isLink ? '[LinkGoogle]' : '[SignInGoogle]';

  // ── 1. Authentification Google ─────────────────────────────────────────────
  final googleSignIn = GoogleSignIn(
    serverClientId: _googleServerClientId,
    scopes: ['email', 'profile'],
  );

  try {
    await googleSignIn.signOut();
  } catch (_) {}

  GoogleSignInAccount? account;
  try {
    account = await googleSignIn.signIn();
  } catch (e) {
    debugPrint('$tag ❌ Erreur signIn: $e');
    return 'Connexion Google annulée';
  }

  if (account == null) {
    debugPrint('$tag ⚠️ signIn() retourné null');
    return 'Connexion Google annulée';
  }

  // ── 2. Récupération du idToken ─────────────────────────────────────────────
  final GoogleSignInAuthentication auth;
  try {
    auth = await account.authentication;
  } catch (e) {
    debugPrint('$tag ❌ Erreur authentication: $e');
    return 'Impossible de récupérer le token Google';
  }

  final idToken = auth.idToken;
  if (idToken == null || idToken.isEmpty) {
    return 'Token Google non disponible (serverClientId manquant?)';
  }

  debugPrint('$tag 🔑 idToken obtenu pour ${account.email}');

  // ── 3. Appel Auth Gateway ──────────────────────────────────────────────────
  final route = isLink ? '/auth/link/google' : '/auth/signin/google';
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
          body: jsonEncode({'token': idToken}),
        )
        .timeout(const Duration(seconds: 15));
  } catch (e) {
    debugPrint('$tag ❌ Erreur réseau: $e');
    return 'Erreur réseau: $e';
  }

  // ── 4. Traitement de la réponse ────────────────────────────────────────────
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
      final googleEmail = data['google_email'] as String? ?? account.email;
      final cur = FFAppState().authUserData;
      FFAppState().authUserData = UserStruct(
        userId: cur.userId,
        email: googleEmail,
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
      debugPrint('$tag ✅ Compte lié à $googleEmail');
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