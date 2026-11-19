import 'dart:convert';
import 'package:http/http.dart' as http;

class ApiResponse {
  const ApiResponse(this.jsonBody, this.statusCode);
  final dynamic jsonBody;
  final int statusCode;
  // Whether we received a 2xx status (which generally marks success).
  bool get succeeded => statusCode >= 200 && statusCode < 300;
}

/// API Call action: sends the request and returns status code and decoded JSON body.
class ApiClient {
  static Future<ApiResponse> call(String method, String url, {String body = ''}) async {
    final uri = Uri.parse(url);
    final headers = {'Content-Type': 'application/json'};
    late http.Response r;
    switch (method) {
      case 'POST':
        r = await http.post(uri, headers: headers, body: body);
        break;
      case 'PUT':
        r = await http.put(uri, headers: headers, body: body);
        break;
      case 'PATCH':
        r = await http.patch(uri, headers: headers, body: body);
        break;
      case 'DELETE':
        r = await http.delete(uri, headers: headers);
        break;
      default:
        r = await http.get(uri, headers: headers);
    }
    dynamic json;
    try {
      json = jsonDecode(r.body);
    } catch (_) {
      json = null;
    }
    return ApiResponse(json, r.statusCode);
  }
}
