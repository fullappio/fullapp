import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// The app's state, shared by every page.
///
/// main.dart provides it to the app (`MultiProvider`). In a widget's build, read a value with
/// `context.select<AppState, T>((s) => s.value)`: the widget is rebuilt when that value changes. A list, a map or JSON
/// is read in a record, `context.select<AppState, (List<T>,)>((s) => (s.value,)).$1`, so that it is compared as the same
/// object and not item by item: give it a new one to change it. Write a value with
/// `context.read<AppState>().value = …` (each setter notifies the widgets that read it). Without a `BuildContext`
/// (a timer, a background task, custom code), use `AppState.instance`.
class AppState extends ChangeNotifier {
  AppState._();

  /// The app's one state: what main.dart provides.
  static final AppState instance = AppState._();

  late SharedPreferences prefs;

  Future initializePersistedState() async {
    prefs = await SharedPreferences.getInstance();
    // A value saved by an earlier version of the app is read under its older key (`ff_<name>`) when the new
    // one is absent: the app keeps what it saved on the device.
    try {
      final stored = prefs.get('userCredits') ?? prefs.get('ff_userCredits');
      if (stored != null) {
        final dynamic value = stored;
        _userCredits = (value as num).toInt();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('userCategories') ?? prefs.get('ff_userCategories');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _userCategories = (value as List).map((item) => item as String).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('userDeviceID') ?? prefs.get('ff_userDeviceID');
      if (stored != null) {
        final dynamic value = stored;
        _userDeviceID = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('userVocals') ?? prefs.get('ff_userVocals');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _userVocals = (value as List).map((item) => item as String).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('userFcmToken') ?? prefs.get('ff_userFcmToken');
      if (stored != null) {
        final dynamic value = stored;
        _userFcmToken = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('userPremium') ?? prefs.get('ff_userPremium');
      if (stored != null) {
        final dynamic value = stored;
        _userPremium = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('userPaywallView') ?? prefs.get('ff_userPaywallView');
      if (stored != null) {
        final dynamic value = stored;
        _userPaywallView = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('userBoardingView') ?? prefs.get('ff_userBoardingView');
      if (stored != null) {
        final dynamic value = stored;
        _userBoardingView = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('supportContactId') ?? prefs.get('ff_supportContactId');
      if (stored != null) {
        final dynamic value = stored;
        _supportContactId = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('supportUnreadCount') ?? prefs.get('ff_supportUnreadCount');
      if (stored != null) {
        final dynamic value = stored;
        _supportUnreadCount = (value as num).toInt();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('supportPubsubToken') ?? prefs.get('ff_supportPubsubToken');
      if (stored != null) {
        final dynamic value = stored;
        _supportPubsubToken = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('authAccessToken') ?? prefs.get('ff_authAccessToken');
      if (stored != null) {
        final dynamic value = stored;
        _authAccessToken = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('authRefreshToken') ?? prefs.get('ff_authRefreshToken');
      if (stored != null) {
        final dynamic value = stored;
        _authRefreshToken = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('authUserId') ?? prefs.get('ff_authUserId');
      if (stored != null) {
        final dynamic value = stored;
        _authUserId = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('authUserData') ?? prefs.get('ff_authUserData');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _authUserData = value;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('authExpiresIn') ?? prefs.get('ff_authExpiresIn');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _authExpiresIn = DateTime.parse(value as String);
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('lightMode') ?? prefs.get('ff_lightMode');
      if (stored != null) {
        final dynamic value = stored;
        _lightMode = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('userHasMedia') ?? prefs.get('ff_userHasMedia');
      if (stored != null) {
        final dynamic value = stored;
        _userHasMedia = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('userHasVocals') ?? prefs.get('ff_userHasVocals');
      if (stored != null) {
        final dynamic value = stored;
        _userHasVocals = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('appVocals') ?? prefs.get('ff_appVocals');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appVocals = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('appMenu') ?? prefs.get('ff_appMenu');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appMenu = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('appUserVocals') ?? prefs.get('ff_appUserVocals');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appUserVocals = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('appQuestions') ?? prefs.get('ff_appQuestions');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appQuestions = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('appReponse') ?? prefs.get('ff_appReponse');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appReponse = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('appUserMedias') ?? prefs.get('ff_appUserMedias');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appUserMedias = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('appPaywall') ?? prefs.get('ff_appPaywall');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appPaywall = value;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('appBoard') ?? prefs.get('ff_appBoard');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appBoard = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
  }

  void update(VoidCallback callback) {
    callback();
    notifyListeners();
  }

  int _userCredits = 0;
  int get userCredits => _userCredits;
  set userCredits(int value) {
    _userCredits = value;
    prefs.setInt('userCredits', value);
    notifyListeners();
  }

  List<String> _userCategories = [];
  List<String> get userCategories => _userCategories;
  set userCategories(List<String> value) {
    _userCategories = value;
    prefs.setString('userCategories', jsonEncode(value.map((item) => item).toList()));
    notifyListeners();
  }

  String _userDeviceID = '';
  String get userDeviceID => _userDeviceID;
  set userDeviceID(String value) {
    _userDeviceID = value;
    prefs.setString('userDeviceID', value);
    notifyListeners();
  }

  List<String> _userVocals = [];
  List<String> get userVocals => _userVocals;
  set userVocals(List<String> value) {
    _userVocals = value;
    prefs.setString('userVocals', jsonEncode(value.map((item) => item).toList()));
    notifyListeners();
  }

  String _userFcmToken = '';
  String get userFcmToken => _userFcmToken;
  set userFcmToken(String value) {
    _userFcmToken = value;
    prefs.setString('userFcmToken', value);
    notifyListeners();
  }

  bool _userPremium = false;
  bool get userPremium => _userPremium;
  set userPremium(bool value) {
    _userPremium = value;
    prefs.setBool('userPremium', value);
    notifyListeners();
  }

  bool _userPaywallView = false;
  bool get userPaywallView => _userPaywallView;
  set userPaywallView(bool value) {
    _userPaywallView = value;
    prefs.setBool('userPaywallView', value);
    notifyListeners();
  }

  bool _userBoardingView = false;
  bool get userBoardingView => _userBoardingView;
  set userBoardingView(bool value) {
    _userBoardingView = value;
    prefs.setBool('userBoardingView', value);
    notifyListeners();
  }

  int _userBoardingProgress = 0;
  int get userBoardingProgress => _userBoardingProgress;
  set userBoardingProgress(int value) {
    _userBoardingProgress = value;
    notifyListeners();
  }

  double _uploadProgress = 0.0;
  double get uploadProgress => _uploadProgress;
  set uploadProgress(double value) {
    _uploadProgress = value;
    notifyListeners();
  }

  String _supportContactId = '';
  String get supportContactId => _supportContactId;
  set supportContactId(String value) {
    _supportContactId = value;
    prefs.setString('supportContactId', value);
    notifyListeners();
  }

  int _supportConversationId = 0;
  int get supportConversationId => _supportConversationId;
  set supportConversationId(int value) {
    _supportConversationId = value;
    notifyListeners();
  }

  int _supportUnreadCount = 0;
  int get supportUnreadCount => _supportUnreadCount;
  set supportUnreadCount(int value) {
    _supportUnreadCount = value;
    prefs.setInt('supportUnreadCount', value);
    notifyListeners();
  }

  List<dynamic> _supportMessages = [];
  List<dynamic> get supportMessages => _supportMessages;
  set supportMessages(List<dynamic> value) {
    _supportMessages = value;
    notifyListeners();
  }

  String _supportPubsubToken = '';
  String get supportPubsubToken => _supportPubsubToken;
  set supportPubsubToken(String value) {
    _supportPubsubToken = value;
    prefs.setString('supportPubsubToken', value);
    notifyListeners();
  }

  String _authAccessToken = '';
  String get authAccessToken => _authAccessToken;
  set authAccessToken(String value) {
    _authAccessToken = value;
    prefs.setString('authAccessToken', value);
    notifyListeners();
  }

  String _authRefreshToken = '';
  String get authRefreshToken => _authRefreshToken;
  set authRefreshToken(String value) {
    _authRefreshToken = value;
    prefs.setString('authRefreshToken', value);
    notifyListeners();
  }

  String _authUserId = '';
  String get authUserId => _authUserId;
  set authUserId(String value) {
    _authUserId = value;
    prefs.setString('authUserId', value);
    notifyListeners();
  }

  dynamic _authUserData = jsonDecode('{"customVocals":"[]","customCategories":"[]"}');
  dynamic get authUserData => _authUserData;
  set authUserData(dynamic value) {
    _authUserData = value;
    prefs.setString('authUserData', jsonEncode((value == null || value is Map ? value : value.toMap())));
    notifyListeners();
  }

  DateTime _authExpiresIn = (DateTime.tryParse('0') ?? DateTime.now());
  DateTime get authExpiresIn => _authExpiresIn;
  set authExpiresIn(DateTime value) {
    _authExpiresIn = value;
    prefs.setString('authExpiresIn', jsonEncode(value.toIso8601String()));
    notifyListeners();
  }

  bool _lightMode = true;
  bool get lightMode => _lightMode;
  set lightMode(bool value) {
    _lightMode = value;
    prefs.setBool('lightMode', value);
    notifyListeners();
  }

  int _appWall = 0;
  int get appWall => _appWall;
  set appWall(int value) {
    _appWall = value;
    notifyListeners();
  }

  bool _appRefresh = false;
  bool get appRefresh => _appRefresh;
  set appRefresh(bool value) {
    _appRefresh = value;
    notifyListeners();
  }

  bool _userHasMedia = false;
  bool get userHasMedia => _userHasMedia;
  set userHasMedia(bool value) {
    _userHasMedia = value;
    prefs.setBool('userHasMedia', value);
    notifyListeners();
  }

  bool _userHasVocals = false;
  bool get userHasVocals => _userHasVocals;
  set userHasVocals(bool value) {
    _userHasVocals = value;
    prefs.setBool('userHasVocals', value);
    notifyListeners();
  }

  List<dynamic> _appVocals = [];
  List<dynamic> get appVocals => _appVocals;
  set appVocals(List<dynamic> value) {
    _appVocals = value;
    prefs.setString('appVocals', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
    notifyListeners();
  }

  List<dynamic> _appMenu = [];
  List<dynamic> get appMenu => _appMenu;
  set appMenu(List<dynamic> value) {
    _appMenu = value;
    prefs.setString('appMenu', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
    notifyListeners();
  }

  List<dynamic> _appUserVocals = [];
  List<dynamic> get appUserVocals => _appUserVocals;
  set appUserVocals(List<dynamic> value) {
    _appUserVocals = value;
    prefs.setString('appUserVocals', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
    notifyListeners();
  }

  List<dynamic> _appQuestions = [];
  List<dynamic> get appQuestions => _appQuestions;
  set appQuestions(List<dynamic> value) {
    _appQuestions = value;
    prefs.setString('appQuestions', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
    notifyListeners();
  }

  List<dynamic> _appReponse = [];
  List<dynamic> get appReponse => _appReponse;
  set appReponse(List<dynamic> value) {
    _appReponse = value;
    prefs.setString('appReponse', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
    notifyListeners();
  }

  List<dynamic> _appUserMedias = [];
  List<dynamic> get appUserMedias => _appUserMedias;
  set appUserMedias(List<dynamic> value) {
    _appUserMedias = value;
    prefs.setString('appUserMedias', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
    notifyListeners();
  }

  dynamic _appPaywall;
  dynamic get appPaywall => _appPaywall;
  set appPaywall(dynamic value) {
    _appPaywall = value;
    prefs.setString('appPaywall', jsonEncode((value == null || value is Map ? value : value.toMap())));
    notifyListeners();
  }

  List<dynamic> _appBoard = [];
  List<dynamic> get appBoard => _appBoard;
  set appBoard(List<dynamic> value) {
    _appBoard = value;
    prefs.setString('appBoard', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
    notifyListeners();
  }

  bool _opengrowPurchasesReady = false;
  bool get opengrowPurchasesReady => _opengrowPurchasesReady;
  set opengrowPurchasesReady(bool value) {
    _opengrowPurchasesReady = value;
    notifyListeners();
  }

  String get gatewayUrl => 'https://api.vocostar.com';
}
