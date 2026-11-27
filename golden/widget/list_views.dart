import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/item_divider.dart';
import '/components/grip.dart';
import '/components/no_items.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import '/core/list_scroll_direction.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  final Map<String, ItemScrollController> _itemScrollControllers = {};
  final Map<String, ItemPositionsListener> _itemPositionsListeners = {};
  final Map<String, bool> _startAtEndApplied = {};
  final Map<String, ScrollDirection> _scrollLastDirections = {};
  final Map<String, double> _scrollOffsets = {};
  final Map<String, double> _scrollMaxExtents = {};
  final Map<String, double> _scrollOffsetsRebuilt = {};
  final Map<String, ListScrollDirection> _scrollDirections = {};
  final Map<String, int> _firstVisibleIndexes = {};
  final Map<String, int> _lastVisibleIndexes = {};
  final Map<String, List<int>> _visibleIndexes = {};
  final Map<String, bool> _itemPositionsAttached = {};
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
    final value = context.select<AppState, double>((s) => s.value);
    final items = context.select<AppState, (List<String>,)>((s) => (s.items,)).$1;

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: context.appColors.primaryBackground,
        appBar: AppBar(
          backgroundColor: context.appColors.primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
                Text('Hello World',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ].divide(SizedBox(height: 8.0)),
            ),
            ListView(
              padding: EdgeInsets.symmetric(horizontal: 12.0),
              shrinkWrap: false,
              scrollDirection: Axis.horizontal,
              reverse: true,
              primary: true,
              physics: const BouncingScrollPhysics(),
              children: <Widget>[
                Text('Hello World',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
                Text('Hello World',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ].divide(SizedBox(width: 12.0)),
            ),
            ListView(
              padding: EdgeInsets.fromLTRB(0, 16.0, 0, 24.0),
              primary: false,
              shrinkWrap: true,
              scrollDirection: Axis.vertical,
              children: <Widget>[
                Text('Hello World',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
                Text('Hello World',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ],
            ),
            ListView(
              padding: EdgeInsets.fromLTRB(0, (value).toDouble(), 0, 4.0),
              primary: false,
              shrinkWrap: true,
              scrollDirection: Axis.vertical,
              children: <Widget>[
                Text('Hello World',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
                Text('Hello World',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ].divide(SizedBox(height: (value).toDouble())),
            ),
            ListView(
              padding: EdgeInsets.zero,
              primary: false,
              shrinkWrap: true,
              scrollDirection: Axis.vertical,
              children: <Widget>[
                Text('Hello World',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
                Text('Hello World',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ].divide(SizedBox(width: null, height: 12.0, child: ItemDivider())),
            ),
            Builder(builder: (context) {
              final items9806 = ((items) as List? ?? const []);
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
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                  if (true && !(_startAtEndApplied['9807'] ?? false) && (_scrollControllers['9807']?.hasClients ?? false)) {
                    _startAtEndApplied['9807'] = true;
                    _scrollControllers['9807']!.jumpTo(_scrollControllers['9807']!.position.maxScrollExtent);
                  }
                });
                return
                  Builder(builder: (context) {
                    final items9807 = ((items) as List? ?? const []);
                    return ReorderableListView.builder(
                      padding: EdgeInsets.zero,
                      primary: false,
                      shrinkWrap: true,
                      scrollDirection: Axis.vertical,
                      scrollController: _scrollControllers['9807'] ??= ScrollController(),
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
                                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
              final items9808 = ((items) as List? ?? const []);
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
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                      Positioned.fill(
                        child: Align(
                          alignment: AlignmentDirectional.centerEnd,
                          child: MouseRegion(
                            cursor: SystemMouseCursors.grab,
                            child: ReorderableDragStartListener(
                              index: itemIndex,
                              child: Grip(),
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
                  if (true && !(_startAtEndApplied['9809'] ?? false) && (_scrollControllers['9809']?.hasClients ?? false)) {
                    _startAtEndApplied['9809'] = true;
                    _scrollControllers['9809']!.jumpTo(_scrollControllers['9809']!.position.maxScrollExtent);
                  }
                });
                return
                  ListView(
                    controller: _scrollControllers['9809'] ??= ScrollController(),
                    padding: EdgeInsets.zero,
                    primary: false,
                    shrinkWrap: true,
                    scrollDirection: Axis.vertical,
                    children: <Widget>[
                      Text('Hello World',
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                      Text('Hello World',
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                    ].divide(SizedBox(height: 8.0)),
                  );
              },
            ),
            NotificationListener<ScrollNotification>(
              onNotification: (notification) {
                if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction.listScrollDirection != _scrollDirections['9810']) {
                  safeSetState(() => _scrollDirections['9810'] = notification.direction.listScrollDirection);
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
                if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction != _scrollLastDirections['9810']) {
                  _scrollLastDirections['9810'] = notification.direction;
                  final scrollDirection = notification.direction.listScrollDirection;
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
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                  ].divide(SizedBox(height: 8.0)),
                ),
            ),
            Builder(builder: (context) {
              final items9811 = ((items) as List? ?? const []);
              return ScrollablePositionedList.separated(
                itemScrollController: _itemScrollControllers['9811'] ??= ItemScrollController(),
                itemPositionsListener: _itemPositionsListeners['9811'] ??= ItemPositionsListener.create(),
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
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                  ].first;
                },
              );
            }),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                if (_itemScrollControllers['9811']?.isAttached ?? false) {
                  await _itemScrollControllers['9811']!.scrollTo(
                    index: 0,
                    alignment: 0.0,
                    duration: Duration(milliseconds: 250),
                    curve: Curves.ease,
                  );
                }
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            Builder(
              builder: (context) {
                if (!(_itemPositionsAttached['9813'] ?? false)) {
                  _itemPositionsAttached['9813'] = true;
                  (_itemPositionsListeners['9813'] ??= ItemPositionsListener.create()).itemPositions.addListener(() {
                    final positions = _itemPositionsListeners['9813']!.itemPositions.value;
                    if (positions.isEmpty) {
                      if ((_visibleIndexes['9813'] ?? <int>[]).isNotEmpty) {
                        safeSetState(() {
                          _firstVisibleIndexes['9813'] = 0;
                          _lastVisibleIndexes['9813'] = 0;
                          _visibleIndexes['9813'] = [];
                        });
                      }
                      return;
                    }
                    final indexes = positions.map((position) => position.index).toList()..sort();
                    if (indexes.length == (_visibleIndexes['9813'] ?? <int>[]).length && indexes.first == (_firstVisibleIndexes['9813'] ?? 0) && indexes.last == (_lastVisibleIndexes['9813'] ?? 0)) {
                      return;
                    }
                    safeSetState(() {
                      _firstVisibleIndexes['9813'] = indexes.first;
                      _lastVisibleIndexes['9813'] = indexes.last;
                      _visibleIndexes['9813'] = indexes;
                    });
                  });
                }
                return
                  Builder(builder: (context) {
                    final items9813 = ((items) as List? ?? const []);
                    return ScrollablePositionedList.builder(
                      itemScrollController: _itemScrollControllers['9813'] ??= ItemScrollController(),
                      itemPositionsListener: _itemPositionsListeners['9813'] ??= ItemPositionsListener.create(),
                      padding: EdgeInsets.zero,
                      shrinkWrap: true,
                      scrollDirection: Axis.vertical,
                      itemCount: items9813.length,
                      itemBuilder: (context, itemIndex) {
                        // ignore: unused_local_variable
                        final item = items9813[itemIndex];
                        return [
                          Text('Hello World',
                            style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                          ),
                        ].first;
                      },
                    );
                  });
              },
            ),
            Text((((_firstVisibleIndexes['9813'] ?? 0)).toString())?.toString() ?? '',
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            Builder(builder: (context) {
              if ((((items) as List? ?? const [])).isEmpty) {
                return (Center(child: SizedBox(width: 200.0, height: null, child: NoItems())));
              }
              return
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: (() {
                  final items9814 = ((items) as List? ?? const []);
                  return List<Widget>.generate(items9814.length, (itemIndex) {
                    // ignore: unused_local_variable
                    final item = items9814[itemIndex];
                    return [
                      Text('Hello World',
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                    ].first;
                  });
                })().divide(SizedBox(height: 8.0)),
              );
            }),
            BackendQuery(requestKey: queryRequestKey('9815:Collection:', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
              stream: (limit) => backendStream('9815', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
              cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 25, maxItems: 0,
              loading: Center(child: Padding(padding: EdgeInsets.all(0), child: const Center(child: CircularProgressIndicator()))),
              builder: (context, query9815) =>
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: (() {
                  final items9815 = ((items) as List? ?? const []);
                  return List<Widget>.generate(items9815.length, (itemIndex) {
                    // ignore: unused_local_variable
                    final item = items9815[itemIndex];
                    return [
                      Text('Hello World',
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                    ].first;
                  });
                })().divide(SizedBox(height: 8.0)),
              ),
            ),
            NotificationListener<ScrollMetricsNotification>(
              onNotification: (notification) {
                if (notification.depth == 0 && ((_scrollOffsets['9816'] ?? 0.0) != notification.metrics.pixels || (_scrollMaxExtents['9816'] ?? 0.0) != notification.metrics.maxScrollExtent)) {
                  _scrollOffsets['9816'] = notification.metrics.pixels;
                  _scrollMaxExtents['9816'] = notification.metrics.maxScrollExtent;
                  _scrollOffsetsRebuilt['9816'] = _scrollOffsets['9816'] ?? 0.0;
                  safeSetState(() {});
                }
                return false;
              },
              child:
                NotificationListener<ScrollNotification>(
                  onNotification: (notification) {
                    if (notification is ScrollUpdateNotification && notification.depth == 0) {
                      _scrollOffsets['9816'] = notification.metrics.pixels;
                      _scrollMaxExtents['9816'] = notification.metrics.maxScrollExtent;
                      if (((_scrollOffsets['9816'] ?? 0.0) - (_scrollOffsetsRebuilt['9816'] ?? 0.0)).abs() >= 120.0) {
                        _scrollOffsetsRebuilt['9816'] = _scrollOffsets['9816'] ?? 0.0;
                        safeSetState(() {});
                      }
                    }
                    if (notification is ScrollEndNotification && notification.depth == 0) {
                      _scrollOffsets['9816'] = notification.metrics.pixels;
                      _scrollMaxExtents['9816'] = notification.metrics.maxScrollExtent;
                      _scrollOffsetsRebuilt['9816'] = _scrollOffsets['9816'] ?? 0.0;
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
                      controller: _scrollControllers['9816'] ??= ScrollController(),
                      padding: EdgeInsets.zero,
                      primary: false,
                      shrinkWrap: true,
                      scrollDirection: Axis.vertical,
                      children: <Widget>[
                        Text('Hello World',
                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                        ),
                        Text('Hello World',
                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                        ),
                      ].divide(SizedBox(height: 8.0)),
                    ),
                ),
            ),
            Text((((_scrollOffsets['9816'] ?? 0.0)).toString())?.toString() ?? '',
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                await _scrollControllers['9816']?.animateTo(
                  0,
                  duration: Duration(milliseconds: 100),
                  curve: Curves.ease,
                );
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            Builder(builder: (context) {
              if ((((items) as List? ?? const [])).isEmpty) {
                return (Center(child: SizedBox(width: null, height: 80.0, child: Image.network('https://example.com/empty.png'))));
              }
              return
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: (() {
                  final items9817 = ((items) as List? ?? const []);
                  return List<Widget>.generate(items9817.length, (itemIndex) {
                    // ignore: unused_local_variable
                    final item = items9817[itemIndex];
                    return [
                      Text('Hello World',
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                    ].first;
                  });
                })().divide(SizedBox(height: 8.0)),
              );
            }),
            Text((((_scrollDirections['9810'] ?? ListScrollDirection.idle).name).toString())?.toString() ?? '',
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
