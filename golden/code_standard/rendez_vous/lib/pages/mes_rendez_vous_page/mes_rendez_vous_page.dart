import '/core/app_theme.dart';
import '/core/util.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

class MesRendezVousPage extends StatefulWidget {
  const MesRendezVousPage({super.key});


  static String routeName = 'MesRendezVousPage';
  static String routePath = '/mesRendezVous';

  @override
  State<MesRendezVousPage> createState() => _MesRendezVousPageState();
}

class _MesRendezVousPageState extends State<MesRendezVousPage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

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
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text(AppLocalizations.of(context)!.mesRendezVous, style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            Padding(padding: EdgeInsets.all(16.0), child:
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  Text(AppLocalizations.of(context)!.aVenir,
                    style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 1.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                    child:
                      Padding(padding: EdgeInsets.all(12.0), child:
                        Material(color: Colors.transparent, child: ListTile(
                          title: Text(AppLocalizations.of(context)!.consultationLun10Nov, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                          subtitle: Text(AppLocalizations.of(context)!.confirme, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                          trailing: Icon(Icons.event, color: context.appColors.primaryText, size: 24.0),
                          tileColor: context.appColors.secondaryBackground,
                          dense: false,
                          contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                        )),
                      ),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 1.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                    child:
                      Padding(padding: EdgeInsets.all(12.0), child:
                        Material(color: Colors.transparent, child: ListTile(
                          title: Text(AppLocalizations.of(context)!.bilanCompletJeu20, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                          subtitle: Text(AppLocalizations.of(context)!.enAttenteDeConfirmation, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                          trailing: Icon(Icons.event, color: context.appColors.primaryText, size: 24.0),
                          tileColor: context.appColors.secondaryBackground,
                          dense: false,
                          contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                        )),
                      ),
                  ),
                  Text(AppLocalizations.of(context)!.passes,
                    style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.alternate,
                    elevation: 0.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                    child:
                      Padding(padding: EdgeInsets.all(12.0), child:
                        Material(color: Colors.transparent, child: ListTile(
                          title: Text(AppLocalizations.of(context)!.consultationMar14Oct, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                          subtitle: Text(AppLocalizations.of(context)!.termine, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                          trailing: Icon(Icons.history, color: context.appColors.primaryText, size: 24.0),
                          tileColor: context.appColors.secondaryBackground,
                          dense: false,
                          contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                        )),
                      ),
                  ),
                ].divide(SizedBox(height: 12.0)),
              ),
            ),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: Color(0xFF574DCF),
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text(AppLocalizations.of(context)!.button, style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
          ],
        ),
        ),
      ),
    );
  }
}
