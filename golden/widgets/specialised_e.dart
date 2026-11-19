import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_e.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {};
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() {
    super.initState();
    variableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: AppTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: AppTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [LatLng(13.1, -59.6)], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [LatLng(13.1, -59.6)], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [LatLng(13.1, -59.6), LatLng(-12.5, 130.0)], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [AppState().spot], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: AppState().spots, markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [AppState().place].map((e) => latLngOf(e is Map ? e['location'] : e.location)).whereType<LatLng>().toList(), markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: (AppState().places as List).map((e) => latLngOf(e is Map ? e['location'] : e.location)).whereType<LatLng>().toList(), markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 48.8566, lng: 2.3522, zoom: 11.5, mapType: MapType.hybrid, style: 'Night', width: double.infinity, height: 250.0, interactive: false, zooming: false, zoomButtons: false, gesturePreference: true, myLocation: true, compass: true, toolbar: true, traffic: true, markers: <LatLng>[], markerHue: BitmapDescriptor.hueAzure, centerOnMarkerTap: false, onCameraIdle: () => safeSetState(() {})),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.satellite, style: 'Silver', width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.terrain, style: 'It\'s mine', width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueRed, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueOrange, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueYellow, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueGreen, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueCyan, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueBlue, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueMagenta, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueRose, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 0.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: 320.0, height: 200.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 0.40, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: null, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: (AppState().value).toDouble(), lng: (AppState().value).toDouble(), zoom: (AppState().value).toDouble(), mapType: MapType.normal, style: null, width: (AppState().value).toDouble(), height: (AppState().count).toDouble(), interactive: true, zooming: AppState().flag, zoomButtons: AppState().flag, gesturePreference: AppState().flag, myLocation: AppState().flag, compass: AppState().flag, toolbar: AppState().flag, traffic: AppState().flag, markers: [AppState().name].map((e) => latLngOf(e)).whereType<LatLng>().toList(), markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: AppState().flag),
            ),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(12.0), child: CachedNetworkImage(imageUrl: 'https://api.mapbox.com/styles/v1/mapbox/dark-v11/static/pin-s+ff0000(2.3522,48.8566)/2.3522,48.8566,14,45,30/300x300@2x?access_token=pk.test', width: 300.0, height: 300.0, fit: BoxFit.contain)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/streets-v12/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/outdoors-v12/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/satellite-v9/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/url-https%3A%2F%2Fexample.com%2Fpin%20it%27s.png%3Fx%3D1%26y%3D2(-79.891704,9.341465)/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/pin-s+4b39ef(-79.891704,9.341465)/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/1280x1@2x?access_token=', width: 2000.0, height: 0.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/${(MediaQuery.sizeOf(context).width * 0.80).clamp(1, 1280).toInt()}x${(MediaQuery.sizeOf(context).height * 0.30).clamp(1, 1280).toInt()}@2x?access_token=', width: MediaQuery.sizeOf(context).width * 0.80, height: MediaQuery.sizeOf(context).height * 0.30, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/${MediaQuery.sizeOf(context).width.clamp(1, 1280).toInt()}x300@2x?access_token=', width: double.infinity, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,0,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular((AppState().value).toDouble()), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/url-${Uri.encodeComponent((AppState().name).toString().trim())}(${AppState().value},${AppState().value})/${AppState().value},${AppState().value},${AppState().count},${AppState().value},${AppState().value}/${((AppState().value).toDouble()).clamp(1, 1280).toInt()}x${((AppState().value).toDouble()).clamp(1, 1280).toInt()}@2x?access_token=${AppState().name}', width: (AppState().value).toDouble(), height: (AppState().value).toDouble(), fit: BoxFit.cover)),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9261'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: AppTheme.of(context).info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: AppTheme.of(context).primary, textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9262'] = place); }, defaultText: 'It\'s here', icon: Icon(Icons.map, color: AppTheme.of(context).secondary, size: 20.0), buttonOptions: FullButtonOptions(width: 250.0, height: 48.0, color: Color(0xFF123456), textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).info), elevation: 2.0, borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(12.0), iconPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 8.0, 0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9263'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: AppTheme.of(context).info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: AppTheme.of(context).primary, textStyle: AppTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0), maxLines: 2, textAlign: TextAlign.center, textOverflow: TextOverflow.ellipsis)),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9264'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: AppTheme.of(context).info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: AppTheme.of(context).primary, textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9265'] = place); }, defaultText: 'Select Location', icon: null, buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: AppTheme.of(context).primary, textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9266'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: AppTheme.of(context).info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: AppTheme.of(context).primary, textStyle: AppTheme.of(context).titleSmall.override(fontWeight: FontWeight.w600), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9267'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: AppTheme.of(context).info, size: 16.0), buttonOptions: FullButtonOptions(width: double.infinity, height: MediaQuery.sizeOf(context).height * 0.30, color: AppTheme.of(context).primary, textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9268'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: AppTheme.of(context).info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: Colors.transparent, textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Colors.transparent, width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9269'] = place); }, defaultText: AppState().name, icon: Icon(Icons.place, color: AppState().tint, size: (AppState().value).toDouble()), buttonOptions: FullButtonOptions(width: (AppState().value).toDouble(), height: (AppState().value).toDouble(), color: AppState().tint, textStyle: AppTheme.of(context).titleSmall.override(color: AppState().tint, fontSize: (AppState().value).toDouble(), letterSpacing: (AppState().value).toDouble(), lineHeight: (AppState().value).toDouble()), elevation: (AppState().value).toDouble(), borderSide: BorderSide(color: AppState().tint, width: (AppState().value).toDouble()), borderRadius: BorderRadius.circular((AppState().value).toDouble()), iconPadding: EdgeInsets.all(0.0), maxLines: AppState().count)),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: AppTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: AppTheme.of(context).bodyMedium, value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: Color(0xFF123456), borderRadius: BorderRadius.circular(12.0), border: Border.all(color: AppTheme.of(context).primary)), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, dropdownColor: AppTheme.of(context).secondaryBackground, iconEnabledColor: AppTheme.of(context).tertiary, style: AppTheme.of(context).bodyMedium, value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) { final flag = languageFlag(locale, 28.0); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag != null) ...[flag, const SizedBox(width: 6.0)], Text(languageName(locale))])); }).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: AppTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: AppTheme.of(context).bodyMedium, value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) { final flag = languageFlag(locale, 24.0); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag != null) ...[flag, const SizedBox(width: 8.0)], Text(languageName(locale))])); }).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: AppTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: AppTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis))).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: AppTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: AppTheme.of(context).bodyMedium.override(fontWeight: FontWeight.w600), value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
            Container(width: 240.0, height: double.infinity, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: AppTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: AppTheme.of(context).bodyMedium, value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
            Container(width: MediaQuery.sizeOf(context).width * 0.60, height: MediaQuery.sizeOf(context).height * 0.10, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: AppTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: AppTheme.of(context).bodyMedium, value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: null, borderRadius: BorderRadius.circular(0.0), border: Border.all(color: Colors.transparent)), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: AppTheme.of(context).bodyMedium, value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) { final flag = languageFlag(locale, 0.0); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag != null) ...[flag, const SizedBox(width: 8.0)], Text(languageName(locale))])); }).toList()))),
            Container(width: (AppState().value).toDouble(), height: (AppState().count).toDouble(), padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: AppState().tint, borderRadius: BorderRadius.circular((AppState().value).toDouble()), border: Border.all(color: AppState().tint)), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, dropdownColor: AppState().tint, iconEnabledColor: AppState().tint, style: AppTheme.of(context).bodyMedium.override(color: AppState().tint, fontSize: (AppState().value).toDouble(), letterSpacing: (AppState().value).toDouble(), lineHeight: (AppState().value).toDouble()), value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) { final flag = languageFlag(locale, (AppState().value).toDouble()); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (!(AppState().flag) && flag != null) ...[flag, SizedBox(width: (AppState().value).toDouble())], Text(languageName(locale))])); }).toList()))),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, color: AppTheme.of(context).primary, iconColor: AppTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['9301'] = range; })),
            FullCalendar(rangeSelection: true, weekView: true, startOnMonday: true, rowHeight: 48.0, showHeader: false, monthsShown: 2, cellRadius: 4.5, showOutsideDays: false, fixedWeeks: true, showNavigation: false, showWeekNumbers: true, bookedDates: [DateTime.parse('2026-11-20'), DateTime.parse('2026-11-21'), DateTime.tryParse('it\'s')].whereType<DateTime>().toList(), titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, color: Color(0xFF123456), iconColor: AppTheme.of(context).tertiary, initialDate: DateTime.tryParse('2026-11-13'), classic: true, onChange: (range) => safeSetState(() { _ffValues['9302'] = range; })),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: AppTheme.of(context).headlineSmall, dayOfWeekStyle: AppTheme.of(context).labelSmall, dateStyle: AppTheme.of(context).bodyLarge, selectedDateStyle: AppTheme.of(context).titleLarge.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodySmall, bookedDateStyle: AppTheme.of(context).labelLarge, inactiveDateStyle: AppTheme.of(context).bodySmall, color: AppTheme.of(context).primary, iconColor: AppTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['9303'] = range; })),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 0.0, showHeader: true, monthsShown: 1, cellRadius: 0.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, onChange: (range) => safeSetState(() { _ffValues['9304'] = range; })),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 3, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, color: AppTheme.of(context).primary, iconColor: AppTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['9305'] = range; })),
            FullCalendar(rangeSelection: false, weekView: AppState().flag, startOnMonday: AppState().flag, rowHeight: (AppState().value).toDouble(), showHeader: true, monthsShown: (AppState().count).toInt(), cellRadius: (AppState().value).toDouble(), showOutsideDays: AppState().flag, fixedWeeks: AppState().flag, showNavigation: AppState().flag, showWeekNumbers: AppState().flag, bookedDates: (AppState().name).toString().split(RegExp(r'[,\n]')).map((d) => DateTime.tryParse(d.trim())).whereType<DateTime>().toList(), titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, color: AppState().tint, iconColor: AppState().tint, initialDate: DateTime.tryParse((AppState().name).toString()), onChange: (range) => safeSetState(() { _ffValues['9306'] = range; })),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, color: AppTheme.of(context).primary, iconColor: AppTheme.of(context).secondaryText, onChange: (range) async {
safeSetState(() { _ffValues['9307'] = range; });
// Navigate To: no page selected
}),
          ],
        ),
        ),
      ),
    );
  }
}
