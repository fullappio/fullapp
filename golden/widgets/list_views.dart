import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/item_divider_widget.dart';
import '/components/grip_widget.dart';
import '/components/no_items_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import '/flutter_flow/ff_builtin_enums.dart';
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

  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, ItemScrollController> _ffItemScrollControllers = {};
  final Map<String, ItemPositionsListener> _ffItemPositionsListeners = {};
  final Map<String, bool> _ffStartAtEndApplied = {};
  final Map<String, ScrollDirection> _ffScrollLastDirections = {};
  final Map<String, double> _ffScrollOffsets = {};
  final Map<String, double> _ffScrollMaxExtents = {};
  final Map<String, double> _ffScrollOffsetsRebuilt = {};
  final Map<String, FFScrollDirection> _ffScrollDirections = {};
  final Map<String, int> _ffFirstVisibleIndexes = {};
  final Map<String, int> _ffLastVisibleIndexes = {};
  final Map<String, List<int>> _ffVisibleIndexes = {};
  final Map<String, bool> _ffItemPositionsAttached = {};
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
            ListView(
              padding: EdgeInsets.zero,
              primary: false,
              shrinkWrap: true,
              scrollDirection: Axis.vertical,
              children: <Widget>[
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
              ].divide(SizedBox(height: 8.0)),
            ),
            ListView(
              padding: EdgeInsets.symmetric(horizontal: 12.0),
              shrinkWrap: false,
              scrollDirection: Axis.horizontal,
              children: <Widget>[
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
              ].divide(SizedBox(width: 12.0)),
            
reverse: true,
primary: true,
physics: const BouncingScrollPhysics(),
),
            ListView(
              padding: EdgeInsets.fromLTRB(0, 16.0, 0, 24.0),
              primary: false,
              shrinkWrap: true,
              scrollDirection: Axis.vertical,
              children: <Widget>[
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
              ],
            ),
            ListView(
              padding: EdgeInsets.fromLTRB(0, (FFAppState().value).toDouble(), 0, 4.0),
              primary: false,
              shrinkWrap: true,
              scrollDirection: Axis.vertical,
              children: <Widget>[
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
              ].divide(SizedBox(height: (FFAppState().value).toDouble())),
            ),
            ListView(
              padding: EdgeInsets.zero,
              primary: false,
              shrinkWrap: true,
              scrollDirection: Axis.vertical,
              children: <Widget>[
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
              ].divide(SizedBox(width: null, height: 12.0, child: ItemDividerWidget())),
            ),
            Builder(builder: (context) {
              final items9806 = ((FFAppState().items) as List? ?? const []);
              return ReorderableListView.builder(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                proxyDecorator: (Widget child, int index, Animation<double> animation) => Material(color: Colors.transparent, child: child),
                itemCount: items9806.length,
                itemBuilder: (context, itemIndex) {
                  final item = items9806[itemIndex];
                  return Container(
                    key: ValueKey("98060" + '_' + itemIndex.toString()),
                    child:
                      Text('Hello World',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                  );
                },
                onReorder: (int reorderableOldIndex, int reorderableNewIndex) async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Moved ${reorderableOldIndex} to ${reorderableNewIndex}'), duration: Duration(milliseconds: 4000)),
);
                },
              );
            }),
            Builder(
              builder: (context) {
                WidgetsBinding.instance.addPostFrameCallback((_) {
                  if (true && !(_ffStartAtEndApplied['9807'] ?? false) && (_ffScrollControllers['9807']?.hasClients ?? false)) {
                    _ffStartAtEndApplied['9807'] = true;
                    _ffScrollControllers['9807']!.jumpTo(_ffScrollControllers['9807']!.position.maxScrollExtent);
                  }
                });
                return
                  Builder(builder: (context) {
                    final items9807 = ((FFAppState().items) as List? ?? const []);
                    return ReorderableListView.builder(
                      padding: EdgeInsets.zero,
                      primary: false,
                      shrinkWrap: true,
                      scrollDirection: Axis.vertical,
                      scrollController: _ffScrollControllers['9807'] ??= ScrollController(),
                      proxyDecorator: (Widget child, int index, Animation<double> animation) => Material(color: Colors.transparent, child: child),
                      buildDefaultDragHandles: false,
                      itemCount: items9807.length,
                      itemBuilder: (context, itemIndex) {
                        final item = items9807[itemIndex];
                        return MouseRegion(
                          key: ValueKey("98070" + '_' + itemIndex.toString()),
                          cursor: SystemMouseCursors.grab,
                          child: ReorderableDragStartListener(
                            index: itemIndex,
                            child:
                              Text('Hello World',
                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                              ),
                          ),
                        );
                      },
                      onReorder: (int reorderableOldIndex, int reorderableNewIndex) async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Moved ${reorderableOldIndex} to ${reorderableNewIndex}'), duration: Duration(milliseconds: 4000)),
);
                      },
                    );
                  });
              },
            ),
            Builder(builder: (context) {
              final items9808 = ((FFAppState().items) as List? ?? const []);
              return ReorderableListView.builder(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                proxyDecorator: (Widget child, int index, Animation<double> animation) => Material(color: Colors.transparent, child: child),
                buildDefaultDragHandles: false,
                itemCount: items9808.length,
                itemBuilder: (context, itemIndex) {
                  final item = items9808[itemIndex];
                  return Stack(
                    key: ValueKey("98080" + '_' + itemIndex.toString()),
                    children: [
                      Text('Hello World',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                      Positioned.fill(
                        child: Align(
                          alignment: AlignmentDirectional.centerEnd,
                          child: MouseRegion(
                            cursor: SystemMouseCursors.grab,
                            child: ReorderableDragStartListener(
                              index: itemIndex,
                              child: GripWidget(),
                            ),
                          ),
                        ),
                      ),
                    ],
                  );
                },
                onReorder: (int reorderableOldIndex, int reorderableNewIndex) async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Moved ${reorderableOldIndex} to ${reorderableNewIndex}'), duration: Duration(milliseconds: 4000)),
);
                },
              );
            }),
            Builder(
              builder: (context) {
                WidgetsBinding.instance.addPostFrameCallback((_) {
                  if (true && !(_ffStartAtEndApplied['9809'] ?? false) && (_ffScrollControllers['9809']?.hasClients ?? false)) {
                    _ffStartAtEndApplied['9809'] = true;
                    _ffScrollControllers['9809']!.jumpTo(_ffScrollControllers['9809']!.position.maxScrollExtent);
                  }
                });
                return
                  ListView(
                    controller: _ffScrollControllers['9809'] ??= ScrollController(),
                    padding: EdgeInsets.zero,
                    primary: false,
                    shrinkWrap: true,
                    scrollDirection: Axis.vertical,
                    children: <Widget>[
                      Text('Hello World',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                      Text('Hello World',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                    ].divide(SizedBox(height: 8.0)),
                  );
              },
            ),
            NotificationListener<ScrollNotification>(
              onNotification: (notification) {
                if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction.ffScrollDirection != _ffScrollDirections['9810']) {
                  safeSetState(() => _ffScrollDirections['9810'] = notification.direction.ffScrollDirection);
                }
                if (notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentAfter <= 50.0 && notification.metrics.extentAfter <= notification.metrics.extentBefore) {
                  final scrollPixels = notification.metrics.pixels;
                  final scrollMaxExtent = notification.metrics.maxScrollExtent;
                  (() async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('At ${scrollPixels} of ${scrollMaxExtent}'), duration: Duration(milliseconds: 4000)),
);
                  })();
                }
                if (notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentBefore <= 50.0 && notification.metrics.extentBefore < notification.metrics.extentAfter) {
                  (() async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Top'), duration: Duration(milliseconds: 4000)),
);
                  })();
                }
                if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction != _ffScrollLastDirections['9810']) {
                  _ffScrollLastDirections['9810'] = notification.direction;
                  final scrollDirection = notification.direction.ffScrollDirection;
                  (() async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('${scrollDirection}'), duration: Duration(milliseconds: 4000)),
);
                  })();
                }
                return false;
              },
              child:
                ListView(
                  padding: EdgeInsets.zero,
                  primary: false,
                  shrinkWrap: true,
                  scrollDirection: Axis.vertical,
                  children: <Widget>[
                    Text('Hello World',
                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                    ),
                    Text('Hello World',
                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                    ),
                  ].divide(SizedBox(height: 8.0)),
                ),
            ),
            Builder(builder: (context) {
              final items9811 = ((FFAppState().items) as List? ?? const []);
              return ScrollablePositionedList.separated(
                itemScrollController: _ffItemScrollControllers['9811'] ??= ItemScrollController(),
                itemPositionsListener: _ffItemPositionsListeners['9811'] ??= ItemPositionsListener.create(),
                padding: EdgeInsets.zero,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                itemCount: items9811.length,
                separatorBuilder: (_, __) => SizedBox(height: 8.0),
                itemBuilder: (context, itemIndex) {
                  // ignore: unused_local_variable
                  final item = items9811[itemIndex];
                  return [
                    Text('Hello World',
                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                    ),
                  ].first;
                },
              );
            }),
            FFButtonWidget(
              onPressed: () async {
                if (_ffItemScrollControllers['9811']?.isAttached ?? false) {
                  await _ffItemScrollControllers['9811']!.scrollTo(
                    index: 0,
                    alignment: 0.0,
                    duration: Duration(milliseconds: 250),
                    curve: Curves.ease,
                  );
                }
              },
              text: 'Button',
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
            Builder(
              builder: (context) {
                if (!(_ffItemPositionsAttached['9813'] ?? false)) {
                  _ffItemPositionsAttached['9813'] = true;
                  (_ffItemPositionsListeners['9813'] ??= ItemPositionsListener.create()).itemPositions.addListener(() {
                    final positions = _ffItemPositionsListeners['9813']!.itemPositions.value;
                    if (positions.isEmpty) {
                      if ((_ffVisibleIndexes['9813'] ?? <int>[]).isNotEmpty) {
                        safeSetState(() {
                          _ffFirstVisibleIndexes['9813'] = 0;
                          _ffLastVisibleIndexes['9813'] = 0;
                          _ffVisibleIndexes['9813'] = [];
                        });
                      }
                      return;
                    }
                    final indexes = positions.map((position) => position.index).toList()..sort();
                    if (indexes.length == (_ffVisibleIndexes['9813'] ?? <int>[]).length && indexes.first == (_ffFirstVisibleIndexes['9813'] ?? 0) && indexes.last == (_ffLastVisibleIndexes['9813'] ?? 0)) {
                      return;
                    }
                    safeSetState(() {
                      _ffFirstVisibleIndexes['9813'] = indexes.first;
                      _ffLastVisibleIndexes['9813'] = indexes.last;
                      _ffVisibleIndexes['9813'] = indexes;
                    });
                  });
                }
                return
                  Builder(builder: (context) {
                    final items9813 = ((FFAppState().items) as List? ?? const []);
                    return ScrollablePositionedList.builder(
                      itemScrollController: _ffItemScrollControllers['9813'] ??= ItemScrollController(),
                      itemPositionsListener: _ffItemPositionsListeners['9813'] ??= ItemPositionsListener.create(),
                      padding: EdgeInsets.zero,
                      shrinkWrap: true,
                      scrollDirection: Axis.vertical,
                      itemCount: items9813.length,
                      itemBuilder: (context, itemIndex) {
                        // ignore: unused_local_variable
                        final item = items9813[itemIndex];
                        return [
                          Text('Hello World',
                            style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                          ),
                        ].first;
                      },
                    );
                  });
              },
            ),
            Text((((_ffFirstVisibleIndexes['9813'] ?? 0)).toString())?.toString() ?? '',
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
            Builder(builder: (context) {
              if ((((FFAppState().items) as List? ?? const [])).isEmpty) {
                return Center(child: SizedBox(width: 200.0, height: null, child: NoItemsWidget()));
              }
              return
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: (() {
                  final items9814 = ((FFAppState().items) as List? ?? const []);
                  return List<Widget>.generate(items9814.length, (itemIndex) {
                    // ignore: unused_local_variable
                    final item = items9814[itemIndex];
                    return [
                      Text('Hello World',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                    ].first;
                  });
                })().divide(SizedBox(height: 8.0)),
              );
            }),
            FFBackendQuery(requestKey: ffQueryRequestKey('9815:Collection:', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
              stream: (limit) => ffBackendStream('9815', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
              cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 25, maxItems: 0,
              loading: Center(child: Padding(padding: EdgeInsets.all(0), child: const Center(child: CircularProgressIndicator()))),
              builder: (context, query9815) =>
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: (() {
                  final items9815 = ((FFAppState().items) as List? ?? const []);
                  return List<Widget>.generate(items9815.length, (itemIndex) {
                    // ignore: unused_local_variable
                    final item = items9815[itemIndex];
                    return [
                      Text('Hello World',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                    ].first;
                  });
                })().divide(SizedBox(height: 8.0)),
              ),
            ),
            NotificationListener<ScrollMetricsNotification>(
              onNotification: (notification) {
                if (notification.depth == 0 && ((_ffScrollOffsets['9816'] ?? 0.0) != notification.metrics.pixels || (_ffScrollMaxExtents['9816'] ?? 0.0) != notification.metrics.maxScrollExtent)) {
                  _ffScrollOffsets['9816'] = notification.metrics.pixels;
                  _ffScrollMaxExtents['9816'] = notification.metrics.maxScrollExtent;
                  _ffScrollOffsetsRebuilt['9816'] = _ffScrollOffsets['9816'] ?? 0.0;
                  safeSetState(() {});
                }
                return false;
              },
              child:
                NotificationListener<ScrollNotification>(
                  onNotification: (notification) {
                    if (notification is ScrollUpdateNotification && notification.depth == 0) {
                      _ffScrollOffsets['9816'] = notification.metrics.pixels;
                      _ffScrollMaxExtents['9816'] = notification.metrics.maxScrollExtent;
                      if (((_ffScrollOffsets['9816'] ?? 0.0) - (_ffScrollOffsetsRebuilt['9816'] ?? 0.0)).abs() >= 120.0) {
                        _ffScrollOffsetsRebuilt['9816'] = _ffScrollOffsets['9816'] ?? 0.0;
                        safeSetState(() {});
                      }
                    }
                    if (notification is ScrollEndNotification && notification.depth == 0) {
                      _ffScrollOffsets['9816'] = notification.metrics.pixels;
                      _ffScrollMaxExtents['9816'] = notification.metrics.maxScrollExtent;
                      _ffScrollOffsetsRebuilt['9816'] = _ffScrollOffsets['9816'] ?? 0.0;
                      safeSetState(() {});
                    }
                    if (notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentAfter <= 50.0 && notification.metrics.extentAfter <= notification.metrics.extentBefore) {
                      (() async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('More'), duration: Duration(milliseconds: 4000)),
);
                      })();
                    }
                    return false;
                  },
                  child:
                    ListView(
                      controller: _ffScrollControllers['9816'] ??= ScrollController(),
                      padding: EdgeInsets.zero,
                      primary: false,
                      shrinkWrap: true,
                      scrollDirection: Axis.vertical,
                      children: <Widget>[
                        Text('Hello World',
                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                        ),
                        Text('Hello World',
                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                        ),
                      ].divide(SizedBox(height: 8.0)),
                    ),
                ),
            ),
            Text((((_ffScrollOffsets['9816'] ?? 0.0)).toString())?.toString() ?? '',
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
            FFButtonWidget(
              onPressed: () async {
                await _ffScrollControllers['9816']?.animateTo(
                  0,
                  duration: Duration(milliseconds: 100),
                  curve: Curves.ease,
                );
              },
              text: 'Button',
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
            Builder(builder: (context) {
              if ((((FFAppState().items) as List? ?? const [])).isEmpty) {
                return Center(child: SizedBox(width: null, height: 80.0, child: Image.network('https://example.com/empty.png')));
              }
              return
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: (() {
                  final items9817 = ((FFAppState().items) as List? ?? const []);
                  return List<Widget>.generate(items9817.length, (itemIndex) {
                    // ignore: unused_local_variable
                    final item = items9817[itemIndex];
                    return [
                      Text('Hello World',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                    ].first;
                  });
                })().divide(SizedBox(height: 8.0)),
              );
            }),
            Text((((_ffScrollDirections['9810'] ?? FFScrollDirection.idle).name).toString())?.toString() ?? '',
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
