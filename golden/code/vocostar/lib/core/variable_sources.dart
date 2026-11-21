import '../backend/schema/structs/user_struct.dart';
import 'package:firebase_core/firebase_core.dart';
// Runtime support for configured Set from Variable bindings.
import 'dart:convert';
export 'dart:convert' show jsonDecode;
import 'package:flutter/material.dart';
export 'package:flutter/foundation.dart' show kIsWeb, kDebugMode, defaultTargetPlatform, TargetPlatform;

class VariableRouteObserver extends NavigatorObserver {
  final _stack = <Route<dynamic>>[];
  List<String> get routes => _stack.map((r) => r.settings.name ?? '/').toList();
  @override
  void didPush(Route<dynamic> route, Route<dynamic>? previousRoute) { _stack.add(route); }
  @override
  void didPop(Route<dynamic> route, Route<dynamic>? previousRoute) { _stack.remove(route); }
  @override
  void didRemove(Route<dynamic> route, Route<dynamic>? previousRoute) { _stack.remove(route); }
  @override
  void didReplace({Route<dynamic>? newRoute, Route<dynamic>? oldRoute}) {
    final index = _stack.indexOf(oldRoute!);
    if (index >= 0) { if (newRoute == null) { _stack.removeAt(index); } else { _stack[index] = newRoute; } }
  }
}
final routeObserver = VariableRouteObserver();

final variableServices = VariableServices();
class VariableServices extends ChangeNotifier {
  final Map<String, dynamic> _remote = {};
  final Map<String, dynamic> revenue = {};
  dynamic location;
  String remoteString(String key) => (_remote[key] ?? '').toString();
  int remoteInt(String key) => (_remote[key] as num?)?.toInt() ?? 0;
  double remoteDouble(String key) => (_remote[key] as num?)?.toDouble() ?? 0.0;
  bool remoteBool(String key) => _remote[key] == true;
  dynamic remoteJson(String key) { final value = _remote[key]; return value is String ? jsonDecode(value) : value; }
  String authToken = '';
  String authRefreshToken = '';
  DateTime? authTokenExpiry;
  String authUserId = '';
  dynamic authUserData;
  void signIn({String? token, String? refreshToken, DateTime? expiry, String? userId, dynamic userData}) {
    authToken = token ?? '';
    authRefreshToken = refreshToken ?? '';
    authTokenExpiry = expiry;
    authUserId = userId ?? '';
    authUserData = userData is UserStruct ? userData.toMap() : userData;
    notifyListeners();
  }
  void signOut() => signIn();
  bool get loggedIn => authToken.isNotEmpty || authUserId.isNotEmpty;
  Future<void> initialize() async {
    try { if (Firebase.apps.isEmpty) await Firebase.initializeApp(); } catch (error) { debugPrint('Firebase initialization failed: $error'); }
    notifyListeners();
  }
}
