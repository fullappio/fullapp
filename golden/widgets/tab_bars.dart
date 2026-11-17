import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/tabs_card_widget.dart';
import '/flutter_flow/flutter_flow_button_tabbar.dart';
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
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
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
                        tabs: [
                          Tab(
                            text: 'Tab 1',
                            icon: Icon(Icons.home, size: 24.0),
                          ),
                          Row(
                            mainAxisAlignment: MainAxisAlignment.center,
                            children: [
                              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 8.0, 0.0), child: Icon(Icons.star, color: Color(0xFF103456), size: 18.0)),
                              Tab(text: 'Tab 2',),
                            ],
                          ),
                          Tab(
                            text: 'Tab 3',
                            icon: Icon(Icons.settings, size: 24.0),
                            iconMargin: EdgeInsetsDirectional.fromSTEB(0.0, 4.0, 0.0, 0.0),
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                              ScaffoldMessenger.of(context).hideCurrentSnackBar();
                              ScaffoldMessenger.of(context).showSnackBar(
                                SnackBar(content: Text('first'), duration: Duration(milliseconds: 4000)),
                              );
                            },
                            () async {
                            },
                            () async {
                              context.safePop();
                            },
                          ][i]();
                        },
                      ),
                    ),
                    Expanded(
                      child: TabBarView(
                        children: [
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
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
                        tabs: [
                          Row(
                            mainAxisAlignment: MainAxisAlignment.center,
                            children: [
                              Icon(Icons.add, size: 24.0),
                              Tab(text: 'Tab 1',),
                            ],
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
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
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Text('Hello World',
                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                              ),
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
                initialIndex: 0,
                child: Column(
                  children: [
                    Expanded(
                      child: TabBarView(
                        children: [
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                    Align(
                      alignment: Alignment(1.0, 0),
                      child: FlutterFlowButtonTabBar(
                        useToggleButtonStyle: false,
                        isScrollable: true,
                        labelColor: FlutterFlowTheme.of(context).primaryText,
                        unselectedLabelColor: FlutterFlowTheme.of(context).secondaryText,
                        labelStyle: FlutterFlowTheme.of(context).titleMedium,
                        unselectedLabelStyle: FlutterFlowTheme.of(context).titleMedium,
                        backgroundColor: Color(0xFF403456),
                        unselectedBackgroundColor: FlutterFlowTheme.of(context).secondaryBackground,
                        borderColor: Color(0xFF503456),
                        unselectedBorderColor: Colors.transparent,
                        borderWidth: 1.5,
                        borderRadius: 20.0,
                        elevation: 2.0,
                        buttonMargin: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0),
                        tabs: [
                          Tab(
                            text: 'Tab 1',
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
                            () async {
                            },
                            () async {
                            },
                          ][i]();
                        },
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
                initialIndex: 2,
                child: Column(
                  children: [
                    Align(
                      alignment: Alignment(0.0, 0),
                      child: FlutterFlowButtonTabBar(
                        useToggleButtonStyle: true,
                        labelColor: FlutterFlowTheme.of(context).primaryText,
                        unselectedLabelColor: FlutterFlowTheme.of(context).secondaryText,
                        labelStyle: FlutterFlowTheme.of(context).titleMedium,
                        unselectedLabelStyle: FlutterFlowTheme.of(context).titleMedium,
                        backgroundColor: FlutterFlowTheme.of(context).accent1,
                        unselectedBackgroundColor: FlutterFlowTheme.of(context).alternate,
                        borderColor: FlutterFlowTheme.of(context).primary,
                        unselectedBorderColor: FlutterFlowTheme.of(context).alternate,
                        borderWidth: 2.0,
                        borderRadius: 8.0,
                        elevation: 0.0,
                        buttonMargin: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),
                        tabs: [
                          Tab(
                            text: 'Tab 1',
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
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
                        physics: const NeverScrollableScrollPhysics(),
                        children: [
                          KeepAliveWidgetWrapper(
                            builder: (context) =>
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: <Widget>[
                                ],
                              ),
                          ),
                          KeepAliveWidgetWrapper(
                            builder: (context) =>
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: <Widget>[
                                ],
                              ),
                          ),
                          KeepAliveWidgetWrapper(
                            builder: (context) =>
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: <Widget>[
                                ],
                              ),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
                initialIndex: 1,
                child: Column(
                  children: [
                    Align(
                      alignment: Alignment(-1.0, 0),
                      child: TabBar(
                        isScrollable: true,
                        tabAlignment: TabAlignment.start,
                        labelColor: Color(0xFF603456),
                        unselectedLabelColor: Color(0xFF703456),
                        labelPadding: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0),
                        labelStyle: FlutterFlowTheme.of(context).bodyLarge.override(fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(1.0, 2.0), blurRadius: 3.0)]),
                        unselectedLabelStyle: FlutterFlowTheme.of(context).labelMedium.override(fontFamily: 'Roboto', fontWeight: FontWeight.w300, fontSize: 12.0, letterSpacing: 0.25, lineHeight: 1.20, shadows: [Shadow(color: Color(0x40000000), offset: Offset(0.0, 1.0), blurRadius: 2.0), Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]),
                        indicatorColor: Color(0xFF803456),
                        indicatorWeight: 3.0,
                        padding: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 4.0),
                        tabs: [
                          Tab(
                            text: 'Tab 1',
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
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
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
                initialIndex: 0,
                child: Column(
                  children: [
                    Align(
                      alignment: Alignment(0.0, 0),
                      child: TabBar(
                        labelColor: FlutterFlowTheme.of(context).primaryText,
                        unselectedLabelColor: FlutterFlowTheme.of(context).secondaryText,
                        labelStyle: FlutterFlowTheme.of(context).titleMedium.override(fontSize: 15.0, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough])),
                        unselectedLabelStyle: FlutterFlowTheme.of(context).titleMedium.override(fontSize: 15.0, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough])),
                        indicatorColor: FlutterFlowTheme.of(context).primary,
                        tabs: [
                          Tab(
                            text: 'Tab 1',
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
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
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
                initialIndex: 0,
                child: Column(
                  children: [
                    Align(
                      alignment: Alignment(0.0, 0),
                      child: TabBar(
                        labelColor: FlutterFlowTheme.of(context).primaryText,
                        unselectedLabelColor: FlutterFlowTheme.of(context).secondaryText,
                        labelStyle: FlutterFlowTheme.of(context).titleMedium.override(fontWeight: FontWeight.w600),
                        unselectedLabelStyle: FlutterFlowTheme.of(context).titleMedium.override(fontWeight: FontWeight.w400),
                        indicatorColor: FlutterFlowTheme.of(context).primary,
                        tabs: [
                          Tab(
                            text: 'Tab 1',
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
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
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
                initialIndex: (FFAppState().count).toInt().clamp(0, 2),
                child: Column(
                  children: [
                    Align(
                      alignment: Alignment(0.0, 0),
                      child: TabBar(
                        labelColor: FFAppState().tint,
                        unselectedLabelColor: FFAppState().tint,
                        labelStyle: FlutterFlowTheme.of(context).titleMedium.override(fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()),
                        unselectedLabelStyle: FlutterFlowTheme.of(context).titleMedium.override(fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()),
                        indicatorColor: FFAppState().tint,
                        indicatorWeight: (FFAppState().count).toDouble(),
                        tabs: [
                          Tab(
                            text: FFAppState().name,
                          ),
                          Tab(
                            text: (FFAppState().value).toString(),
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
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
                        physics: (FFAppState().flag) ? const NeverScrollableScrollPhysics() : null,
                        children: [
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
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
                        tabs: [
                          Tab(
                            text: 'Tab 1',
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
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
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Container(),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 0,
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
                        tabs: [
                        ],
                        onTap: (i) async {
                          [
                          ][i]();
                        },
                      ),
                    ),
                    Expanded(
                      child: TabBarView(
                        children: [
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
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
                        tabs: [
                          Tab(
                            text: '',
                            icon: Icon(Icons.star, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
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
                          const SizedBox(),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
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
