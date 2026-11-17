import 'package:flutter/material.dart';
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/actions/action_blocks.dart' as action_blocks;

// Action blocks: reusable groups of actions.

Future onChunk(BuildContext context, {dynamic data}) async {
  debugPrint('Chunk: ${data.serverSentEvent.data}');
}

Future onStreamError(BuildContext context, {dynamic data}) async {
  debugPrint('Stream error: ${data}');
}

Future onStreamClosed(BuildContext context, {dynamic data}) async {
  debugPrint('Stream closed');
}
