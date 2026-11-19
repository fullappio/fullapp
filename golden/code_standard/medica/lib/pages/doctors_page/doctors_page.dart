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
import '/pages/doctor_detail_page/doctor_detail_page.dart';
import '/pages/appointments_page/appointments_page.dart';
import '/pages/health_record_page/health_record_page.dart';
import '/pages/messages_page/messages_page.dart';
import '/pages/profile_page/profile_page.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// Trouver un médecin
class DoctorsPage extends StatefulWidget {
  const DoctorsPage({super.key});


  static String routeName = 'DoctorsPage';
  static String routePath = '/medecins';

  @override
  State<DoctorsPage> createState() => _DoctorsPageState();
}

class _DoctorsPageState extends State<DoctorsPage> {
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
    final specialtyFilter = context.select<AppState, String>((s) => s.specialtyFilter);
    final searchQuery = context.select<AppState, String>((s) => s.searchQuery);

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
                      Text(AppLocalizations.of(context)!.votreEspace,
                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0, fontWeight: FontWeight.w600),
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
                                    Text(AppLocalizations.of(context)!.accueil,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                  Icon(Icons.search_rounded, color: Color(0xFF245C49), size: 20.0),
                                  Expanded(flex: 1, child:
                                    Text(AppLocalizations.of(context)!.trouverUnMedecin,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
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
                                    Text(AppLocalizations.of(context)!.mesRendezVous,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                    Text(AppLocalizations.of(context)!.dossierMedical,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                    Text(AppLocalizations.of(context)!.messages,
                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF68786F), fontSize: 13.0),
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
                                      Text(AppLocalizations.of(context)!.text1,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 10.0, fontWeight: FontWeight.w600),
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
                              Text(AppLocalizations.of(context)!.monProfil,
                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                        Text(AppLocalizations.of(context)!.prenezSoinDeVous,
                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0),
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
                          Text(AppLocalizations.of(context)!.monEspaceSante,
                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                                  Text(AppLocalizations.of(context)!.parisFrance,
                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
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
                                  title: Text(AppLocalizations.of(context)!.vosNotifications),
                                  content: Text(AppLocalizations.of(context)!.retrouvezLeDetailDe),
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
                                              Text(AppLocalizations.of(context)!.annuaireMedical,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context)!.trouverVotreMedecin,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text(AppLocalizations.of(context)!.unPraticienAVotre,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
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
                                  padding: EdgeInsets.all(22.0),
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
                                              Container(width: double.infinity, height: 52.0, child:
                                                custom_widgets.DemoField(width: double.infinity, height: 52.0, field: 'searchQuery', hint: 'Rechercher un nom ou une spécialité'),
                                              ),
                                            ),
                                            if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFFFFFFF),
                                                borderRadius: BorderRadius.circular(10.0),
                                                border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                              ),
                                              padding: EdgeInsets.all(16.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Row(
                                                  mainAxisSize: MainAxisSize.max,
                                                  mainAxisAlignment: MainAxisAlignment.start,
                                                  crossAxisAlignment: CrossAxisAlignment.center,
                                                  children: <Widget>[
                                                    Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 18.0),
                                                    Text(AppLocalizations.of(context)!.paris,
                                                      style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                                    ),
                                                  ].divide(SizedBox(width: 7.0)),
                                                ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Wrap(spacing: 10.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                          children: <Widget>[
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(specialtyFilter, 'Tous'))
                                                InkWell(
                                                  onTap: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.specialtyFilter = 'Tous';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFF245C49),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(AppLocalizations.of(context)!.tous,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                      ),
                                                  ),
                                                ),
                                                if (functions.differentValue(specialtyFilter, 'Tous'))
                                                InkWell(
                                                  onTap: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.specialtyFilter = 'Tous';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFFFFFFFF),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(AppLocalizations.of(context)!.tous,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                      ),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(specialtyFilter, 'Généraliste'))
                                                InkWell(
                                                  onTap: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.specialtyFilter = 'Généraliste';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFF245C49),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(AppLocalizations.of(context)!.generaliste,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                      ),
                                                  ),
                                                ),
                                                if (functions.differentValue(specialtyFilter, 'Généraliste'))
                                                InkWell(
                                                  onTap: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.specialtyFilter = 'Généraliste';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFFFFFFFF),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(AppLocalizations.of(context)!.generaliste,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                      ),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(specialtyFilter, 'Cardiologie'))
                                                InkWell(
                                                  onTap: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.specialtyFilter = 'Cardiologie';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFF245C49),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(AppLocalizations.of(context)!.cardiologie,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                      ),
                                                  ),
                                                ),
                                                if (functions.differentValue(specialtyFilter, 'Cardiologie'))
                                                InkWell(
                                                  onTap: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.specialtyFilter = 'Cardiologie';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFFFFFFFF),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(AppLocalizations.of(context)!.cardiologie,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                      ),
                                                  ),
                                                ),
                                              ],
                                            ),
                                            Column(
                                              mainAxisSize: MainAxisSize.max,
                                              mainAxisAlignment: MainAxisAlignment.start,
                                              crossAxisAlignment: CrossAxisAlignment.start,
                                              children: <Widget>[
                                                if (functions.sameValue(specialtyFilter, 'Dermatologie'))
                                                InkWell(
                                                  onTap: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.specialtyFilter = 'Dermatologie';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFF245C49),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(AppLocalizations.of(context)!.dermatologie,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 12.0, fontWeight: FontWeight.w600),
                                                      ),
                                                  ),
                                                ),
                                                if (functions.differentValue(specialtyFilter, 'Dermatologie'))
                                                InkWell(
                                                  onTap: () async {
                                                    final appState = context.read<AppState>();
                                                    appState.specialtyFilter = 'Dermatologie';
                                                    safeSetState(() {});
                                                  },
                                                  child:
                                                  Container(
                                                    decoration: BoxDecoration(
                                                      color: Color(0xFFFFFFFF),
                                                      borderRadius: BorderRadius.circular(9.0),
                                                      border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                                    ),
                                                    padding: EdgeInsets.all(12.0),
                                                    alignment: AlignmentDirectional(-1.0, -1.0),
                                                    child:
                                                      Text(AppLocalizations.of(context)!.dermatologie,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                                      ),
                                                  ),
                                                ),
                                              ],
                                            ),
                                          ],
                                        ),
                                      ].divide(SizedBox(height: 18.0)),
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
                                          Text(AppLocalizations.of(context)!.lesPraticiensDeVotre,
                                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
                                          ),
                                          Text(AppLocalizations.of(context)!.disponibilitesEtAvisAffiches,
                                            style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                          ),
                                        ].divide(SizedBox(height: 5.0)),
                                      ),
                                    ),
                                  ].divide(SizedBox(width: 8.0)),
                                ),
                                if (functions.doctorMatches('Dr Léa Bernard Médecin généraliste Paris', 'Généraliste', searchQuery, specialtyFilter))
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(22.0),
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
                                            Container(width: 68.0, height: 68.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                                              child: Image.asset('assets/images/doctor_lea_1d7c830b55cbb775_35dd1506b5d2d7ff.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                                            ),
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(AppLocalizations.of(context)!.drLeaBernard,
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(AppLocalizations.of(context)!.medecinGeneraliste,
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                                  ),
                                                  Row(
                                                    mainAxisSize: MainAxisSize.max,
                                                    mainAxisAlignment: MainAxisAlignment.start,
                                                    crossAxisAlignment: CrossAxisAlignment.center,
                                                    children: <Widget>[
                                                      Icon(Icons.star_rounded, color: Color(0xFFD7A447), size: 15.0),
                                                      Text(AppLocalizations.of(context)!.text49128Avis,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                                      ),
                                                    ].divide(SizedBox(width: 5.0)),
                                                  ),
                                                ].divide(SizedBox(height: 7.0)),
                                              ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(AppLocalizations.of(context)!.conventionne,
                                                  style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                                            Expanded(flex: 1, child:
                                              Text(AppLocalizations.of(context)!.text18RueDeLa,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 7.0)),
                                        ),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(AppLocalizations.of(context)!.demainA0900,
                                                  style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Spacer(flex: 1),
                                            Text(AppLocalizations.of(context)!.text30,
                                              style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 16.0, fontWeight: FontWeight.w600),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        FullButton(
                                          onPressed: () async {
                                            final appState = context.read<AppState>();
                                            appState.selectedDoctor = 'Dr Léa Bernard';
                                            safeSetState(() {});
                                            appState.selectedSpecialty = 'Médecin généraliste';
                                            safeSetState(() {});
                                            appState.selectedAddress = '18 rue de la Paix, 75002 Paris';
                                            safeSetState(() {});
                                            appState.selectedPrice = '30 €';
                                            safeSetState(() {});
                                            appState.selectedBio = 'Médecin généraliste depuis 12 ans, je vous accompagne dans votre suivi de santé, avec une attention particulière à la prévention et à l’écoute. Adultes et enfants à partir de 6 ans.';
                                            safeSetState(() {});
                                            appState.selectedExperience = '12 ans';
                                            safeSetState(() {});
                                            appState.selectedRating = '4,9';
                                            safeSetState(() {});
                                            context.pushNamed(DoctorDetailPage.routeName);
                                          },
                                          text: AppLocalizations.of(context)!.consulterLeProfil,
                                          icon: Icon(Icons.arrow_forward_rounded, size: 24.0),
                                          options: FullButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: double.infinity,
                                            height: 44.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: Color(0xFF245C49),
                                            textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                      ].divide(SizedBox(height: 18.0)),
                                    ),
                                ),
                                if (functions.doctorMatches('Dr Thomas Martin Cardiologue Paris', 'Cardiologie', searchQuery, specialtyFilter))
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(22.0),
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
                                            Container(width: 68.0, height: 68.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                                              child: Image.asset('assets/images/doctor_martin_ec38a7b666397cc0_5cd7e4f0e4fbe494.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                                            ),
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(AppLocalizations.of(context)!.drThomasMartin,
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(AppLocalizations.of(context)!.cardiologue,
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                                  ),
                                                  Row(
                                                    mainAxisSize: MainAxisSize.max,
                                                    mainAxisAlignment: MainAxisAlignment.start,
                                                    crossAxisAlignment: CrossAxisAlignment.center,
                                                    children: <Widget>[
                                                      Icon(Icons.star_rounded, color: Color(0xFFD7A447), size: 15.0),
                                                      Text(AppLocalizations.of(context)!.text4894Avis,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                                      ),
                                                    ].divide(SizedBox(width: 5.0)),
                                                  ),
                                                ].divide(SizedBox(height: 7.0)),
                                              ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(AppLocalizations.of(context)!.conventionne,
                                                  style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                                            Expanded(flex: 1, child:
                                              Text(AppLocalizations.of(context)!.text42BoulevardHaussmann75009,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 7.0)),
                                        ),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(AppLocalizations.of(context)!.jeudiA1030,
                                                  style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Spacer(flex: 1),
                                            Text(AppLocalizations.of(context)!.text70,
                                              style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 16.0, fontWeight: FontWeight.w600),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        FullButton(
                                          onPressed: () async {
                                            final appState = context.read<AppState>();
                                            appState.selectedDoctor = 'Dr Thomas Martin';
                                            safeSetState(() {});
                                            appState.selectedSpecialty = 'Cardiologue';
                                            safeSetState(() {});
                                            appState.selectedAddress = '42 boulevard Haussmann, 75009 Paris';
                                            safeSetState(() {});
                                            appState.selectedPrice = '70 €';
                                            safeSetState(() {});
                                            appState.selectedBio = 'Spécialiste en cardiologie, je propose des consultations de suivi, des bilans cardiovasculaires et des consultations de prévention. Apportez vos examens récents lors du rendez-vous.';
                                            safeSetState(() {});
                                            appState.selectedExperience = '15 ans';
                                            safeSetState(() {});
                                            appState.selectedRating = '4,8';
                                            safeSetState(() {});
                                            context.pushNamed(DoctorDetailPage.routeName);
                                          },
                                          text: AppLocalizations.of(context)!.consulterLeProfil,
                                          icon: Icon(Icons.arrow_forward_rounded, size: 24.0),
                                          options: FullButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: double.infinity,
                                            height: 44.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: Color(0xFF245C49),
                                            textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                      ].divide(SizedBox(height: 18.0)),
                                    ),
                                ),
                                if (functions.doctorMatches('Dr Sarah Moreau Dermatologue Paris', 'Dermatologie', searchQuery, specialtyFilter))
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                    border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                                  ),
                                  padding: EdgeInsets.all(22.0),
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
                                            Container(width: 68.0, height: 68.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                                              child: Image.asset('assets/images/doctor_sarah_647eff7260592840_9c2160524ad59cb5.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                                            ),
                                            Expanded(flex: 1, child:
                                              Column(
                                                mainAxisSize: MainAxisSize.max,
                                                mainAxisAlignment: MainAxisAlignment.start,
                                                crossAxisAlignment: CrossAxisAlignment.start,
                                                children: <Widget>[
                                                  Text(AppLocalizations.of(context)!.drSarahMoreau,
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
                                                  ),
                                                  Text(AppLocalizations.of(context)!.dermatologue,
                                                    style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                                  ),
                                                  Row(
                                                    mainAxisSize: MainAxisSize.max,
                                                    mainAxisAlignment: MainAxisAlignment.start,
                                                    crossAxisAlignment: CrossAxisAlignment.center,
                                                    children: <Widget>[
                                                      Icon(Icons.star_rounded, color: Color(0xFFD7A447), size: 15.0),
                                                      Text(AppLocalizations.of(context)!.text4986Avis,
                                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 11.0),
                                                      ),
                                                    ].divide(SizedBox(width: 5.0)),
                                                  ),
                                                ].divide(SizedBox(height: 7.0)),
                                              ),
                                            ),
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(AppLocalizations.of(context)!.conventionne,
                                                  style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                          ].divide(SizedBox(width: 14.0)),
                                        ),
                                        Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                                            Expanded(flex: 1, child:
                                              Text(AppLocalizations.of(context)!.text7RueMonge75005,
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 12.0),
                                              ),
                                            ),
                                          ].divide(SizedBox(width: 7.0)),
                                        ),
                                        Row(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.start,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0xFFE4F1E9),
                                                borderRadius: BorderRadius.circular(7.0),
                                              ),
                                              padding: EdgeInsets.all(7.0),
                                              alignment: AlignmentDirectional(-1.0, -1.0),
                                              child:
                                                Text(AppLocalizations.of(context)!.vendrediA1400,
                                                  style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                                                ),
                                            ),
                                            Spacer(flex: 1),
                                            Text(AppLocalizations.of(context)!.text60,
                                              style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 16.0, fontWeight: FontWeight.w600),
                                            ),
                                          ].divide(SizedBox(width: 8.0)),
                                        ),
                                        FullButton(
                                          onPressed: () async {
                                            final appState = context.read<AppState>();
                                            appState.selectedDoctor = 'Dr Sarah Moreau';
                                            safeSetState(() {});
                                            appState.selectedSpecialty = 'Dermatologue';
                                            safeSetState(() {});
                                            appState.selectedAddress = '7 rue Monge, 75005 Paris';
                                            safeSetState(() {});
                                            appState.selectedPrice = '60 €';
                                            safeSetState(() {});
                                            appState.selectedBio = 'Je vous reçois pour le suivi dermatologique, les contrôles de grains de beauté et les affections courantes de la peau. Une consultation adaptée à chaque âge.';
                                            safeSetState(() {});
                                            appState.selectedExperience = '9 ans';
                                            safeSetState(() {});
                                            appState.selectedRating = '4,9';
                                            safeSetState(() {});
                                            context.pushNamed(DoctorDetailPage.routeName);
                                          },
                                          text: AppLocalizations.of(context)!.consulterLeProfil,
                                          icon: Icon(Icons.arrow_forward_rounded, size: 24.0),
                                          options: FullButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            width: double.infinity,
                                            height: 44.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: Color(0xFF245C49),
                                            textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                            elevation: 0.0,
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                      ].divide(SizedBox(height: 18.0)),
                                    ),
                                ),
                                if (functions.noDoctors(searchQuery, specialtyFilter))
                                Container(
                                  decoration: BoxDecoration(
                                    color: Color(0xFFFFFFFF),
                                    borderRadius: BorderRadius.circular(16.0),
                                  ),
                                  padding: EdgeInsets.all(28.0),
                                  alignment: AlignmentDirectional(-1.0, -1.0),
                                  child:
                                    Column(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.start,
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
                                            Icon(Icons.search_off_rounded, color: Color(0xFF245C49), size: 22.0),
                                        ),
                                        Text(AppLocalizations.of(context)!.aucunMedecinTrouve,
                                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFF203D32), fontSize: 20.0, fontWeight: FontWeight.w600),
                                        ),
                                        Text(AppLocalizations.of(context)!.essayezUnAutreNom,
                                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 13.0),
                                        ),
                                        FullButton(
                                          onPressed: () async {
                                            final appState = context.read<AppState>();
                                            appState.searchQuery = '';
                                            safeSetState(() {});
                                            appState.specialtyFilter = 'Tous';
                                            safeSetState(() {});
                                            context.pushNamed(DoctorsPage.routeName);
                                          },
                                          text: AppLocalizations.of(context)!.reinitialiserLesFiltres,
                                          options: FullButtonOptions(
                                            iconPadding: EdgeInsets.all(0.0),
                                            height: 44.0,
                                            padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                            color: Color(0xFFFFFFFF),
                                            textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFF245C49)),
                                            elevation: 0.0,
                                            borderSide: BorderSide(color: Color(0xFFE8EDE9), width: 1.0),
                                            borderRadius: BorderRadius.circular(10.0),
                                          ),
                                        ),
                                      ].divide(SizedBox(height: 14.0)),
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
                                      Text(AppLocalizations.of(context)!.accueil,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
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
                                      Icon(Icons.search_rounded, color: Color(0xFF245C49), size: 20.0),
                                      Text(AppLocalizations.of(context)!.medecins,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF245C49), fontSize: 9.0, fontWeight: FontWeight.w600),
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
                                      Text(AppLocalizations.of(context)!.rdv,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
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
                                      Text(AppLocalizations.of(context)!.dossier,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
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
                                      Text(AppLocalizations.of(context)!.profil,
                                        style: context.appTextStyles.bodyMedium.override(color: Color(0xFF7B8882), fontSize: 9.0),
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
