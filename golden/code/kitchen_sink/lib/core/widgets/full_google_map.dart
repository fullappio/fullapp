import 'package:flutter/foundation.dart' show Factory;
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:google_maps_flutter/google_maps_flutter.dart' as gm;
import '/core/lat_lng.dart';
import '/core/widgets.dart';

/// Google Map (right/googlemap): google_maps_flutter with the panel's settings; the map styles
/// are the original's (Silver, Retro, Dark, Night, Aubergine).
/// The controllers of the maps the Google Map action moves, by widget id.
final Map<String, gm.GoogleMapController> googleMapControllers = {};

/// Google Map action: the map's camera moves to the place (the original's animateCamera(CameraUpdate.newLatLng…)).
Future<void> moveGoogleMap(String id, LatLng location, {double? zoom}) async {
  final target = gm.LatLng(location.latitude, location.longitude);
  await googleMapControllers[id]?.animateCamera(zoom == null ? gm.CameraUpdate.newLatLng(target) : gm.CameraUpdate.newLatLngZoom(target, zoom));
}

class FullGoogleMap extends StatefulWidget {
  const FullGoogleMap({super.key, required this.lat, required this.lng, this.zoom = 14.0, this.mapType = gm.MapType.normal, this.style, this.width, this.height, this.interactive = true, this.zooming = true, this.zoomButtons = true, this.gesturePreference = false, this.myLocation = false, this.compass = false, this.toolbar = false, this.traffic = false, this.markers = const <LatLng>[], this.markerHue = gm.BitmapDescriptor.hueViolet, this.markerImage, this.centerOnMarkerTap = true, this.onCameraIdle, this.onMarkerTap, this.mapId});
  /// Set when the Google Map action moves this map: its controller is kept under this id.
  final String? mapId;
  final double lat;
  final double lng;
  final double zoom;
  final gm.MapType mapType;
  final String? style;
  final double? width;
  final double? height;
  final bool interactive;
  final bool zooming;
  final bool zoomButtons;
  final bool gesturePreference;
  final bool myLocation;
  final bool compass;
  final bool toolbar;
  final bool traffic;
  final List<LatLng> markers;
  final double markerHue;
  /// Marker Icon "Asset": the markers' picture (an asset of the app); the hue's default marker until it is loaded.
  final String? markerImage;
  final bool centerOnMarkerTap;
  final VoidCallback? onCameraIdle;
  /// On Marker Tap (an import's): the tapped marker's position.
  final Future<void> Function(LatLng)? onMarkerTap;

  @override
  State<FullGoogleMap> createState() => _FullGoogleMapState();
}

class _FullGoogleMapState extends State<FullGoogleMap> {
  gm.GoogleMapController? _controller;
  gm.BitmapDescriptor? _markerImage;

  @override
  void initState() {
    super.initState();
    _loadMarkerImage();
  }

  @override
  void didUpdateWidget(FullGoogleMap oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.markerImage != widget.markerImage) _loadMarkerImage();
  }

  void _loadMarkerImage() {
    final image = widget.markerImage;
    _markerImage = null;
    if (image == null) return;
    gm.BitmapDescriptor.asset(const ImageConfiguration(size: Size.square(48)), image).then((icon) {
      if (mounted && widget.markerImage == image) setState(() => _markerImage = icon);
    });
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: gm.GoogleMap(
          onMapCreated: (controller) { _controller = controller; if (widget.mapId != null) googleMapControllers[widget.mapId!] = controller; },
          initialCameraPosition: gm.CameraPosition(target: gm.LatLng(widget.lat, widget.lng), zoom: widget.zoom),
          mapType: widget.mapType,
          style: widget.style == null ? null : kFFMapStyles[widget.style],
          markers: {
            for (var i = 0; i < widget.markers.length; i++)
              gm.Marker(
                markerId: gm.MarkerId('marker_$i'),
                position: gm.LatLng(widget.markers[i].latitude, widget.markers[i].longitude),
                icon: _markerImage ?? gm.BitmapDescriptor.defaultMarkerWithHue(widget.markerHue),
                onTap: () {
                  if (widget.centerOnMarkerTap) _controller?.animateCamera(gm.CameraUpdate.newLatLng(gm.LatLng(widget.markers[i].latitude, widget.markers[i].longitude)));
                  widget.onMarkerTap?.call(widget.markers[i]);
                },
              ),
          },
          scrollGesturesEnabled: widget.interactive,
          rotateGesturesEnabled: widget.interactive,
          tiltGesturesEnabled: widget.interactive,
          zoomGesturesEnabled: widget.interactive && widget.zooming,
          zoomControlsEnabled: widget.zoomButtons,
          myLocationEnabled: widget.myLocation,
          myLocationButtonEnabled: widget.myLocation,
          compassEnabled: widget.compass,
          mapToolbarEnabled: widget.toolbar,
          trafficEnabled: widget.traffic,
          onCameraIdle: widget.onCameraIdle,
          gestureRecognizers: widget.gesturePreference
              ? <Factory<OneSequenceGestureRecognizer>>{Factory<OneSequenceGestureRecognizer>(() => EagerGestureRecognizer())}
              : const <Factory<OneSequenceGestureRecognizer>>{},
        ),
      );
}
