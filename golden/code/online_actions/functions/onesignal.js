const functions = require("firebase-functions/v1");
const axios = require("axios");

// Credentials (Settings › OneSignal)
const kOneSignalAppId = "onesignal-app";
const kOneSignalApiKey = "onesignal-key";
const kOneSignalUsageHeader = "FlutterFlow | Partner Integration";

/**
 * The original's OneSignal Cloud Functions: the signed-in user added to the app's OneSignal users (with their email and
 * SMS subscriptions and tags), or deleted.
 */
exports.addUser = functions.https.onCall(async (data, context) => {
  if (!context.auth || context.auth.uid != data.user_id) {
    return "Unauthenticated calls are not allowed.";
  }
  const user = {
    identity: { external_id: data.user_id },
    properties: { tags: data.tags || {} },
    subscriptions: data.subscriptions || [],
  };
  const response = await axios.post(`https://api.onesignal.com/apps/${kOneSignalAppId}/users`, user, {
    headers: { Authorization: `Key ${kOneSignalApiKey}`, "OneSignal-Usage": kOneSignalUsageHeader },
  });
  return response.data;
});

exports.deleteUser = functions.https.onCall(async (data, context) => {
  if (!context.auth || context.auth.uid != data.user_id) {
    return "Unauthenticated calls are not allowed.";
  }
  const url = `https://api.onesignal.com/apps/${kOneSignalAppId}/users/by/external_id/${data.user_id}`;
  await axios.delete(url, {
    headers: { Authorization: `Key ${kOneSignalApiKey}`, "OneSignal-Usage": kOneSignalUsageHeader },
  });
  return "User deleted.";
});
