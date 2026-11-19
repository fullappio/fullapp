import 'package:flutter/material.dart';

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
