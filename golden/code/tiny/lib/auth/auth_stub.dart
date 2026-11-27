/// No authentication is set up: the signed-in user is nobody (Settings › Authentication).
String get currentUserUid => '';
String get currentUserEmail => '';
dynamic get currentUserReference => null;
Map<String, dynamic>? get currentUserDocument => null;
String get currentUserDisplayName => '';
String get currentUserPhoto => '';
String get currentUserPhoneNumber => '';
bool get currentUserEmailVerified => false;
Future<String> get currentJwtToken async => '';
