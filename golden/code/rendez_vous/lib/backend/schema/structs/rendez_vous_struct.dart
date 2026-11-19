import 'package:flutter/material.dart';

class RendezVousStruct {
  RendezVousStruct({
    String? nom,
    String? telephone,
    String? email,
    String? service,
    DateTime? date,
    String? heure,
    String? notes,
  }) : _nom = nom,
        _telephone = telephone,
        _email = email,
        _service = service,
        _date = date,
        _heure = heure,
        _notes = notes;

  String? _nom;
  String get nom => _nom ?? '';
  set nom(String? val) => _nom = val;
  bool hasNom() => _nom != null;

  String? _telephone;
  String get telephone => _telephone ?? '';
  set telephone(String? val) => _telephone = val;
  bool hasTelephone() => _telephone != null;

  String? _email;
  String get email => _email ?? '';
  set email(String? val) => _email = val;
  bool hasEmail() => _email != null;

  String? _service;
  String get service => _service ?? '';
  set service(String? val) => _service = val;
  bool hasService() => _service != null;

  DateTime? _date;
  DateTime? get date => _date;
  set date(DateTime? val) => _date = val;
  bool hasDate() => _date != null;

  String? _heure;
  String get heure => _heure ?? '';
  set heure(String? val) => _heure = val;
  bool hasHeure() => _heure != null;

  String? _notes;
  String get notes => _notes ?? '';
  set notes(String? val) => _notes = val;
  bool hasNotes() => _notes != null;


  static RendezVousStruct fromMap(Map<String, dynamic> data) => RendezVousStruct(
        nom: data['nom'],
        telephone: data['telephone'],
        email: data['email'],
        service: data['service'],
        date: data['date'],
        heure: data['heure'],
        notes: data['notes'],
      );

  Map<String, dynamic> toMap() => {
        'nom': _nom,
        'telephone': _telephone,
        'email': _email,
        'service': _service,
        'date': _date,
        'heure': _heure,
        'notes': _notes,
      };

  dynamic operator [](String key) => toMap()[key];
}
