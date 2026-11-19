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
    await Supabase.initialize(url: projectUrl, publishableKey: publicKey, postgrestOptions: const PostgrestClientOptions(schema: schema));
  }
  static SupabaseQueryBuilder table(String name) => client.from(name);
  static Future<AuthResponse> signIn(String email, String password) => client.auth.signInWithPassword(email: email, password: password);
  static Future<AuthResponse> signUp(String email, String password) => client.auth.signUp(email: email, password: password, emailRedirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<void> signOut() => client.auth.signOut();
  static Future<void> resetPassword(String email) => client.auth.resetPasswordForEmail(email, redirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<bool> signInWithOAuth(OAuthProvider provider) => client.auth.signInWithOAuth(provider, redirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<String> upload(String path, Uint8List bytes) => client.storage.from(defaultBucket).uploadBinary(path, bytes);
  static Future<String> fileUrl(String path) async => await signedUrl(path);
  static Future<String> signedUrl(String path, {int expiresIn = 3600}) => client.storage.from(defaultBucket).createSignedUrl(path, expiresIn);
}

abstract class SupabaseTable {
  SupabaseTable(this.tableName);
  final String tableName;

  Future<Map<String, dynamic>> insert(Map<String, dynamic> data) async =>
      Map<String, dynamic>.from(await SupaFlow.client.from(tableName).insert(data).select().single());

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

// Table: notes
class NotesTable extends SupabaseTable {
  NotesTable() : super('notes');
  static SupabaseQueryBuilder get query => SupaFlow.client.from('notes');
}
