import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';

class FFAppState extends ChangeNotifier {
  static FFAppState _instance = FFAppState._internal();
  factory FFAppState() => _instance;
  FFAppState._internal();

  late SharedPreferences prefs;

  Future initializePersistedState() async {
    prefs = await SharedPreferences.getInstance();
    try {
      final stored = prefs.get('ff_rendezVous');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _rendezVous = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
  }

  void update(VoidCallback callback) {
    callback();
    notifyListeners();
  }

  List<dynamic> _rendezVous = [];
  List<dynamic> get rendezVous => _rendezVous;
  set rendezVous(List<dynamic> value) {
    _rendezVous = value;
    prefs.setString('ff_rendezVous', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
  }
}
