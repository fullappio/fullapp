import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import 'package:provider/provider.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class PatientIdentity extends StatelessWidget {
  const PatientIdentity({super.key});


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
            color: const Color(0xFFE4F1E9),
            borderRadius: BorderRadius.circular(22.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            Text(AppLocalizations.of(context)!.cd,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
            ),
        ),
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(AppLocalizations.of(context)!.patientName(patientName.toString()),
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 13.0, fontWeight: FontWeight.w600),
            ),
            Text(AppLocalizations.of(context)!.espacePatient,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
            ),
          ].divide(const SizedBox(height: 3.0)),
        ),
        const Icon(Icons.keyboard_arrow_down_rounded, color: Color(0xFF7B8882), size: 18.0),
      ].divide(const SizedBox(width: 10.0)),
    );
  }
}
