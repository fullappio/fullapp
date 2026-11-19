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

/// Sent when the cart changes.
class CartUpdated extends AppEvent {
  const CartUpdated({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: AppEventScope.LOCAL);
}

class UserSignedOut extends AppEvent {
  const UserSignedOut({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: AppEventScope.GLOBAL);
}

/// Handles global events.
Future<void> handleGlobalEvent(AppEvent event, BuildContext? context) async {
  if (context == null) return;
  switch (event) {
    case UserSignedOut():
      await action_blocks.onSignOut(context,);
      return;
    default:
      return;
  }
}
