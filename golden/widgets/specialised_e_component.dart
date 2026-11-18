import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class SpecialEWidget extends StatefulWidget {
  const SpecialEWidget({super.key});


  @override
  State<SpecialEWidget> createState() => _SpecialEWidgetState();
}

class _SpecialEWidgetState extends State<SpecialEWidget> {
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
  void initState() { super.initState(); ffVariableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Expanded(flex: 1, child:
          FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: FFAppState().spots, markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
        ),
        ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=pk.component', width: 300.0, height: 300.0, fit: BoxFit.cover)),
        FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['9804'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: FlutterFlowTheme.of(context).info, size: 16.0), buttonOptions: FFButtonOptions(width: 200.0, height: 40.0, color: FFAppState().tint, textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
        Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: FlutterFlowTheme.of(context).bodyMedium, value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) { final region = (locale.countryCode ?? '').toUpperCase(); final flag = region.length == 2 ? String.fromCharCodes(region.codeUnits.map((c) => c + 127397)) : ''; return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag.isNotEmpty) ...[Text(flag, style: const TextStyle(fontSize: 24.0)), const SizedBox(width: 8.0)], Text(locale.toString())])); }).toList()))),
        FFCalendar(rangeSelection: true, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['9806'] = range; })),
      ],
    );
  }
}
