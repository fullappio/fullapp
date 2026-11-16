// ignore_for_file: constant_identifier_names
import 'dart:async';
import 'package:flutter/material.dart';
import '/actions/action_blocks.dart' as action_blocks;

/// Scope of where the event is being handled.
enum FFAppEventScope { GLOBAL, LOCAL }

abstract class FFAppEvent {
  const FFAppEvent({required this.scope, this.debugId, this.waitForCompletion = true, required this.timestamp});
  final FFAppEventScope scope;
  final String? debugId;
  final bool waitForCompletion;
  final DateTime timestamp;
}

class FFAppEventService {
  FFAppEventService._();
  static final FFAppEventService instance = FFAppEventService._();
  final StreamController<FFAppEvent> _localEvents = StreamController<FFAppEvent>.broadcast();
  Stream<FFAppEvent> get localEventsStream => _localEvents.stream;

  Future<void> triggerAppEvent(FFAppEvent event, {BuildContext? context}) async {
    if (event.scope == FFAppEventScope.LOCAL) {
      _localEvents.add(event);
      return;
    }
    final handled = handleGlobalEvent(event, context);
    if (event.waitForCompletion) {
      await handled;
    }
  }
}

class NewAppEvent1 extends FFAppEvent {
  const NewAppEvent1({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: FFAppEventScope.LOCAL);
}

class NewAppEvent2 extends FFAppEvent {
  const NewAppEvent2({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: FFAppEventScope.LOCAL);
}

class NewAppEvent3 extends FFAppEvent {
  const NewAppEvent3({super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: FFAppEventScope.LOCAL);
}

/// Handles global events.
Future<void> handleGlobalEvent(FFAppEvent event, BuildContext? context) async {
  if (context == null) return;
  switch (event) {
    default:
      return;
  }
}
