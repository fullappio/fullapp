
class UserStruct {
  UserStruct({
    String? userId,
    String? email,
    bool? isAnonymous,
    String? deviceId,
    bool? premium,
    bool? subscription,
    int? credits,
    String? language,
    String? operatingSystem,
    bool? onBoarding,
    String? fcmToken,
    List<String>? customVocals,
    List<String>? customCategories,
    String? createdAt,
  }) : _userId = userId,
        _email = email,
        _isAnonymous = isAnonymous,
        _deviceId = deviceId,
        _premium = premium,
        _subscription = subscription,
        _credits = credits,
        _language = language,
        _operatingSystem = operatingSystem,
        _onBoarding = onBoarding,
        _fcmToken = fcmToken,
        _customVocals = customVocals,
        _customCategories = customCategories,
        _createdAt = createdAt;

  String? _userId;
  String get userId => _userId ?? '';
  set userId(String? val) => _userId = val;
  bool hasUserId() => _userId != null;

  String? _email;
  String get email => _email ?? '';
  set email(String? val) => _email = val;
  bool hasEmail() => _email != null;

  bool? _isAnonymous;
  bool get isAnonymous => _isAnonymous ?? false;
  set isAnonymous(bool? val) => _isAnonymous = val;
  bool hasIsAnonymous() => _isAnonymous != null;

  String? _deviceId;
  String get deviceId => _deviceId ?? '';
  set deviceId(String? val) => _deviceId = val;
  bool hasDeviceId() => _deviceId != null;

  bool? _premium;
  bool get premium => _premium ?? false;
  set premium(bool? val) => _premium = val;
  bool hasPremium() => _premium != null;

  bool? _subscription;
  bool get subscription => _subscription ?? false;
  set subscription(bool? val) => _subscription = val;
  bool hasSubscription() => _subscription != null;

  int? _credits;
  int get credits => _credits ?? 0;
  set credits(int? val) => _credits = val;
  bool hasCredits() => _credits != null;

  String? _language;
  String get language => _language ?? '';
  set language(String? val) => _language = val;
  bool hasLanguage() => _language != null;

  String? _operatingSystem;
  String get operatingSystem => _operatingSystem ?? '';
  set operatingSystem(String? val) => _operatingSystem = val;
  bool hasOperatingSystem() => _operatingSystem != null;

  bool? _onBoarding;
  bool get onBoarding => _onBoarding ?? false;
  set onBoarding(bool? val) => _onBoarding = val;
  bool hasOnBoarding() => _onBoarding != null;

  String? _fcmToken;
  String get fcmToken => _fcmToken ?? '';
  set fcmToken(String? val) => _fcmToken = val;
  bool hasFcmToken() => _fcmToken != null;

  List<String>? _customVocals;
  List<String> get customVocals => _customVocals ?? const [];
  set customVocals(List<String>? val) => _customVocals = val;
  bool hasCustomVocals() => _customVocals != null;

  List<String>? _customCategories;
  List<String> get customCategories => _customCategories ?? const [];
  set customCategories(List<String>? val) => _customCategories = val;
  bool hasCustomCategories() => _customCategories != null;

  String? _createdAt;
  String get createdAt => _createdAt ?? '';
  set createdAt(String? val) => _createdAt = val;
  bool hasCreatedAt() => _createdAt != null;


  static UserStruct fromMap(Map<String, dynamic> data) => UserStruct(
        userId: data['userId'],
        email: data['email'],
        isAnonymous: data['isAnonymous'],
        deviceId: data['deviceId'],
        premium: data['premium'],
        subscription: data['subscription'],
        credits: data['credits'],
        language: data['language'],
        operatingSystem: data['operatingSystem'],
        onBoarding: data['onBoarding'],
        fcmToken: data['fcmToken'],
        customVocals: data['customVocals'],
        customCategories: data['customCategories'],
        createdAt: data['createdAt'],
      );

  Map<String, dynamic> toMap() => {
        'userId': _userId,
        'email': _email,
        'isAnonymous': _isAnonymous,
        'deviceId': _deviceId,
        'premium': _premium,
        'subscription': _subscription,
        'credits': _credits,
        'language': _language,
        'operatingSystem': _operatingSystem,
        'onBoarding': _onBoarding,
        'fcmToken': _fcmToken,
        'customVocals': _customVocals,
        'customCategories': _customCategories,
        'createdAt': _createdAt,
      };

  static UserStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
