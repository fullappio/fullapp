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
      final stored = prefs.get('hasBooking') ?? prefs.get('ff_hasBooking');
      if (stored != null) {
        final dynamic value = stored;
        _hasBooking = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('defaultAppointment') ?? prefs.get('ff_defaultAppointment');
      if (stored != null) {
        final dynamic value = stored;
        _defaultAppointment = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('bookedDoctor') ?? prefs.get('ff_bookedDoctor');
      if (stored != null) {
        final dynamic value = stored;
        _bookedDoctor = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('bookedSpecialty') ?? prefs.get('ff_bookedSpecialty');
      if (stored != null) {
        final dynamic value = stored;
        _bookedSpecialty = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('bookedDate') ?? prefs.get('ff_bookedDate');
      if (stored != null) {
        final dynamic value = stored;
        _bookedDate = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('bookedTime') ?? prefs.get('ff_bookedTime');
      if (stored != null) {
        final dynamic value = stored;
        _bookedTime = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('bookedMode') ?? prefs.get('ff_bookedMode');
      if (stored != null) {
        final dynamic value = stored;
        _bookedMode = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('bookedAddress') ?? prefs.get('ff_bookedAddress');
      if (stored != null) {
        final dynamic value = stored;
        _bookedAddress = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('bookedPrice') ?? prefs.get('ff_bookedPrice');
      if (stored != null) {
        final dynamic value = stored;
        _bookedPrice = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('patientName') ?? prefs.get('ff_patientName');
      if (stored != null) {
        final dynamic value = stored;
        _patientName = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('patientEmail') ?? prefs.get('ff_patientEmail');
      if (stored != null) {
        final dynamic value = stored;
        _patientEmail = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('patientPhone') ?? prefs.get('ff_patientPhone');
      if (stored != null) {
        final dynamic value = stored;
        _patientPhone = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('patientBirth') ?? prefs.get('ff_patientBirth');
      if (stored != null) {
        final dynamic value = stored;
        _patientBirth = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('emailNotifications') ?? prefs.get('ff_emailNotifications');
      if (stored != null) {
        final dynamic value = stored;
        _emailNotifications = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('sentMessage') ?? prefs.get('ff_sentMessage');
      if (stored != null) {
        final dynamic value = stored;
        _sentMessage = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('messageSent') ?? prefs.get('ff_messageSent');
      if (stored != null) {
        final dynamic value = stored;
        _messageSent = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
  }

  void update(VoidCallback callback) {
    callback();
    notifyListeners();
  }

  String _searchQuery = '';
  String get searchQuery => _searchQuery;
  set searchQuery(String value) {
    _searchQuery = value;
    notifyListeners();
  }

  String _specialtyFilter = 'Tous';
  String get specialtyFilter => _specialtyFilter;
  set specialtyFilter(String value) {
    _specialtyFilter = value;
    notifyListeners();
  }

  String _selectedDoctor = 'Dr Léa Bernard';
  String get selectedDoctor => _selectedDoctor;
  set selectedDoctor(String value) {
    _selectedDoctor = value;
    notifyListeners();
  }

  String _selectedSpecialty = 'Médecin généraliste';
  String get selectedSpecialty => _selectedSpecialty;
  set selectedSpecialty(String value) {
    _selectedSpecialty = value;
    notifyListeners();
  }

  String _selectedAddress = '18 rue de la Paix, 75002 Paris';
  String get selectedAddress => _selectedAddress;
  set selectedAddress(String value) {
    _selectedAddress = value;
    notifyListeners();
  }

  String _selectedPrice = '30 €';
  String get selectedPrice => _selectedPrice;
  set selectedPrice(String value) {
    _selectedPrice = value;
    notifyListeners();
  }

  String _selectedBio = 'Médecin généraliste depuis 12 ans, je vous accompagne dans votre suivi de santé, avec une attention particulière à la prévention et à l’écoute. Adultes et enfants à partir de 6 ans.';
  String get selectedBio => _selectedBio;
  set selectedBio(String value) {
    _selectedBio = value;
    notifyListeners();
  }

  String _selectedExperience = '12 ans';
  String get selectedExperience => _selectedExperience;
  set selectedExperience(String value) {
    _selectedExperience = value;
    notifyListeners();
  }

  String _selectedRating = '4,9';
  String get selectedRating => _selectedRating;
  set selectedRating(String value) {
    _selectedRating = value;
    notifyListeners();
  }

  String _selectedDate = 'Mercredi 11 novembre 2026';
  String get selectedDate => _selectedDate;
  set selectedDate(String value) {
    _selectedDate = value;
    notifyListeners();
  }

  String _selectedTime = '09:00';
  String get selectedTime => _selectedTime;
  set selectedTime(String value) {
    _selectedTime = value;
    notifyListeners();
  }

  String _consultationMode = 'Au cabinet';
  String get consultationMode => _consultationMode;
  set consultationMode(String value) {
    _consultationMode = value;
    notifyListeners();
  }

  bool _hasBooking = false;
  bool get hasBooking => _hasBooking;
  set hasBooking(bool value) {
    _hasBooking = value;
    prefs.setBool('hasBooking', value);
    notifyListeners();
  }

  bool _defaultAppointment = true;
  bool get defaultAppointment => _defaultAppointment;
  set defaultAppointment(bool value) {
    _defaultAppointment = value;
    prefs.setBool('defaultAppointment', value);
    notifyListeners();
  }

  String _bookedDoctor = '';
  String get bookedDoctor => _bookedDoctor;
  set bookedDoctor(String value) {
    _bookedDoctor = value;
    prefs.setString('bookedDoctor', value);
    notifyListeners();
  }

  String _bookedSpecialty = '';
  String get bookedSpecialty => _bookedSpecialty;
  set bookedSpecialty(String value) {
    _bookedSpecialty = value;
    prefs.setString('bookedSpecialty', value);
    notifyListeners();
  }

  String _bookedDate = '';
  String get bookedDate => _bookedDate;
  set bookedDate(String value) {
    _bookedDate = value;
    prefs.setString('bookedDate', value);
    notifyListeners();
  }

  String _bookedTime = '';
  String get bookedTime => _bookedTime;
  set bookedTime(String value) {
    _bookedTime = value;
    prefs.setString('bookedTime', value);
    notifyListeners();
  }

  String _bookedMode = '';
  String get bookedMode => _bookedMode;
  set bookedMode(String value) {
    _bookedMode = value;
    prefs.setString('bookedMode', value);
    notifyListeners();
  }

  String _bookedAddress = '';
  String get bookedAddress => _bookedAddress;
  set bookedAddress(String value) {
    _bookedAddress = value;
    prefs.setString('bookedAddress', value);
    notifyListeners();
  }

  String _bookedPrice = '';
  String get bookedPrice => _bookedPrice;
  set bookedPrice(String value) {
    _bookedPrice = value;
    prefs.setString('bookedPrice', value);
    notifyListeners();
  }

  bool _editingAppointment = false;
  bool get editingAppointment => _editingAppointment;
  set editingAppointment(bool value) {
    _editingAppointment = value;
    notifyListeners();
  }

  String _patientName = 'Camille Dubois';
  String get patientName => _patientName;
  set patientName(String value) {
    _patientName = value;
    prefs.setString('patientName', value);
    notifyListeners();
  }

  String _patientEmail = 'camille.dubois@example.fr';
  String get patientEmail => _patientEmail;
  set patientEmail(String value) {
    _patientEmail = value;
    prefs.setString('patientEmail', value);
    notifyListeners();
  }

  String _patientPhone = '06 12 34 56 78';
  String get patientPhone => _patientPhone;
  set patientPhone(String value) {
    _patientPhone = value;
    prefs.setString('patientPhone', value);
    notifyListeners();
  }

  String _patientBirth = '15/06/1994';
  String get patientBirth => _patientBirth;
  set patientBirth(String value) {
    _patientBirth = value;
    prefs.setString('patientBirth', value);
    notifyListeners();
  }

  bool _emailNotifications = true;
  bool get emailNotifications => _emailNotifications;
  set emailNotifications(bool value) {
    _emailNotifications = value;
    prefs.setBool('emailNotifications', value);
    notifyListeners();
  }

  String _messageDraft = '';
  String get messageDraft => _messageDraft;
  set messageDraft(String value) {
    _messageDraft = value;
    notifyListeners();
  }

  String _sentMessage = '';
  String get sentMessage => _sentMessage;
  set sentMessage(String value) {
    _sentMessage = value;
    prefs.setString('sentMessage', value);
    notifyListeners();
  }

  bool _messageSent = false;
  bool get messageSent => _messageSent;
  set messageSent(bool value) {
    _messageSent = value;
    prefs.setBool('messageSent', value);
    notifyListeners();
  }

  String get constant1 => '';
}
