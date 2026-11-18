class FFDevEnvironmentValues {
  static const String currentEnvironment = 'Production';

  static final FFDevEnvironmentValues _instance = FFDevEnvironmentValues._internal();
  factory FFDevEnvironmentValues() => _instance;
  FFDevEnvironmentValues._internal();
  static const bool testMode = false;
}
