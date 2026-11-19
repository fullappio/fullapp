import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/components/medica_brand.dart';
import '/components/patient_identity.dart';
import '/components/patient_help.dart';
import '/components/demo_notice.dart';
import '/pages/home_page/home_page.dart';
import '/pages/doctors_page/doctors_page.dart';
import '/pages/appointments_page/appointments_page.dart';
import '/pages/messages_page/messages_page.dart';
import '/pages/profile_page/profile_page.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// Dossier médical
class HealthRecordPage extends StatefulWidget {
  const HealthRecordPage({super.key});


  static String routeName = 'HealthRecordPage';
  static String routePath = '/dossier';

  @override
  State<HealthRecordPage> createState() => _HealthRecordPageState();
}

class _HealthRecordPageState extends State<HealthRecordPage> {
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
        backgroundColor: Color(0xFFF6F8F7),
        body: SafeArea(
          top: true,
          child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
            Container(
              width: 226.0,
              height: double.infinity,
              decoration: BoxDecoration(
                color: Color(0xFFFFFFFF),
                border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
              ),
              padding: EdgeInsets.all(18.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Container(
                      decoration: BoxDecoration(
                        color: Color(0xFFFFFFFF),
                      ),
                      padding: EdgeInsets.all(10.0),
                      alignment: AlignmentDirectional(-1.0, -1.0),
                      child:
                        MedicaBrand(),
                    ),
                    Container(
                      height: 19.0,
                      decoration: BoxDecoration(
                        color: Colors.transparent,
                      ),
                    ),
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(14.0, 0.0, 0.0, 5.0), child:
                      Text(AppLocalizations.of(context).getText('txt_d3452dd9fa08061e', fallback: 'VOTRE ESPACE', variables: {}),
                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0, fontWeight: FontWeight.w600),
                      ),
                    ),
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        InkWell(
                          onTap: () async {
                            context.pushNamed(HomePage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.space_dashboard_outlined, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context).getText('txt_e627415befeda34d', fallback: 'Accueil', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(DoctorsPage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.search_rounded, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context).getText('txt_64c2fc1ad97325d7', fallback: 'Trouver un médecin', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(AppointmentsPage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.calendar_today_outlined, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context).getText('txt_e13cac9bfef73a14', fallback: 'Mes rendez-vous', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(HealthRecordPage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFE4F1E9),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.folder_outlined, color: Color(0xFF245C49), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context).getText('txt_a6ec1011a988841a', fallback: 'Dossier médical', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
                                    ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                        InkWell(
                          onTap: () async {
                            context.pushNamed(MessagesPage.routeName);
                          },
                          child:
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(9.0),
                            ),
                            padding: EdgeInsets.all(13.0),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.chat_bubble_outline_rounded, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context).getText('txt_bdeedc1c60306b35', fallback: 'Messages', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
                                    ),
                                  ),
                                  Container(
                                    decoration: BoxDecoration(
                                      color: Color(0xFFE4F1E9),
                                      borderRadius: BorderRadius.circular(5.0),
                                    ),
                                    padding: EdgeInsets.all(4.0),
                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                    child:
                                      Text(AppLocalizations.of(context).getText('txt_af63ac4c86019afc', fallback: '1', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 10.0, fontWeight: FontWeight.w600),
                                      ),
                                  ),
                                ].divide(SizedBox(width: 12.0)),
                              ),
                          ),
                        ),
                      ].divide(SizedBox(height: 7.0)),
                    ),
                    Spacer(flex: 1),
                    PatientHelp(),
                    Container(
                      height: 6.0,
                      decoration: BoxDecoration(
                        color: Colors.transparent,
                      ),
                    ),
                    InkWell(
                      onTap: () async {
                        context.pushNamed(ProfilePage.routeName);
                      },
                      child:
                      Container(
                        decoration: BoxDecoration(
                          color: Color(0xFFFFFFFF),
                          borderRadius: BorderRadius.circular(16.0),
                        ),
                        padding: EdgeInsets.all(13.0),
                        alignment: AlignmentDirectional(-1.0, -1.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Icon(Icons.settings_outlined, color: Color(0xFF7B8882), size: 20.0),
                              Text(AppLocalizations.of(context).getText('txt_b1ae6414f46b7471', fallback: 'Mon profil', variables: {}),
                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                              ),
                            ].divide(SizedBox(width: 12.0)),
                          ),
                      ),
                    ),
                    Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Container(
                          width: 28.0,
                          height: 28.0,
                          decoration: BoxDecoration(
                            color: Color(0xFFE4F1E9),
                            borderRadius: BorderRadius.circular(12.0),
                          ),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Icon(Icons.favorite_border_rounded, color: Color(0xFF245C49), size: 22.0),
                        ),
                        Text(AppLocalizations.of(context).getText('txt_10096c05bd266a4c', fallback: 'Prenez soin de vous.', variables: {}),
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0),
                        ),
                      ].divide(SizedBox(width: 7.0)),
                    ),
                  ].divide(SizedBox(height: 10.0)),
                ),
            ),
            Expanded(flex: 1, child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Container(
                    height: 77.0,
                    decoration: BoxDecoration(
                      color: Color(0xFFFFFFFF),
                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(24.0, 16.0, 24.0, 16.0),
                    alignment: AlignmentDirectional(-1.0, -1.0),
                    child:
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Text(AppLocalizations.of(context).getText('txt_3b2b8e62d458bc42', fallback: 'Mon espace santé', variables: {}),
                            style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                          ),
                          Spacer(flex: 1),
                          if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
                          Container(
                            decoration: BoxDecoration(
                              color: Color(0xFFFFFFFF),
                              borderRadius: BorderRadius.circular(16.0),
                            ),
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            child:
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                                  Text(AppLocalizations.of(context).getText('txt_1c20bf2f3b78a59f', fallback: 'Paris, France', variables: {}),
                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                  ),
                                ].divide(SizedBox(width: 6.0)),
                              ),
                          ),
                          Material(
                            color: Color(0xFFF6F8F7),
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                            clipBehavior: Clip.antiAlias,
                            child: InkWell(
                              onTap: () async {
                                await showDialog(
                                  context: context,
                                  builder: (alertDialogContext) => AlertDialog(
                                    title: Text(AppLocalizations.of(context).getText('txt_e63a284fae88b2c3', fallback: 'Vos notifications', variables: {})),
                                    content: Text(AppLocalizations.of(context).getText('txt_43d07bb517fec0d3', fallback: 'Retrouvez le détail de vos rendez-vous et leur statut dans la rubrique « Mes rendez-vous ». Les rappels de cette démonstration sont locaux.', variables: {})),
                                    actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                  ),
                                );
                              },
                              child: SizedBox(width: 36.0, height: 36.0, child: Center(child: Icon(Icons.notifications_none_rounded, color: Color(0xFF203D32), size: 22.0))),
                            ),
                          ),
                          if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
                          InkWell(
                            onTap: () async {
                              context.pushNamed(ProfilePage.routeName);
                            },
                            child:
                            Container(
                              decoration: BoxDecoration(
                                color: Color(0xFFFFFFFF),
                                borderRadius: BorderRadius.circular(16.0),
                              ),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
                                PatientIdentity(),
                            ),
                          ),
                        ].divide(SizedBox(width: 18.0)),
                      ),
                  ),
                  Expanded(flex: 1, child:
                    ListView(
                      padding: EdgeInsets.zero,
                      primary: false,
                      shrinkWrap: true,
                      scrollDirection: Axis.vertical,
                      children: <Widget>[
                        Container(
                          width: double.infinity,
                          decoration: BoxDecoration(
                            color: Color(0xFFF6F8F7),
                          ),
                          padding: EdgeInsets.all(28.0),
                          alignment: AlignmentDirectional(-1.0, -1.0),
                          child:
                            Column(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Column(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.start,
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: <Widget>[
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(AppLocalizations.of(context).getText('txt_d071357fb28e81bc', fallback: 'VOTRE SANTÉ EN UN REGARD', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_a08be4ae66a66fa8', fallback: 'Mon dossier médical', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_9db6ba0e265231e5', fallback: 'Vos informations et vos documents, toujours à portée de main.', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                              ),
                                            ].divide(SizedBox(height: 7.0)),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                    Container(
                                      height: 5.0,
                                      decoration: BoxDecoration(
                                        color: Colors.transparent,
                                      ),
                                    ),
                                  ],
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(24.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Container(
                                          width: 44.0,
                                          height: 44.0,
                                          decoration: BoxDecoration(
                                            color: Color(0xFFE4F1E9),
                                            borderRadius: BorderRadius.circular(12.0),
                                          ),
                                          alignment: AlignmentDirectional(0.0, 0.0),
                                          child:
                                            Icon(Icons.person_outline_rounded, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(AppLocalizations.of(context).getText('txt_ebb5b16c3f2c8201', fallback: '${AppState().patientName}', variables: {'patientName': (AppState().patientName).toString()}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 20.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_930230d3a169fc8e', fallback: 'Né(e) le ${AppState().patientBirth} · Profil de démonstration', variables: {'patientBirth': (AppState().patientBirth).toString()}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ].divide(SizedBox(height: 6.0)),
                                          ),
                                        ),
                                        SizedBox(height: 44.0, child: ElevatedButton(
                                          onPressed: () async {
                                            context.pushNamed(ProfilePage.routeName);
                                          },
                                          style: ElevatedButton.styleFrom(
                                            backgroundColor: Color(0xFFFFFFFF),
                                            foregroundColor: Color(0xFF245C49),
                                            elevation: 0.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                          ),
                                          child: Text(AppLocalizations.of(context).getText('txt_b1ae6414f46b7471', fallback: 'Mon profil', variables: {}), style: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49))),
                                        )),
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(24.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Column(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.start,
                                      children: <Widget>[
                                        Text(AppLocalizations.of(context).getText('txt_fee892ab1e1b436d', fallback: 'Informations de santé', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                        ),
                                        Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                          children: <Widget>[
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFF6F8F7),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(AppLocalizations.of(context).getText('txt_e3a13f7db4262988', fallback: 'Groupe sanguin : non renseigné', variables: {}),
                                                  style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFF6F8F7),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(AppLocalizations.of(context).getText('txt_b7f0ef52504b225c', fallback: 'Allergies : à compléter', variables: {}),
                                                  style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFF6F8F7),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(AppLocalizations.of(context).getText('txt_64d579c80a922839', fallback: 'Médecin traitant : Dr Léa Bernard', variables: {}),
                                                  style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                          ],
                                        ),
                                        Text(AppLocalizations.of(context).getText('txt_c00dd8516f9fcb53', fallback: 'Ces informations sont des exemples. Faites confirmer votre dossier par votre professionnel de santé.', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                        ),
                                      ].divide(SizedBox(height: 17.0)),
                                    ),
                                ),
                                Row(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.start,
                                  crossAxisAlignment: CrossAxisAlignment.center,
                                  children: <Widget>[
                                    Expanded(flex: 1, child:
                                      Column(
                                        mainAxisSize: MainAxisSize.max,
                                        mainAxisAlignment: MainAxisAlignment.start,
                                        crossAxisAlignment: CrossAxisAlignment.start,
                                        children: <Widget>[
                                          Text(AppLocalizations.of(context).getText('txt_ae0e6176d950e612', fallback: 'Mes documents', variables: {}),
                                            style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(AppLocalizations.of(context).getText('txt_d899060374534e3d', fallback: '3 documents d’exemple', variables: {}),
                                            style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                          ),
                                        ].divide(SizedBox(height: 5.0)),
                                      ),
                                    ),
                                  ].divide(SizedBox(width: 8.0)),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(14.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(21.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Container(
                                          width: 44.0,
                                          height: 44.0,
                                          decoration: BoxDecoration(
                                            color: Color(0xFFEFF2EA),
                                            borderRadius: BorderRadius.circular(12.0),
                                          ),
                                          alignment: AlignmentDirectional(0.0, 0.0),
                                          child:
                                            Icon(Icons.science_outlined, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(AppLocalizations.of(context).getText('txt_86d871bbb2e37711', fallback: 'Bilan biologique', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_6c42a496ef3e219f', fallback: 'Résultats d’analyse · 22 septembre 2026', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                              ),
                                            ].divide(SizedBox(height: 7.0)),
                                          ),
                                        ),
                                        Material(
                                          color: Color(0xFFE4F1E9),
                                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                                          clipBehavior: Clip.antiAlias,
                                          child: InkWell(
                                            onTap: () async {
                                              await showDialog(
                                                context: context,
                                                builder: (alertDialogContext) => AlertDialog(
                                                  title: Text(AppLocalizations.of(context).getText('txt_86d871bbb2e37711', fallback: 'Bilan biologique', variables: {})),
                                                  content: Text(AppLocalizations.of(context).getText('txt_cf626ca2049cf249', fallback: 'Exemple de document : bilan biologique du 22 septembre 2026. Aucun résultat clinique réel n’est enregistré. Pour interpréter des résultats, consultez votre professionnel de santé.', variables: {})),
                                                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                                ),
                                              );
                                            },
                                            child: SizedBox(width: 38.0, height: 38.0, child: Center(child: Icon(Icons.visibility_outlined, color: Color(0xFF245C49), size: 20.0))),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(14.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(21.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Container(
                                          width: 44.0,
                                          height: 44.0,
                                          decoration: BoxDecoration(
                                            color: Color(0xFFEFF2EA),
                                            borderRadius: BorderRadius.circular(12.0),
                                          ),
                                          alignment: AlignmentDirectional(0.0, 0.0),
                                          child:
                                            Icon(Icons.description_outlined, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(AppLocalizations.of(context).getText('txt_b08bbd654cd880fb', fallback: 'Ordonnance de suivi', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_ff4b2fe0c79435ec', fallback: 'Ordonnance · 22 septembre 2026', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                              ),
                                            ].divide(SizedBox(height: 7.0)),
                                          ),
                                        ),
                                        Material(
                                          color: Color(0xFFE4F1E9),
                                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                                          clipBehavior: Clip.antiAlias,
                                          child: InkWell(
                                            onTap: () async {
                                              await showDialog(
                                                context: context,
                                                builder: (alertDialogContext) => AlertDialog(
                                                  title: Text(AppLocalizations.of(context).getText('txt_b08bbd654cd880fb', fallback: 'Ordonnance de suivi', variables: {})),
                                                  content: Text(AppLocalizations.of(context).getText('txt_12c829312228fd7e', fallback: 'Exemple d’ordonnance. Ce document ne contient aucune prescription valide et ne peut pas être utilisé en pharmacie.', variables: {})),
                                                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                                ),
                                              );
                                            },
                                            child: SizedBox(width: 38.0, height: 38.0, child: Center(child: Icon(Icons.visibility_outlined, color: Color(0xFF245C49), size: 20.0))),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(14.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(21.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Container(
                                          width: 44.0,
                                          height: 44.0,
                                          decoration: BoxDecoration(
                                            color: Color(0xFFEFF2EA),
                                            borderRadius: BorderRadius.circular(12.0),
                                          ),
                                          alignment: AlignmentDirectional(0.0, 0.0),
                                          child:
                                            Icon(Icons.article_outlined, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(AppLocalizations.of(context).getText('txt_b3be497ca04d9da7', fallback: 'Compte rendu de consultation', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_7f30069e8d1586a7', fallback: 'Compte rendu · 22 septembre 2026', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                              ),
                                            ].divide(SizedBox(height: 7.0)),
                                          ),
                                        ),
                                        Material(
                                          color: Color(0xFFE4F1E9),
                                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                                          clipBehavior: Clip.antiAlias,
                                          child: InkWell(
                                            onTap: () async {
                                              await showDialog(
                                                context: context,
                                                builder: (alertDialogContext) => AlertDialog(
                                                  title: Text(AppLocalizations.of(context).getText('txt_b3be497ca04d9da7', fallback: 'Compte rendu de consultation', variables: {})),
                                                  content: Text(AppLocalizations.of(context).getText('txt_88e6da20d2867a81', fallback: 'Exemple de compte rendu : consultation de suivi annuel. Les notes cliniques et les recommandations seraient affichées ici dans une version reliée à votre cabinet.', variables: {})),
                                                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                                ),
                                              );
                                            },
                                            child: SizedBox(width: 38.0, height: 38.0, child: Center(child: Icon(Icons.visibility_outlined, color: Color(0xFF245C49), size: 20.0))),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 16.0)),
                                    ),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFE4F1E9),
                                    borderRadius: BorderRadius.circular(14.0),
                                  ),
                                  padding: EdgeInsets.all(21.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Row(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Icon(Icons.lock_outline_rounded, color: Color(0xFF245C49), size: 22.0),
                                        Expanded(flex: 1, child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text(AppLocalizations.of(context).getText('txt_5d7c8150690404fc', fallback: 'Vous gardez le contrôle', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 14.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_9e7fb8d6dc3faf41', fallback: 'Cette démonstration conserve vos modifications uniquement dans ce navigateur.', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ].divide(SizedBox(height: 6.0)),
                                          ),
                                        ),
                                      ].divide(SizedBox(width: 15.0)),
                                    ),
                                ),
                                Container(
                                  height: 6.0,
                                  decoration: BoxDecoration(
                                    color: Colors.transparent,
                                  ),
                                ),
                                DemoNotice(),
                              ].divide(SizedBox(height: 24.0)),
                            ),
                        ),
                      ],
                    ),
                  ),
                  if (responsiveVisibility(context: context, phone: true, tablet: true, tabletLandscape: false, desktop: false))
                  Container(
                    decoration: BoxDecoration(
                      color: Color(0xFFFFFFFF),
                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                    ),
                    padding: EdgeInsets.all(8.0),
                    alignment: AlignmentDirectional(-1.0, -1.0),
                    child:
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(HomePage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFFFFFFF),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.home_outlined, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context).getText('txt_e627415befeda34d', fallback: 'Accueil', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(DoctorsPage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFFFFFFF),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.search_rounded, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context).getText('txt_a9c9e2f5edf08684', fallback: 'Médecins', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(AppointmentsPage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFFFFFFF),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.calendar_today_outlined, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context).getText('txt_a062b219ff0c8b6f', fallback: 'RDV', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(HealthRecordPage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFE4F1E9),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.folder_outlined, color: Color(0xFF245C49), size: 20.0),
                                      Text(AppLocalizations.of(context).getText('txt_2f697540e39c2b0a', fallback: 'Dossier', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 9.0, fontWeight: FontWeight.w600),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                          Expanded(flex: 1, child:
                            InkWell(
                              onTap: () async {
                                context.pushNamed(ProfilePage.routeName);
                              },
                              child:
                              Container(
                                decoration: BoxDecoration(
                                  color: Color(0xFFFFFFFF),
                                  borderRadius: BorderRadius.circular(9.0),
                                ),
                                padding: EdgeInsets.all(8.0),
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Icon(Icons.person_outline_rounded, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context).getText('txt_a02d94fa5282edbf', fallback: 'Profil', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                              ),
                            ),
                          ),
                        ].divide(SizedBox(width: 4.0)),
                      ),
                  ),
                ],
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
