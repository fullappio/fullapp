
DateTime? parseDate(String? dateString) {
  /// MODIFY CODE ONLY BELOW THIS LINE


  if (dateString == null || dateString.isEmpty) return null;
  return DateTime.tryParse(dateString);

  /// MODIFY CODE ONLY ABOVE THIS LINE
}
