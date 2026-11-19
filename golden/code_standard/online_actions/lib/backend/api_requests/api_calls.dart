import 'dart:async';
import 'dart:convert';

import 'package:http/http.dart' as http;

import 'api_streaming.dart';
import 'get_streamed_response.dart';

export 'api_streaming.dart' show ResponseStreamMessage;

class ApiCallResponse {
  const ApiCallResponse(this.jsonBody, this.headers, this.statusCode, {this.bodyText = '', this.streamedResponse});

  final dynamic jsonBody;
  final Map<String, String> headers;
  final int statusCode;
  final String bodyText;
  final http.StreamedResponse? streamedResponse;

  bool get succeeded => statusCode >= 200 && statusCode < 300;
}

/// Reads a JSON path such as `$.data[:].name`.
dynamic getJsonField(dynamic json, String path) {
  final parts = <String>[];
  final re = RegExp(r'\.([^.\[]+)|\[([^\]]+)\]');
  for (final m in re.allMatches(path)) {
    parts.add(m.group(1) ?? '[${m.group(2)}]');
  }
  dynamic walk(dynamic v, int i) {
    if (i >= parts.length || v == null) return v;
    final p = parts[i];
    if (p == '[:]' || p == '[*]') {
      return v is List ? v.map((e) => walk(e, i + 1)).toList() : null;
    }
    if (p.startsWith('[')) {
      final n = int.tryParse(p.substring(1, p.length - 1));
      return v is List && n != null && n < v.length ? walk(v[n], i + 1) : null;
    }
    return v is Map ? walk(v[p], i + 1) : null;
  }

  return walk(json, 0);
}

class ApiManager {

  static final ApiManager instance = ApiManager();

  // Map of active streaming response subscriptions
  // Key is a unique identifier for the subscription
  // Value is the stream subscription
  final Map<String, StreamSubscription<ResponseStreamMessage>>
      _activeStreamingResponseSubscriptions = {};

  // Add a new active streaming response subscription
  void addActiveStreamingResponseSubscription(
    String subscriptionKey,
    StreamSubscription<ResponseStreamMessage>? subscription,
  ) {
    // Check if the subscription key is empty or if the subscription is null
    if (subscriptionKey.isEmpty || subscription == null) {
      return;
    }
    // Add the subscription to the map
    _activeStreamingResponseSubscriptions[subscriptionKey] = subscription;
  }

  // Cancel an active streaming response subscription
  Future<void> cancelActiveStreamingResponseSubscription(
    String subscriptionKey,
  ) async {
    // Check if the subscription key is in the map
    if (_activeStreamingResponseSubscriptions.containsKey(subscriptionKey)) {
      // Cancel the subscription
      await _activeStreamingResponseSubscriptions[subscriptionKey]!.cancel();
    }
    // Remove the subscription from the map
    _activeStreamingResponseSubscriptions.remove(subscriptionKey);
  }
  static final Map<String, ApiCallResponse> _cache = {};

  static Future<ApiCallResponse> makeApiCall({
    required String method,
    required String url,
    Map<String, String> headers = const {},
    String? body,
    bool decodeJson = true,
    bool cache = false,
    bool isStreamingApi = false,
  }) async {
    final key = '$method $url $body';
    if (cache && _cache.containsKey(key)) {
      return _cache[key]!;
    }
    final request = http.Request(method, Uri.parse(url));
    request.headers.addAll(headers);
    if (body != null) {
      request.body = body;
    }
    if (isStreamingApi) {
      final streamed = await getStreamedResponse(request);
      return ApiCallResponse(null, streamed.headers, streamed.statusCode, streamedResponse: streamed);
    }
    final streamed = await request.send();
    final response = await http.Response.fromStream(streamed);
    dynamic json;
    if (decodeJson) {
      try {
        json = jsonDecode(response.body);
      } catch (_) {}
    }
    final result = ApiCallResponse(json, response.headers, response.statusCode, bodyText: response.body);
    if (cache) {
      _cache[key] = result;
    }
    return result;
  }
}

class ChatStreamCall {
  static Future<ApiCallResponse> call({
    String? prompt,
  }) async {
    return ApiManager.makeApiCall(
      method: 'POST',
      url: 'https://example.com/chat/stream',
      headers: const {
        'Content-Type': 'application/json',
      },
      body: '{"prompt": "${prompt}"}',
      decodeJson: true,
      cache: false,
      isStreamingApi: true,
    );
  }
}

class GetNotesCall {
  static Future<ApiCallResponse> call() async {
    return ApiManager.makeApiCall(
      method: 'GET',
      url: 'https://example.com/notes',
      headers: const {
      },
      decodeJson: true,
      cache: false,
    );
  }
}
