import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/medica_brand.dart';
import '/components/patient_identity.dart';
import '/components/patient_help.dart';
import '/components/demo_notice.dart';
import '/pages/home_page/home_page.dart';
import '/pages/doctors_page/doctors_page.dart';
import '/pages/appointments_page/appointments_page.dart';
import '/pages/health_record_page/health_record_page.dart';
import '/pages/messages_page/messages_page.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// Mon profil
class ProfilePage extends StatefulWidget {
  const ProfilePage({super.key});


  static String routeName = 'ProfilePage';
  static String routePath = '/profil';

  @override
  State<ProfilePage> createState() => _ProfilePageState();
}

class _ProfilePageState extends State<ProfilePage> {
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
                                  Icon(Icons.folder_outlined, color: Color(0xFF7B8882), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context).getText('txt_a6ec1011a988841a', fallback: 'Dossier médical', variables: {}),
                                      style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                          FullIconButton(
                            borderRadius: 0.0,
                            buttonSize: 36.0,
                            fillColor: Color(0xFFF6F8F7),
                            icon: Icon(Icons.notifications_none_rounded, color: Color(0xFF203D32), size: 22.0),
                            onPressed: () async {
                              await showDialog(
                                context: context,
                                builder: (alertDialogContext) => AlertDialog(
                                  title: Text(AppLocalizations.of(context).getText('txt_e63a284fae88b2c3', fallback: 'Vos notifications', variables: {})),
                                  content: Text(AppLocalizations.of(context).getText('txt_43d07bb517fec0d3', fallback: 'Retrouvez le détail de vos rendez-vous et leur statut dans la rubrique « Mes rendez-vous ». Les rappels de cette démonstration sont locaux.', variables: {})),
                                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                                ),
                              );
                            },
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
                                              Text(AppLocalizations.of(context).getText('txt_17a2823716d3ca75', fallback: 'VOTRE COMPTE', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_b1ae6414f46b7471', fallback: 'Mon profil', variables: {}),
                                                style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context).getText('txt_1a8087cad97a3671', fallback: 'Un espace qui vous ressemble.', variables: {}),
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
                                  padding: EdgeInsets.all(28.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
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
                                            Container(
                                              width: 58.0,
                                              height: 58.0,
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(12.0),
                                              ),
                                              alignment: AlignmentDirectional(0.0, 0.0),
                                              child:
                                                Icon(Icons.person_outline_rounded, color: Color(0xFF245C49), size: 22.0),
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                Text(AppLocalizations.of(context).getText('txt_ebb5b16c3f2c8201', fallback: '${AppState().patientName}', variables: {'patientName': (AppState().patientName).toString()}),
                                                  style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 22.0, fontWeight: FontWeight.w600),
                                                ),
                                                Text(AppLocalizations.of(context).getText('txt_91476196c491bcb7', fallback: 'Compte patient · Démonstration', variables: {}),
                                                  style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                ),
                                              ].divide(SizedBox(height: 7.0)),
                                            ),
                                          ].divide(SizedBox(width: 16.0)),
                                        ),
                                        Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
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
                                                  Text(AppLocalizations.of(context).getText('txt_0aeb4f17734316a6', fallback: 'Informations personnelles', variables: {}),
                                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                                  ),
                                                ].divide(SizedBox(height: 5.0)),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        Text(AppLocalizations.of(context).getText('txt_1a69cb787cf9642a', fallback: 'Nom et prénom', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0, fontWeight: FontWeight.w600),
                                        ),
                                        Container(width: double.infinity, height: 52.0, child:
                                          custom_widgets.DemoField(width: double.infinity, height: 52.0, field: 'patientName', hint: 'Votre nom'),
                                        ),
                                        Text(AppLocalizations.of(context).getText('txt_de351933349ba8d7', fallback: 'Adresse e-mail', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0, fontWeight: FontWeight.w600),
                                        ),
                                        Container(width: double.infinity, height: 52.0, child:
                                          custom_widgets.DemoField(width: double.infinity, height: 52.0, field: 'patientEmail', hint: 'Votre adresse e-mail'),
                                        ),
                                        Text(AppLocalizations.of(context).getText('txt_48dba5acac51701b', fallback: 'Téléphone', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0, fontWeight: FontWeight.w600),
                                        ),
                                        Container(width: double.infinity, height: 52.0, child:
                                          custom_widgets.DemoField(width: double.infinity, height: 52.0, field: 'patientPhone', hint: 'Votre numéro de téléphone'),
                                        ),
                                        Text(AppLocalizations.of(context).getText('txt_ddc7ef330df1b301', fallback: 'Date de naissance', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0, fontWeight: FontWeight.w600),
                                        ),
                                        Container(width: double.infinity, height: 52.0, child:
                                          custom_widgets.DemoField(width: double.infinity, height: 52.0, field: 'patientBirth', hint: 'JJ/MM/AAAA'),
                                        ),
                                        FullButton(
                                          onPressed: () async {
                                            ScaffoldMessenger.of(context).hideCurrentSnackBar();
                                            ScaffoldMessenger.of(context).showSnackBar(
                                              SnackBar(content: Text(AppLocalizations.of(context).getText('txt_8bf853260f3262f5', fallback: 'Vos informations sont enregistrées sur cet appareil.', variables: {})), duration: Duration(milliseconds: 3000)),
                                            );
                                          },
                                          text: AppLocalizations.of(context).getText('txt_6ab101b8a594b88d', fallback: 'Enregistrer mes informations', variables: {}),
                                          icon: Icon(Icons.check_rounded, size: 24.0),
                                          options: FullButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: double.infinity,
                                            height: 44.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: Color(0xFF245C49),
                                            textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                        Text(AppLocalizations.of(context).getText('txt_ab3c96ad1f395104', fallback: 'Les modifications sont mémorisées automatiquement dans ce navigateur.', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                        ),
                                      ].divide(SizedBox(height: 16.0)),
                                    ),
                                ),
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(26.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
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
                                                  Text(AppLocalizations.of(context).getText('txt_d77d1761db9a0829', fallback: 'Préférences', variables: {}),
                                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                                  ),
                                                ].divide(SizedBox(height: 5.0)),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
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
                                                  Text(AppLocalizations.of(context).getText('txt_4867225aff6d78b6', fallback: 'Rappels par e-mail', variables: {}),
                                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 14.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(AppLocalizations.of(context).getText('txt_eb4054b5ad2fd95d', fallback: 'Préférence locale · aucun e-mail envoyé', variables: {}),
                                                    style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                                  ),
                                                ].divide(SizedBox(height: 6.0)),
                                              ),
                                            ),
                                            if (AppState().emailNotifications)
                                            FullButton(
                                              onPressed: () async {
                                                AppState().emailNotifications = false;
                                                safeSetState(() {});
                                              },
                                              text: AppLocalizations.of(context).getText('txt_cf740e91a99199c9', fallback: 'Activés', variables: {}),
                                              options: FullButtonOptions(
                                                iconPadding: EdgeInsets.all(0.0),
                                                height: 44.0,
                                                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                color: Color(0xFFFFFFFF),
                                                textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
                                                elevation: 0.0,
                                                borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                borderRadius: BorderRadius.circular(10.0),
                                              ),
                                            ),
                                            if (functions.differentValue(AppState().emailNotifications, 'true'))
                                            FullButton(
                                              onPressed: () async {
                                                AppState().emailNotifications = true;
                                                safeSetState(() {});
                                              },
                                              text: AppLocalizations.of(context).getText('txt_09389c05106870e8', fallback: 'Désactivés', variables: {}),
                                              options: FullButtonOptions(
                                                iconPadding: EdgeInsets.all(0.0),
                                                height: 44.0,
                                                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                color: Color(0xFFFFFFFF),
                                                textStyle: AppTheme.of(context).titleSmall.override(color: Color(0xFF245C49)),
                                                elevation: 0.0,
                                                borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                                borderRadius: BorderRadius.circular(10.0),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                        Text(AppLocalizations.of(context).getText('txt_4c2b8e6ca248fa2d', fallback: 'À propos de cette application', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                                        ),
                                        Text(AppLocalizations.of(context).getText('txt_691dc7cefcc8d839', fallback: 'médica est une démonstration d’espace patient. Les praticiens et les données sont fictifs. Aucun service médical, stockage sécurisé de données de santé ou système de rendez-vous réel n’est connecté.', variables: {}),
                                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                        ),
                                      ].divide(SizedBox(height: 20.0)),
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
                                      Icon(Icons.folder_outlined, color: Color(0xFF7B8882), size: 20.0),
                                      Text(AppLocalizations.of(context).getText('txt_2f697540e39c2b0a', fallback: 'Dossier', variables: {}),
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
                                context.pushNamed(ProfilePage.routeName);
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
                                      Icon(Icons.person_outline_rounded, color: Color(0xFF245C49), size: 20.0),
                                      Text(AppLocalizations.of(context).getText('txt_a02d94fa5282edbf', fallback: 'Profil', variables: {}),
                                        style: AppTheme.of(context).bodyMedium.override(color: Color(0xFF245C49), fontSize: 9.0, fontWeight: FontWeight.w600),
                                      ),
                                      ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/doctor_martin_ec38a7b666397cc0_5cd7e4f0e4fbe494.jpg',
                                        width: 300.0,
                                        height: 200.0,
                                        fit: BoxFit.cover,
                                      )),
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
