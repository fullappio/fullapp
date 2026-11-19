import 'package:collection/collection.dart';

enum TaskStatus {
  todo,
  doing,
  done,
}

extension EnumExtensions<T extends Enum> on T {
  String serialize() => name;
}

extension EnumListExtensions<T extends Enum> on Iterable<T> {
  T? deserialize(String? value) =>
      firstWhereOrNull((e) => e.serialize() == value);
}

T? deserializeEnum<T>(String? value) {
  switch (T) {
    case (TaskStatus):
      return TaskStatus.values.deserialize(value) as T?;
    default:
      return null;
  }
}
