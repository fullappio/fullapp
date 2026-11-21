
class AppointmentStruct {
  AppointmentStruct({
    String? doctor,
    String? date,
    String? time,
    String? mode,
  }) : _doctor = doctor,
        _date = date,
        _time = time,
        _mode = mode;

  String? _doctor;
  String get doctor => _doctor ?? '';
  set doctor(String? val) => _doctor = val;
  bool hasDoctor() => _doctor != null;

  String? _date;
  String get date => _date ?? '';
  set date(String? val) => _date = val;
  bool hasDate() => _date != null;

  String? _time;
  String get time => _time ?? '';
  set time(String? val) => _time = val;
  bool hasTime() => _time != null;

  String? _mode;
  String get mode => _mode ?? '';
  set mode(String? val) => _mode = val;
  bool hasMode() => _mode != null;


  static AppointmentStruct fromMap(Map<String, dynamic> data) => AppointmentStruct(
        doctor: data['doctor'],
        date: data['date'],
        time: data['time'],
        mode: data['mode'],
      );

  Map<String, dynamic> toMap() => {
        'doctor': _doctor,
        'date': _date,
        'time': _time,
        'mode': _mode,
      };

  static AppointmentStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
