class EnvironmentValues {
  static const String currentEnvironment = 'Production';

  static final EnvironmentValues _instance = EnvironmentValues._internal();
  factory EnvironmentValues() => _instance;
  EnvironmentValues._internal();
  static const bool testMode = false;

  final String apiBase = 'https://api.example.com';

  // Private: kept out of the app; read it from your backend.
  final String secretKey = '';
}
