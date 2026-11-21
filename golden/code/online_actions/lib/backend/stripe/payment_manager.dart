import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter_stripe/flutter_stripe.dart';

import '../cloud_functions/cloud_functions.dart';

/// Settings › Stripe › Production mode.
const bool _isProd = false;

// Settings › Stripe: the publishable key of the mode chosen and the merchant.
const _kStripePublishableKey = 'pk_test_123';
const _kMerchantDisplayName = 'Online Actions';
const _kMerchantCountryCode = 'US';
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

class StripePaymentResponse {
  const StripePaymentResponse({this.paymentId, this.errorMessage});
  final String? paymentId;
  final String? errorMessage;
}

/// The project's initStripePayment Cloud Function (functions/stripe.js) makes the payment intent, the payment sheet
/// collects the payment.
Future<StripePaymentResponse> processStripePayment(
  BuildContext context, {
  required num amount,
  required String currency,
  required String customerEmail,
  String customerName = '',
  String description = '',
  bool allowGooglePay = false,
  bool allowApplePay = false,
  ThemeMode themeStyle = ThemeMode.system,
  Color? buttonColor,
  Color? buttonTextColor,
}) async {
  if (kIsWeb) {
    return const StripePaymentResponse(errorMessage: 'Stripe payments are not supported on the web in this app.');
  }
  try {
    await initializeStripe();
    final response = await makeCloudCall(
      _isProd ? 'initStripePayment' : 'initStripeTestPayment',
      {
        'amount': amount.round(),
        'currency': currency,
        'email': customerEmail,
        'name': customerName,
        'description': description,
      },
    );
    if (response['success'] != true) {
      return StripePaymentResponse(errorMessage: (response['error'] ?? 'Unable to start the payment.').toString());
    }
    final wallets = _kMerchantCountryCode.isNotEmpty;
    await Stripe.instance.initPaymentSheet(
      paymentSheetParameters: SetupPaymentSheetParameters(
        paymentIntentClientSecret: response['paymentIntent'] as String,
        customerEphemeralKeySecret: response['ephemeralKey'] as String,
        customerId: response['customer'] as String,
        merchantDisplayName: _kMerchantDisplayName,
        googlePay: allowGooglePay && wallets ? PaymentSheetGooglePay(merchantCountryCode: _kMerchantCountryCode, currencyCode: currency, testEnv: !_isProd) : null,
        applePay: allowApplePay && wallets && _kAppleMerchantId.isNotEmpty ? const PaymentSheetApplePay(merchantCountryCode: _kMerchantCountryCode) : null,
        style: themeStyle,
      ),
    );
    await Stripe.instance.presentPaymentSheet();
    return StripePaymentResponse(paymentId: response['paymentId'] as String?);
  } on StripeException catch (e) {
    return StripePaymentResponse(errorMessage: e.error.localizedMessage ?? e.error.message);
  } catch (e) {
    return StripePaymentResponse(errorMessage: '$e');
  }
}
