import 'dart:async';
import 'dart:convert';
import 'package:flutter/foundation.dart' show TargetPlatform, defaultTargetPlatform, kIsWeb;
import 'package:flutter/material.dart';
import 'package:http/http.dart' as http;
import '/core/lat_lng.dart';

/// A place chosen with a Place Picker: its point, name and address.
class Place {
  const Place({this.latLng = const LatLng(0.0, 0.0), this.name = '', this.address = '', this.city = '', this.state = '', this.country = '', this.zipCode = ''});
  final LatLng latLng;
  final String name;
  final String address;
  final String city;
  final String state;
  final String country;
  final String zipCode;

  @override
  String toString() => name;
}

/// Place Picker (right/placepicker): its button searches Google's Places API (New) with the project's Google Maps
/// API key of the platform; the place chosen is given to onSelect and its name becomes the button's text.
class FullPlacePicker extends StatefulWidget {
  const FullPlacePicker({super.key, required this.iOSGoogleMapsApiKey, required this.androidGoogleMapsApiKey, required this.webGoogleMapsApiKey, required this.onSelect, required this.defaultText, this.icon, required this.buttonOptions});
  final String iOSGoogleMapsApiKey;
  final String androidGoogleMapsApiKey;
  final String webGoogleMapsApiKey;
  final Future Function(Place place) onSelect;
  final String defaultText;
  final Widget? icon;
  final FullButtonOptions buttonOptions;

  @override
  State<FullPlacePicker> createState() => _FullPlacePickerState();
}

class _FullPlacePickerState extends State<FullPlacePicker> {
  String? _selected;

  String get _apiKey {
    if (kIsWeb) return widget.webGoogleMapsApiKey;
    switch (defaultTargetPlatform) {
      case TargetPlatform.iOS:
        return widget.iOSGoogleMapsApiKey;
      case TargetPlatform.android:
        return widget.androidGoogleMapsApiKey;
      default:
        return widget.webGoogleMapsApiKey;
    }
  }

  Future _pick() async {
    final key = _apiKey.trim();
    if (key.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Place Picker: this platform has no Google Maps API key (Settings › Google Maps).')));
      return;
    }
    final place = await showModalBottomSheet<Place>(context: context, isScrollControlled: true, builder: (context) => _PlaceSearch(apiKey: key));
    if (place == null || !mounted) return;
    setState(() => _selected = place.name);
    await widget.onSelect(place);
  }

  @override
  Widget build(BuildContext context) => _PlacePickerButton(onPressed: _pick, text: _selected ?? widget.defaultText, icon: widget.icon, options: widget.buttonOptions);
}

class _PlaceSearch extends StatefulWidget {
  const _PlaceSearch({required this.apiKey});
  final String apiKey;

  @override
  State<_PlaceSearch> createState() => _PlaceSearchState();
}

class _PlaceSearchState extends State<_PlaceSearch> {
  List<Map> _suggestions = const [];
  String? _error;
  Timer? _debounce;
  int _request = 0;

  @override
  void dispose() {
    _debounce?.cancel();
    super.dispose();
  }

  void _search(String input) {
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 300), () => _autocomplete(input.trim()));
  }

  Future<void> _autocomplete(String input) async {
    final request = ++_request;
    if (input.isEmpty) {
      setState(() => _suggestions = const []);
      return;
    }
    try {
      final response = await http.post(Uri.https('places.googleapis.com', '/v1/places:autocomplete'),
          headers: {'Content-Type': 'application/json', 'X-Goog-Api-Key': widget.apiKey}, body: jsonEncode({'input': input}));
      final body = jsonDecode(response.body);
      if (!mounted || request != _request) return;
      if (response.statusCode != 200) {
        setState(() => _error = placesError(body, response.statusCode));
        return;
      }
      final suggestions = (body is Map ? body['suggestions'] as List? ?? const [] : const []).map((s) => s is Map ? s['placePrediction'] : null).whereType<Map>().toList();
      setState(() {
        _suggestions = suggestions;
        _error = null;
      });
    } catch (error) {
      if (mounted && request == _request) setState(() => _error = 'Google Places search failed: $error');
    }
  }

  Future<void> _choose(Map prediction) async {
    try {
      final response = await http.get(Uri.https('places.googleapis.com', '/v1/places/${prediction['placeId']}'),
          headers: {'X-Goog-Api-Key': widget.apiKey, 'X-Goog-FieldMask': 'displayName,formattedAddress,location,addressComponents'});
      final body = jsonDecode(response.body);
      if (!mounted) return;
      if (response.statusCode != 200 || body is! Map) {
        setState(() => _error = placesError(body, response.statusCode));
        return;
      }
      Navigator.of(context).pop(placeOf(body));
    } catch (error) {
      if (mounted) setState(() => _error = 'Google Places details failed: $error');
    }
  }

  @override
  Widget build(BuildContext context) => Padding(
        padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
        child: SizedBox(
          height: MediaQuery.sizeOf(context).height * 0.6,
          child: Column(children: [
            Padding(
              padding: const EdgeInsets.all(16),
              child: TextField(autofocus: true, onChanged: _search, decoration: const InputDecoration(hintText: 'Search places', prefixIcon: Icon(Icons.search))),
            ),
            if (_error != null)
              Padding(padding: const EdgeInsets.symmetric(horizontal: 16), child: Text(_error!, style: TextStyle(color: Theme.of(context).colorScheme.error))),
            Expanded(
              child: ListView(children: [
                for (final p in _suggestions)
                  ListTile(
                    leading: const Icon(Icons.place),
                    title: Text('${(p['structuredFormat'] as Map?)?['mainText']?['text'] ?? (p['text'] as Map?)?['text'] ?? ''}'),
                    subtitle: Text('${(p['structuredFormat'] as Map?)?['secondaryText']?['text'] ?? ''}'),
                    onTap: () => _choose(p),
                  ),
              ]),
            ),
          ]),
        ),
      );
}

