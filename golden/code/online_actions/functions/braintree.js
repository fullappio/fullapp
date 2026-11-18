const functions = require("firebase-functions/v1");
const braintree = require("braintree");

// Credentials (Settings › Braintree)
const kMerchantId = "merchant";
const kPublicKey = "public";
const kPrivateKey = "private";

/**
 * The original's Braintree Cloud Functions (pool 0xb1ae8…0xb1b30).
 */
exports.processBraintreePayment = functions.https.onCall(
  async (data, context) => {
    if (!context.auth) {
      return "Unauthenticated calls are not allowed.";
    }
    return await processTransaction(data.amount, data.paymentNonce, data.deviceData, true);
  }
);

exports.processBraintreeTestPayment = functions.https.onCall(
  async (data, context) => {
    if (!context.auth) {
      return "Unauthenticated calls are not allowed.";
    }
    return await processTransaction(data.amount, data.paymentNonce, data.deviceData, false);
  }
);

async function processTransaction(amount, paymentNonce, deviceData, isProd) {
  const gateway = new braintree.BraintreeGateway({
    environment: false ? braintree.Environment.Production : braintree.Environment.Sandbox,
    merchantId: kMerchantId,
    publicKey: kPublicKey,
    privateKey: kPrivateKey,
  });
  return await gateway.transaction
    .sale({
      amount,
      paymentMethodNonce: paymentNonce,
      deviceData,
      options: {
        submitForSettlement: true,
      },
    })
    .then(
      (result) => {
        return result.success
          ? { transactionId: result.transaction.id }
          : { error: "Error processing payment." };
      },
      async (error) => {
        console.log(`Error: ${error}`);
        return { error: userFacingMessage(error) };
      }
    );
}

/**
 * Sanitize the error message for the user.
 */
function userFacingMessage(error) {
  return error.type
    ? error.message
    : "An error occurred, developers have been alerted";
}
