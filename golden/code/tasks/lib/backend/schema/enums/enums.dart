import 'package:collection/collection.dart';

enum Status1 {
  active,
  inactive,
}

extension FFEnumExtensions<T extends Enum> on T {
  String serialize() => name;
}

extension FFEnumListExtensions<T extends Enum> on Iterable<T> {
  T? deserialize(String? value) =>
      firstWhereOrNull((e) => e.serialize() == value);
}

T? deserializeEnum<T>(String? value) {
  switch (T) {
    case (Status1):
      return Status1.values.deserialize(value) as T?;
    default:
      return null;
  }
}
