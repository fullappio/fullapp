
class NewType5Struct {
  NewType5Struct({
    String? name,
  }) : _name = name;

  String? _name;
  String get name => _name ?? '';
  set name(String? val) => _name = val;
  bool hasName() => _name != null;


  static NewType5Struct fromMap(Map<String, dynamic> data) => NewType5Struct(
        name: data['name'],
      );

  Map<String, dynamic> toMap() => {
        'name': _name,
      };

  static NewType5Struct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
