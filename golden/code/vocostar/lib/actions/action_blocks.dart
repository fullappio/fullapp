import 'package:provider/provider.dart';
import 'package:flutter/material.dart';
import '/app_state.dart';

// Action blocks: reusable groups of actions.

Future getAppPaywall(BuildContext context, {dynamic data}) async {
}

Future initUp(BuildContext context, {dynamic data}) async {
  final appState = context.read<AppState>();
  appState.uploadProgress = 0.0;
}

Future getUserMedia(BuildContext context, {dynamic data}) async {
}

Future getAppVocals(BuildContext context, {dynamic data}) async {
}

/// Navigates to the single OpenGrow Paywalls and Billing authority.
Future paywallR1(BuildContext context, {String? audioUnlock, dynamic data}) async {
}

Future getAppOnBording(BuildContext context, {dynamic data}) async {
}

Future test(BuildContext context, {dynamic data}) async {
}
