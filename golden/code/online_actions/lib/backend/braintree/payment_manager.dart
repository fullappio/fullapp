import '../cloud_functions/cloud_functions.dart';

const bool _isProd = false;

// The Braintree tokenization key (Settings › Braintree).
const _kTokenizationKey = 'sandbox_key';
const _kAppleMerchantId = '';
const _kGoogleMerchantId = '';

String braintreeClientToken() => _kTokenizationKey;
String braintreeAppleMerchantId() => _kAppleMerchantId;
String braintreeGoogleMerchantId() => _kGoogleMerchantId;

class PaymentResponse {
  const PaymentResponse({this.transactionId, this.errorMessage});
  final String? transactionId;
  final String? errorMessage;
}

/// The original's processBraintreePayment: the project's processBraintreePayment Cloud Function (functions/braintree.js).
Future<PaymentResponse> processBraintreePayment(
  double amount,
  String nonce, [
  String? deviceData,
]) async {
  final response = await makeCloudCall(
    _isProd ? 'processBraintreePayment' : 'processBraintreeTestPayment',
    {
      'amount': amount,
      'paymentNonce': nonce,
      if (deviceData != null) 'deviceData': deviceData,
    },
  );
  if (response.containsKey('error') || !response.containsKey('transactionId')) {
    return PaymentResponse(errorMessage: (response['error'] ?? 'Error processing payment.').toString());
  }
  return PaymentResponse(transactionId: response['transactionId'] as String?);
}
