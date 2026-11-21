
class UserMediasStruct {
  UserMediasStruct({
    String? id,
    String? userId,
    String? vocalId,
    String? vocalType,
    String? mediaType,
    bool? job,
    String? vocalDisplay,
    String? vocalImage,
    double? progress,
    String? createdAt,
    String? output,
    String? input,
  }) : _id = id,
        _userId = userId,
        _vocalId = vocalId,
        _vocalType = vocalType,
        _mediaType = mediaType,
        _job = job,
        _vocalDisplay = vocalDisplay,
        _vocalImage = vocalImage,
        _progress = progress,
        _createdAt = createdAt,
        _output = output,
        _input = input;

  String? _id;
  String get id => _id ?? '';
  set id(String? val) => _id = val;
  bool hasId() => _id != null;

  String? _userId;
  String get userId => _userId ?? '';
  set userId(String? val) => _userId = val;
  bool hasUserId() => _userId != null;

  String? _vocalId;
  String get vocalId => _vocalId ?? '';
  set vocalId(String? val) => _vocalId = val;
  bool hasVocalId() => _vocalId != null;

  String? _vocalType;
  String get vocalType => _vocalType ?? '';
  set vocalType(String? val) => _vocalType = val;
  bool hasVocalType() => _vocalType != null;

  String? _mediaType;
  String get mediaType => _mediaType ?? '';
  set mediaType(String? val) => _mediaType = val;
  bool hasMediaType() => _mediaType != null;

  bool? _job;
  bool get job => _job ?? false;
  set job(bool? val) => _job = val;
  bool hasJob() => _job != null;

  String? _vocalDisplay;
  String get vocalDisplay => _vocalDisplay ?? '';
  set vocalDisplay(String? val) => _vocalDisplay = val;
  bool hasVocalDisplay() => _vocalDisplay != null;

  String? _vocalImage;
  String get vocalImage => _vocalImage ?? '';
  set vocalImage(String? val) => _vocalImage = val;
  bool hasVocalImage() => _vocalImage != null;

  double? _progress;
  double get progress => _progress ?? 0.0;
  set progress(double? val) => _progress = val;
  bool hasProgress() => _progress != null;

  String? _createdAt;
  String get createdAt => _createdAt ?? '';
  set createdAt(String? val) => _createdAt = val;
  bool hasCreatedAt() => _createdAt != null;

  String? _output;
  String get output => _output ?? '';
  set output(String? val) => _output = val;
  bool hasOutput() => _output != null;

  String? _input;
  String get input => _input ?? '';
  set input(String? val) => _input = val;
  bool hasInput() => _input != null;


  static UserMediasStruct fromMap(Map<String, dynamic> data) => UserMediasStruct(
        id: data['id'],
        userId: data['user_id'],
        vocalId: data['vocal_id'],
        vocalType: data['vocal_type'],
        mediaType: data['media_type'],
        job: data['job'],
        vocalDisplay: data['vocal_display'],
        vocalImage: data['vocal_image'],
        progress: data['progress'],
        createdAt: data['created_at'],
        output: data['output'],
        input: data['input'],
      );

  Map<String, dynamic> toMap() => {
        'id': _id,
        'user_id': _userId,
        'vocal_id': _vocalId,
        'vocal_type': _vocalType,
        'media_type': _mediaType,
        'job': _job,
        'vocal_display': _vocalDisplay,
        'vocal_image': _vocalImage,
        'progress': _progress,
        'created_at': _createdAt,
        'output': _output,
        'input': _input,
      };

  static UserMediasStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
