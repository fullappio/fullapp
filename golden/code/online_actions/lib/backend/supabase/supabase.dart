import 'dart:typed_data';
import 'package:supabase_flutter/supabase_flutter.dart';
export 'package:supabase_flutter/supabase_flutter.dart';

class SupaFlow {
  static const projectUrl = String.fromEnvironment('SUPABASE_URL', defaultValue: 'https://example.supabase.co');
  static const publicKey = String.fromEnvironment('SUPABASE_ANON_KEY', defaultValue: 'public-anon-key');
  static const schema = 'public';
  static const defaultBucket = '';
  static const redirectUrl = '';
  static SupabaseClient get client => Supabase.instance.client;
  static User? get currentUser => client.auth.currentUser;
  static Future<void> initialize() async {
    if (projectUrl.isEmpty || publicKey.isEmpty) { throw StateError('Set Supabase URL and public key for this environment.'); }
    await Supabase.initialize(url: projectUrl, anonKey: publicKey, postgrestOptions: const PostgrestClientOptions(schema: schema));
  }
  static SupabaseQueryBuilder table(String name) => client.from(name);
  static Future<AuthResponse> signIn(String email, String password) => client.auth.signInWithPassword(email: email, password: password);
  static Future<AuthResponse> signUp(String email, String password) => client.auth.signUp(email: email, password: password, emailRedirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<void> signOut() => client.auth.signOut();
  static Future<void> resetPassword(String email) => client.auth.resetPasswordForEmail(email, redirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<bool> signInWithOAuth(OAuthProvider provider) => client.auth.signInWithOAuth(provider, redirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<String> upload(String path, Uint8List bytes) => client.storage.from(defaultBucket).uploadBinary(path, bytes);
  static Future<String> fileUrl(String path) async => true ? await signedUrl(path) : client.storage.from(defaultBucket).getPublicUrl(path);
  static Future<String> signedUrl(String path, {int expiresIn = 3600}) => client.storage.from(defaultBucket).createSignedUrl(path, expiresIn);
}
