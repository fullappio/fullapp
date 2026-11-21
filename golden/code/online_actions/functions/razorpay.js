const functions = require("firebase-functions/v1");
const crypto = require("crypto");

// Credentials (Settings › Razorpay), the secret of each mode.
const kTestKeySecret = "rzp_secret_123";
const kProdKeySecret = "";

/**
 * Checks a Razorpay payment's signature with the key secret of the mode used.
 */
exports.verifyRazorpayPayment = functions.https.onCall(async (data, context) => {
  if (!context.auth) {
    return "Unauthenticated calls are not allowed.";
  }
  const secret = data.isProd ? kProdKeySecret : kTestKeySecret;
  const expected = crypto
    .createHmac("sha256", secret)
    .update(`${data.orderId}|${data.paymentId}`)
    .digest("hex");
  return { valid: expected === data.signature };
});
