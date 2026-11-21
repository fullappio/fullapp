import 'package:flutter/foundation.dart';
import 'dart:async';
import 'package:purchases_flutter/purchases_flutter.dart';
import 'package:firebase_auth/firebase_auth.dart';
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
  bool get loggedIn => Firebase.apps.isNotEmpty && FirebaseAuth.instance.currentUser != null;
  Future<void> initialize() async {
    try { if (Firebase.apps.isEmpty) await Firebase.initializeApp(); } catch (error) { debugPrint('Firebase initialization failed: $error'); }
    if (Firebase.apps.isNotEmpty) FirebaseAuth.instance.authStateChanges().listen((_) => notifyListeners());
    try {
      final apiKey = kIsWeb ? '' : (defaultTargetPlatform == TargetPlatform.iOS || defaultTargetPlatform == TargetPlatform.macOS) ? 'appl_key' : defaultTargetPlatform == TargetPlatform.android ? 'goog_key' : '';
      if (apiKey.isNotEmpty) {
        await Purchases.configure(PurchasesConfiguration(apiKey));
        Purchases.addCustomerInfoUpdateListener(_customer);
        unawaited(refreshRevenue().catchError((Object error) => debugPrint('RevenueCat data unavailable: $error')));
      }
    } catch (error) { debugPrint('RevenueCat initialization failed: $error'); }
    notifyListeners();
  }
  Map<String, dynamic>? _offering(Offering? value) {
    if (value == null) return null;
    return {'identifier': value.identifier, 'description': value.serverDescription, 'metadata': value.metadata,
      'availablePackages': value.availablePackages.map((p) => {'identifier': p.identifier,
        'storeProduct': {'identifier': p.storeProduct.identifier, 'title': p.storeProduct.title,
          'description': p.storeProduct.description, 'price': p.storeProduct.price,
          'priceString': p.storeProduct.priceString, 'currencyCode': p.storeProduct.currencyCode}}).toList()};
  }
  void _customer(CustomerInfo info) {
    revenue['Active Entitlement IDs'] = info.entitlements.active.keys.toList();
    revenue['Original App User ID'] = info.originalAppUserId;
    revenue['Has Active Subscription'] = info.activeSubscriptions.isNotEmpty;
    revenue['Customer Info'] = {'originalAppUserId': info.originalAppUserId, 'activeSubscriptions': info.activeSubscriptions,
      'allPurchasedProductIdentifiers': info.allPurchasedProductIdentifiers, 'latestExpirationDate': info.latestExpirationDate,
      'firstSeen': info.firstSeen, 'managementURL': info.managementURL, 'allExpirationDates': info.allExpirationDates,
      'allPurchaseDates': info.allPurchaseDates, 'requestDate': info.requestDate};
    notifyListeners();
  }
  Future<void> refreshRevenue() async {
    _customer(await Purchases.getCustomerInfo());
    final offerings = await Purchases.getOfferings();
    revenue['Current Offering'] = _offering(offerings.current);
    revenue['All Offerings'] = offerings.all.map((key, value) => MapEntry(key, _offering(value)));
    notifyListeners();
  }
}
