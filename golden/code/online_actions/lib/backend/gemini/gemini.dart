import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:google_generative_ai/google_generative_ai.dart';

// API keys can be restricted per platform in the Google Cloud console.
// Android and iOS use their own keys when configured. All other platforms,
// including desktop, use the web key.
const _kGeminiWebApiKey = 'gemini-key';
const _kGeminiAndroidApiKey = '';
const _kGeminiIosApiKey = '';

String get _kGeminiApiKey {
  if (!kIsWeb && defaultTargetPlatform == TargetPlatform.android && _kGeminiAndroidApiKey.isNotEmpty) {
    return _kGeminiAndroidApiKey;
  }
  if (!kIsWeb && defaultTargetPlatform == TargetPlatform.iOS && _kGeminiIosApiKey.isNotEmpty) {
    return _kGeminiIosApiKey;
  }
  return _kGeminiWebApiKey;
}

/// The original's geminiGenerateText (lib/backend/gemini/gemini.dart).
Future<String?> geminiGenerateText(
  BuildContext context,
  String prompt,
) async {
  final model = GenerativeModel(model: 'gemini-1.5-pro', apiKey: _kGeminiApiKey);
  final content = [Content.text(prompt)];

  try {
    final response = await model.generateContent(content);
    return response.text;
  } catch (e) {
    if (context.mounted) {
      if (!context.mounted) return null;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
    }
    return null;
  }
}

Future<String?> geminiCountTokens(
  BuildContext context,
  String prompt,
) async {
  final model = GenerativeModel(model: 'gemini-1.5-pro', apiKey: _kGeminiApiKey);
  final content = [Content.text(prompt)];

  try {
    final response = await model.countTokens(content);
    return response.totalTokens.toString();
  } catch (e) {
    if (context.mounted) {
      if (!context.mounted) return null;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
    }
    return null;
  }
}
