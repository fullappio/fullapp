
class UserVocalsStruct {
  UserVocalsStruct({
    String? id,
    String? clone,
    String? displayName,
    String? image,
    String? refs,
    String? audioUnlock,
    String? audioAudio,
    double? progress,
    bool? job,
    String? createdAt,
  }) : _id = id,
        _clone = clone,
        _displayName = displayName,
        _image = image,
        _refs = refs,
        _audioUnlock = audioUnlock,
        _audioAudio = audioAudio,
        _progress = progress,
        _job = job,
        _createdAt = createdAt;

  String? _id;
  String get id => _id ?? '';
  set id(String? val) => _id = val;
  bool hasId() => _id != null;

  String? _clone;
  String get clone => _clone ?? '';
  set clone(String? val) => _clone = val;
  bool hasClone() => _clone != null;

  String? _displayName;
  String get displayName => _displayName ?? '';
  set displayName(String? val) => _displayName = val;
  bool hasDisplayName() => _displayName != null;

  String? _image;
  String get image => _image ?? '';
  set image(String? val) => _image = val;
  bool hasImage() => _image != null;

  String? _refs;
  String get refs => _refs ?? '';
  set refs(String? val) => _refs = val;
  bool hasRefs() => _refs != null;

  String? _audioUnlock;
  String get audioUnlock => _audioUnlock ?? '';
  set audioUnlock(String? val) => _audioUnlock = val;
  bool hasAudioUnlock() => _audioUnlock != null;

  String? _audioAudio;
  String get audioAudio => _audioAudio ?? '';
  set audioAudio(String? val) => _audioAudio = val;
  bool hasAudioAudio() => _audioAudio != null;

  double? _progress;
  double get progress => _progress ?? 0.0;
  set progress(double? val) => _progress = val;
  bool hasProgress() => _progress != null;

  bool? _job;
  bool get job => _job ?? false;
  set job(bool? val) => _job = val;
  bool hasJob() => _job != null;

  String? _createdAt;
  String get createdAt => _createdAt ?? '';
  set createdAt(String? val) => _createdAt = val;
  bool hasCreatedAt() => _createdAt != null;


  static UserVocalsStruct fromMap(Map<String, dynamic> data) => UserVocalsStruct(
        id: data['id'],
        clone: data['clone'],
        displayName: data['display_name'],
        image: data['image'],
        refs: data['refs'],
        audioUnlock: data['audio_unlock'],
        audioAudio: data['audio_audio'],
        progress: data['progress'],
        job: data['job'],
        createdAt: data['created_at'],
      );

  Map<String, dynamic> toMap() => {
        'id': _id,
        'clone': _clone,
        'display_name': _displayName,
        'image': _image,
        'refs': _refs,
        'audio_unlock': _audioUnlock,
        'audio_audio': _audioAudio,
        'progress': _progress,
        'job': _job,
        'created_at': _createdAt,
      };

  static UserVocalsStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
