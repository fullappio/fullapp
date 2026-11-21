import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:razorpay_flutter/razorpay_flutter.dart';

// The Razorpay key id (Settings › Razorpay).
const _kRazorpayKeyId = 'rzp_test_123';
const _kBusinessName = 'Online Actions';
const bool _isProd = false;

bool get razorpayLiveMode => _isProd;

/// The original's processRazorpayPayment: Razorpay's checkout, the payment id given to onReceivedResponse.
Future processRazorpayPayment(
  BuildContext context, {
  required num amount,
  required String currency,
  String? receipt,
  String? description,
  String? userName,
  String? userEmail,
  String? userContact,
  required void Function(String paymentId) onReceivedResponse,
}) async {
  if (kIsWeb) {
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Razorpay payments are not supported on the web in this app.')));
    return;
  }
  final razorpay = Razorpay();
  razorpay.on(Razorpay.EVENT_PAYMENT_SUCCESS, (PaymentSuccessResponse response) {
    onReceivedResponse(response.paymentId ?? '');
    razorpay.clear();
  });
  razorpay.on(Razorpay.EVENT_PAYMENT_ERROR, (PaymentFailureResponse response) {
    if (context.mounted) {
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Error: ${response.message ?? response.code}')));
    }
    razorpay.clear();
  });
  razorpay.open({
    'key': _kRazorpayKeyId,
    if (_kBusinessName.isNotEmpty) 'name': _kBusinessName,
    'amount': amount.round(),
    'currency': currency,
    if (description != null) 'description': description,
    'prefill': {
      if (userContact != null) 'contact': userContact,
      if (userEmail != null) 'email': userEmail,
    },
  });
}
