import 'package:flutter/foundation.dart';
import 'package:supabase_flutter/supabase_flutter.dart';
export 'package:supabase_flutter/supabase_flutter.dart';

class SupaFlow {
  static const projectUrl = String.fromEnvironment('SUPABASE_URL', defaultValue: 'https://example.supabase.co');
  static const publicKey = String.fromEnvironment('SUPABASE_ANON_KEY', defaultValue: 'supabase_anon_key_example');
  static const schema = 'public';
  static const defaultBucket = 'media';
  static const privateBucket = true;
  static const signedUrlExpiry = 600;
  static const redirectUrl = 'supabaseactions://login-callback';
  static bool _ready = false;

  /// Supabase answered at start-up: false when its URL or key is missing.
  static bool get ready => _ready;

  /// Where Supabase Auth sends the user back (OAuth, email confirmation,
  /// password reset): the app's deep link on Android and iOS, the Site URL of
  /// the Supabase project on the web.
  static String? get authRedirect => kIsWeb || redirectUrl.isEmpty ? null : redirectUrl;
  static SupabaseClient get client => Supabase.instance.client;
  static User? get currentUser => _ready ? client.auth.currentUser : null;
  static Future<void> initialize() async {
    if (projectUrl.isEmpty || publicKey.isEmpty) {
      debugPrint('Supabase is not configured: set its URL and public key in Project Settings > Backend > Supabase.');
      return;
    }
    await Supabase.initialize(url: projectUrl, publishableKey: publicKey, postgrestOptions: const PostgrestClientOptions(schema: schema));
    _ready = true;
  }
  static SupabaseQueryBuilder table(String name) => client.from(name);
  static Future<AuthResponse> signIn(String email, String password) => client.auth.signInWithPassword(email: email, password: password);
  static Future<AuthResponse> signUp(String email, String password) => client.auth.signUp(email: email, password: password, emailRedirectTo: authRedirect);
  static Future<void> signOut() => client.auth.signOut();
  static Future<void> resetPassword(String email) => client.auth.resetPasswordForEmail(email, redirectTo: authRedirect);
  static Future<bool> signInWithOAuth(OAuthProvider provider) => client.auth.signInWithOAuth(provider, redirectTo: authRedirect);
  static Future<String> upload(String path, Uint8List bytes, {String? bucket}) => client.storage.from(bucket ?? defaultBucket).uploadBinary(path, bytes);

  /// The URL of an uploaded file: a signed URL for a private bucket, the
  /// public URL otherwise.
  static Future<String> fileUrl(String path, {String? bucket}) async {
    final storage = client.storage.from(bucket ?? defaultBucket);
    return privateBucket ? await storage.createSignedUrl(path, signedUrlExpiry) : storage.getPublicUrl(path);
  }
  static Future<String> signedUrl(String path, {int expiresIn = signedUrlExpiry, String? bucket}) => client.storage.from(bucket ?? defaultBucket).createSignedUrl(path, expiresIn);
}

abstract class SupabaseTable {
  SupabaseTable(this.tableName);
  final String tableName;

  Future<Map<String, dynamic>> insert(Map<String, dynamic> data) async {
    final rows = await SupaFlow.client.from(tableName).insert(data).select();
    return Map<String, dynamic>.from(rows.first);
  }

  Future<List<Map<String, dynamic>>> update({
    required Map<String, dynamic> data,
    required PostgrestFilterBuilder Function(PostgrestFilterBuilder) matchingRows,
    bool returnRows = false,
  }) async {
    final update = matchingRows(SupaFlow.client.from(tableName).update(data));
    if (!returnRows) {
      await update;
      return [];
    }
    return List<Map<String, dynamic>>.from(await update.select());
  }

  Future<List<Map<String, dynamic>>> delete({
    required PostgrestFilterBuilder Function(PostgrestFilterBuilder) matchingRows,
    bool returnRows = false,
  }) async {
    final delete = matchingRows(SupaFlow.client.from(tableName).delete());
    if (!returnRows) {
      await delete;
      return [];
    }
    return List<Map<String, dynamic>>.from(await delete.select());
  }

  Future<List<Map<String, dynamic>>> queryRows({
    required PostgrestFilterBuilder Function(PostgrestFilterBuilder) queryFn,
    int? limit,
  }) async {
    final query = queryFn(SupaFlow.client.from(tableName).select());
    return List<Map<String, dynamic>>.from(await (limit != null ? query.limit(limit) : query));
  }
}

extension NullSafePostgrestFilters on PostgrestFilterBuilder {
  PostgrestFilterBuilder eqOrNull(String column, dynamic value) => value != null ? eq(column, value) : this;
  PostgrestFilterBuilder neqOrNull(String column, dynamic value) => value != null ? neq(column, value) : this;
  PostgrestFilterBuilder ltOrNull(String column, dynamic value) => value != null ? lt(column, value) : this;
  PostgrestFilterBuilder lteOrNull(String column, dynamic value) => value != null ? lte(column, value) : this;
  PostgrestFilterBuilder gtOrNull(String column, dynamic value) => value != null ? gt(column, value) : this;
  PostgrestFilterBuilder gteOrNull(String column, dynamic value) => value != null ? gte(column, value) : this;
}

// Table: todos
class TodosTable extends SupabaseTable {
  TodosTable() : super('todos');
  static SupabaseQueryBuilder get query => SupaFlow.client.from('todos');
}
