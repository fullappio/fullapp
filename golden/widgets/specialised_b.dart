import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_b.dart';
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

  final Map<String, dynamic> _values = {'90010': '', '90011': '', '90020': '', '90021': '', '90030': '', '90031': ''};
  final Map<String, FocusNode> _focus = {'90010': FocusNode(), '90011': FocusNode(), '90020': FocusNode(), '90021': FocusNode(), '90030': FocusNode(), '90031': FocusNode()};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  final Map<String, GlobalKey<FormState>> _formKeys = {};
  final Map<String, FullSwipeableStackController> _swipeableStackControllers = {};
  final Map<String, FlipCardController> _flipCardControllers = {};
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
  bool pageOpen = false;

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
    final flag = context.select<AppState, bool>((s) => s.flag);
    final ready = context.select<AppState, bool>((s) => s.ready);
    final appName = context.select<AppState, String>((s) => s.name);
    final tint = context.select<AppState, Color>((s) => s.tint);
    final count = context.select<AppState, int>((s) => s.count);
    final names = context.select<AppState, (List<String>,)>((s) => (s.names,)).$1;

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
            Form(
              key: _formKeys['9001'] ??= GlobalKey<FormState>(),
              autovalidateMode: AutovalidateMode.disabled,
              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  TextFormField(
                    initialValue: (_values['90010'] ?? '').toString(),
                    focusNode: _focus['90010'],
                    onChanged: (v) async {
safeSetState(() { _values['90010'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Name',
                      labelStyle: context.appTextStyles.labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  TextFormField(
                    initialValue: (_values['90011'] ?? '').toString(),
                    focusNode: _focus['90011'],
                    onChanged: (v) async {
safeSetState(() { _values['90011'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Email',
                      labelStyle: context.appTextStyles.labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  SizedBox(width: double.infinity, height: 40.0, child: ElevatedButton(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: context.appColors.primary,
                      foregroundColor: Color(0xFFFFFFFF),
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    child: Text('Submit', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
                  )),
                ].divide(SizedBox(height: 12.0)),
              ),
            ),
            Form(
              key: _formKeys['9002'] ??= GlobalKey<FormState>(),
              autovalidateMode: AutovalidateMode.disabled,
              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  TextFormField(
                    initialValue: (_values['90020'] ?? '').toString(),
                    focusNode: _focus['90020'],
                    onChanged: (v) async {
safeSetState(() { _values['90020'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Name',
                      labelStyle: context.appTextStyles.labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  TextFormField(
                    initialValue: (_values['90021'] ?? '').toString(),
                    focusNode: _focus['90021'],
                    onChanged: (v) async {
safeSetState(() { _values['90021'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Email',
                      labelStyle: context.appTextStyles.labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  SizedBox(width: double.infinity, height: 40.0, child: ElevatedButton(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: context.appColors.primary,
                      foregroundColor: Color(0xFFFFFFFF),
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    child: Text('Submit', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
                  )),
                ],
              ),
            ),
            Form(
              key: _formKeys['9003'] ??= GlobalKey<FormState>(),
              autovalidateMode: AutovalidateMode.disabled,
              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  TextFormField(
                    initialValue: (_values['90030'] ?? '').toString(),
                    focusNode: _focus['90030'],
                    onChanged: (v) async {
safeSetState(() { _values['90030'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Name',
                      labelStyle: context.appTextStyles.labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  TextFormField(
                    initialValue: (_values['90031'] ?? '').toString(),
                    focusNode: _focus['90031'],
                    onChanged: (v) async {
safeSetState(() { _values['90031'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Email',
                      labelStyle: context.appTextStyles.labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  SizedBox(width: double.infinity, height: 40.0, child: ElevatedButton(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: context.appColors.primary,
                      foregroundColor: Color(0xFFFFFFFF),
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    child: Text('Submit', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
                  )),
                ].divide(SizedBox(height: (value).toDouble())),
              ),
            ),
            Form(
              key: _formKeys['9004'] ??= GlobalKey<FormState>(),
              autovalidateMode: AutovalidateMode.disabled,
              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                ].divide(SizedBox(height: 7.5)),
              ),
            ),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                // ignore: unused_local_variable
                final formValid = _formKeys['9001']?.currentState?.validate() ?? false;
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            [
              Container(),
              Container(),
            ][0],
            [
              Text('Yes',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
              Text('No',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
            ][flag ? 0 : 1],
            [
              Text('First',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
              Text('Second',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
              const SizedBox(),
              const SizedBox(),
            ][flag ? 0 : ready ? 1 : 2],
            [
              Text('Open',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
              Container(
                width: 100.0,
                height: 100.0,
                decoration: BoxDecoration(
                  color: context.appColors.secondaryBackground,
                ),
              ),
            ][pageOpen ? 0 : 1],
            [
              const SizedBox(),
              const SizedBox(),
            ][0],
            MouseRegion(cursor: MouseCursor.defer, opaque: false,
              child:
                [
                  Text('Hover',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                ][0],
            ),
            MouseRegion(cursor: SystemMouseCursors.grab, opaque: true,
              child:
                [
                  Text('Hover',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                ][0],
            ),
            MouseRegion(cursor: SystemMouseCursors.click, opaque: false,
              child:
                [
                  Text('Hover',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                ][0],
            ),
            MouseRegion(cursor: SystemMouseCursors.none, opaque: false,
              child:
                const SizedBox(),
            ),
            MouseRegion(cursor: MouseCursor.defer, opaque: flag,
              child:
                [
                  Text('Hover',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                ][0],
            ),
            Draggable<String>(data: '',
              feedback: const SizedBox(),
              child: const SizedBox(),
            ),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
              return Draggable<int>(data: 7,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
              return Draggable<double>(data: 2.50,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
              return Draggable<bool>(data: true,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
              return Draggable<String>(data: 'card',
                feedback: Material(color: Colors.transparent, child: draggableChild),
                childWhenDragging:
                  Text('Ghost',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                child: draggableChild,
              );
            }),
            Draggable<String>(data: 'card',
              feedback: Material(color: Colors.transparent, child:
                Text('Dragged',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ),
              childWhenDragging:
                Text('Ghost',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              child:
                Text('Card',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
            ),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
              return Draggable<int>(data: 0,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
              return Draggable<String>(data: appName,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
              return Draggable<String>(data: 'it\'s',
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            DragTarget<Object>(
              onAcceptWithDetails: (details) {},
              builder: (context, candidates, rejected) =>
                Container(height: 100.0, decoration: BoxDecoration(border: Border.all(color: context.appColors.primary), borderRadius: BorderRadius.circular(12.0))),
            ),
            DragTarget<Object>(
              onAcceptWithDetails: (details) {},
              builder: (context, candidates, rejected) =>
                [
                  Text('Drop',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                ][0],
            ),
            DragTarget<Object>(
              onAcceptWithDetails: (details) {},
              builder: (context, candidates, rejected) =>
                Container(height: 100.0, decoration: BoxDecoration(border: Border.all(color: Colors.transparent), borderRadius: BorderRadius.circular(0.0))),
            ),
            DragTarget<Object>(
              onAcceptWithDetails: (details) {},
              builder: (context, candidates, rejected) =>
                Container(height: (value).toDouble(), decoration: BoxDecoration(border: Border.all(color: tint), borderRadius: BorderRadius.circular((value).toDouble()))),
            ),
            Expanded(flex: 1, child:
              FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _swipeableStackControllers['9501'] ??= FullSwipeableStackController(), children:
                [
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/11/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/13/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/15/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              FullSwipeableStack(height: 280.0, loop: true, direction: 'Vertical', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _swipeableStackControllers['9502'] ??= FullSwipeableStackController(), children:
                [
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/21/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/23/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/25/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              FullSwipeableStack(height: 320.0, loop: false, direction: 'All', displayCount: 5, nextCardScale: 0.80, maxAngle: 20.0, threshold: 0.30, backCardOffset: const Offset(4.0, -8.0), cardPadding: EdgeInsetsDirectional.fromSTEB(4.0, 8.0, 4.0, 8.0), controller: _swipeableStackControllers['9503'] ??= FullSwipeableStackController(), children:
                [
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/31/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/33/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/35/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              FullSwipeableStack(height: (value).toDouble(), loop: flag, direction: appName, displayCount: (count).round(), nextCardScale: (value).toDouble(), maxAngle: (value).toDouble(), threshold: (value).toDouble(), backCardOffset: Offset((value).toDouble(), (value).toDouble()), controller: _swipeableStackControllers['9504'] ??= FullSwipeableStackController(), children:
                [
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/41/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/43/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 4.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                    child:
                      ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/45/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                  ),
                ],
              ),
            ),
            Expanded(flex: 1, child:
              FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _swipeableStackControllers['9505'] ??= FullSwipeableStackController(), children:
                (() {
                  final items9505 = ((names) as List? ?? const []).take(2).toList();
                  return List<Widget>.generate(items9505.length, (nameIndex) {
                    // ignore: unused_local_variable
                    final name = items9505[nameIndex];
                    return [
                      Text('Card',
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                    ].first;
                  });
                })(),
              ),
            ),
            Expanded(flex: 1, child:
              FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 1, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _swipeableStackControllers['9506'] ??= FullSwipeableStackController(), children:
                [
                ],
              ),
            ),
            SizedBox(
              width: 100.0,
              height: 100.0,
              child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _flipCardControllers['9601'] ??= FlipCardController(),
                front:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: context.appColors.primary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Front',
                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
                back:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: context.appColors.secondary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Back',
                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
              ),
            ),
            SizedBox(
              width: 100.0,
              height: 100.0,
              child: FlipCard(flipOnTouch: false, direction: FlipDirection.VERTICAL, speed: 800, controller: _flipCardControllers['9602'] ??= FlipCardController(),
                front:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: context.appColors.primary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Front',
                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
                back:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: context.appColors.secondary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Back',
                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
              ),
            ),
            SizedBox(
              width: 100.0,
              height: 100.0,
              child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _flipCardControllers['9603'] ??= FlipCardController(),
                front:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: context.appColors.primary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Front',
                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
                back:
                  const SizedBox(),
              ),
            ),
            SizedBox(
              width: 100.0,
              height: 100.0,
              child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _flipCardControllers['9604'] ??= FlipCardController(),
                front:
                  const SizedBox(),
                back:
                  const SizedBox(),
              ),
            ),
            SizedBox(
              width: 100.0,
              height: 100.0,
              child: FlipCard(flipOnTouch: flag, direction: FlipDirection.HORIZONTAL, speed: (count).toInt(), controller: _flipCardControllers['9605'] ??= FlipCardController(),
                front:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: context.appColors.primary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Front',
                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
                back:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: context.appColors.secondary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Back',
                          style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
              ),
            ),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                _swipeableStackControllers['9501']?.swipeRight();
                _swipeableStackControllers['9502']?.reset();
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                await _flipCardControllers['9601']?.toggleCard();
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
          ],
        ),
        ),
      ),
    );
  }
}
