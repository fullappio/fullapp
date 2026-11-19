import 'package:cloud_functions/cloud_functions.dart';
import 'package:flutter/foundation.dart';

/// Calls a callable Cloud Function of the project and returns its data as a map.
Future<Map<String, dynamic>> makeCloudCall(
  String callName,
  Map<String, dynamic> input,
) async {
  try {
    final response = await FirebaseFunctions.instance
        .httpsCallable(callName, options: HttpsCallableOptions(timeout: const Duration(seconds: 300)))
        .call(input);
    return response.data is Map
        ? Map<String, dynamic>.from(response.data as Map)
        : {'data': response.data};
  } on FirebaseFunctionsException catch (e) {
    if (kDebugMode) {
      debugPrint('Cloud call error!\nCode: ${e.code}\nDetails: ${e.details}\nMessage: ${e.message}');
    }
    return {};
  } catch (e) {
    if (kDebugMode) {
      debugPrint('Cloud call error: $e');
    }
    return {};
  }
}
