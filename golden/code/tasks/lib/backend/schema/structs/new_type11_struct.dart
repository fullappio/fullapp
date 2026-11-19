import 'package:flutter/material.dart';

class NewType11Struct {
  NewType11Struct({
    String? name,
  }) : _name = name;

  String? _name;
  String get name => _name ?? '';
  set name(String? val) => _name = val;
  bool hasName() => _name != null;


  static NewType11Struct fromMap(Map<String, dynamic> data) => NewType11Struct(
        name: data['name'],
      );

  Map<String, dynamic> toMap() => {
        'name': _name,
      };

  dynamic operator [](String key) => toMap()[key];
}
