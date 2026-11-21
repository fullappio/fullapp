
class AppBoardStruct {
  AppBoardStruct({
    String? title,
    String? text,
    int? index,
    String? space,
    String? image,
  }) : _title = title,
        _text = text,
        _index = index,
        _space = space,
        _image = image;

  String? _title;
  String get title => _title ?? '';
  set title(String? val) => _title = val;
  bool hasTitle() => _title != null;

  String? _text;
  String get text => _text ?? '';
  set text(String? val) => _text = val;
  bool hasText() => _text != null;

  int? _index;
  int get index => _index ?? 0;
  set index(int? val) => _index = val;
  bool hasIndex() => _index != null;

  String? _space;
  String get space => _space ?? '';
  set space(String? val) => _space = val;
  bool hasSpace() => _space != null;

  String? _image;
  String get image => _image ?? '';
  set image(String? val) => _image = val;
  bool hasImage() => _image != null;


  static AppBoardStruct fromMap(Map<String, dynamic> data) => AppBoardStruct(
        title: data['title'],
        text: data['text'],
        index: data['index'],
        space: data['space'],
        image: data['image'],
      );

  Map<String, dynamic> toMap() => {
        'title': _title,
        'text': _text,
        'index': _index,
        'space': _space,
        'image': _image,
      };

  static AppBoardStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
