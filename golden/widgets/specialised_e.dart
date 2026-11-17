import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_e_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePageWidget extends StatefulWidget {
  const HomePageWidget({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePageWidget> createState() => _HomePageWidgetState();
}

class _HomePageWidgetState extends State<HomePageWidget> {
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
    ffVariableServices.removeListener(_ffVariableChanged);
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
    ffVariableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    context.watch<FFAppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: FlutterFlowTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: FlutterFlowTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [LatLng(13.1, -59.6)], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [LatLng(13.1, -59.6)], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [LatLng(13.1, -59.6), LatLng(-12.5, 130.0)], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [FFAppState().spot], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: FFAppState().spots, markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [FFAppState().place].map((e) => ffLatLngOf(e is Map ? e['location'] : e.location)).whereType<LatLng>().toList(), markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: (FFAppState().places as List).map((e) => ffLatLngOf(e is Map ? e['location'] : e.location)).whereType<LatLng>().toList(), markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 48.8566, lng: 2.3522, zoom: 11.5, mapType: MapType.hybrid, style: 'Night', width: double.infinity, height: 250.0, interactive: false, zooming: false, zoomButtons: false, gesturePreference: true, myLocation: true, compass: true, toolbar: true, traffic: true, markers: <LatLng>[], markerHue: BitmapDescriptor.hueAzure, centerOnMarkerTap: false, onCameraIdle: () => safeSetState(() {})),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.satellite, style: 'Silver', width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.terrain, style: 'It\'s mine', width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueRed, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueOrange, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueYellow, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueGreen, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueCyan, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueBlue, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueMagenta, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueRose, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 0.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: 320.0, height: 200.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 0.40, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: null, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(lat: (FFAppState().value).toDouble(), lng: (FFAppState().value).toDouble(), zoom: (FFAppState().value).toDouble(), mapType: MapType.normal, style: null, width: (FFAppState().value).toDouble(), height: (FFAppState().count).toDouble(), interactive: true, zooming: FFAppState().flag, zoomButtons: FFAppState().flag, gesturePreference: FFAppState().flag, myLocation: FFAppState().flag, compass: FFAppState().flag, toolbar: FFAppState().flag, traffic: FFAppState().flag, markers: [FFAppState().name].map((e) => ffLatLngOf(e)).whereType<LatLng>().toList(), markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: FFAppState().flag),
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
            ClipRRect(borderRadius: BorderRadius.circular((FFAppState().value).toDouble()), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/url-${Uri.encodeComponent((FFAppState().name).toString().trim())}(${FFAppState().value},${FFAppState().value})/${FFAppState().value},${FFAppState().value},${FFAppState().count},${FFAppState().value},${FFAppState().value}/${((FFAppState().value).toDouble()).clamp(1, 1280).toInt()}x${((FFAppState().value).toDouble()).clamp(1, 1280).toInt()}@2x?access_token=${FFAppState().name}', width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), fit: BoxFit.cover)),
            FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9261'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: FlutterFlowTheme.of(context).info, size: 16.0), buttonOptions: FFButtonOptions(width: 200.0, height: 40.0, color: FlutterFlowTheme.of(context).primary, textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9262'] = place); }, defaultText: 'It\'s here', icon: Icon(Icons.map, color: FlutterFlowTheme.of(context).secondary, size: 20.0), buttonOptions: FFButtonOptions(width: 250.0, height: 48.0, color: Color(0xFF123456), textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).info), elevation: 2.0, borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(12.0), iconPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 8.0, 0.0))),
            FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9263'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: FlutterFlowTheme.of(context).info, size: 16.0), buttonOptions: FFButtonOptions(width: 200.0, height: 40.0, color: FlutterFlowTheme.of(context).primary, textStyle: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0), maxLines: 2, textAlign: TextAlign.center, textOverflow: TextOverflow.ellipsis)),
            FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9264'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: FlutterFlowTheme.of(context).info, size: 16.0), buttonOptions: FFButtonOptions(width: 200.0, height: 40.0, color: FlutterFlowTheme.of(context).primary, textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9265'] = place); }, defaultText: 'Select Location', icon: null, buttonOptions: FFButtonOptions(width: 200.0, height: 40.0, color: FlutterFlowTheme.of(context).primary, textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9266'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: FlutterFlowTheme.of(context).info, size: 16.0), buttonOptions: FFButtonOptions(width: 200.0, height: 40.0, color: FlutterFlowTheme.of(context).primary, textStyle: FlutterFlowTheme.of(context).titleSmall.override(fontWeight: FontWeight.w600), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9267'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: FlutterFlowTheme.of(context).info, size: 16.0), buttonOptions: FFButtonOptions(width: double.infinity, height: MediaQuery.sizeOf(context).height * 0.30, color: FlutterFlowTheme.of(context).primary, textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9268'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: FlutterFlowTheme.of(context).info, size: 16.0), buttonOptions: FFButtonOptions(width: 200.0, height: 40.0, color: Colors.transparent, textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Colors.transparent, width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9269'] = place); }, defaultText: FFAppState().name, icon: Icon(Icons.place, color: FFAppState().tint, size: (FFAppState().value).toDouble()), buttonOptions: FFButtonOptions(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), color: FFAppState().tint, textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()), elevation: (FFAppState().value).toDouble(), borderSide: BorderSide(color: FFAppState().tint, width: (FFAppState().value).toDouble()), borderRadius: BorderRadius.circular((FFAppState().value).toDouble()), iconPadding: EdgeInsets.all(0.0), maxLines: FFAppState().count)),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: FlutterFlowTheme.of(context).bodyMedium, value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(locale.toString()))).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: Color(0xFF123456), borderRadius: BorderRadius.circular(12.0), border: Border.all(color: FlutterFlowTheme.of(context).primary)), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, dropdownColor: FlutterFlowTheme.of(context).secondaryBackground, iconEnabledColor: FlutterFlowTheme.of(context).tertiary, style: FlutterFlowTheme.of(context).bodyMedium, value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) { final region = (locale.countryCode ?? '').toUpperCase(); final flag = region.length == 2 ? String.fromCharCodes(region.codeUnits.map((c) => c + 127397)) : ''; return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag.isNotEmpty) ...[Text(flag, style: const TextStyle(fontSize: 28.0)), const SizedBox(width: 6.0)], Text(locale.toString())])); }).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: FlutterFlowTheme.of(context).bodyMedium, value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) { final region = (locale.countryCode ?? '').toUpperCase(); final flag = region.length == 2 ? String.fromCharCodes(region.codeUnits.map((c) => c + 127397)) : ''; return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag.isNotEmpty) ...[Text(flag, style: const TextStyle(fontSize: 24.0)), const SizedBox(width: 8.0)], Text(locale.toString())])); }).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(locale.toString(), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis))).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: FlutterFlowTheme.of(context).bodyMedium.override(fontWeight: FontWeight.w600), value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(locale.toString()))).toList()))),
            Container(width: 240.0, height: double.infinity, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: FlutterFlowTheme.of(context).bodyMedium, value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(locale.toString()))).toList()))),
            Container(width: MediaQuery.sizeOf(context).width * 0.60, height: MediaQuery.sizeOf(context).height * 0.10, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: FlutterFlowTheme.of(context).bodyMedium, value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(locale.toString()))).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: null, borderRadius: BorderRadius.circular(0.0), border: Border.all(color: Colors.transparent)), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: FlutterFlowTheme.of(context).bodyMedium, value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) { final region = (locale.countryCode ?? '').toUpperCase(); final flag = region.length == 2 ? String.fromCharCodes(region.codeUnits.map((c) => c + 127397)) : ''; return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag.isNotEmpty) ...[Text(flag, style: const TextStyle(fontSize: 0.0)), const SizedBox(width: 8.0)], Text(locale.toString())])); }).toList()))),
            Container(width: (FFAppState().value).toDouble(), height: (FFAppState().count).toDouble(), padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: FFAppState().tint, borderRadius: BorderRadius.circular((FFAppState().value).toDouble()), border: Border.all(color: FFAppState().tint)), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, dropdownColor: FFAppState().tint, iconEnabledColor: FFAppState().tint, style: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()), value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) { final region = (locale.countryCode ?? '').toUpperCase(); final flag = region.length == 2 ? String.fromCharCodes(region.codeUnits.map((c) => c + 127397)) : ''; return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (!(FFAppState().flag) && flag.isNotEmpty) ...[Text(flag, style: TextStyle(fontSize: (FFAppState().value).toDouble())), SizedBox(width: (FFAppState().value).toDouble())], Text(locale.toString())])); }).toList()))),
            FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['9301'] = range; })),
            FFCalendar(rangeSelection: true, weekView: true, startOnMonday: true, rowHeight: 48.0, showHeader: false, monthsShown: 2, cellRadius: 4.5, showOutsideDays: false, fixedWeeks: true, showNavigation: false, showWeekNumbers: true, bookedDates: [DateTime.parse('2026-11-20'), DateTime.parse('2026-11-21'), DateTime.tryParse('it\'s')].whereType<DateTime>().toList(), titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: Color(0xFF123456), iconColor: FlutterFlowTheme.of(context).tertiary, initialDate: DateTime.tryParse('2026-11-13'), classic: true, onChange: (range) => safeSetState(() { _ffValues['9302'] = range; })),
            FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).headlineSmall, dayOfWeekStyle: FlutterFlowTheme.of(context).labelSmall, dateStyle: FlutterFlowTheme.of(context).bodyLarge, selectedDateStyle: FlutterFlowTheme.of(context).titleLarge.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodySmall, bookedDateStyle: FlutterFlowTheme.of(context).labelLarge, inactiveDateStyle: FlutterFlowTheme.of(context).bodySmall, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['9303'] = range; })),
            FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 0.0, showHeader: true, monthsShown: 1, cellRadius: 0.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, onChange: (range) => safeSetState(() { _ffValues['9304'] = range; })),
            FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 3, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['9305'] = range; })),
            FFCalendar(rangeSelection: false, weekView: FFAppState().flag, startOnMonday: FFAppState().flag, rowHeight: (FFAppState().value).toDouble(), showHeader: true, monthsShown: (FFAppState().count).toInt(), cellRadius: (FFAppState().value).toDouble(), showOutsideDays: FFAppState().flag, fixedWeeks: FFAppState().flag, showNavigation: FFAppState().flag, showWeekNumbers: FFAppState().flag, bookedDates: (FFAppState().name).toString().split(RegExp(r'[,\n]')).map((d) => DateTime.tryParse(d.trim())).whereType<DateTime>().toList(), titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FFAppState().tint, iconColor: FFAppState().tint, initialDate: DateTime.tryParse((FFAppState().name).toString()), onChange: (range) => safeSetState(() { _ffValues['9306'] = range; })),
            FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) async {
safeSetState(() { _ffValues['9307'] = range; });
context.pushNamed(HomePageWidget.routeName);
}),
          ],
        ),
        ),
      ),
    );
  }
}
