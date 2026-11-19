import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter_stripe/flutter_stripe.dart';

import '../cloud_functions/cloud_functions.dart';

final _isProd = true;

// Stripe Credentials
const _kStripePublishableKey = 'pk_test_123';
const _kAppleMerchantId = '';
const _kMerchantDisplayName = 'Online Actions';

String stripePublishableKey() => _kStripePublishableKey;

Future initializeStripe() async {
  Stripe.publishableKey = stripePublishableKey();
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

/// The original's processStripePayment: the project's initStripePayment Cloud Function (functions/stripe.js) makes the
/// payment intent, the payment sheet collects the payment.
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
    await Stripe.instance.initPaymentSheet(
      paymentSheetParameters: SetupPaymentSheetParameters(
        paymentIntentClientSecret: response['paymentIntent'] as String,
        customerEphemeralKeySecret: response['ephemeralKey'] as String,
        customerId: response['customer'] as String,
        merchantDisplayName: _kMerchantDisplayName,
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
