
class AppCategoryStruct {
  AppCategoryStruct({
    String? id,
    String? name,
    String? questionName,
    String? nameLanguage,
    String? img,
    String? icon,
    bool? menuVisibility,
    int? menuIndex,
    String? extra,
    List<String>? appPage,
  }) : _id = id,
        _name = name,
        _questionName = questionName,
        _nameLanguage = nameLanguage,
        _img = img,
        _icon = icon,
        _menuVisibility = menuVisibility,
        _menuIndex = menuIndex,
        _extra = extra,
        _appPage = appPage;

  String? _id;
  String get id => _id ?? '';
  set id(String? val) => _id = val;
  bool hasId() => _id != null;

  String? _name;
  String get name => _name ?? '';
  set name(String? val) => _name = val;
  bool hasName() => _name != null;

  String? _questionName;
  String get questionName => _questionName ?? '';
  set questionName(String? val) => _questionName = val;
  bool hasQuestionName() => _questionName != null;

  String? _nameLanguage;
  String get nameLanguage => _nameLanguage ?? '';
  set nameLanguage(String? val) => _nameLanguage = val;
  bool hasNameLanguage() => _nameLanguage != null;

  String? _img;
  String get img => _img ?? '';
  set img(String? val) => _img = val;
  bool hasImg() => _img != null;

  String? _icon;
  String get icon => _icon ?? '';
  set icon(String? val) => _icon = val;
  bool hasIcon() => _icon != null;

  bool? _menuVisibility;
  bool get menuVisibility => _menuVisibility ?? false;
  set menuVisibility(bool? val) => _menuVisibility = val;
  bool hasMenuVisibility() => _menuVisibility != null;

  int? _menuIndex;
  int get menuIndex => _menuIndex ?? 0;
  set menuIndex(int? val) => _menuIndex = val;
  bool hasMenuIndex() => _menuIndex != null;

  String? _extra;
  String get extra => _extra ?? '';
  set extra(String? val) => _extra = val;
  bool hasExtra() => _extra != null;

  List<String>? _appPage;
  List<String> get appPage => _appPage ?? const [];
  set appPage(List<String>? val) => _appPage = val;
  bool hasAppPage() => _appPage != null;


  static AppCategoryStruct fromMap(Map<String, dynamic> data) => AppCategoryStruct(
        id: data['id'],
        name: data['name'],
        questionName: data['question_name'],
        nameLanguage: data['name_language'],
        img: data['img'],
        icon: data['icon'],
        menuVisibility: data['menu_visibility'],
        menuIndex: data['menu_index'],
        extra: data['extra'],
        appPage: data['app_page'],
      );

  Map<String, dynamic> toMap() => {
        'id': _id,
        'name': _name,
        'question_name': _questionName,
        'name_language': _nameLanguage,
        'img': _img,
        'icon': _icon,
        'menu_visibility': _menuVisibility,
        'menu_index': _menuIndex,
        'extra': _extra,
        'app_page': _appPage,
      };

  static AppCategoryStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
