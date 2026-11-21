
class DestinationStruct {
  DestinationStruct({
    String? title,
    int? nights,
    double? price,
    String? photo,
  }) : _title = title,
        _nights = nights,
        _price = price,
        _photo = photo;

  String? _title;
  String get title => _title ?? '';
  set title(String? val) => _title = val;
  bool hasTitle() => _title != null;

  int? _nights;
  int get nights => _nights ?? 0;
  set nights(int? val) => _nights = val;
  bool hasNights() => _nights != null;

  double? _price;
  double get price => _price ?? 0.0;
  set price(double? val) => _price = val;
  bool hasPrice() => _price != null;

  String? _photo;
  String get photo => _photo ?? '';
  set photo(String? val) => _photo = val;
  bool hasPhoto() => _photo != null;


  static DestinationStruct fromMap(Map<String, dynamic> data) => DestinationStruct(
        title: data['title'],
        nights: data['nights'],
        price: data['price'],
        photo: data['photo'],
      );

  Map<String, dynamic> toMap() => {
        'title': _title,
        'nights': _nights,
        'price': _price,
        'photo': _photo,
      };

  static DestinationStruct fromSerializableMap(Map<String, dynamic> data) => fromMap(data);

  Map<String, dynamic> toSerializableMap() => toMap();

  dynamic operator [](String key) => toMap()[key];
}
