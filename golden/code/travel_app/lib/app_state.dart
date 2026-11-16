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
      final stored = prefs.get('ff_userName');
      if (stored != null) {
        final dynamic value = stored;
        _userName = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
  }

  void update(VoidCallback callback) {
    callback();
    notifyListeners();
  }

  int _favoriteCount = 0;
  int get favoriteCount => _favoriteCount;
  set favoriteCount(int value) {
    _favoriteCount = value;
  }

  String _userName = 'Traveler';
  String get userName => _userName;
  set userName(String value) {
    _userName = value;
    prefs.setString('ff_userName', value);
  }

  bool _isBooked = false;
  bool get isBooked => _isBooked;
  set isBooked(bool value) {
    _isBooked = value;
  }
}
