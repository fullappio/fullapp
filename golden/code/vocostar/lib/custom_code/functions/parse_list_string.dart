
String parseListString(List<String>? items) {
  /// MODIFY CODE ONLY BELOW THIS LINE


  if (items == null || items.isEmpty) return '';
  return items.map((e) => e.trim()).where((e) => e.isNotEmpty).join(',');

  /// MODIFY CODE ONLY ABOVE THIS LINE
}
