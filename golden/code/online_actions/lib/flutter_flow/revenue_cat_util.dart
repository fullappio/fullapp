import 'package:flutter/foundation.dart';
import 'package:purchases_flutter/purchases_flutter.dart';

/// The offerings RevenueCat returned last.
Offerings? offerings;

/// The original's revenue_cat util, as the RevenueCat actions call it (pool 0x6aa48…0x6ab28).
Future loadOfferings() async {
  try {
    offerings = await Purchases.getOfferings();
  } catch (e) {
    debugPrint('Unable to load offerings: $e');
  }
}

/// Purchases the package of the current offering; whether it went through.
Future<bool> purchasePackage(String package) async {
  if (offerings == null) {
    await loadOfferings();
  }
  final match = offerings?.current?.availablePackages.where((p) => p.identifier == package).firstOrNull;
  if (match == null) {
    return false;
  }
  try {
    await Purchases.purchase(PurchaseParams.package(match));
    return true;
  } catch (e) {
    debugPrint('Unable to purchase package: $e');
    return false;
  }
}

Future restorePurchases() async {
  try {
    await Purchases.restorePurchases();
  } catch (e) {
    debugPrint('Unable to restore purchases: $e');
  }
}

Future<bool?> isEntitled(String entitlementId) async {
  try {
    final info = await Purchases.getCustomerInfo();
    return info.entitlements.active.containsKey(entitlementId);
  } catch (_) {
    return null;
  }
}
