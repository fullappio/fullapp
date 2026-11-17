const functions = require("firebase-functions/v1");
const admin = require("firebase-admin");

if (!admin.apps.length) admin.initializeApp();
const firestore = admin.firestore();
const kUsersCollection = 'users';

// The original's sendPushNotificationsTrigger: a new ff_push_notifications document is sent to its users' devices.
exports.sendPushNotificationsTrigger = functions.firestore
  .document("ff_push_notifications/{id}")
  .onCreate(async (snapshot) => {
    const data = snapshot.data();
    const title = data.notification_title || "";
    const body = data.notification_text || "";
    if (title === "" || body === "") {
      await snapshot.ref.update({ status: "failed" });
      return;
    }
    const userRefs = (data.user_refs || "").split(",").filter((r) => r !== "");
    const tokenDocs = userRefs.length
      ? (await Promise.all(userRefs.map((r) => firestore.doc(r).collection("fcm_tokens").get()))).flatMap((s) => s.docs)
      : (await firestore.collectionGroup("fcm_tokens").get()).docs.filter((d) => d.ref.parent.parent.parent.id === kUsersCollection);
    const tokens = [...new Set(tokenDocs.map((d) => d.data().fcm_token).filter((t) => t))];
    for (let i = 0; i < tokens.length; i += 500) {
      await admin.messaging().sendEachForMulticast({
        tokens: tokens.slice(i, i + 500),
        notification: { title, body, ...(data.notification_image_url && { imageUrl: data.notification_image_url }) },
        data: { initialPageName: data.initial_page_name || "", parameterData: data.parameter_data || "" },
        android: { notification: { sound: data.notification_sound || "default" } },
        apns: { payload: { aps: { sound: data.notification_sound || "default" } } },
      });
    }
    await snapshot.ref.update({ status: "succeeded", num_sent: tokens.length });
  });
