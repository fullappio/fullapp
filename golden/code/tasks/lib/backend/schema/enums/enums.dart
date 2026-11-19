import 'package:collection/collection.dart';

enum Status1 {
  active,
  inactive,
}

extension EnumExtensions<T extends Enum> on T {
  String serialize() => name;
}

extension EnumListExtensions<T extends Enum> on Iterable<T> {
  T? deserialize(String? value) =>
      firstWhereOrNull((e) => e.serialize() == value);
}

T? deserializeEnum<T>(String? value) {
  if (T == Status1) {
    return Status1.values.deserialize(value) as T?;
  }
  return null;
}
