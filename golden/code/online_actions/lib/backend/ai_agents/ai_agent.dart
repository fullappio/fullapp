import 'package:flutter/material.dart';

import '../cloud_functions/cloud_functions.dart';

void _error(BuildContext context, Object message) {
  if (!context.mounted) return;
  ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(message.toString())));
}

/// The original's callAiAgent: the agent's Cloud Function (functions/ai_agents.js) answers the prompt.
Future<String?> callAiAgent({
  required BuildContext context,
  required String prompt,
  required String threadId,
  required String agentCloudFunctionName,
  required String provider,
  required String responseType,
}) async {
  final response = await makeCloudCall(agentCloudFunctionName, {
    'prompt': prompt,
    'threadId': threadId,
    'provider': provider,
    'responseType': responseType,
  });
  if (response['error'] != null || response['text'] == null) {
    if (!context.mounted) return null;
    _error(context, response['error'] ?? 'The AI agent did not answer.');
    return null;
  }
  return response['text'] as String;
}

Future<String?> _media(BuildContext context, String function, Map<String, dynamic> input) async {
  final response = await makeCloudCall(function, input);
  if (response['error'] != null || response['url'] == null) {
    if (!context.mounted) return null;
    _error(context, response['error'] ?? 'The agent did not answer.');
    return null;
  }
  return response['url'] as String;
}

/// The original's media agents: an image, a video or speech made by the project's Cloud Functions, and the URL of the
/// file they stored in Firebase Storage; a transcription of an audio file.
Future<String?> callImageGenAgent({required BuildContext context, required String prompt}) =>
    _media(context, 'generateImage', {'prompt': prompt});

Future<String?> callVideoGenAgent({required BuildContext context, required String prompt}) =>
    _media(context, 'generateVideo', {'prompt': prompt});

Future<String?> callTtsAgent({required BuildContext context, required String text}) =>
    _media(context, 'generateSpeech', {'text': text});

Future<String?> callSttAgent({required BuildContext context, required String audioUrl}) async {
  final response = await makeCloudCall('transcribeAudio', {'audioUrl': audioUrl});
  if (response['error'] != null || response['text'] == null) {
    if (!context.mounted) return null;
    _error(context, response['error'] ?? 'The agent did not answer.');
    return null;
  }
  return response['text'] as String;
}
