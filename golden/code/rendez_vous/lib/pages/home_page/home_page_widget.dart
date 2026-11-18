import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/pages/confirmation_page/confirmation_page_widget.dart';
import '/pages/mes_rendez_vous_page/mes_rendez_vous_page_widget.dart';
import '/pages/prise_rendez_vous_page/prise_rendez_vous_page_widget.dart';
import '/flutter_flow/flutter_flow_data_table.dart';
import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePageWidget extends StatefulWidget {
  const HomePageWidget({super.key, this.parameter1});
  final String? parameter1;


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePageWidget> createState() => _HomePageWidgetState();
}

class _HomePageWidgetState extends State<HomePageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'330': '', '331': ''};
  final Map<String, FocusNode> _ffFocus = {'330': FocusNode(), '331': FocusNode()};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, dynamic> _ffCarouselControllers = {};
  final Map<String, FlutterFlowDataTableController<dynamic>> _ffDataTableControllers = {};
  final Map<String, GlobalKey<FormState>> _ffFormKeys = {};
  final Map<String, ExpandableController> _ffExpandableControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    ffVariableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    for (final controller in _ffDataTableControllers.values) { controller.dispose(); }
    for (final controller in _ffExpandableControllers.values) { controller.dispose(); }
    super.dispose();
  }
  String pageField1 = '';

  @override
  void initState() {
    super.initState();
    ffVariableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      await actions.customAction1(context);
    });
  }

  @override
  Widget build(BuildContext context) {
    context.watch<FFAppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: FlutterFlowTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: FlutterFlowTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text(FFLocalizations.of(context).getText('txt_3ca5029ac693b7d5', fallback: 'HomePage', variables: {}), style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        floatingActionButton: FloatingActionButton(onPressed: () {}, backgroundColor: FlutterFlowTheme.of(context).primary, child: Icon(Icons.add)),
        body: SafeArea(
          top: true,
          child:
        FFBackendQuery(requestKey: ffQueryRequestKey('4:Api:', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
          stream: (limit) => ffBackendStream('4', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
          cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 0, maxItems: 0,
          loading: Center(child: Padding(padding: EdgeInsets.all(0), child: const Center(child: CircularProgressIndicator()))),
          builder: (context, query4) =>
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Padding(padding: EdgeInsets.all(20.0), child:
                ListView(
                  padding: EdgeInsets.zero,
                  primary: false,
                  shrinkWrap: true,
                  scrollDirection: Axis.vertical,
                  children: <Widget>[
                    Container(
                      width: double.infinity,
                      decoration: BoxDecoration(
                        gradient: LinearGradient(colors: [FlutterFlowTheme.of(context).primary, FlutterFlowTheme.of(context).secondary], begin: AlignmentDirectional(0.0, -1.0), end: AlignmentDirectional(0, 1.0)),
                        borderRadius: BorderRadius.circular(20.0),
                      ),
                      padding: EdgeInsets.all(24.0),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Column(
                          mainAxisSize: MainAxisSize.max,
                          mainAxisAlignment: MainAxisAlignment.start,
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: (() {
                            final items273 = ((FFAppState().rendezVous) as List? ?? const []);
                            return List<Widget>.generate(items273.length, (erwIndex) {
                              // ignore: unused_local_variable
                              final erw = items273[erwIndex];
                              return [
                                Icon(Icons.event_available, color: Color(0xFFFFFFFF), size: 48.0),
                              ].first;
                            });
                          })().divide(SizedBox(height: 8.0)),
                        ),
                    ),
                    Text(FFLocalizations.of(context).getText('txt_c3cb58bb965cdfa4', fallback: 'Réservez votre rendez-vous en quelques secondes.', variables: {}),
                      style: FlutterFlowTheme.of(context).bodyLarge.override(color: Color(0xFFFFFFFF)),
                    ),
                    FFButtonWidget(
                      onPressed: () async {
                        context.pushNamed(PriseRendezVousPageWidget.routeName, transition: TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
                      },
                      text: FFLocalizations.of(context).getText('txt_1f2b56e5531f19a5', fallback: 'Prendre rendez-vous', variables: {}),
                      icon: Icon(Icons.calendar_month, size: 24.0),
                      options: FFButtonOptions(
                        iconPadding: EdgeInsets.all(0.0),
                        width: double.infinity,
                        height: 52.0,
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                        color: FlutterFlowTheme.of(context).primary,
                        textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                        elevation: 0.0,
                        borderRadius: BorderRadius.circular(12.0),
                      ),
                    ),
                    FFButtonWidget(
                      onPressed: () async {
                        context.pushNamed(MesRendezVousPageWidget.routeName);
                      },
                      text: FFLocalizations.of(context).getText('txt_e13cac9bfef73a14', fallback: 'Mes rendez-vous', variables: {}),
                      icon: Icon(Icons.list_alt, size: 24.0),
                      options: FFButtonOptions(
                        iconPadding: EdgeInsets.all(0.0),
                        width: double.infinity,
                        height: 52.0,
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                        color: FlutterFlowTheme.of(context).secondaryBackground,
                        textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).primary),
                        elevation: 0.0,
                        borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 1.0),
                        borderRadius: BorderRadius.circular(12.0),
                      ),
                    ),
                    Text(FFLocalizations.of(context).getText('txt_638a2eaab2180a89', fallback: 'Nos services', variables: {}),
                      style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText),
                    ),
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: FlutterFlowTheme.of(context).secondaryBackground,
                      elevation: 1.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                      child:
                        Padding(padding: EdgeInsets.all(12.0), child:
                          Material(color: Colors.transparent, child: ListTile(
                            title: Text(FFLocalizations.of(context).getText('txt_169996f3e7741304', fallback: 'Consultation', variables: {}), style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                            subtitle: Text(FFLocalizations.of(context).getText('txt_0da7c24afa41c0f8', fallback: '30 min • Premier rendez-vous ou suivi', variables: {}), style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                            trailing: Icon(Icons.medical_services, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                            tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                            dense: false,
                            contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                          )),
                        ),
                    ),
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: FlutterFlowTheme.of(context).secondaryBackground,
                      elevation: 1.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                      child:
                        Padding(padding: EdgeInsets.all(12.0), child:
                          FFAnimatedWidget(id: '293', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
                            Material(color: Colors.transparent, child: ListTile(
                              title: Text(FFLocalizations.of(context).getText('txt_0cda61ebf7ac832b', fallback: 'Bilan complet', variables: {}), style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                              subtitle: Text(FFLocalizations.of(context).getText('txt_61b542a967b29513', fallback: '60 min • Examen approfondi', variables: {}), style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                              trailing: Icon(Icons.assignment, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                              tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                              dense: false,
                              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                            )),
                          ),
                        ),
                    ),
                    FFAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), elevation: 0.0, durationTextStyle: FlutterFlowTheme.of(context).labelMedium, fillColor: FlutterFlowTheme.of(context).secondaryBackground, playbackButtonColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate),
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: FlutterFlowTheme.of(context).secondaryBackground,
                      elevation: 1.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                      child:
                        Padding(padding: EdgeInsets.all(12.0), child:
                          Material(color: Colors.transparent, child: ListTile(
                            title: Text(FFLocalizations.of(context).getText('txt_43d6b78b31a004a0', fallback: 'Urgence', variables: {}), style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                            subtitle: Text(FFLocalizations.of(context).getText('txt_886fd9a750aec541', fallback: '15 min • Créneau prioritaire', variables: {}), style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                            trailing: Icon(Icons.bolt, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                            tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                            dense: false,
                            contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                          )),
                        ),
                    ),
                  ].divide(SizedBox(height: 16.0)),
                ),
              ),
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Text(FFLocalizations.of(context).getText('txt_3d58dee72d4e0c27', fallback: 'Hello World', variables: {}),
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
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
                          FFButtonWidget(
                            onPressed: () async {
                            },
                            text: FFLocalizations.of(context).getText('txt_0312976fe9da5951', fallback: 'Button', variables: {}),
                            options: FFButtonOptions(
                              iconPadding: EdgeInsets.all(0.0),
                              height: 40.0,
                              padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                              color: FlutterFlowTheme.of(context).primary,
                              textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                              elevation: 0.0,
                              borderRadius: BorderRadius.circular(8.0),
                            ),
                          ),
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 100.0,
                                height: 100.0,
                                decoration: BoxDecoration(
                                  color: FlutterFlowTheme.of(context).secondaryBackground,
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Row(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Column(
                                        mainAxisSize: MainAxisSize.max,
                                        mainAxisAlignment: MainAxisAlignment.start,
                                        crossAxisAlignment: CrossAxisAlignment.start,
                                        children: <Widget>[
                                          ListView(
                                            padding: EdgeInsets.zero,
                                            primary: false,
                                            shrinkWrap: true,
                                            scrollDirection: Axis.vertical,
                                            children: <Widget>[
                                              Card(
                                                clipBehavior: Clip.antiAliasWithSaveLayer,
                                                color: FlutterFlowTheme.of(context).secondaryBackground,
                                                elevation: 2.0,
                                                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                                                child:
                                                  Padding(padding: EdgeInsets.all(12.0), child:
                                                    Stack(
                                                      alignment: AlignmentDirectional(-1.0, -1.0),
                                                      children: <Widget>[
                                                        GridView(
                                                          padding: EdgeInsets.zero,
                                                          gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                                                          shrinkWrap: true,
                                                          children: <Widget>[
                                                            Spacer(flex: 1),
                                                            Divider(height: 2.0, thickness: 1.0, color: FlutterFlowTheme.of(context).alternate),
                                                            Container(
                                                              height: 300.0,
                                                              child: Stack(
                                                                children: [
                                                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                                                                    PageView(
                                                                      controller: _ffPageControllers['318'] ??= PageController(initialPage: 0),
                                                                      onPageChanged: (_) => safeSetState(() {}),
                                                                      scrollDirection: Axis.horizontal,
                                                                      children: [
                                                                        DefaultTabController(
                                                                          length: 2,
                                                                          initialIndex: 0,
                                                                          child: Column(
                                                                            children: [
                                                                              Align(
                                                                                alignment: Alignment(0.0, 0),
                                                                                child: TabBar(
                                                                                  labelColor: FlutterFlowTheme.of(context).primaryText,
                                                                                  unselectedLabelColor: FlutterFlowTheme.of(context).secondaryText,
                                                                                  labelStyle: FlutterFlowTheme.of(context).titleMedium,
                                                                                  unselectedLabelStyle: FlutterFlowTheme.of(context).titleMedium,
                                                                                  indicatorColor: FlutterFlowTheme.of(context).primary,
                                                                                  padding: EdgeInsets.all(4.0),
                                                                                  tabs: [
                                                                                    Tab(
                                                                                      text: 'Tab 1',
                                                                                    ),
                                                                                    Tab(
                                                                                      text: 'Tab 2',
                                                                                    ),
                                                                                  ],
                                                                                  onTap: (i) async {
                                                                                    [
                                                                                      () async {
                                                                                      },
                                                                                      () async {
                                                                                      },
                                                                                    ][i]();
                                                                                  },
                                                                                ),
                                                                              ),
                                                                              Expanded(
                                                                                child: TabBarView(
                                                                                  children: [
                                                                                    SizedBox(height: 40.0, child: VerticalDivider(thickness: 1.0, color: FlutterFlowTheme.of(context).alternate)),
                                                                                    Container(
                                                                                      child: ExpandableNotifier(
                                                                                        controller: _ffExpandableControllers['321'] ??= ExpandableController(initialExpanded: false),
                                                                                        child: ExpandablePanel(
                                                                                          header: Text(FFLocalizations.of(context).getText('txt_0bcf244d67e407c2', fallback: 'Expandable header', variables: {}), style: FlutterFlowTheme.of(context).titleMedium),
                                                                                          collapsed: Container(),
                                                                                          expanded: Column(
                                                                                            mainAxisSize: MainAxisSize.min,
                                                                                            children: <Widget>[
                                                                                              Wrap(spacing: 8.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                                                                                children: <Widget>[
                                                                                                  Container(
                                                                                                    width: double.infinity,
                                                                                                    height: 180.0,
                                                                                                    child: CarouselSlider(
                                                                                                      items:
                                                                                                        [
                                                                                                          ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/10/600',
                                                                                                            width: double.infinity,
                                                                                                            height: double.infinity,
                                                                                                            fit: BoxFit.cover,
                                                                                                          )),
                                                                                                          ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/11/600',
                                                                                                            width: double.infinity,
                                                                                                            height: double.infinity,
                                                                                                            fit: BoxFit.cover,
                                                                                                          )),
                                                                                                          ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/12/600',
                                                                                                            width: double.infinity,
                                                                                                            height: double.infinity,
                                                                                                            fit: BoxFit.cover,
                                                                                                          )),
                                                                                                          [
                                                                                                            Text(FFLocalizations.of(context).getText('txt_5842d8fe7282a548', fallback: 'Shown when the condition is true', variables: {}),
                                                                                                              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                                                                                                            ),
                                                                                                            Form(
                                                                                                              key: _ffFormKeys['333'] ??= GlobalKey<FormState>(),
                                                                                                              autovalidateMode: AutovalidateMode.disabled,
                                                                                                              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                                                                                                                children: <Widget>[
                                                                                                                  TextFormField(
                                                                                                                    initialValue: (_ffValues['330'] ?? '').toString(),
                                                                                                                    focusNode: _ffFocus['330'],
                                                                                                                    onChanged: (v) async {
safeSetState(() { _ffValues['330'] = v; });
},
                                                                                                                    obscureText: false,
                                                                                                                    decoration: InputDecoration(
                                                                                                                      labelText: FFLocalizations.of(context).getText('txt_ef49aec68fd1dc66', fallback: 'Name', variables: {}),
                                                                                                                      labelStyle: FlutterFlowTheme.of(context).labelMedium,
                                                                                                                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                                                                                                                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                                                                                                                      filled: true,
                                                                                                                      fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                                                                                                                    ),
                                                                                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                                                                                                                  ),
                                                                                                                  TextFormField(
                                                                                                                    initialValue: (_ffValues['331'] ?? '').toString(),
                                                                                                                    focusNode: _ffFocus['331'],
                                                                                                                    onChanged: (v) async {
safeSetState(() { _ffValues['331'] = v; });
},
                                                                                                                    obscureText: false,
                                                                                                                    decoration: InputDecoration(
                                                                                                                      labelText: FFLocalizations.of(context).getText('txt_d1f44f1a8bc20e67', fallback: 'Email', variables: {}),
                                                                                                                      labelStyle: FlutterFlowTheme.of(context).labelMedium,
                                                                                                                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                                                                                                                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                                                                                                                      filled: true,
                                                                                                                      fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                                                                                                                    ),
                                                                                                                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                                                                                                                  ),
                                                                                                                  FFButtonWidget(
                                                                                                                    onPressed: () async {
                                                                                                                    },
                                                                                                                    text: FFLocalizations.of(context).getText('txt_b3d4f79d9d8b71e5', fallback: 'Submit', variables: {}),
                                                                                                                    options: FFButtonOptions(
                                                                                                                      iconPadding: EdgeInsets.all(0.0),
                                                                                                                      width: double.infinity,
                                                                                                                      height: 40.0,
                                                                                                                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                                                                                      color: FlutterFlowTheme.of(context).primary,
                                                                                                                      textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                                                                                                                      elevation: 0.0,
                                                                                                                      borderRadius: BorderRadius.circular(8.0),
                                                                                                                    ),
                                                                                                                  ),
                                                                                                                  ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: 4.0, sigmaY: 4.0),
                                                                                                                    child:
                                                                                                                      const SizedBox(),
                                                                                                                  ),
                                                                                                                ].divide(SizedBox(height: 12.0)),
                                                                                                              ),
                                                                                                            ),
                                                                                                          ][0],
                                                                                                        ],
                                                                                                      carouselController: _ffCarouselControllers['326'] ??= CarouselSliderController(),
                                                                                                      options: CarouselOptions(
                                                                                                        initialPage: 1,
                                                                                                        viewportFraction: 0.5,
                                                                                                        disableCenter: true,
                                                                                                        enlargeCenterPage: true,
                                                                                                        enlargeFactor: 0.25,
                                                                                                        enableInfiniteScroll: true,
                                                                                                        scrollDirection: Axis.horizontal,
                                                                                                        autoPlay: false,
                                                                                                      ),
                                                                                                    ),
                                                                                                  ),
                                                                                                ],
                                                                                              ),
                                                                                            ],
                                                                                          ),
                                                                                          theme: ExpandableThemeData(
                                                                                            tapHeaderToExpand: true,
                                                                                            tapBodyToExpand: false,
                                                                                            tapBodyToCollapse: false,
                                                                                            headerAlignment: ExpandablePanelHeaderAlignment.center,
                                                                                            hasIcon: true,
                                                                                            expandIcon: Icons.expand_more,
                                                                                            collapseIcon: Icons.expand_less,
                                                                                          ),
                                                                                        ),
                                                                                      ),
                                                                                    ),
                                                                                  ],
                                                                                ),
                                                                              ),
                                                                            ],
                                                                          ),
                                                                        ),
                                                                      ],
                                                                    ),
                                                                  ),
                                                                  Align(alignment: AlignmentDirectional(-1.0, 1.0), child: Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 16.0), child:
                                                                    smooth_page_indicator.SmoothPageIndicator(
                                                                      controller: _ffPageControllers['318'] ??= PageController(initialPage: 0),
                                                                      count: 1,
                                                                      axisDirection: Axis.horizontal,
                                                                      onDotClicked: (i) async {
                                                                        await _ffPageControllers['318']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                                                                        safeSetState(() {});
                                                                      },
                                                                      effect: smooth_page_indicator.ExpandingDotsEffect(
                                                                        expansionFactor: 3.0,
                                                                        spacing: 8.0,
                                                                        radius: 16.0,
                                                                        dotWidth: 16.0,
                                                                        dotHeight: 8.0,
                                                                        dotColor: FlutterFlowTheme.of(context).accent1,
                                                                        activeDotColor: FlutterFlowTheme.of(context).primary,
                                                                        paintStyle: PaintingStyle.fill,
                                                                      ),
                                                                    ),
                                                                  )),
                                                                ],
                                                              ),
                                                            ),
                                                          ],
                                                        ),
                                                      ],
                                                    ),
                                                  ),
                                              ),
                                            ].divide(SizedBox(height: 8.0)),
                                          ),
                                        ],
                                      ),
                                    ],
                                  ),
                              ),
                            ],
                          ),
                        ],
                      ),
                    ],
                  ),
                ],
              ),
              Container(width: 370.0, height: 230.0, color: null, child: BarChart(BarChartData(barTouchData: BarTouchData(enabled: false), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 4.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 1, barRods: [BarChartRodData(toY: 7.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 2, barRods: [BarChartRodData(toY: 3.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 3, barRods: [BarChartRodData(toY: 8.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 4, barRods: [BarChartRodData(toY: 6.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 5, barRods: [BarChartRodData(toY: 9.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)])]))),
              FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['336'] = range; })),
              Container(width: 370.0, height: 230.0, color: null, child: BarChart(BarChartData(barTouchData: BarTouchData(enabled: false), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 4.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 1, barRods: [BarChartRodData(toY: 7.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 2, barRods: [BarChartRodData(toY: 3.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 3, barRods: [BarChartRodData(toY: 8.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 4, barRods: [BarChartRodData(toY: 6.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 5, barRods: [BarChartRodData(toY: 9.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)])]))),
              FlutterFlowDataTable<dynamic>(
                controller: _ffDataTableControllers['338'] ??= FlutterFlowDataTableController<dynamic>(),
                data: List.generate(4, (index) => index),
                columnsBuilder: (onSortChanged) => [
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(FFLocalizations.of(context).getText('txt_ef49aec68fd1dc66', fallback: 'Name', variables: {}),
                          style: FlutterFlowTheme.of(context).labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(FFLocalizations.of(context).getText('txt_ca7fed2bef53cb99', fallback: 'Role', variables: {}),
                          style: FlutterFlowTheme.of(context).labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(FFLocalizations.of(context).getText('txt_ad3e3c8146fc920f', fallback: 'Status', variables: {}),
                          style: FlutterFlowTheme.of(context).labelLarge,
                        ),
                    ),
                  ),
                ],
                dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
                  color: MaterialStateProperty.all(index % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                  selected: selected,
                  onSelectChanged: onSelectChanged,
                  cells: [
                    Text(FFLocalizations.of(context).getText('txt_422eefcc902aa54e', fallback: 'Edit Column 1', variables: {}),
                      style: FlutterFlowTheme.of(context).bodyMedium,
                    ),
                    Text(FFLocalizations.of(context).getText('txt_422eeecc902aa39b', fallback: 'Edit Column 2', variables: {}),
                      style: FlutterFlowTheme.of(context).bodyMedium,
                    ),
                    Text(FFLocalizations.of(context).getText('txt_422eedcc902aa1e8', fallback: 'Edit Column 3', variables: {}),
                      style: FlutterFlowTheme.of(context).bodyMedium,
                    ),
                  ].map((c) => DataCell(c)).toList(),
                ),
                paginated: true,
                selectable: false,
                hidePaginator: false,
                showFirstLastButtons: false,
                headingRowHeight: 56.0,
                dataRowHeight: 48.0,
                columnSpacing: 20.0,
                headingRowColor: FlutterFlowTheme.of(context).primary,
                borderRadius: BorderRadius.circular(8.0),
                addHorizontalDivider: true,
                addTopAndBottomDivider: false,
                hideDefaultHorizontalDivider: true,
                horizontalDividerColor: FlutterFlowTheme.of(context).secondaryBackground,
                horizontalDividerThickness: 1.0,
                addVerticalDivider: false,
              ),
              FFChat(hintText: 'Type message here', bubbleColor: FlutterFlowTheme.of(context).primary, height: 420.0),
              ListTile(leading: CircleAvatar(child: Text('S')), title: Text(FFLocalizations.of(context).getText('txt_9836be19fa8f043c', fallback: 'Sam', variables: {}), style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text(FFLocalizations.of(context).getText('txt_c296940649d5a349', fallback: 'See you tomorrow!', variables: {})), trailing: const Text('12:30'), tileColor: FlutterFlowTheme.of(context).secondaryBackground),
              FFAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), elevation: 0.0, durationTextStyle: FlutterFlowTheme.of(context).labelMedium, fillColor: FlutterFlowTheme.of(context).secondaryBackground, playbackButtonColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate),
              Text(pageField1,
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              Container(
                width: 100.0,
                height: 100.0,
                decoration: BoxDecoration(
                  color: FlutterFlowTheme.of(context).secondaryBackground,
                ),
                alignment: AlignmentDirectional(0.0, 0.0),
                child:
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: FlutterFlowTheme.of(context).secondaryBackground,
                    elevation: 2.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  ),
              ),
              ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
                width: 300.0,
                height: 200.0,
                fit: BoxFit.cover,
              )),
              Container(
                width: 100.0,
                height: 100.0,
                decoration: BoxDecoration(
                  color: FlutterFlowTheme.of(context).secondaryBackground,
                ),
                alignment: AlignmentDirectional(0.0, 0.0),
                child:
                  Container(
                    width: 100.0,
                    height: 100.0,
                    decoration: BoxDecoration(
                      color: FlutterFlowTheme.of(context).secondaryBackground,
                    ),
                    alignment: AlignmentDirectional(0.0, 0.0),
                    child:
                      Text(FFLocalizations.of(context).getText('txt_3d58dee72d4e0c27', fallback: 'Hello World', variables: {}),
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                  ),
              ),
            ],
          ),
        ),
        ),
      ),
    );
  }
}
