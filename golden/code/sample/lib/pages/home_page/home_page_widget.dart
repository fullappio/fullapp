import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/price_tag_widget.dart';
import '/pages/saved_page/saved_page_widget.dart';
import '/pages/profile_page/profile_page_widget.dart';
import '/pages/destination_details/destination_details_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePageWidget extends StatefulWidget {
  const HomePageWidget({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePageWidget> createState() => _HomePageWidgetState();
}

class _HomePageWidgetState extends State<HomePageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'8': '', '9': ''};
  final Map<String, FocusNode> _ffFocus = {'8': FocusNode()};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    ffVariableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() {
    super.initState();
    ffVariableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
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
          title: Text('Explore', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsets.all(16.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Text('Hi ${FFAppState().userName}, where to next?',
                style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              TextFormField(
                initialValue: (_ffValues['8'] ?? '').toString(),
                focusNode: _ffFocus['8'],
                onChanged: (v) async {
safeSetState(() { _ffValues['8'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: 'Search destinations',
                  labelStyle: FlutterFlowTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                  prefixIcon: Icon(Icons.search),
                ),
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              FlutterFlowChoiceChips(options: [ChipData('Beaches'), ChipData('Cities'), ChipData('Mountains')], onChanged: (val) async {
safeSetState(() { _ffValues['9'] = val; });
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: ['Option 1'], alignment: WrapAlignment.start, selectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).primary, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).info)), unselectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: FlutterFlowTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText))),
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  InkWell(
                    onTap: () async {
                      context.pushNamed(DestinationDetailsWidget.routeName);
                    },
                    child:
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: FlutterFlowTheme.of(context).secondaryBackground,
                      elevation: 0.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                      child:
                        Padding(padding: EdgeInsets.all(10.0), child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/12/600',
                                width: 72.0,
                                height: 72.0,
                                fit: BoxFit.cover,
                              )),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: <Widget>[
                                      Text('Harbor town',
                                        style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                                      ),
                                      Text('3 nights',
                                        style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                            ],
                          ),
                        ),
                    ),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(DestinationDetailsWidget.routeName);
                    },
                    child:
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: FlutterFlowTheme.of(context).secondaryBackground,
                      elevation: 0.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                      child:
                        Padding(padding: EdgeInsets.all(10.0), child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/20/600',
                                width: 72.0,
                                height: 72.0,
                                fit: BoxFit.cover,
                              )),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: <Widget>[
                                      Text('Alpine lodge',
                                        style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                                      ),
                                      Text('5 nights',
                                        style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                            ],
                          ),
                        ),
                    ),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(DestinationDetailsWidget.routeName);
                    },
                    child:
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: FlutterFlowTheme.of(context).secondaryBackground,
                      elevation: 0.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                      child:
                        Padding(padding: EdgeInsets.all(10.0), child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/28/600',
                                width: 72.0,
                                height: 72.0,
                                fit: BoxFit.cover,
                              )),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: <Widget>[
                                      Text('Old quarter',
                                        style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                                      ),
                                      Text('2 nights',
                                        style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText),
                                      ),
                                    ].divide(SizedBox(height: 4.0)),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                            ],
                          ),
                        ),
                    ),
                  ),
                ].divide(SizedBox(height: 12.0)),
              ),
            ].divide(SizedBox(height: 14.0)),
          ),
        ),
        ),
      ),
    );
  }
}
