import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';

class FFAppState extends ChangeNotifier {
  static FFAppState _instance = FFAppState._internal();
  factory FFAppState() => _instance;
  FFAppState._internal();

  late SharedPreferences prefs;

  Future initializePersistedState() async {
    prefs = await SharedPreferences.getInstance();
    try {
      final stored = prefs.get('ff_userCredits');
      if (stored != null) {
        final dynamic value = stored;
        _userCredits = (value as num).toInt();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_userCategories');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _userCategories = (value as List).map((item) => item as String).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_userDeviceID');
      if (stored != null) {
        final dynamic value = stored;
        _userDeviceID = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_userVocals');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _userVocals = (value as List).map((item) => item as String).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_userFcmToken');
      if (stored != null) {
        final dynamic value = stored;
        _userFcmToken = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_userPremium');
      if (stored != null) {
        final dynamic value = stored;
        _userPremium = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_userPaywallView');
      if (stored != null) {
        final dynamic value = stored;
        _userPaywallView = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_userBoardingView');
      if (stored != null) {
        final dynamic value = stored;
        _userBoardingView = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_supportContactId');
      if (stored != null) {
        final dynamic value = stored;
        _supportContactId = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_supportUnreadCount');
      if (stored != null) {
        final dynamic value = stored;
        _supportUnreadCount = (value as num).toInt();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_supportPubsubToken');
      if (stored != null) {
        final dynamic value = stored;
        _supportPubsubToken = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_authAccessToken');
      if (stored != null) {
        final dynamic value = stored;
        _authAccessToken = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_authRefreshToken');
      if (stored != null) {
        final dynamic value = stored;
        _authRefreshToken = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_authUserId');
      if (stored != null) {
        final dynamic value = stored;
        _authUserId = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_authUserData');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _authUserData = value;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_authExpiresIn');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _authExpiresIn = DateTime.parse(value as String);
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_lightMode');
      if (stored != null) {
        final dynamic value = stored;
        _lightMode = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_userHasMedia');
      if (stored != null) {
        final dynamic value = stored;
        _userHasMedia = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_userHasVocals');
      if (stored != null) {
        final dynamic value = stored;
        _userHasVocals = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_appVocals');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appVocals = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_appMenu');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appMenu = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_appUserVocals');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appUserVocals = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_appQuestions');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appQuestions = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_appReponse');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appReponse = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_appUserMedias');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appUserMedias = (value as List).map((item) => item).toList();
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_appPaywall');
      if (stored != null) {
        final dynamic value = jsonDecode(stored as String);
        _appPaywall = value;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_appBoard');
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
    prefs.setInt('ff_userCredits', value);
  }

  List<String> _userCategories = [];
  List<String> get userCategories => _userCategories;
  set userCategories(List<String> value) {
    _userCategories = value;
    prefs.setString('ff_userCategories', jsonEncode(value.map((item) => item).toList()));
  }

  String _userDeviceID = '';
  String get userDeviceID => _userDeviceID;
  set userDeviceID(String value) {
    _userDeviceID = value;
    prefs.setString('ff_userDeviceID', value);
  }

  List<String> _userVocals = [];
  List<String> get userVocals => _userVocals;
  set userVocals(List<String> value) {
    _userVocals = value;
    prefs.setString('ff_userVocals', jsonEncode(value.map((item) => item).toList()));
  }

  String _userFcmToken = '';
  String get userFcmToken => _userFcmToken;
  set userFcmToken(String value) {
    _userFcmToken = value;
    prefs.setString('ff_userFcmToken', value);
  }

  bool _userPremium = false;
  bool get userPremium => _userPremium;
  set userPremium(bool value) {
    _userPremium = value;
    prefs.setBool('ff_userPremium', value);
  }

  bool _userPaywallView = false;
  bool get userPaywallView => _userPaywallView;
  set userPaywallView(bool value) {
    _userPaywallView = value;
    prefs.setBool('ff_userPaywallView', value);
  }

  bool _userBoardingView = false;
  bool get userBoardingView => _userBoardingView;
  set userBoardingView(bool value) {
    _userBoardingView = value;
    prefs.setBool('ff_userBoardingView', value);
  }

  int _userBoardingProgress = 0;
  int get userBoardingProgress => _userBoardingProgress;
  set userBoardingProgress(int value) {
    _userBoardingProgress = value;
  }

  double _uploadProgress = 0.0;
  double get uploadProgress => _uploadProgress;
  set uploadProgress(double value) {
    _uploadProgress = value;
  }

  String _supportContactId = '';
  String get supportContactId => _supportContactId;
  set supportContactId(String value) {
    _supportContactId = value;
    prefs.setString('ff_supportContactId', value);
  }

  int _supportConversationId = 0;
  int get supportConversationId => _supportConversationId;
  set supportConversationId(int value) {
    _supportConversationId = value;
  }

  int _supportUnreadCount = 0;
  int get supportUnreadCount => _supportUnreadCount;
  set supportUnreadCount(int value) {
    _supportUnreadCount = value;
    prefs.setInt('ff_supportUnreadCount', value);
  }

  List<dynamic> _supportMessages = [];
  List<dynamic> get supportMessages => _supportMessages;
  set supportMessages(List<dynamic> value) {
    _supportMessages = value;
  }

  String _supportPubsubToken = '';
  String get supportPubsubToken => _supportPubsubToken;
  set supportPubsubToken(String value) {
    _supportPubsubToken = value;
    prefs.setString('ff_supportPubsubToken', value);
  }

  String _authAccessToken = '';
  String get authAccessToken => _authAccessToken;
  set authAccessToken(String value) {
    _authAccessToken = value;
    prefs.setString('ff_authAccessToken', value);
  }

  String _authRefreshToken = '';
  String get authRefreshToken => _authRefreshToken;
  set authRefreshToken(String value) {
    _authRefreshToken = value;
    prefs.setString('ff_authRefreshToken', value);
  }

  String _authUserId = '';
  String get authUserId => _authUserId;
  set authUserId(String value) {
    _authUserId = value;
    prefs.setString('ff_authUserId', value);
  }

  dynamic _authUserData = null;
  dynamic get authUserData => _authUserData;
  set authUserData(dynamic value) {
    _authUserData = value;
    prefs.setString('ff_authUserData', jsonEncode((value == null || value is Map ? value : value.toMap())));
  }

  DateTime _authExpiresIn = DateTime.now();
  DateTime get authExpiresIn => _authExpiresIn;
  set authExpiresIn(DateTime value) {
    _authExpiresIn = value;
    prefs.setString('ff_authExpiresIn', jsonEncode(value.toIso8601String()));
  }

  bool _lightMode = false;
  bool get lightMode => _lightMode;
  set lightMode(bool value) {
    _lightMode = value;
    prefs.setBool('ff_lightMode', value);
  }

  int _appWall = 0;
  int get appWall => _appWall;
  set appWall(int value) {
    _appWall = value;
  }

  bool _appRefresh = false;
  bool get appRefresh => _appRefresh;
  set appRefresh(bool value) {
    _appRefresh = value;
  }

  bool _userHasMedia = false;
  bool get userHasMedia => _userHasMedia;
  set userHasMedia(bool value) {
    _userHasMedia = value;
    prefs.setBool('ff_userHasMedia', value);
  }

  bool _userHasVocals = false;
  bool get userHasVocals => _userHasVocals;
  set userHasVocals(bool value) {
    _userHasVocals = value;
    prefs.setBool('ff_userHasVocals', value);
  }

  List<dynamic> _appVocals = [];
  List<dynamic> get appVocals => _appVocals;
  set appVocals(List<dynamic> value) {
    _appVocals = value;
    prefs.setString('ff_appVocals', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
  }

  List<dynamic> _appMenu = [];
  List<dynamic> get appMenu => _appMenu;
  set appMenu(List<dynamic> value) {
    _appMenu = value;
    prefs.setString('ff_appMenu', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
  }

  List<dynamic> _appUserVocals = [];
  List<dynamic> get appUserVocals => _appUserVocals;
  set appUserVocals(List<dynamic> value) {
    _appUserVocals = value;
    prefs.setString('ff_appUserVocals', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
  }

  List<dynamic> _appQuestions = [];
  List<dynamic> get appQuestions => _appQuestions;
  set appQuestions(List<dynamic> value) {
    _appQuestions = value;
    prefs.setString('ff_appQuestions', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
  }

  List<dynamic> _appReponse = [];
  List<dynamic> get appReponse => _appReponse;
  set appReponse(List<dynamic> value) {
    _appReponse = value;
    prefs.setString('ff_appReponse', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
  }

  List<dynamic> _appUserMedias = [];
  List<dynamic> get appUserMedias => _appUserMedias;
  set appUserMedias(List<dynamic> value) {
    _appUserMedias = value;
    prefs.setString('ff_appUserMedias', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
  }

  dynamic _appPaywall = null;
  dynamic get appPaywall => _appPaywall;
  set appPaywall(dynamic value) {
    _appPaywall = value;
    prefs.setString('ff_appPaywall', jsonEncode((value == null || value is Map ? value : value.toMap())));
  }

  List<dynamic> _appBoard = [];
  List<dynamic> get appBoard => _appBoard;
  set appBoard(List<dynamic> value) {
    _appBoard = value;
    prefs.setString('ff_appBoard', jsonEncode(value.map((item) => (item == null || item is Map ? item : item.toMap())).toList()));
  }

  bool _opengrowPurchasesReady = false;
  bool get opengrowPurchasesReady => _opengrowPurchasesReady;
  set opengrowPurchasesReady(bool value) {
    _opengrowPurchasesReady = value;
  }

  String get gatewayUrl => 'https://api.vocostar.com';
}
