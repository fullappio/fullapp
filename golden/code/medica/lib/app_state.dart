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
      final stored = prefs.get('ff_hasBooking');
      if (stored != null) {
        final dynamic value = stored;
        _hasBooking = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_defaultAppointment');
      if (stored != null) {
        final dynamic value = stored;
        _defaultAppointment = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_bookedDoctor');
      if (stored != null) {
        final dynamic value = stored;
        _bookedDoctor = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_bookedSpecialty');
      if (stored != null) {
        final dynamic value = stored;
        _bookedSpecialty = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_bookedDate');
      if (stored != null) {
        final dynamic value = stored;
        _bookedDate = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_bookedTime');
      if (stored != null) {
        final dynamic value = stored;
        _bookedTime = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_bookedMode');
      if (stored != null) {
        final dynamic value = stored;
        _bookedMode = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_bookedAddress');
      if (stored != null) {
        final dynamic value = stored;
        _bookedAddress = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_bookedPrice');
      if (stored != null) {
        final dynamic value = stored;
        _bookedPrice = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_patientName');
      if (stored != null) {
        final dynamic value = stored;
        _patientName = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_patientEmail');
      if (stored != null) {
        final dynamic value = stored;
        _patientEmail = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_patientPhone');
      if (stored != null) {
        final dynamic value = stored;
        _patientPhone = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_patientBirth');
      if (stored != null) {
        final dynamic value = stored;
        _patientBirth = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_emailNotifications');
      if (stored != null) {
        final dynamic value = stored;
        _emailNotifications = value as bool;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_sentMessage');
      if (stored != null) {
        final dynamic value = stored;
        _sentMessage = value as String;
      }
    } catch (error, stack) {
      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));
    }
    try {
      final stored = prefs.get('ff_messageSent');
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
  }

  String _specialtyFilter = 'Tous';
  String get specialtyFilter => _specialtyFilter;
  set specialtyFilter(String value) {
    _specialtyFilter = value;
  }

  String _selectedDoctor = 'Dr Léa Bernard';
  String get selectedDoctor => _selectedDoctor;
  set selectedDoctor(String value) {
    _selectedDoctor = value;
  }

  String _selectedSpecialty = 'Médecin généraliste';
  String get selectedSpecialty => _selectedSpecialty;
  set selectedSpecialty(String value) {
    _selectedSpecialty = value;
  }

  String _selectedAddress = '18 rue de la Paix, 75002 Paris';
  String get selectedAddress => _selectedAddress;
  set selectedAddress(String value) {
    _selectedAddress = value;
  }

  String _selectedPrice = '30 €';
  String get selectedPrice => _selectedPrice;
  set selectedPrice(String value) {
    _selectedPrice = value;
  }

  String _selectedBio = 'Médecin généraliste depuis 12 ans, je vous accompagne dans votre suivi de santé, avec une attention particulière à la prévention et à l’écoute. Adultes et enfants à partir de 6 ans.';
  String get selectedBio => _selectedBio;
  set selectedBio(String value) {
    _selectedBio = value;
  }

  String _selectedExperience = '12 ans';
  String get selectedExperience => _selectedExperience;
  set selectedExperience(String value) {
    _selectedExperience = value;
  }

  String _selectedRating = '4,9';
  String get selectedRating => _selectedRating;
  set selectedRating(String value) {
    _selectedRating = value;
  }

  String _selectedDate = 'Mercredi 11 novembre 2026';
  String get selectedDate => _selectedDate;
  set selectedDate(String value) {
    _selectedDate = value;
  }

  String _selectedTime = '09:00';
  String get selectedTime => _selectedTime;
  set selectedTime(String value) {
    _selectedTime = value;
  }

  String _consultationMode = 'Au cabinet';
  String get consultationMode => _consultationMode;
  set consultationMode(String value) {
    _consultationMode = value;
  }

  bool _hasBooking = false;
  bool get hasBooking => _hasBooking;
  set hasBooking(bool value) {
    _hasBooking = value;
    prefs.setBool('ff_hasBooking', value);
  }

  bool _defaultAppointment = true;
  bool get defaultAppointment => _defaultAppointment;
  set defaultAppointment(bool value) {
    _defaultAppointment = value;
    prefs.setBool('ff_defaultAppointment', value);
  }

  String _bookedDoctor = '';
  String get bookedDoctor => _bookedDoctor;
  set bookedDoctor(String value) {
    _bookedDoctor = value;
    prefs.setString('ff_bookedDoctor', value);
  }

  String _bookedSpecialty = '';
  String get bookedSpecialty => _bookedSpecialty;
  set bookedSpecialty(String value) {
    _bookedSpecialty = value;
    prefs.setString('ff_bookedSpecialty', value);
  }

  String _bookedDate = '';
  String get bookedDate => _bookedDate;
  set bookedDate(String value) {
    _bookedDate = value;
    prefs.setString('ff_bookedDate', value);
  }

  String _bookedTime = '';
  String get bookedTime => _bookedTime;
  set bookedTime(String value) {
    _bookedTime = value;
    prefs.setString('ff_bookedTime', value);
  }

  String _bookedMode = '';
  String get bookedMode => _bookedMode;
  set bookedMode(String value) {
    _bookedMode = value;
    prefs.setString('ff_bookedMode', value);
  }

  String _bookedAddress = '';
  String get bookedAddress => _bookedAddress;
  set bookedAddress(String value) {
    _bookedAddress = value;
    prefs.setString('ff_bookedAddress', value);
  }

  String _bookedPrice = '';
  String get bookedPrice => _bookedPrice;
  set bookedPrice(String value) {
    _bookedPrice = value;
    prefs.setString('ff_bookedPrice', value);
  }

  bool _editingAppointment = false;
  bool get editingAppointment => _editingAppointment;
  set editingAppointment(bool value) {
    _editingAppointment = value;
  }

  String _patientName = 'Camille Dubois';
  String get patientName => _patientName;
  set patientName(String value) {
    _patientName = value;
    prefs.setString('ff_patientName', value);
  }

  String _patientEmail = 'camille.dubois@example.fr';
  String get patientEmail => _patientEmail;
  set patientEmail(String value) {
    _patientEmail = value;
    prefs.setString('ff_patientEmail', value);
  }

  String _patientPhone = '06 12 34 56 78';
  String get patientPhone => _patientPhone;
  set patientPhone(String value) {
    _patientPhone = value;
    prefs.setString('ff_patientPhone', value);
  }

  String _patientBirth = '15/06/1994';
  String get patientBirth => _patientBirth;
  set patientBirth(String value) {
    _patientBirth = value;
    prefs.setString('ff_patientBirth', value);
  }

  bool _emailNotifications = true;
  bool get emailNotifications => _emailNotifications;
  set emailNotifications(bool value) {
    _emailNotifications = value;
    prefs.setBool('ff_emailNotifications', value);
  }

  String _messageDraft = '';
  String get messageDraft => _messageDraft;
  set messageDraft(String value) {
    _messageDraft = value;
  }

  String _sentMessage = '';
  String get sentMessage => _sentMessage;
  set sentMessage(String value) {
    _sentMessage = value;
    prefs.setString('ff_sentMessage', value);
  }

  bool _messageSent = false;
  bool get messageSent => _messageSent;
  set messageSent(bool value) {
    _messageSent = value;
    prefs.setBool('ff_messageSent', value);
  }

  String get constant1 => '';
}
