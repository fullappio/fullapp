
class TodosStruct {
  TodosStruct({
    bool? completed,
    int? id,
    String? title,
  }) : _completed = completed,
        _id = id,
        _title = title;

  bool? _completed;
  bool get completed => _completed ?? false;
  set completed(bool? val) => _completed = val;
  bool hasCompleted() => _completed != null;

  int? _id;
  int get id => _id ?? 0;
  set id(int? val) => _id = val;
  bool hasId() => _id != null;

  String? _title;
  String get title => _title ?? '';
  set title(String? val) => _title = val;
  bool hasTitle() => _title != null;


  static TodosStruct fromMap(Map<String, dynamic> data) => TodosStruct(
        completed: data['completed'],
        id: data['id'],
        title: data['title'],
      );

  Map<String, dynamic> toMap() => {
        'completed': _completed,
        'id': _id,
        'title': _title,
      };

  static TodosStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
