class FFDevEnvironmentValues {
  static const String currentEnvironment = 'Production';

  static final FFDevEnvironmentValues _instance = FFDevEnvironmentValues._internal();
  factory FFDevEnvironmentValues() => _instance;
  FFDevEnvironmentValues._internal();
  static const bool testMode = false;

  final String apiBase = 'https://api.example.com';

  // Private: kept out of the app; read it from your backend.
  final String secretKey = '';
}
