import '/core/app_theme.dart';
import '/core/util.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import '/core/widgets/full_button.dart';

class PatientHelp extends StatelessWidget {
  const PatientHelp({super.key});


  @override
  Widget build(BuildContext context) {
    return
    Container(
      decoration: BoxDecoration(
        color: const Color(0xFFF0F5EF),
        borderRadius: BorderRadius.circular(13.0),
      ),
      padding: const EdgeInsets.all(16.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        const _AVosCotesColumn(),
    );
  }
}

class _AVosCotesColumn extends StatelessWidget {
  const _AVosCotesColumn();

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Container(
          width: 36.0,
          height: 36.0,
          decoration: BoxDecoration(
            color: const Color(0xFFFFFFFF),
            borderRadius: BorderRadius.circular(12.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            const Icon(Icons.support_agent_rounded, color: Color(0xFF245C49), size: 22.0),
        ),
        Text(AppLocalizations.of(context)!.aVosCotesA,
          style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 15.0, fontWeight: FontWeight.w600),
        ),
        Text(AppLocalizations.of(context)!.uneQuestionSurVotre,
          style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
        ),
        SizedBox(width: double.infinity, height: 44.0, child: FullButton(
          onPressed: () async {
            await showDialog(
              context: context,
              builder: (alertDialogContext) => AlertDialog(
                title: Text(AppLocalizations.of(context)!.nousSommesLaPour),
                content: Text(AppLocalizations.of(context)!.cetteApplicationDeDemonstration),
                actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('Ok'))],
              ),
            );
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          icon: const Icon(Icons.arrow_outward_rounded, size: 24.0),
          loadingColor: const Color(0xFF245C49),
          child: Text(AppLocalizations.of(context)!.nousContacter, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ].divide(const SizedBox(height: 12.0)),
    );
  }
}
