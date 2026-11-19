import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';
import '/core/widgets/full_button.dart';

class PatientHelp extends StatefulWidget {
  const PatientHelp({super.key});


  @override
  State<PatientHelp> createState() => _PatientHelpState();
}

class _PatientHelpState extends State<PatientHelp> {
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
    return
    Container(
      decoration: BoxDecoration(
        color: Color(0xFFF0F5EF),
        borderRadius: BorderRadius.circular(13.0),
      ),
      padding: EdgeInsets.all(16.0),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Container(
              width: 36.0,
              height: 36.0,
              decoration: BoxDecoration(
                color: Color(0xFFFFFFFF),
                borderRadius: BorderRadius.circular(12.0),
              ),
              alignment: AlignmentDirectional(0.0, 0.0),
              child:
                Icon(Icons.support_agent_rounded, color: Color(0xFF245C49), size: 22.0),
            ),
            Text(AppLocalizations.of(context).getText('txt_3a53e9eb1bbce9f1', fallback: 'À vos côtés,\nà chaque étape.', variables: {}),
              style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 15.0, fontWeight: FontWeight.w600),
            ),
            Text(AppLocalizations.of(context).getText('txt_3e8074d74f684fe5', fallback: 'Une question sur votre espace ?', variables: {}),
              style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
            ),
            SizedBox(width: double.infinity, height: 44.0, child: FullButton(
              onPressed: () async {
                await showDialog(
                  context: context,
                  builder: (alertDialogContext) => AlertDialog(
                    title: Text(AppLocalizations.of(context).getText('txt_34bb66981864eaf0', fallback: 'Nous sommes là pour vous', variables: {})),
                    content: Text(AppLocalizations.of(context).getText('txt_93dc6c97ec5183db', fallback: 'Cette application de démonstration ne dispose pas de service client connecté. Pour une urgence médicale en France, appelez le 15 ou le 112.', variables: {})),
                    actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                  ),
                );
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: Color(0xFFFFFFFF),
                foregroundColor: Color(0xFF245C49),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
              ),
              icon: Icon(Icons.arrow_outward_rounded, size: 24.0),
              loadingColor: Color(0xFF245C49),
              child: Text(AppLocalizations.of(context).getText('txt_a640456cfc838679', fallback: 'Nous contacter', variables: {}), style: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49))),
            )),
          ].divide(SizedBox(height: 12.0)),
        ),
    );
  }
}
