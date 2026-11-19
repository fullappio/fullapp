import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import 'package:provider/provider.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class PatientIdentity extends StatefulWidget {
  const PatientIdentity({super.key});


  @override
  State<PatientIdentity> createState() => _PatientIdentityState();
}

class _PatientIdentityState extends State<PatientIdentity> {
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
    final patientName = context.select<AppState, String>((s) => s.patientName);

    return
    Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 38.0,
          height: 38.0,
          decoration: BoxDecoration(
            color: Color(0xFFE4F1E9),
            borderRadius: BorderRadius.circular(22.0),
          ),
          alignment: AlignmentDirectional(0.0, 0.0),
          child:
            Text(AppLocalizations.of(context)!.cd,
              style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
            ),
        ),
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(AppLocalizations.of(context)!.patientName(patientName.toString()),
              style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 13.0, fontWeight: FontWeight.w600),
            ),
            Text(AppLocalizations.of(context)!.espacePatient,
              style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
            ),
          ].divide(SizedBox(height: 3.0)),
        ),
        Icon(Icons.keyboard_arrow_down_rounded, color: Color(0xFF7B8882), size: 18.0),
      ].divide(SizedBox(width: 10.0)),
    );
  }
}
