import 'package:flutter/material.dart';

class NewType4Struct {
  NewType4Struct({
    String? name,
  }) : _name = name;

  String? _name;
  String get name => _name ?? '';
  set name(String? val) => _name = val;
  bool hasName() => _name != null;


  static NewType4Struct fromMap(Map<String, dynamic> data) => NewType4Struct(
        name: data['name'],
      );

  Map<String, dynamic> toMap() => {
        'name': _name,
      };

  dynamic operator [](String key) => toMap()[key];
}
