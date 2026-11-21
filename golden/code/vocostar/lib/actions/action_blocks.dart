import 'package:provider/provider.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;

// Action blocks: reusable groups of actions.

Future getAppPaywall(BuildContext context, {dynamic data}) async {
  final appState = context.read<AppState>();
  final getwall = await actions.appGetPaywall(variableServices.authToken);
  appState.appPaywall = (() { final dynamic computed = getwall; return computed; })();
}

Future initUp(BuildContext context, {dynamic data}) async {
  final appState = context.read<AppState>();
  appState.uploadProgress = 0.0;
}

Future getUserMedia(BuildContext context, {dynamic data}) async {
  final appState = context.read<AppState>();
  final userMedias = await GetUserMediasCall.call(bearerAuth: variableServices.authToken);
  appState.appUserMedias = (() { final dynamic computed = (userMedias as dynamic).jsonBody; return computed; })();
}

Future getAppVocals(BuildContext context, {dynamic data}) async {
  final appState = context.read<AppState>();
  final appVocals = await GetAppVocalsCall.call(isOnline: true, bearerAuth: variableServices.authToken);
  final getPageMenu = await GetAppCategoriesCall.call(bearerAuth: variableServices.authToken);
  appState.appVocals = (() { final dynamic vCurrentLanguageCode = AppLocalizations.of(context)!.localeName; final dynamic computed = functions.appVocalsMix((appVocals as dynamic).jsonBody, vCurrentLanguageCode); return computed; })();
  appState.appMenu = (() { final dynamic vCurrentLanguageCode = AppLocalizations.of(context)!.localeName; final dynamic computed = functions.appCategories((getPageMenu as dynamic).jsonBody, vCurrentLanguageCode); return computed; })();
}

/// Navigates to the single OpenGrow Paywalls and Billing authority.
Future paywallR1(BuildContext context, {String? audioUnlock, dynamic data}) async {
  // Custom Action openGrowPaywall: excluded from compilation, not called
}

Future getAppOnBording(BuildContext context, {dynamic data}) async {
  final appState = context.read<AppState>();
  final appBoard = await GetAppBoardCall.call(bearerAuth: variableServices.authToken);
  appState.appBoard = (() { final dynamic vAuth = variableServices.authUserData?['language']; final dynamic computed = functions.appBoard((appBoard as dynamic).jsonBody, vAuth); return computed; })();
  final appQuestion = await GetAppQuestionsCall.call(bearerAuth: variableServices.authToken);
  final appReponse = await GetAppCategoriesCall.call(bearerAuth: variableServices.authToken);
  appState.appQuestions = (() { final dynamic vCurrentLanguageCode = AppLocalizations.of(context)!.localeName; final dynamic computed = functions.appQuestions((appQuestion as dynamic).jsonBody, vCurrentLanguageCode); return computed; })();
  appState.appReponse = (() { final dynamic vCurrentLanguageCode = AppLocalizations.of(context)!.localeName; final dynamic computed = functions.appCategories((appReponse as dynamic).jsonBody, vCurrentLanguageCode); return computed; })();
}

Future test(BuildContext context, {dynamic data}) async {
}

/// The callback callbackAction given to the custom action wsSubscribe.
Future wsSubscribeCallbackAction(BuildContext context, {dynamic data}) async {
  AppEventService.instance.triggerAppEvent(GetUserMedia(timestamp: DateTime.now(), waitForCompletion: false,), context: context,);
}
