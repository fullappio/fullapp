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

  final Map<String, dynamic> _values = {};
  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    final spot = context.select<AppState, LatLng>((s) => s.spot);
    final spots = context.select<AppState, (List<LatLng>,)>((s) => (s.spots,)).$1;
    final appPlace = context.select<AppState, (dynamic,)>((s) => (s.place,)).$1;
    final places = context.select<AppState, (List<dynamic>,)>((s) => (s.places,)).$1;
    final appValue = context.select<AppState, double>((s) => s.value);
    final count = context.select<AppState, int>((s) => s.count);
    final appFlag = context.select<AppState, bool>((s) => s.flag);
    final name = context.select<AppState, String>((s) => s.name);
    final tint = context.select<AppState, Color>((s) => s.tint);

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: context.appColors.primaryBackground,
        appBar: AppBar(
          backgroundColor: context.appColors.primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [spot], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: spots, markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: [appPlace].map((e) => latLngOf(e is Map ? e['location'] : e.location)).whereType<LatLng>().toList(), markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            Expanded(flex: 1, child:
              FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: (places as List).map((e) => latLngOf(e is Map ? e['location'] : e.location)).whereType<LatLng>().toList(), markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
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
              FullGoogleMap(lat: (appValue).toDouble(), lng: (appValue).toDouble(), zoom: (appValue).toDouble(), mapType: MapType.normal, style: null, width: (appValue).toDouble(), height: (count).toDouble(), interactive: true, zooming: appFlag, zoomButtons: appFlag, gesturePreference: appFlag, myLocation: appFlag, compass: appFlag, toolbar: appFlag, traffic: appFlag, markers: [name].map((e) => latLngOf(e)).whereType<LatLng>().toList(), markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: appFlag),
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
            ClipRRect(borderRadius: BorderRadius.circular((appValue).toDouble()), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/url-${Uri.encodeComponent((name).toString().trim())}($appValue,$appValue)/$appValue,$appValue,$count,$appValue,$appValue/${((appValue).toDouble()).clamp(1, 1280).toInt()}x${((appValue).toDouble()).clamp(1, 1280).toInt()}@2x?access_token=$name', width: (appValue).toDouble(), height: (appValue).toDouble(), fit: BoxFit.cover)),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9261'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9262'] = place); }, defaultText: 'It\'s here', icon: Icon(Icons.map, color: context.appColors.secondary, size: 20.0), buttonOptions: FullButtonOptions(width: 250.0, height: 48.0, color: Color(0xFF123456), textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation: 2.0, borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(12.0), iconPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 8.0, 0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9263'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, textStyle: context.appTextStyles.titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0), maxLines: 2, textAlign: TextAlign.center, textOverflow: TextOverflow.ellipsis)),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9264'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9265'] = place); }, defaultText: 'Select Location', icon: null, buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9266'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, textStyle: context.appTextStyles.titleSmall.override(fontWeight: FontWeight.w600), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9267'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: double.infinity, height: MediaQuery.sizeOf(context).height * 0.30, color: context.appColors.primary, textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9268'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: Colors.transparent, textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation: 0.0, borderSide: BorderSide(color: Colors.transparent, width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
            FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9269'] = place); }, defaultText: name, icon: Icon(Icons.place, color: tint, size: (appValue).toDouble()), buttonOptions: FullButtonOptions(width: (appValue).toDouble(), height: (appValue).toDouble(), color: tint, textStyle: context.appTextStyles.titleSmall.override(color: tint, fontSize: (appValue).toDouble(), letterSpacing: (appValue).toDouble(), lineHeight: (appValue).toDouble()), elevation: (appValue).toDouble(), borderSide: BorderSide(color: tint, width: (appValue).toDouble()), borderRadius: BorderRadius.circular((appValue).toDouble()), iconPadding: EdgeInsets.all(0.0), maxLines: count)),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style: context.appTextStyles.bodyMedium, value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: Color(0xFF123456), borderRadius: BorderRadius.circular(12.0), border: Border.all(color: context.appColors.primary)), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, dropdownColor: context.appColors.secondaryBackground, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.tertiary), style: context.appTextStyles.bodyMedium, value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) { final flag = languageFlag(locale, 28.0); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag != null) ...[flag, const SizedBox(width: 6.0)], Text(languageName(locale))])); }).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style: context.appTextStyles.bodyMedium, value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) { final flag = languageFlag(locale, 24.0); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag != null) ...[flag, const SizedBox(width: 8.0)], Text(languageName(locale))])); }).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style: context.appTextStyles.titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis))).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style: context.appTextStyles.bodyMedium.override(fontWeight: FontWeight.w600), value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
            Container(width: 240.0, height: double.infinity, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style: context.appTextStyles.bodyMedium, value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
            Container(width: MediaQuery.sizeOf(context).width * 0.60, height: MediaQuery.sizeOf(context).height * 0.10, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style: context.appTextStyles.bodyMedium, value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
            Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: null, borderRadius: BorderRadius.circular(0.0), border: Border.all(color: Colors.transparent)), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style: context.appTextStyles.bodyMedium, value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) { final flag = languageFlag(locale, 0.0); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag != null) ...[flag, const SizedBox(width: 8.0)], Text(languageName(locale))])); }).toList()))),
            Container(width: (appValue).toDouble(), height: (count).toDouble(), padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: tint, borderRadius: BorderRadius.circular((appValue).toDouble()), border: Border.all(color: tint)), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, dropdownColor: tint, icon: Icon(Icons.keyboard_arrow_down_rounded, color: tint), style: context.appTextStyles.bodyMedium.override(color: tint, fontSize: (appValue).toDouble(), letterSpacing: (appValue).toDouble(), lineHeight: (appValue).toDouble()), value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) { final flag = languageFlag(locale, (appValue).toDouble()); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (!(appFlag) && flag != null) ...[flag, SizedBox(width: (appValue).toDouble())], Text(languageName(locale))])); }).toList()))),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() { _values['9301'] = range; })),
            FullCalendar(rangeSelection: true, weekView: true, startOnMonday: true, rowHeight: 48.0, showHeader: false, monthsShown: 2, cellRadius: 4.5, showOutsideDays: false, fixedWeeks: true, showNavigation: false, showWeekNumbers: true, bookedDates: [DateTime.parse('2026-11-20'), DateTime.parse('2026-11-21'), DateTime.tryParse('it\'s')].whereType<DateTime>().toList(), titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: Color(0xFF123456), iconColor: context.appColors.tertiary, initialDate: DateTime.tryParse('2026-11-13'), classic: true, onChange: (range) => safeSetState(() { _values['9302'] = range; })),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: context.appTextStyles.headlineSmall, dayOfWeekStyle: context.appTextStyles.labelSmall, dateStyle: context.appTextStyles.bodyLarge, selectedDateStyle: context.appTextStyles.titleLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodySmall, bookedDateStyle: context.appTextStyles.labelLarge, inactiveDateStyle: context.appTextStyles.bodySmall, color: context.appColors.primary, iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() { _values['9303'] = range; })),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 0.0, showHeader: true, monthsShown: 1, cellRadius: 0.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, onChange: (range) => safeSetState(() { _values['9304'] = range; })),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 3, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() { _values['9305'] = range; })),
            FullCalendar(rangeSelection: false, weekView: appFlag, startOnMonday: appFlag, rowHeight: (appValue).toDouble(), showHeader: true, monthsShown: (count).toInt(), cellRadius: (appValue).toDouble(), showOutsideDays: appFlag, fixedWeeks: appFlag, showNavigation: appFlag, showWeekNumbers: appFlag, bookedDates: (name).toString().split(RegExp(r'[,\n]')).map((d) => DateTime.tryParse(d.trim())).whereType<DateTime>().toList(), titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: tint, iconColor: tint, initialDate: DateTime.tryParse((name).toString()), onChange: (range) => safeSetState(() { _values['9306'] = range; })),
            FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, iconColor: context.appColors.secondaryText, onChange: (range) async {
safeSetState(() { _values['9307'] = range; });
// Navigate To: no page selected
}),
          ],
        ),
        ),
      ),
    );
  }
}
