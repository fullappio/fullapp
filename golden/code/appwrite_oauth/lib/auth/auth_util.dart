import 'package:appwrite/appwrite.dart' show AppwriteException;
import 'package:appwrite/models.dart' as models;
import 'package:flutter/material.dart';

import 'appwrite_auth/appwrite_auth.dart';

final authManager = AppwriteAuthManager();

String get currentUserUid => currentAppwriteUser?.$id ?? '';
String get currentUserEmail => currentAppwriteUser?.email ?? '';
dynamic get currentUserReference => null;
Map<String, dynamic>? get currentUserDocument => null;
String get currentUserDisplayName => currentAppwriteUser?.name ?? '';
String get currentUserPhoto => '';
String get currentUserPhoneNumber => currentAppwriteUser?.phone ?? '';
bool get currentUserEmailVerified => currentAppwriteUser?.emailVerification ?? false;
Future<String> get currentJwtToken => appwriteJwt();

class AppwriteAuthManager {
  void _error(BuildContext context, Object e) {
    final messenger = ScaffoldMessenger.of(context);
    messenger.hideCurrentSnackBar();
    messenger.showSnackBar(SnackBar(content: Text('Error: ${e is AppwriteException ? e.message ?? e.type ?? e.code : e}')));
  }

  Future<models.User?> _signIn(BuildContext context, Future<models.User> Function() signIn) async {
    try {
      return await signIn();
    } catch (e) {
      if (context.mounted) _error(context, e);
      return null;
    }
  }

  Future<models.User?> signInWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => appwriteSignIn(email, password));

  Future<models.User?> createAccountWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => appwriteCreateAccount(email, password));

  Future<models.User?> signInWithGoogle(BuildContext context) => _signIn(context, appwriteSignInWithGoogle);

  Future<models.User?> signInWithApple(BuildContext context) => _signIn(context, appwriteSignInWithApple);

  Future<models.User?> signInAnonymously(BuildContext context) => _signIn(context, appwriteSignInAnonymously);

  Future signOut() async {
    try {
      await appwriteSignOut();
    } catch (e) {
      debugPrint('Appwrite sign out: $e');
    }
  }

  Future resetPassword({required String email, required BuildContext context}) async {
    try {
      await appwriteResetPassword(email);
    } catch (e) {
      if (context.mounted) _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password reset email sent')));
  }

  Future<String?> _currentPassword(BuildContext context, {String title = 'Current password'}) {
    var password = '';
    return showDialog<String>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        title: Text(title),
        content: TextField(obscureText: true, autofocus: true, onChanged: (value) => password = value),
        actions: [
          TextButton(onPressed: () => Navigator.of(dialogContext).pop(), child: const Text('Cancel')),
          TextButton(onPressed: () => Navigator.of(dialogContext).pop(password), child: const Text('OK')),
        ],
      ),
    );
  }

  Future updateEmail({required String email, required BuildContext context}) async {
    final password = await _currentPassword(context, title: appwriteUserIsAnonymous ? 'Choose a password' : 'Current password');
    if (password == null || !context.mounted) return;
    try {
      await appwriteUpdateEmail(email, password);
    } catch (e) {
      if (context.mounted) _error(context, e);
    }
  }

  Future sendEmailVerification() async {
    try {
      await appwriteSendEmailVerification();
    } catch (e) {
      debugPrint('Appwrite email verification: $e');
    }
  }

  Future updatePassword({required String newPassword, required BuildContext context}) async {
    final password = await _currentPassword(context);
    if (password == null || !context.mounted) return;
    try {
      await appwriteUpdatePassword(newPassword, password);
    } catch (e) {
      if (context.mounted) _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password updated successfully')));
  }

  Future deleteUser(BuildContext context) async {
    try {
      await appwriteBlockUser();
    } catch (e) {
      if (context.mounted) _error(context, e);
    }
  }
}
