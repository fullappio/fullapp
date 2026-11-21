import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter_stripe/flutter_stripe.dart';

/// Settings › Stripe › Production mode.
const bool _isProd = false;

// Settings › Stripe: the publishable key of the mode chosen and the merchant.
const _kStripePublishableKey = '';
const _kMerchantDisplayName = '';
const _kMerchantCountryCode = '';
const _kAppleMerchantId = '';

String stripePublishableKey() => _kStripePublishableKey;
String stripeMerchantDisplayName() => _kMerchantDisplayName;
String stripeMerchantCountryCode() => _kMerchantCountryCode;
bool get stripeLiveMode => _isProd;

/// Called by main() before the app starts.
Future initializeStripe() async {
  if (kIsWeb || _kStripePublishableKey.isEmpty) {
    return;
  }
  Stripe.publishableKey = _kStripePublishableKey;
  if (_kAppleMerchantId.isNotEmpty) {
    Stripe.merchantIdentifier = _kAppleMerchantId;
  }
  await Stripe.instance.applySettings();
}
