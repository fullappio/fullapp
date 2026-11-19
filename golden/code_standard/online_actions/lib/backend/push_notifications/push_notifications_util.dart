import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:firebase_core/firebase_core.dart';
import 'package:firebase_messaging/firebase_messaging.dart';
import 'package:flutter/foundation.dart';

const kUserPushNotificationsCollectionName = 'ff_push_notifications';

/// The original's triggerPushNotification: a document of ff_push_notifications, which the project's
/// sendPushNotificationsTrigger Cloud Function sends (functions/push_notifications.js). No user: every user.
void triggerPushNotification({
  required String notificationTitle,
  required String notificationText,
  String? notificationImageUrl,
  String? notificationSound,
  required List<DocumentReference> userRefs,
  required String initialPageName,
  required Map<String, dynamic> parameterData,
}) {
  if ((kIsWeb || !(defaultTargetPlatform == TargetPlatform.android || defaultTargetPlatform == TargetPlatform.iOS)) && kReleaseMode) {
    return;
  }
  FirebaseFirestore.instance.collection(kUserPushNotificationsCollectionName).doc().set({
    'notification_title': notificationTitle,
    'notification_text': notificationText,
    if (notificationImageUrl != null) 'notification_image_url': notificationImageUrl,
    if (notificationSound != null) 'notification_sound': notificationSound,
    'user_refs': userRefs.map((u) => u.path).join(','),
    'initial_page_name': initialPageName,
    'parameter_data': parameterData.toString(),
    'timestamp': FieldValue.serverTimestamp(),
  });
}

/// Keeps the signed-in user's device token in their fcm_tokens, where the Cloud Function finds it.
/// Without a Firebase app (its configuration not generated yet) there is no signed-in user to keep a token for:
/// FirebaseAuth.instance threw before runApp, and the app stayed a blank page.
void registerPushNotificationToken(String usersCollection) {
  if (Firebase.apps.isEmpty) return;
  FirebaseAuth.instance.authStateChanges().listen((user) async {
    if (user == null || kIsWeb) return;
    await FirebaseMessaging.instance.requestPermission();
    final token = await FirebaseMessaging.instance.getToken();
    if (token == null) return;
    await FirebaseFirestore.instance.collection(usersCollection).doc(user.uid).collection('fcm_tokens').doc(token).set({
      'fcm_token': token,
      'device_type': defaultTargetPlatform == TargetPlatform.iOS ? 'iOS' : 'Android',
      'created_at': FieldValue.serverTimestamp(),
    });
  });
}
