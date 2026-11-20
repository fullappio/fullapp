
class NotesStruct {
  NotesStruct({
    int? id,
    String? title,
  }) : _id = id,
        _title = title;

  int? _id;
  int get id => _id ?? 0;
  set id(int? val) => _id = val;
  bool hasId() => _id != null;

  String? _title;
  String get title => _title ?? '';
  set title(String? val) => _title = val;
  bool hasTitle() => _title != null;


  static NotesStruct fromMap(Map<String, dynamic> data) => NotesStruct(
        id: data['id'],
        title: data['title'],
      );

  Map<String, dynamic> toMap() => {
        'id': _id,
        'title': _title,
      };

  static NotesStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
