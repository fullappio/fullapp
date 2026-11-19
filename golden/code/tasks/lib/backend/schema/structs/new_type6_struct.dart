import 'package:flutter/material.dart';

class NewType6Struct {
  NewType6Struct({
    String? name,
  }) : _name = name;

  String? _name;
  String get name => _name ?? '';
  set name(String? val) => _name = val;
  bool hasName() => _name != null;


  static NewType6Struct fromMap(Map<String, dynamic> data) => NewType6Struct(
        name: data['name'],
      );

  Map<String, dynamic> toMap() => {
        'name': _name,
      };

  dynamic operator [](String key) => toMap()[key];
}
