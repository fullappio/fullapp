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

class PostUserVocalsCall {
  static Future<ApiCallResponse> call({
    String? bearerAuth,
    String? language,
    String? refs,
  }) async {
    return ApiManager.makeApiCall(
      method: 'POST',
      url: 'https://api.vocostar.com/users/vocals',
      headers: {
        'Authorization': 'Bearer ${bearerAuth}',
        'Content-Type': 'application/json',
      },
      body: '{\n  "refs": "${refs}",\n  "language": "${language}"\n}',
      decodeJson: true,
      cache: false,
    );
  }
}

class GetUserMediasCall {
  static Future<ApiCallResponse> call({
    String? mediaType,
    int? job,
    String? bearerAuth,
    String? id,
  }) async {
    return ApiManager.makeApiCall(
      method: 'GET',
      url: 'https://api.vocostar.com/users/medias?media_type=${mediaType}&job=${job}&id=${id}',
      headers: {
        'Authorization': 'Bearer ${bearerAuth}',
      },
      decodeJson: true,
      cache: false,
    );
  }

  static dynamic userMedia(dynamic response) => getJsonField(response, r'$.results');
}

class GetAppBoardCall {
  static Future<ApiCallResponse> call({
    String? bearerAuth,
    String? space,
  }) async {
    return ApiManager.makeApiCall(
      method: 'GET',
      url: 'https://api.vocostar.com/app/board?space=${space}',
      headers: {
        'Authorization': 'Bearer ${bearerAuth}',
      },
      decodeJson: true,
      cache: false,
    );
  }
}

class PostUserMediaCall {
  static Future<ApiCallResponse> call({
    String? bearerAuth,
    String? vocalId,
    String? mediaType,
    String? input,
    String? vocalType,
  }) async {
    return ApiManager.makeApiCall(
      method: 'POST',
      url: 'https://api.vocostar.com/users/medias',
      headers: {
        'Authorization': 'Bearer ${bearerAuth}',
        'Content-Type': 'application/json',
      },
      body: '{\n  "vocal_id": "${vocalId}",\n  "vocal_type": "${vocalType}",\n  "media_type": "${mediaType}",\n  "input": ${input}\n}',
      decodeJson: true,
      cache: false,
    );
  }
}

class AuthLogoutCall {
  static Future<ApiCallResponse> call({
    String? bearerAuth,
  }) async {
    return ApiManager.makeApiCall(
      method: 'POST',
      url: 'https://api.vocostar.com/auth/logout',
      headers: {
        'Authorization': 'Bearer ${bearerAuth}',
        'Content-Type': 'application/json',
      },
      body: '{\n  "refresh_token": "",\n  "all": false\n}',
      decodeJson: true,
      cache: false,
    );
  }
}

class GetAppQuestionsCall {
  static Future<ApiCallResponse> call({
    String? bearerAuth,
  }) async {
    return ApiManager.makeApiCall(
      method: 'GET',
      url: 'https://api.vocostar.com/app/questions',
      headers: {
        'Authorization': 'Bearer ${bearerAuth}',
      },
      decodeJson: true,
      cache: false,
    );
  }
}

class GetUserVocalsCall {
  static Future<ApiCallResponse> call({
    String? bearerAuth,
  }) async {
    return ApiManager.makeApiCall(
      method: 'GET',
      url: 'https://api.vocostar.com/users/vocals',
      headers: {
        'Authorization': 'Bearer ${bearerAuth}',
      },
      decodeJson: true,
      cache: false,
    );
  }
}

class GetAppVocalsCall {
  static Future<ApiCallResponse> call({
    bool isOnline = true,
    String? bearerAuth,
    String? id,
  }) async {
    return ApiManager.makeApiCall(
      method: 'GET',
      url: 'https://api.vocostar.com/app/vocals?is_online=${isOnline}&id=${id}',
      headers: {
        'Authorization': 'Bearer ${bearerAuth}',
      },
      decodeJson: true,
      cache: false,
    );
  }

  static dynamic appVocal(dynamic response) => getJsonField(response, r'$.results');
}

class GetAppCategoriesCall {
  static Future<ApiCallResponse> call({
    String? questionName,
    String? bearerAuth,
    String? appPage,
  }) async {
    return ApiManager.makeApiCall(
      method: 'GET',
      url: 'https://api.vocostar.com/app/categories?question_name=${questionName}&app_page=${appPage}',
      headers: {
        'Authorization': 'Bearer ${bearerAuth}',
      },
      decodeJson: true,
      cache: false,
    );
  }

  static dynamic appCategory(dynamic response) => getJsonField(response, r'$.results');
}
