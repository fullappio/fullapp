import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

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
    context.watch<AppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: AppTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: AppTheme.of(context).primary,
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text(AppLocalizations.of(context).getText('txt_e13cac9bfef73a14', fallback: 'Mes rendez-vous', variables: {}), style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
                  Text(AppLocalizations.of(context).getText('txt_bc62a52d12cd0220', fallback: 'À venir', variables: {}),
                    style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: AppTheme.of(context).secondaryBackground,
                    elevation: 1.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                    child:
                      Padding(padding: EdgeInsets.all(12.0), child:
                        Material(color: Colors.transparent, child: ListTile(
                          title: Text(AppLocalizations.of(context).getText('txt_b7aa23be5702d605', fallback: 'Consultation — Lun. 10 nov. • 09:30', variables: {}), style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                          subtitle: Text(AppLocalizations.of(context).getText('txt_f1a8890a1369db17', fallback: 'Confirmé', variables: {}), style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText)),
                          trailing: Icon(Icons.event, color: AppTheme.of(context).primaryText, size: 24.0),
                          tileColor: AppTheme.of(context).secondaryBackground,
                          dense: false,
                          contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                        )),
                      ),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: AppTheme.of(context).secondaryBackground,
                    elevation: 1.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                    child:
                      Padding(padding: EdgeInsets.all(12.0), child:
                        Material(color: Colors.transparent, child: ListTile(
                          title: Text(AppLocalizations.of(context).getText('txt_62fdc5360761f62d', fallback: 'Bilan complet — Jeu. 20 nov. • 14:00', variables: {}), style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                          subtitle: Text(AppLocalizations.of(context).getText('txt_098a5a8b3f7ab919', fallback: 'En attente de confirmation', variables: {}), style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText)),
                          trailing: Icon(Icons.event, color: AppTheme.of(context).primaryText, size: 24.0),
                          tileColor: AppTheme.of(context).secondaryBackground,
                          dense: false,
                          contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                        )),
                      ),
                  ),
                  Text(AppLocalizations.of(context).getText('txt_be9d49f35ddcc911', fallback: 'Passés', variables: {}),
                    style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: AppTheme.of(context).alternate,
                    elevation: 0.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                    child:
                      Padding(padding: EdgeInsets.all(12.0), child:
                        Material(color: Colors.transparent, child: ListTile(
                          title: Text(AppLocalizations.of(context).getText('txt_0eb7f473a02b60af', fallback: 'Consultation — Mar. 14 oct. • 11:00', variables: {}), style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                          subtitle: Text(AppLocalizations.of(context).getText('txt_64141b025d76e08c', fallback: 'Terminé', variables: {}), style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText)),
                          trailing: Icon(Icons.history, color: AppTheme.of(context).primaryText, size: 24.0),
                          tileColor: AppTheme.of(context).secondaryBackground,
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
              child: Text(AppLocalizations.of(context).getText('txt_0312976fe9da5951', fallback: 'Button', variables: {}), style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
          ],
        ),
        ),
      ),
    );
  }
}
