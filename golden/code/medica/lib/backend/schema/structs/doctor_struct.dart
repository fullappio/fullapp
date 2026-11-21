
class DoctorStruct {
  DoctorStruct({
    String? name,
    String? specialty,
    String? address,
    String? fee,
  }) : _name = name,
        _specialty = specialty,
        _address = address,
        _fee = fee;

  String? _name;
  String get name => _name ?? '';
  set name(String? val) => _name = val;
  bool hasName() => _name != null;

  String? _specialty;
  String get specialty => _specialty ?? '';
  set specialty(String? val) => _specialty = val;
  bool hasSpecialty() => _specialty != null;

  String? _address;
  String get address => _address ?? '';
  set address(String? val) => _address = val;
  bool hasAddress() => _address != null;

  String? _fee;
  String get fee => _fee ?? '';
  set fee(String? val) => _fee = val;
  bool hasFee() => _fee != null;


  static DoctorStruct fromMap(Map<String, dynamic> data) => DoctorStruct(
        name: data['name'],
        specialty: data['specialty'],
        address: data['address'],
        fee: data['fee'],
      );

  Map<String, dynamic> toMap() => {
        'name': _name,
        'specialty': _specialty,
        'address': _address,
        'fee': _fee,
      };

  static DoctorStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
