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
