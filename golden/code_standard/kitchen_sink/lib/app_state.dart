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

  bool _flag = true;
  bool get flag => _flag;
  set flag(bool value) {
    _flag = value;
  }

  int _count = 0;
  int get count => _count;
  set count(int value) {
    _count = value;
  }
}
