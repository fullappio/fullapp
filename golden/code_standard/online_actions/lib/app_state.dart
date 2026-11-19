import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// The app's state, shared by every page.
///
/// main.dart provides it to the app (`MultiProvider`). In a widget's build, read a value with
/// `context.select<AppState, T>((s) => s.value)`: the widget is rebuilt when that value changes. Write it with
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

  List<String> _tags = ['red', 'green'];
  List<String> get tags => _tags;
  set tags(List<String> value) {
    _tags = value;
    notifyListeners();
  }
}
