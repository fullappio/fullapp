Future<List<Map<String, Object?>>> sqliteRead(String sql, List<Object?> args) => Future.error(UnsupportedError('SQLite queries require an Android, iOS or macOS local run.'));
