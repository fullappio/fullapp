import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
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
          title: Text('Page Title', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
              tileColor: FlutterFlowTheme.of(context).secondaryBackground,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: FlutterFlowTheme.of(context).headlineSmall.override(color: Color(0xFFFF5722), fontSize: 22.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis),
              subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText, decoration: TextDecoration.underline, letterSpacing: 0.5)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
              tileColor: Color(0xFF123456),
              dense: true,
              contentPadding: EdgeInsetsDirectional.fromSTEB(16.0, 4.0, 8.0, 2.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0))),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
              tileColor: FlutterFlowTheme.of(context).secondaryBackground,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((FFAppState().value).toDouble())),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
              tileColor: FlutterFlowTheme.of(context).secondaryBackground,
              dense: false,
              contentPadding: EdgeInsets.all(10.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular((FFAppState().value).toDouble()), topRight: Radius.circular(6.0), bottomLeft: Radius.circular(6.0), bottomRight: Radius.circular(6.0))),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
              leading: Icon(Icons.home),
              trailing: Icon(Icons.star, color: Color(0x80112233), size: 30.0),
              tileColor: FlutterFlowTheme.of(context).secondaryBackground,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
              tileColor: Colors.transparent,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text(FFAppState().name, style: FlutterFlowTheme.of(context).titleLarge.override(fontSize: FFAppState().value, color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text((FFAppState().count).toString(), style: FlutterFlowTheme.of(context).labelMedium.override(color: FFAppState().tint)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: FFAppState().tint, size: 24.0),
              tileColor: FFAppState().tint,
              dense: FFAppState().flag,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
              subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: FFAppState().tint, size: 24.0),
              tileColor: FlutterFlowTheme.of(context).secondaryBackground,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.25,
                children: [
                  SlidableAction(
                    label: 'Delete',
                    backgroundColor: FlutterFlowTheme.of(context).error,
                    icon: Icons.delete_outline_rounded,
                    onPressed: (_) { print('SlidableActionWidget pressed ...'); },
                  ),
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                  subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                  tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                ),
              ),
            ),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.5,
                children: [
                  SlidableAction(
                    label: 'Delete',
                    backgroundColor: FlutterFlowTheme.of(context).error,
                    icon: Icons.delete_outline_rounded,
                    onPressed: (_) async {
                      ScaffoldMessenger.of(context).hideCurrentSnackBar();
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(content: Text('Deleted'), duration: Duration(milliseconds: 4000)),
                      );
                      context.safePop();
                    },
                  ),
                  SlidableAction(
                    label: 'Archive',
                    backgroundColor: Color(0xFF123456),
                    onPressed: (_) { print('Archive action pressed ...'); },
                  ),
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                  subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                  tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                ),
              ),
            ),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.25,
                children: [
                  SlidableAction(
                    label: FFAppState().name,
                    backgroundColor: FFAppState().tint,
                    icon: Icons.delete_outline_rounded,
                    onPressed: (_) { print('SlidableActionWidget pressed ...'); },
                  ),
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text(FFAppState().name, style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                  subtitle: Text((FFAppState().count).toString(), style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                  tileColor: FFAppState().tint,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((FFAppState().value).toDouble())),
                ),
              ),
            ),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.25,
                children: [
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                  subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                  tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                ),
              ),
            ),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.25,
                children: [
                  SlidableAction(
                    label: 'Delete',
                    backgroundColor: FlutterFlowTheme.of(context).error,
                    icon: Icons.delete_outline_rounded,
                    onPressed: (_) { print('SlidableActionWidget pressed ...'); },
                  ),
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text('Title', style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).primaryText)),
                  trailing: Icon(Icons.arrow_forward_ios, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                  tileColor: Colors.transparent,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                ),
              ),
            ),
            InkWell(
              onTap: () async {
                context.safePop();
              },
              child:
              Slidable(
                endActionPane: ActionPane(
                  motion: const ScrollMotion(),
                  extentRatio: 0.75,
                  children: [
                    SlidableAction(
                      label: 'Delete',
                      backgroundColor: FlutterFlowTheme.of(context).error,
                      icon: Icons.delete_outline_rounded,
                      onPressed: (_) { print('SlidableActionWidget pressed ...'); },
                    ),
                    SlidableAction(
                      label: 'Don\'t',
                      backgroundColor: FlutterFlowTheme.of(context).error,
                      icon: Icons.delete_outline_rounded,
                      onPressed: (_) { print('SlidableActionWidget pressed ...'); },
                    ),
                    SlidableAction(
                      label: 'Delete',
                      backgroundColor: FlutterFlowTheme.of(context).error,
                      icon: Icons.delete_outline_rounded,
                      onPressed: (_) { print('SlidableActionWidget pressed ...'); },
                    ),
                  ],
                ),
                child: Material(
                  color: Colors.transparent,
                  child: ListTile(
                    title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  ),
                ),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
