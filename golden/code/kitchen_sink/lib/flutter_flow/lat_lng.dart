/// A point on the map: latitude and longitude in degrees.
class LatLng {
  const LatLng(this.latitude, this.longitude);

  final double latitude;
  final double longitude;

  @override
  bool operator ==(Object other) => other is LatLng && other.latitude == latitude && other.longitude == longitude;

  @override
  int get hashCode => Object.hash(latitude, longitude);

  @override
  String toString() => 'LatLng(lat: $latitude, lng: $longitude)';
}

/// A LatLng from a LatLng, "lat, lng" text, a map with lat / lng, or an object with latitude / longitude (a Firestore
/// GeoPoint: a document's LatLng field); null otherwise.
LatLng? ffLatLngOf(dynamic value) {
  if (value == null) return null;
  if (value is LatLng) return value;
  if (value is String) {
    final parts = value.split(',').map((s) => double.tryParse(s.trim())).toList();
    if (parts.length == 2 && parts[0] != null && parts[1] != null) return LatLng(parts[0]!, parts[1]!);
    return null;
  }
  if (value is Map) {
    final lat = value['lat'] ?? value['latitude'];
    final lng = value['lng'] ?? value['longitude'];
    if (lat is num && lng is num) return LatLng(lat.toDouble(), lng.toDouble());
    return null;
  }
  if (value is num || value is bool || value is Iterable) return null;
  try {
    final lat = value.latitude;
    final lng = value.longitude;
    if (lat is num && lng is num) return LatLng(lat.toDouble(), lng.toDouble());
  } on NoSuchMethodError {
    // Not a point.
  }
  return null;
}
