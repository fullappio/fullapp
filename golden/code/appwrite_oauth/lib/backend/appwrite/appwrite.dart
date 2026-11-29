import 'package:appwrite/appwrite.dart';
import 'package:flutter/foundation.dart';
export 'package:appwrite/appwrite.dart';

class AppwriteBackend {
  static const endpoint = String.fromEnvironment('APPWRITE_ENDPOINT', defaultValue: 'https://appwrite.example.com/v1');
  static const projectId = String.fromEnvironment('APPWRITE_PROJECT_ID', defaultValue: 'fullapp-test-project');
  static const redirectUrl = '';
  static Client client = Client();
  static Account get account => Account(client);
  static bool get configured => endpoint.isNotEmpty && projectId.isNotEmpty;
  static String get redirect => redirectUrl.isNotEmpty ? redirectUrl : (kIsWeb ? Uri.base.origin : 'https://localhost');
  static Future<void> initialize() async {
    if (!configured) {
      debugPrint('Set the Appwrite API endpoint and project ID of this app in Settings › Appwrite.');
      return;
    }
    client = Client(endPoint: endpoint).setProject(projectId);
  }
}