/// Google Places' error message, with its HTTP status.
String placesError(dynamic body, int status) {
  final error = body is Map ? body['error'] : null;
  final message = error is Map ? error['message'] : null;
  return 'Google Places returned HTTP $status${message == null ? '' : ': $message'}';
}

/// An Place from a Place of Google's Places API (New).
Place placeOf(Map place) {
  String part(String type) {
    for (final c in place['addressComponents'] as List? ?? const []) {
      if (c is Map && (c['types'] as List? ?? const []).contains(type)) return '${c['longText'] ?? ''}';
    }
    return '';
  }
  final location = place['location'] is Map ? place['location'] as Map : const {};
  final lat = location['latitude'];
  final lng = location['longitude'];
  return Place(
    latLng: LatLng(lat is num ? lat.toDouble() : 0.0, lng is num ? lng.toDouble() : 0.0),
    name: '${(place['displayName'] as Map?)?['text'] ?? ''}',
    address: '${place['formattedAddress'] ?? ''}',
    city: part('locality'),
    state: part('administrative_area_level_1'),
    country: part('country'),
    zipCode: part('postal_code'),
  );
}
class FullButtonOptions {
  const FullButtonOptions({this.width, this.height, this.padding, this.color, this.textStyle, this.elevation, this.borderSide, this.borderRadius, this.iconColor, this.iconPadding, this.iconAlignment, this.disabledColor, this.disabledTextColor, this.hoverColor, this.hoverTextColor, this.hoverBorderSide, this.hoverElevation, this.maxLines, this.textAlign, this.textOverflow});
  final BorderSide? hoverBorderSide;
  final double? hoverElevation;
  final Color? iconColor;
  final EdgeInsetsGeometry? iconPadding;
  final IconAlignment? iconAlignment;
  final Color? disabledColor;
  final Color? disabledTextColor;
  final Color? hoverColor;
  final Color? hoverTextColor;
  final double? width;
  final double? height;
  final EdgeInsetsGeometry? padding;
  final Color? color;
  final TextStyle? textStyle;
  final double? elevation;
  final BorderSide? borderSide;
  final BorderRadius? borderRadius;
  final int? maxLines;
  final TextAlign? textAlign;
  final TextOverflow? textOverflow;
}

class _PlacePickerButton extends StatefulWidget {
  const _PlacePickerButton({required this.text, required this.onPressed, this.icon, required this.options});
  final String text;
  final Future Function()? onPressed;
  final Widget? icon;
  final FullButtonOptions options;
  final bool showLoadingIndicator = true;

  @override
  State<_PlacePickerButton> createState() => _PlacePickerButtonState();
}

class _PlacePickerButtonState extends State<_PlacePickerButton> {
  bool loading = false;

  Future<void> _press() async {
    if (widget.onPressed == null) return;
    if (widget.showLoadingIndicator) setState(() => loading = true);
    try {
      await widget.onPressed!();
    } finally {
      if (mounted && widget.showLoadingIndicator) setState(() => loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final options = widget.options;
    final style = ElevatedButton.styleFrom(
      backgroundColor: options.color,
      foregroundColor: options.textStyle?.color,
      disabledBackgroundColor: options.disabledColor,
      disabledForegroundColor: options.disabledTextColor,
      elevation: options.elevation,
      padding: options.padding,
      shape: RoundedRectangleBorder(borderRadius: options.borderRadius ?? BorderRadius.circular(8), side: options.borderSide ?? BorderSide.none),
    ).copyWith(
      overlayColor: options.hoverColor == null ? null : WidgetStatePropertyAll(options.hoverColor),
      side: options.hoverBorderSide == null ? null : WidgetStateProperty.resolveWith((states) =>
          states.contains(WidgetState.hovered) ? options.hoverBorderSide : options.borderSide),
      elevation: options.hoverElevation == null ? null : WidgetStateProperty.resolveWith((states) =>
          states.contains(WidgetState.hovered) ? options.hoverElevation : options.elevation),
      foregroundColor: options.hoverTextColor == null ? null : WidgetStateProperty.resolveWith((states) =>
          states.contains(WidgetState.hovered) ? options.hoverTextColor : options.textStyle?.color),
    );
    final Widget label = loading
        ? SizedBox(width: 23, height: 23, child: CircularProgressIndicator(strokeWidth: 2, color: options.textStyle?.color))
        : Text(widget.text, style: options.textStyle, maxLines: options.maxLines, textAlign: options.textAlign, overflow: options.textOverflow);
    Widget? icon = widget.icon;
    if (icon != null && options.iconColor != null) icon = IconTheme.merge(data: IconThemeData(color: options.iconColor), child: icon);
    if (icon != null && options.iconPadding != null) icon = Padding(padding: options.iconPadding!, child: icon);
    return SizedBox(
      width: options.width,
      height: options.height,
      child: icon == null || loading
          ? ElevatedButton(onPressed: loading ? null : _press, style: style, child: label)
          : ElevatedButton.icon(onPressed: _press, style: style, icon: icon, label: label, iconAlignment: options.iconAlignment ?? IconAlignment.start),
    );
  }
}
