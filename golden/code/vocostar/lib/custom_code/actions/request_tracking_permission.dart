// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

import 'package:app_tracking_transparency/app_tracking_transparency.dart';
import 'dart:io';

Future requestTrackingPermission() async {
  if (Platform.isIOS) {
    // Vérifie le statut actuel
    final status = await AppTrackingTransparency.trackingAuthorizationStatus;

    // Si c'est la première fois qu'on demande
    if (status == TrackingStatus.notDetermined) {
      // Petite pause pour laisser l'interface s'afficher
      await Future.delayed(const Duration(milliseconds: 1000));
      // Affiche le pop-up système
      await AppTrackingTransparency.requestTrackingAuthorization();
    }
  }
}