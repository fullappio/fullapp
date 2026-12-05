import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import '/backend/supabase/supabase.dart';

/// The signed-in user (Supabase Auth), as the original's auth_util.
final authManager = SupabaseAuthManager();

String get currentUserUid => Supabase.instance.client.auth.currentUser?.id ?? '';
String get currentUserEmail => Supabase.instance.client.auth.currentUser?.email ?? '';
// Firestore's user document and reference don't exist with Supabase: none.
dynamic get currentUserReference => null;
Map<String, dynamic>? get currentUserDocument => null;
String get currentUserDisplayName => (Supabase.instance.client.auth.currentUser?.userMetadata?['full_name'] ?? '').toString();
String get currentUserPhoto => (Supabase.instance.client.auth.currentUser?.userMetadata?['avatar_url'] ?? '').toString();
String get currentUserPhoneNumber => Supabase.instance.client.auth.currentUser?.phone ?? '';
bool get currentUserEmailVerified => Supabase.instance.client.auth.currentUser?.emailConfirmedAt != null;
Future<String> get currentJwtToken async => Supabase.instance.client.auth.currentSession?.accessToken ?? '';

class SupabaseAuthManager {
  GoTrueClient get _auth => Supabase.instance.client.auth;
  String _phone = '';

  void _error(BuildContext context, Object e) {
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).hideCurrentSnackBar();
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Error: ${e is AuthException ? e.message : e}')));
  }

  Future<User?> _signIn(BuildContext context, Future<AuthResponse> Function() signIn) async {
    try {
      return (await signIn()).user;
    } catch (e) {
      if (!context.mounted) return null;
      _error(context, e);
      return null;
    }
  }

  /// Opens the provider's page; Supabase comes back to the app by its deep link
  /// (SupaFlow.authRedirect) and signs the user in. On the web the page itself
  /// leaves for the provider and comes back signed in.
  Future<User?> _oauth(BuildContext context, OAuthProvider provider) async {
    final before = _auth.currentSession?.accessToken;
    final signedIn = kIsWeb
        ? null
        : _auth.onAuthStateChange
            .firstWhere((state) => state.event == AuthChangeEvent.signedIn && state.session != null && state.session!.accessToken != before)
            .timeout(const Duration(minutes: 5));
    try {
      final launched = await _auth.signInWithOAuth(provider, redirectTo: SupaFlow.authRedirect);
      if (!launched || signedIn == null) {
        signedIn?.ignore();
        return null;
      }
      return (await signedIn).session?.user;
    } catch (e) {
      signedIn?.ignore();
      if (!context.mounted) return null;
      _error(context, e);
      return null;
    }
  }

  Future<User?> signInWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => _auth.signInWithPassword(email: email.trim(), password: password));

  Future<User?> createAccountWithEmail(BuildContext context, String email, String password) async {
    try {
      final response = await _auth.signUp(email: email.trim(), password: password, emailRedirectTo: SupaFlow.authRedirect);
      if (response.session == null && response.user != null) {
        // The project confirms addresses: the user signs in from the link of the email.
        if (context.mounted) {
          if (!context.mounted) return null;
          ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Check your email to confirm your account.')));
        }
        return null;
      }
      return response.user;
    } catch (e) {
      if (!context.mounted) return null;
      _error(context, e);
      return null;
    }
  }

  Future<User?> signInAnonymously(BuildContext context) => _signIn(context, () => _auth.signInAnonymously());
  Future<User?> signInWithGoogle(BuildContext context) => _oauth(context, OAuthProvider.google);
  Future<User?> signInWithApple(BuildContext context) => _oauth(context, OAuthProvider.apple);
  Future<User?> signInWithGithub(BuildContext context) => _oauth(context, OAuthProvider.github);

  Future signOut() => _auth.signOut();

  Future resetPassword({required String email, required BuildContext context}) async {
    try {
      await _auth.resetPasswordForEmail(email.trim(), redirectTo: SupaFlow.authRedirect);
    } catch (e) {
      if (!context.mounted) return;
      _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password reset email sent')));
  }

  Future updateEmail({required String email, required BuildContext context}) async {
    try {
      await _auth.updateUser(UserAttributes(email: email.trim()), emailRedirectTo: SupaFlow.authRedirect);
    } catch (e) {
      if (!context.mounted) return;
      _error(context, e);
    }
  }

  // Supabase confirms the address with the link of its sign-up email: nothing more to send from the app.
  Future sendEmailVerification() async {}

  Future updatePassword({required String newPassword, required BuildContext context}) async {
    try {
      await _auth.updateUser(UserAttributes(password: newPassword));
    } catch (e) {
      if (!context.mounted) return;
      _error(context, e);
    }
  }

  Future beginPhoneAuth({
    required BuildContext context,
    required String phoneNumber,
    required void Function(BuildContext) onCodeSent,
  }) async {
    try {
      _phone = phoneNumber;
      await _auth.signInWithOtp(phone: phoneNumber);
    } catch (e) {
      if (!context.mounted) return;
      _error(context, e);
      return;
    }
    if (context.mounted) onCodeSent(context);
  }

  Future<User?> verifySmsCode({required BuildContext context, required String smsCode}) =>
      _signIn(context, () => _auth.verifyOTP(type: OtpType.sms, phone: _phone, token: smsCode));
}
