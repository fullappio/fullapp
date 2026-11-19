import 'dart:convert';

import 'package:http/http.dart' as http;

class ApiCallResponse {
  const ApiCallResponse(this.jsonBody, this.headers, this.statusCode, {this.bodyText = ''});

  final dynamic jsonBody;
  final Map<String, String> headers;
  final int statusCode;
  final String bodyText;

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
  static final Map<String, ApiCallResponse> _cache = {};

  static Future<ApiCallResponse> makeApiCall({
    required String method,
    required String url,
    Map<String, String> headers = const {},
    String? body,
    bool decodeJson = true,
    bool cache = false,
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

class GetTodoCall {
  static Future<ApiCallResponse> call({
    int id = 1,
  }) async {
    return ApiManager.makeApiCall(
      method: 'GET',
      url: 'https://jsonplaceholder.typicode.com/todos/${id}',
      headers: const {
        'Accept': 'application/json',
      },
      decodeJson: true,
      cache: false,
    );
  }

  static dynamic title(dynamic response) => getJsonField(response, r'$.title');

  static dynamic done(dynamic response) => getJsonField(response, r'$.completed');
}

class CreatePostCall {
  static Future<ApiCallResponse> call({
    String? title,
  }) async {
    return ApiManager.makeApiCall(
      method: 'POST',
      url: 'https://jsonplaceholder.typicode.com/posts',
      headers: const {
        'Content-Type': 'application/json',
      },
      body: '{"title": "${title}", "price": "\$5"}',
      decodeJson: true,
      cache: false,
    );
  }
}
