import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class SpecialE extends StatefulWidget {
  const SpecialE({super.key});


  @override
  State<SpecialE> createState() => _SpecialEState();
}

class _SpecialEState extends State<SpecialE> {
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
  void initState() { super.initState(); variableServices.addListener(_variableChanged); for (final node in _focus.values) { node.addListener(_variableChanged); } }
  @override
  Widget build(BuildContext context) {
    final spots = context.select<AppState, (List<LatLng>,)>((s) => (s.spots,)).$1;
    final tint = context.select<AppState, Color>((s) => s.tint);

    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Expanded(flex: 1, child:
          FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: spots, markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
        ),
        ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=pk.component', width: 300.0, height: 300.0, fit: BoxFit.cover)),
        FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['9804'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: tint, textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
        Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style: context.appTextStyles.bodyMedium, value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) { final flag = languageFlag(locale, 24.0); return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag != null) ...[flag, const SizedBox(width: 8.0)], Text(languageName(locale))])); }).toList()))),
        FullCalendar(rangeSelection: true, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() { _values['9806'] = range; })),
      ],
    );
  }
}
