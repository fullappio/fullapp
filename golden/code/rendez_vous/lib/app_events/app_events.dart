// ignore_for_file: constant_identifier_names
import 'dart:async';
import 'package:flutter/material.dart';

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

class NewAppEvent1 extends AppEvent {
  const NewAppEvent1({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: AppEventScope.LOCAL);
}

class NewAppEvent2 extends AppEvent {
  const NewAppEvent2({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: AppEventScope.LOCAL);
}

class NewAppEvent3 extends AppEvent {
  const NewAppEvent3({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: AppEventScope.LOCAL);
}

/// Handles global events.
Future<void> handleGlobalEvent(AppEvent event, BuildContext? context) async {
  if (context == null) return;
  switch (event) {
    default:
      return;
  }
}
