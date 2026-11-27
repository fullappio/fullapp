import 'dart:async';

import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

/// The signed-in user (Firebase Auth), as the original's auth_util.
final authManager = FirebaseAuthManager();

String get currentUserUid => FirebaseAuth.instance.currentUser?.uid ?? '';
String get currentUserEmail => FirebaseAuth.instance.currentUser?.email ?? '';
DocumentReference? get currentUserReference => currentUserUid.isEmpty
    ? null
    : FirebaseFirestore.instance.collection('users').doc(currentUserUid);
String get currentUserDisplayName => FirebaseAuth.instance.currentUser?.displayName ?? '';
String get currentUserPhoto => FirebaseAuth.instance.currentUser?.photoURL ?? '';
String get currentUserPhoneNumber => FirebaseAuth.instance.currentUser?.phoneNumber ?? '';
bool get currentUserEmailVerified => FirebaseAuth.instance.currentUser?.emailVerified ?? false;
Future<String> get currentJwtToken async => await FirebaseAuth.instance.currentUser?.getIdToken() ?? '';

/// The signed-in user's document of the users collection (the original's currentUserDocument), kept up to date once
/// it is first read.
Map<String, dynamic>? _currentUserDocument;
bool _watchingUserDocument = false;
StreamSubscription<DocumentSnapshot<Map<String, dynamic>>>? _userDocumentSubscription;
Map<String, dynamic>? get currentUserDocument {
  if (!_watchingUserDocument) {
    _watchingUserDocument = true;
    FirebaseAuth.instance.authStateChanges().listen((user) {
      _userDocumentSubscription?.cancel();
      _currentUserDocument = null;
      if (user == null) return;
      _userDocumentSubscription = FirebaseFirestore.instance.collection('users').doc(user.uid).snapshots().listen((s) => _currentUserDocument = s.data());
    });
  }
  return _currentUserDocument;
}

class FirebaseAuthManager {
  String? _phoneVerificationId;
  ConfirmationResult? _webPhoneConfirmation;

  Future<User?> _signIn(BuildContext context, Future<UserCredential> Function() signIn) async {
    try {
      final credential = await signIn();
      final user = credential.user;
      if (user != null && credential.additionalUserInfo?.isNewUser == true) {
        await FirebaseFirestore.instance.collection('users').doc(user.uid).set({
          'email': user.email,
          'display_name': user.displayName,
          'photo_url': user.photoURL,
          'uid': user.uid,
          'created_time': FieldValue.serverTimestamp(),
        }, SetOptions(merge: true));
      }
      return user;
    } on FirebaseAuthException catch (e) {
      if (!context.mounted) return null;
      _error(context, e);
      return null;
    }
  }

  void _error(BuildContext context, FirebaseAuthException e) {
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).hideCurrentSnackBar();
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Error: ${e.message ?? e.code}')));
  }

  Future<User?> signInWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => FirebaseAuth.instance.signInWithEmailAndPassword(email: email.trim(), password: password));

  Future<User?> createAccountWithEmail(BuildContext context, String email, String password) =>
      _signIn(context, () => FirebaseAuth.instance.createUserWithEmailAndPassword(email: email.trim(), password: password));

  Future<User?> signInAnonymously(BuildContext context) =>
      _signIn(context, () => FirebaseAuth.instance.signInAnonymously());

  Future<User?> _signInWithProvider(BuildContext context, AuthProvider provider) => _signIn(
      context, () => kIsWeb ? FirebaseAuth.instance.signInWithPopup(provider) : FirebaseAuth.instance.signInWithProvider(provider));

  Future<User?> signInWithGoogle(BuildContext context) => _signInWithProvider(context, GoogleAuthProvider());
  Future<User?> signInWithApple(BuildContext context) => _signInWithProvider(context, AppleAuthProvider());
  Future<User?> signInWithGithub(BuildContext context) => _signInWithProvider(context, GithubAuthProvider());

  Future<User?> signInWithJwtToken(BuildContext context, String jwtToken) =>
      _signIn(context, () => FirebaseAuth.instance.signInWithCustomToken(jwtToken));

  Future signOut() => FirebaseAuth.instance.signOut();

  Future resetPassword({required String email, required BuildContext context}) async {
    try {
      await FirebaseAuth.instance.sendPasswordResetEmail(email: email);
    } on FirebaseAuthException catch (e) {
      if (!context.mounted) return;
      _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password reset email sent')));
  }

  Future updateEmail({required String email, required BuildContext context}) async {
    try {
      await FirebaseAuth.instance.currentUser?.verifyBeforeUpdateEmail(email);
    } on FirebaseAuthException catch (e) {
      if (!context.mounted) return;
      _error(context, e);
    }
  }

  Future sendEmailVerification() async => FirebaseAuth.instance.currentUser?.sendEmailVerification();

  Future updatePassword({required String newPassword, required BuildContext context}) async {
    try {
      await FirebaseAuth.instance.currentUser?.updatePassword(newPassword);
    } on FirebaseAuthException catch (e) {
      if (!context.mounted) return;
      _error(context, e);
      return;
    }
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Password updated successfully')));
  }

  Future deleteUser(BuildContext context) async {
    try {
      await FirebaseAuth.instance.currentUser?.delete();
    } on FirebaseAuthException catch (e) {
      if (!context.mounted) return;
      _error(context, e);
    }
  }

  Future beginPhoneAuth({
    required BuildContext context,
    required String phoneNumber,
    required void Function(BuildContext) onCodeSent,
  }) async {
    if (kIsWeb) {
      _webPhoneConfirmation = await FirebaseAuth.instance.signInWithPhoneNumber(phoneNumber);
      if (context.mounted) onCodeSent(context);
      return;
    }
    final completer = Completer<bool>();
    await FirebaseAuth.instance.verifyPhoneNumber(
      phoneNumber: phoneNumber,
      verificationCompleted: (_) {},
      verificationFailed: (e) {
        if (!completer.isCompleted) completer.complete(false);
        _error(context, e);
      },
      codeSent: (verificationId, _) {
        _phoneVerificationId = verificationId;
        if (!completer.isCompleted) completer.complete(true);
        if (context.mounted) onCodeSent(context);
      },
      codeAutoRetrievalTimeout: (_) {},
    );
    await completer.future;
  }

  Future<User?> verifySmsCode({required BuildContext context, required String smsCode}) {
    final confirmation = _webPhoneConfirmation;
    if (confirmation != null) {
      return _signIn(context, () => confirmation.confirm(smsCode));
    }
    return _signIn(
        context,
        () => FirebaseAuth.instance.signInWithCredential(
            PhoneAuthProvider.credential(verificationId: _phoneVerificationId ?? '', smsCode: smsCode)));
  }
}
