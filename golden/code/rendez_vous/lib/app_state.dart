import 'dart:convert';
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
    // A value saved by an earlier version of the app is read under its older key (`ff_<name>`) when the new
    // one is absent: the app keeps what it saved on the device.
    try {
      final stored = prefs.get('rendezVous') ?? prefs.get('ff_rendezVous');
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
    prefs.setString('rendezVous', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
    notifyListeners();
  }
}
