import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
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

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_ffVariableChanged);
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
    variableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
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
          title: Text('Page Title', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
              GridView(
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 3, crossAxisSpacing: 4.5, mainAxisSpacing: 6.0, childAspectRatio: 1.50),
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.fromLTRB(0, 16.0, 0, 24.0),
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.fromLTRB(0.0, 0, 8.0, 0),
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                scrollDirection: Axis.horizontal,
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                scrollDirection: Axis.horizontal,
                shrinkWrap: false,
                primary: true,
                physics: const BouncingScrollPhysics(),
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              
scrollDirection: Axis.vertical,
primary: false,
),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: (AppState().flag) ? EdgeInsets.fromLTRB((AppState().value).toDouble(), 0, (AppState().value).toDouble(), 0) : EdgeInsets.fromLTRB(0, (AppState().value).toDouble(), 0, (AppState().value).toDouble()),
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: (AppState().count).toInt(), crossAxisSpacing: (AppState().value).toDouble(), mainAxisSpacing: (AppState().value).toDouble(), childAspectRatio: (AppState().value).toDouble()),
                scrollDirection: (AppState().flag) ? Axis.horizontal : Axis.vertical,
                shrinkWrap: AppState().flag,
                primary: AppState().flag,
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 12.0, mainAxisSpacing: 12.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                children: (() {
                  final items9709 = ((AppState().items) as List? ?? const []);
                  return List<Widget>.generate(items9709.length, (itemIndex) {
                    // ignore: unused_local_variable
                    final item = items9709[itemIndex];
                    return [
                      Text('Hello World',
                        style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                      ),
                    ].first;
                  });
                })(),
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                controller: _ffScrollControllers['9710'] ??= ScrollController(),
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              ),
            ),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                await _ffScrollControllers['9710']?.animateTo(
                  0,
                  duration: Duration(milliseconds: 100),
                  curve: Curves.ease,
                );
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Button', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            Expanded(flex: 1, child:
              BackendQuery(requestKey: queryRequestKey('9711:Collection:', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
                stream: (limit) => backendStream('9711', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
                cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 25, maxItems: 0,
                loading: Center(child: Padding(padding: EdgeInsets.all(0), child: const Center(child: CircularProgressIndicator()))),
                builder: (context, query9711) =>
                GridView(
                  padding: EdgeInsets.zero,
                  gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                  shrinkWrap: true,
                  children: (() {
                    final items9711 = ((AppState().items) as List? ?? const []);
                    return List<Widget>.generate(items9711.length, (itemIndex) {
                      // ignore: unused_local_variable
                      final item = items9711[itemIndex];
                      return [
                        Text('Hello World',
                          style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                        ),
                      ].first;
                    });
                  })(),
                ),
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  Text('Hello World',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ],
              
cacheExtent: 100.0,
),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  [
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                  ];
                return MasonryGridView.count(crossAxisCount: 2, mainAxisSpacing: 10.0, crossAxisSpacing: 10.0, shrinkWrap: false, itemCount: children.length, itemBuilder: (context,index) => children[index]);
              }),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  [
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                  ];
                return MasonryGridView.count(crossAxisCount: 3, mainAxisSpacing: 6.0, crossAxisSpacing: 4.5, shrinkWrap: true, physics: const NeverScrollableScrollPhysics(), padding: EdgeInsets.fromLTRB(0, 8.0, 0, 2.5), itemCount: children.length, itemBuilder: (context,index) => children[index]);
              }),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  [
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                  ];
                return MasonryGridView.count(crossAxisCount: 2, mainAxisSpacing: 10.0, crossAxisSpacing: 10.0, shrinkWrap: false, padding: EdgeInsets.fromLTRB(0, 0.0, 0, 12.0), itemCount: children.length, itemBuilder: (context,index) => children[index]);
              }),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  (() {
                    final items9754 = ((AppState().items) as List? ?? const []);
                    return List<Widget>.generate(items9754.length, (itemIndex) {
                      // ignore: unused_local_variable
                      final item = items9754[itemIndex];
                      return [
                        Text('Hello World',
                          style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                        ),
                      ].first;
                    });
                  })();
                return MasonryGridView.count(crossAxisCount: 2, mainAxisSpacing: 10.0, crossAxisSpacing: 10.0, shrinkWrap: false, itemCount: children.length, itemBuilder: (context,index) => children[index]);
              }),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  [
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                  ];
                return MasonryGridView.count(crossAxisCount: (AppState().count).toInt(), mainAxisSpacing: (AppState().value).toDouble(), crossAxisSpacing: (AppState().value).toDouble(), shrinkWrap: false, padding: EdgeInsets.fromLTRB(0, (AppState().value).toDouble(), 0, (AppState().value).toDouble()), itemCount: children.length, itemBuilder: (context,index) => children[index]);
              }),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  [
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                  ];
                return MasonryGridView.count(crossAxisCount: 2, mainAxisSpacing: 10.0, crossAxisSpacing: 10.0, shrinkWrap: false, itemCount: children.length, itemBuilder: (context,index) => children[index]);
              }),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  [
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                    Text('Hello World',
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                    ),
                  ];
                return MasonryGridView.count(crossAxisCount: 2, mainAxisSpacing: 10.0, crossAxisSpacing: 10.0, shrinkWrap: false, itemCount: children.length, itemBuilder: (context,index) => children[index],
cacheExtent: 100.0,
);
              }),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
