
dynamic listItem(dynamic value, int index) {
  if (value is! List || value.isEmpty) return null;
  final position = index == -1 ? value.length - 1 : index;
  return position >= 0 && position < value.length ? value[position] : null;
}
dynamic jsonField(dynamic value, String path) {
  final parts = path.replaceFirst(RegExp(r'^\$\.?'), '').replaceAll('[', '.').replaceAll(']', '').split('.').where((part) => part.isNotEmpty);
  for (final part in parts) {
    if (value is Map) { value = value[part]; }
    else if (value is List) { value = listItem(value, int.tryParse(part) ?? -2); }
    else { return null; }
  }
  return value;
}
