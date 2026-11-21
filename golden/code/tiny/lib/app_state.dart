import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// The app's state, shared by every page.
///
/// main.dart provides it to the app (`MultiProvider`). In a widget's build, read a value with
/// `context.select<AppState, T>((s) => s.value)`: the widget is rebuilt when that value changes. A list, a map or JSON
/// is read in a record, `context.select<AppState, (List<T>,)>((s) => (s.value,)).$1`, so that it is compared as the same
/// object and not item by item: give it a new one to change it. Write a value with
/// `context.read<AppState>().value = …` (each setter notifies the widgets that read it). Without a `BuildContext`
/// (a timer, a background task, custom code), use `AppState.instance`.
class AppState extends ChangeNotifier {
  AppState._();

  /// The app's one state: what main.dart provides.
  static final AppState instance = AppState._();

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
    notifyListeners();
  }

  String _variable2 = '';
  String get variable2 => _variable2;
  set variable2(String value) {
    _variable2 = value;
    notifyListeners();
  }
}
