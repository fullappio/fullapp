import '/core/app_theme.dart';
import '/core/util.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class MedicaBrand extends StatelessWidget {
  const MedicaBrand({super.key});


  @override
  Widget build(BuildContext context) {
    return
    Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 36.0,
          height: 36.0,
          decoration: BoxDecoration(
            color: const Color(0xFF245C49),
            borderRadius: BorderRadius.circular(11.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            const Icon(Icons.add_rounded, color: Color(0xFFFFFFFF), size: 25.0),
        ),
        Text(AppLocalizations.of(context)!.medica,
          style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 28.0, fontWeight: FontWeight.w600),
        ),
      ].divide(const SizedBox(width: 10.0)),
    );
  }
}
