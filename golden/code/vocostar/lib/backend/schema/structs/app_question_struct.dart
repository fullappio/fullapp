
class AppQuestionStruct {
  AppQuestionStruct({
    String? id,
    String? name,
    int? indexOrder,
    String? image,
    String? question,
  }) : _id = id,
        _name = name,
        _indexOrder = indexOrder,
        _image = image,
        _question = question;

  String? _id;
  String get id => _id ?? '';
  set id(String? val) => _id = val;
  bool hasId() => _id != null;

  String? _name;
  String get name => _name ?? '';
  set name(String? val) => _name = val;
  bool hasName() => _name != null;

  int? _indexOrder;
  int get indexOrder => _indexOrder ?? 0;
  set indexOrder(int? val) => _indexOrder = val;
  bool hasIndexOrder() => _indexOrder != null;

  String? _image;
  String get image => _image ?? '';
  set image(String? val) => _image = val;
  bool hasImage() => _image != null;

  String? _question;
  String get question => _question ?? '';
  set question(String? val) => _question = val;
  bool hasQuestion() => _question != null;


  static AppQuestionStruct fromMap(Map<String, dynamic> data) => AppQuestionStruct(
        id: data['id'],
        name: data['name'],
        indexOrder: data['index_order'],
        image: data['image'],
        question: data['question'],
      );

  Map<String, dynamic> toMap() => {
        'id': _id,
        'name': _name,
        'index_order': _indexOrder,
        'image': _image,
        'question': _question,
      };

  static AppQuestionStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
