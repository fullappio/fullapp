import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';

class AppState extends ChangeNotifier {
  static AppState _instance = AppState._internal();
  factory AppState() => _instance;
  AppState._internal();

  late SharedPreferences prefs;

  Future initializePersistedState() async {
    prefs = await SharedPreferences.getInstance();
  }

  void update(VoidCallback callback) {
    callback();
    notifyListeners();
  }

  String _variable1 = '';
  String get variable1 => _variable1;
  set variable1(String value) {
    _variable1 = value;
  }

  String _variable2 = '';
  String get variable2 => _variable2;
  set variable2(String value) {
    _variable2 = value;
  }
}
