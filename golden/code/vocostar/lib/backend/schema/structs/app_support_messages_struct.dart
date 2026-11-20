
class AppSupportMessagesStruct {
  AppSupportMessagesStruct({
    int? id,
    String? content,
    String? authorType,
    int? createdAt,
  }) : _id = id,
        _content = content,
        _authorType = authorType,
        _createdAt = createdAt;

  int? _id;
  int get id => _id ?? 0;
  set id(int? val) => _id = val;
  bool hasId() => _id != null;

  String? _content;
  String get content => _content ?? '';
  set content(String? val) => _content = val;
  bool hasContent() => _content != null;

  String? _authorType;
  String get authorType => _authorType ?? '';
  set authorType(String? val) => _authorType = val;
  bool hasAuthorType() => _authorType != null;

  int? _createdAt;
  int get createdAt => _createdAt ?? 0;
  set createdAt(int? val) => _createdAt = val;
  bool hasCreatedAt() => _createdAt != null;


  static AppSupportMessagesStruct fromMap(Map<String, dynamic> data) => AppSupportMessagesStruct(
        id: data['id'],
        content: data['content'],
        authorType: data['author_type'],
        createdAt: data['created_at'],
      );

  Map<String, dynamic> toMap() => {
        'id': _id,
        'content': _content,
        'author_type': _authorType,
        'created_at': _createdAt,
      };

  static AppSupportMessagesStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
