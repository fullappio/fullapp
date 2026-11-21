import 'package:flutter_secure_storage/flutter_secure_storage.dart';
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
    authUserData = userData;
    notifyListeners();
    _saveAuthSession();
  }
  // Persist Auth Sessions: the session is kept on the device and given back when the app starts.
  static const _authSessionKey = 'authSession';
  Future<void> _saveAuthSession() async {
    try {
      final value = jsonEncode({'token': authToken, 'refreshToken': authRefreshToken, 'expiry': authTokenExpiry?.millisecondsSinceEpoch, 'userId': authUserId, 'userData': authUserData});
      await const FlutterSecureStorage().write(key: _authSessionKey, value: value);
    } catch (error) {
      debugPrint('Auth session not saved: $error');
    }
  }
  Future<void> _restoreAuthSession() async {
    try {
      final value = await const FlutterSecureStorage().read(key: _authSessionKey);
      if (value == null || value.isEmpty) return;
      final session = jsonDecode(value) as Map<String, dynamic>;
      authToken = session['token'] as String? ?? '';
      authRefreshToken = session['refreshToken'] as String? ?? '';
      final expiry = session['expiry'] as int?;
      authTokenExpiry = expiry == null ? null : DateTime.fromMillisecondsSinceEpoch(expiry);
      authUserId = session['userId'] as String? ?? '';
      authUserData = session['userData'];
    } catch (error) {
      debugPrint('Auth session not restored: $error');
    }
  }
  void signOut() => signIn();
  bool get loggedIn => authToken.isNotEmpty || authUserId.isNotEmpty;
  Future<void> initialize() async {
    await _restoreAuthSession();
    notifyListeners();
  }
}
