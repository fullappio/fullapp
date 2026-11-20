// ignore_for_file: constant_identifier_names
import 'dart:async';
import 'package:flutter/material.dart';
import '/actions/action_blocks.dart' as action_blocks;

/// Scope of where the event is being handled.
enum AppEventScope { GLOBAL, LOCAL }

abstract class AppEvent {
  const AppEvent({required this.scope, this.debugId, this.waitForCompletion = true, required this.timestamp});
  final AppEventScope scope;
  final String? debugId;
  final bool waitForCompletion;
  final DateTime timestamp;
}

class AppEventService {
  AppEventService._();
  static final AppEventService instance = AppEventService._();
  final StreamController<AppEvent> _localEvents = StreamController<AppEvent>.broadcast();
  Stream<AppEvent> get localEventsStream => _localEvents.stream;

  Future<void> triggerAppEvent(AppEvent event, {BuildContext? context}) async {
    if (event.scope == AppEventScope.LOCAL) {
      _localEvents.add(event);
      return;
    }
    final handled = handleGlobalEvent(event, context);
    if (event.waitForCompletion) {
      await handled;
    }
  }
}

class GetAppOnBoarding extends AppEvent {
  const GetAppOnBoarding({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: AppEventScope.GLOBAL);
}

class GetAppPaywall extends AppEvent {
  const GetAppPaywall({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: AppEventScope.GLOBAL);
}

class GetUserMedia extends AppEvent {
  const GetUserMedia({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: AppEventScope.GLOBAL);
}

class GetAppDatabase extends AppEvent {
  const GetAppDatabase({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: AppEventScope.GLOBAL);
}

/// Handles global events.
Future<void> handleGlobalEvent(AppEvent event, BuildContext? context) async {
  if (context == null) return;
  switch (event) {
    case GetAppOnBoarding():
      await action_blocks.getAppOnBording(context,);
      return;
    case GetAppPaywall():
      if (!context.mounted) return;
      await action_blocks.getAppPaywall(context,);
      return;
    case GetUserMedia():
      if (!context.mounted) return;
      await action_blocks.getUserMedia(context,);
      return;
    case GetAppDatabase():
      if (!context.mounted) return;
      await action_blocks.getAppVocals(context,);
      return;
    default:
      return;
  }
}
