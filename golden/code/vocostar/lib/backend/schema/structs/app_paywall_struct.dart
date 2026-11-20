
class AppPaywallStruct {
  AppPaywallStruct({
    int? appWall,
    String? appStoreWeeklyId,
    String? appStoreMonthlyId,
    String? appStoreYearlyId,
    String? playStoreWeeklyId,
    String? playStoreMonthlyId,
    String? playStoreYearlyId,
  }) : _appWall = appWall,
        _appStoreWeeklyId = appStoreWeeklyId,
        _appStoreMonthlyId = appStoreMonthlyId,
        _appStoreYearlyId = appStoreYearlyId,
        _playStoreWeeklyId = playStoreWeeklyId,
        _playStoreMonthlyId = playStoreMonthlyId,
        _playStoreYearlyId = playStoreYearlyId;

  int? _appWall;
  int get appWall => _appWall ?? 0;
  set appWall(int? val) => _appWall = val;
  bool hasAppWall() => _appWall != null;

  String? _appStoreWeeklyId;
  String get appStoreWeeklyId => _appStoreWeeklyId ?? '';
  set appStoreWeeklyId(String? val) => _appStoreWeeklyId = val;
  bool hasAppStoreWeeklyId() => _appStoreWeeklyId != null;

  String? _appStoreMonthlyId;
  String get appStoreMonthlyId => _appStoreMonthlyId ?? '';
  set appStoreMonthlyId(String? val) => _appStoreMonthlyId = val;
  bool hasAppStoreMonthlyId() => _appStoreMonthlyId != null;

  String? _appStoreYearlyId;
  String get appStoreYearlyId => _appStoreYearlyId ?? '';
  set appStoreYearlyId(String? val) => _appStoreYearlyId = val;
  bool hasAppStoreYearlyId() => _appStoreYearlyId != null;

  String? _playStoreWeeklyId;
  String get playStoreWeeklyId => _playStoreWeeklyId ?? '';
  set playStoreWeeklyId(String? val) => _playStoreWeeklyId = val;
  bool hasPlayStoreWeeklyId() => _playStoreWeeklyId != null;

  String? _playStoreMonthlyId;
  String get playStoreMonthlyId => _playStoreMonthlyId ?? '';
  set playStoreMonthlyId(String? val) => _playStoreMonthlyId = val;
  bool hasPlayStoreMonthlyId() => _playStoreMonthlyId != null;

  String? _playStoreYearlyId;
  String get playStoreYearlyId => _playStoreYearlyId ?? '';
  set playStoreYearlyId(String? val) => _playStoreYearlyId = val;
  bool hasPlayStoreYearlyId() => _playStoreYearlyId != null;


  static AppPaywallStruct fromMap(Map<String, dynamic> data) => AppPaywallStruct(
        appWall: data['app_wall'],
        appStoreWeeklyId: data['app_store_weekly_id'],
        appStoreMonthlyId: data['app_store_monthly_id'],
        appStoreYearlyId: data['app_store_yearly_id'],
        playStoreWeeklyId: data['play_store_weekly_id'],
        playStoreMonthlyId: data['play_store_monthly_id'],
        playStoreYearlyId: data['play_store_yearly_id'],
      );

  Map<String, dynamic> toMap() => {
        'app_wall': _appWall,
        'app_store_weekly_id': _appStoreWeeklyId,
        'app_store_monthly_id': _appStoreMonthlyId,
        'app_store_yearly_id': _appStoreYearlyId,
        'play_store_weekly_id': _playStoreWeeklyId,
        'play_store_monthly_id': _playStoreMonthlyId,
        'play_store_yearly_id': _playStoreYearlyId,
      };

  static AppPaywallStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
