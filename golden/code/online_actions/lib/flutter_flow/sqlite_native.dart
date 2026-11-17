import 'dart:io';
import 'package:flutter/services.dart';
import 'package:sqflite/sqflite.dart';
Future<Database>? _database;
Future<Database> _open() async {
  final root = await getDatabasesPath();
  final file = File('$root/flowcraft.db');
  if (!await file.exists()) {
    await file.parent.create(recursive: true);
    final bytes = await rootBundle.load('assets/database.db');
    await file.writeAsBytes(bytes.buffer.asUint8List(bytes.offsetInBytes,bytes.lengthInBytes));
  }
  return openDatabase(file.path, readOnly: true);
}
Future<List<Map<String,Object?>>> ffSqliteRead(String sql, List<Object?> args) async {
  final database = await (_database ??= _open());
  return database.rawQuery(sql,args);
}
