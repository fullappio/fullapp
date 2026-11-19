class EnvironmentValues {
  static const String currentEnvironment = 'Production';

  static final EnvironmentValues _instance = EnvironmentValues._internal();
  factory EnvironmentValues() => _instance;
  EnvironmentValues._internal();
  static const bool testMode = false;
}
