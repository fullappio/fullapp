import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class SavedPage extends StatefulWidget {
  const SavedPage({super.key});


  static String routeName = 'SavedPage';
  static String routePath = '/savedPage';

  @override
  State<SavedPage> createState() => _SavedPageState();
}

class _SavedPageState extends State<SavedPage> {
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
          automaticallyImplyLeading: false,
          title: Text('SavedPage', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsets.all(16.0), child:
          ListView(
            padding: EdgeInsets.zero,
            primary: false,
            shrinkWrap: true,
            scrollDirection: Axis.vertical,
            children: <Widget>[
              Card(
                clipBehavior: Clip.antiAliasWithSaveLayer,
                color: AppTheme.of(context).secondaryBackground,
                elevation: 2.0,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                child:
                  Padding(padding: EdgeInsets.all(12.0), child:
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Expanded(flex: 1, child:
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                            Column(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Text('Item 1',
                                  style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText),
                                ),
                                Text('A short description',
                                  style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText),
                                ),
                              ].divide(SizedBox(height: 4.0)),
                            ),
                          ),
                        ),
                        Icon(Icons.chevron_right, color: AppTheme.of(context).secondaryText, size: 24.0),
                      ],
                    ),
                  ),
              ),
              ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
                width: 64.0,
                height: 64.0,
                fit: BoxFit.cover,
              )),
              Card(
                clipBehavior: Clip.antiAliasWithSaveLayer,
                color: AppTheme.of(context).secondaryBackground,
                elevation: 2.0,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                child:
                  Padding(padding: EdgeInsets.all(12.0), child:
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/2/600',
                          width: 64.0,
                          height: 64.0,
                          fit: BoxFit.cover,
                        )),
                        Expanded(flex: 1, child:
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                            Column(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Text('Item 2',
                                  style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText),
                                ),
                                Text('A short description',
                                  style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText),
                                ),
                              ].divide(SizedBox(height: 4.0)),
                            ),
                          ),
                        ),
                        Icon(Icons.chevron_right, color: AppTheme.of(context).secondaryText, size: 24.0),
                      ],
                    ),
                  ),
              ),
              Card(
                clipBehavior: Clip.antiAliasWithSaveLayer,
                color: AppTheme.of(context).secondaryBackground,
                elevation: 2.0,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                child:
                  Padding(padding: EdgeInsets.all(12.0), child:
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/3/600',
                          width: 64.0,
                          height: 64.0,
                          fit: BoxFit.cover,
                        )),
                        Expanded(flex: 1, child:
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                            Column(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Text('Item 3',
                                  style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText),
                                ),
                                Text('A short description',
                                  style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText),
                                ),
                              ].divide(SizedBox(height: 4.0)),
                            ),
                          ),
                        ),
                        Icon(Icons.chevron_right, color: AppTheme.of(context).secondaryText, size: 24.0),
                      ],
                    ),
                  ),
              ),
              Card(
                clipBehavior: Clip.antiAliasWithSaveLayer,
                color: AppTheme.of(context).secondaryBackground,
                elevation: 2.0,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                child:
                  Padding(padding: EdgeInsets.all(12.0), child:
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/4/600',
                          width: 64.0,
                          height: 64.0,
                          fit: BoxFit.cover,
                        )),
                        Expanded(flex: 1, child:
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                            Column(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Text('Item 4',
                                  style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText),
                                ),
                                Text('A short description',
                                  style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText),
                                ),
                              ].divide(SizedBox(height: 4.0)),
                            ),
                          ),
                        ),
                        Icon(Icons.chevron_right, color: AppTheme.of(context).secondaryText, size: 24.0),
                      ],
                    ),
                  ),
              ),
              Card(
                clipBehavior: Clip.antiAliasWithSaveLayer,
                color: AppTheme.of(context).secondaryBackground,
                elevation: 2.0,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                child:
                  Padding(padding: EdgeInsets.all(12.0), child:
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/5/600',
                          width: 64.0,
                          height: 64.0,
                          fit: BoxFit.cover,
                        )),
                        Expanded(flex: 1, child:
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                            Column(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Text('Item 5',
                                  style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText),
                                ),
                                Text('A short description',
                                  style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText),
                                ),
                              ].divide(SizedBox(height: 4.0)),
                            ),
                          ),
                        ),
                        Icon(Icons.chevron_right, color: AppTheme.of(context).secondaryText, size: 24.0),
                      ],
                    ),
                  ),
              ),
            ].divide(SizedBox(height: 12.0)),
          ),
        ),
        ),
      ),
    );
  }
}
