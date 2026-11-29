import 'dart:async';

import 'package:appwrite/enums.dart' as enums;
import 'package:appwrite/models.dart' as models;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/services.dart' show PlatformException;

import '/backend/appwrite/appwrite.dart';

models.User? _currentAppwriteUser;
final _appwriteUserChanges = StreamController<models.User?>.broadcast();

models.User? get currentAppwriteUser => _currentAppwriteUser;
Stream<models.User?> get appwriteUserChanges => _appwriteUserChanges.stream;

void _setAppwriteUser(models.User? user) {
  _currentAppwriteUser = user;
  _appwriteUserChanges.add(user);
}

Future<models.User?> restoreAppwriteSession() async {
  if (!AppwriteBackend.configured) return null;
  try {
    _setAppwriteUser(await AppwriteBackend.account.get().timeout(const Duration(seconds: 10)));
  } catch (_) {
    _setAppwriteUser(null);
  }
  return _currentAppwriteUser;
}

Future<void> _endSession() async {
  try {
    await AppwriteBackend.account.deleteSession(sessionId: 'current');
  } on AppwriteException catch (e) {
    if (e.code != 401) rethrow;
  }
}

Future<models.User> appwriteSignIn(String email, String password) async {
  try {
    await AppwriteBackend.account.createEmailPasswordSession(email: email.trim(), password: password);
  } on AppwriteException catch (e) {
    if (e.type != 'user_session_already_exists') rethrow;
    await _endSession();
    await AppwriteBackend.account.createEmailPasswordSession(email: email.trim(), password: password);
  }
  final user = await AppwriteBackend.account.get();
  _setAppwriteUser(user);
  return user;
}

Future<models.User> appwriteCreateAccount(String email, String password) async {
  if (appwriteUserIsAnonymous) {
    final user = await AppwriteBackend.account.updateEmail(email: email.trim(), password: password);
    _setAppwriteUser(user);
    return user;
  }
  await AppwriteBackend.account.create(userId: ID.unique(), email: email.trim(), password: password);
  return appwriteSignIn(email, password);
}

Future<void> appwriteSignOut() async {
  try {
    await _endSession();
  } finally {
    _setAppwriteUser(null);
  }
}

Future<void> appwriteResetPassword(String email) =>
    AppwriteBackend.account.createRecovery(email: email.trim(), url: AppwriteBackend.redirect);

Future<models.User> appwriteUpdateEmail(String email, String password) async {
  final user = await AppwriteBackend.account.updateEmail(email: email.trim(), password: password);
  _setAppwriteUser(user);
  return user;
}

Future<models.User> appwriteUpdatePassword(String password, String oldPassword) async {
  final user = await AppwriteBackend.account.updatePassword(password: password, oldPassword: oldPassword);
  _setAppwriteUser(user);
  return user;
}

Future<void> appwriteSendEmailVerification() =>
    AppwriteBackend.account.createEmailVerification(url: AppwriteBackend.redirect);

Future<void> appwriteBlockUser() async {
  await AppwriteBackend.account.updateStatus();
  _setAppwriteUser(null);
}

Future<String> appwriteJwt() async {
  if (_currentAppwriteUser == null) return '';
  try {
    return (await AppwriteBackend.account.createJWT()).jwt;
  } on AppwriteException {
    return '';
  }
}

Future<models.User> _appwriteSignInWithOAuth(enums.OAuthProvider provider) async {
  if (_currentAppwriteUser?.email.isNotEmpty ?? false) await _endSession();
  try {
    if (kIsWeb) {
      final callback = '${Uri.base.origin}/auth.html';
      final result = await AppwriteBackend.account.createOAuth2Session(provider: provider, success: callback, failure: callback);
      final error = Uri.tryParse('$result')?.queryParameters['error'];
      if (error != null && error.isNotEmpty) throw AppwriteException(error);
    } else {
      await AppwriteBackend.account.createOAuth2Session(provider: provider);
    }
  } on PlatformException catch (e) {
    throw AppwriteException(e.code == 'CANCELED' ? 'Sign in cancelled' : e.message ?? e.code);
  }
  final user = await AppwriteBackend.account.get();
  _setAppwriteUser(user);
  return user;
}

Future<models.User> appwriteSignInWithGoogle() => _appwriteSignInWithOAuth(enums.OAuthProvider.google);

Future<models.User> appwriteSignInWithApple() => _appwriteSignInWithOAuth(enums.OAuthProvider.apple);

bool get appwriteUserIsAnonymous => _currentAppwriteUser != null && _currentAppwriteUser!.email.isEmpty;

Future<models.User> appwriteSignInAnonymously() async {
  final current = _currentAppwriteUser;
  if (current != null && current.email.isEmpty) return current;
  try {
    await AppwriteBackend.account.createAnonymousSession();
  } on AppwriteException catch (e) {
    if (e.type != 'user_session_already_exists') rethrow;
    await _endSession();
    await AppwriteBackend.account.createAnonymousSession();
  }
  final user = await AppwriteBackend.account.get();
  _setAppwriteUser(user);
  return user;
}
