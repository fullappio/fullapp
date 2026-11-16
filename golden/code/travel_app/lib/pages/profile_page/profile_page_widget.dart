import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/price_tag_widget.dart';
import '/pages/home_page/home_page_widget.dart';
import '/pages/saved_page/saved_page_widget.dart';
import '/pages/destination_details/destination_details_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class ProfilePageWidget extends StatefulWidget {
  const ProfilePageWidget({super.key});


  static String routeName = 'ProfilePage';
  static String routePath = '/profilePage';

  @override
  State<ProfilePageWidget> createState() => _ProfilePageWidgetState();
}

class _ProfilePageWidgetState extends State<ProfilePageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {};
  final Map<String, FocusNode> _ffFocus = {};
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
          title: Text('ProfilePage', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 24.0, 16.0, 16.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Container(width: 96.0, height: 96.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                child: Image.network('https://picsum.photos/seed/5/600', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))),
              ),
              Text('Alex Doe',
                style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
              Text('alex@example.com',
                style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText),
              ),
              Divider(height: 2.0, thickness: 1.0, color: FlutterFlowTheme.of(context).alternate),
              Material(color: Colors.transparent, child: ListTile(
                title: Text('Edit profile', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                subtitle: Text('Name, photo and bio', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                trailing: Icon(Icons.person, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                dense: false,
                contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
              )),
              Material(color: Colors.transparent, child: ListTile(
                title: Text('Notifications', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                subtitle: Text('Choose what you hear about', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                trailing: Icon(Icons.notifications, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                dense: false,
                contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
              )),
              Material(color: Colors.transparent, child: ListTile(
                title: Text('Log out', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                trailing: Icon(Icons.logout, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                dense: false,
                contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
              )),
            ].divide(SizedBox(height: 12.0)),
          ),
        ),
        ),
      ),
    );
  }
}
