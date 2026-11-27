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
    final flag = context.select<AppState, bool>((s) => s.flag);
    final value = context.select<AppState, double>((s) => s.value);
    final count = context.select<AppState, int>((s) => s.count);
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
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                primary: false,
                children: <Widget>[
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                padding: (flag) ? EdgeInsets.fromLTRB((value).toDouble(), 0, (value).toDouble(), 0) : EdgeInsets.fromLTRB(0, (value).toDouble(), 0, (value).toDouble()),
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: (count).toInt(), crossAxisSpacing: (value).toDouble(), mainAxisSpacing: (value).toDouble(), childAspectRatio: (value).toDouble()),
                scrollDirection: (flag) ? Axis.horizontal : Axis.vertical,
                shrinkWrap: flag,
                primary: flag,
                children: <Widget>[
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                  final items9709 = ((items) as List? ?? const []);
                  return List<Widget>.generate(items9709.length, (itemIndex) {
                    // ignore: unused_local_variable
                    final item = items9709[itemIndex];
                    return [
                      Text('Hello World',
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                    ].first;
                  });
                })(),
              ),
            ),
            Expanded(flex: 1, child:
              GridView(
                controller: _scrollControllers['9710'] ??= ScrollController(),
                padding: EdgeInsets.zero,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                shrinkWrap: true,
                children: <Widget>[
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                ],
              ),
            ),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                await _scrollControllers['9710']?.animateTo(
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
                    final items9711 = ((items) as List? ?? const []);
                    return List<Widget>.generate(items9711.length, (itemIndex) {
                      // ignore: unused_local_variable
                      final item = items9711[itemIndex];
                      return [
                        Text('Hello World',
                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                cacheExtent: 100.0,
                children: <Widget>[
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Text('Hello World',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  [
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                  ];
                return MasonryGridView.count(crossAxisCount: 2, mainAxisSpacing: 10.0, crossAxisSpacing: 10.0, shrinkWrap: false, padding: EdgeInsets.fromLTRB(0, 0.0, 0, 12.0), itemCount: children.length, itemBuilder: (context,index) => children[index]);
              }),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  (() {
                    final items9754 = ((items) as List? ?? const []);
                    return List<Widget>.generate(items9754.length, (itemIndex) {
                      // ignore: unused_local_variable
                      final item = items9754[itemIndex];
                      return [
                        Text('Hello World',
                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                  ];
                return MasonryGridView.count(crossAxisCount: (count).toInt(), mainAxisSpacing: (value).toDouble(), crossAxisSpacing: (value).toDouble(), shrinkWrap: false, padding: EdgeInsets.fromLTRB(0, (value).toDouble(), 0, (value).toDouble()), itemCount: children.length, itemBuilder: (context,index) => children[index]);
              }),
            ),
            Expanded(flex: 1, child:
              Builder(builder: (context) {
                final children =
                  [
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
