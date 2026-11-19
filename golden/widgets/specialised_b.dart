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

  final Map<String, dynamic> _ffValues = {'90010': '', '90011': '', '90020': '', '90021': '', '90030': '', '90031': ''};
  final Map<String, FocusNode> _ffFocus = {'90010': FocusNode(), '90011': FocusNode(), '90020': FocusNode(), '90021': FocusNode(), '90030': FocusNode(), '90031': FocusNode()};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, GlobalKey<FormState>> _ffFormKeys = {};
  final Map<String, FullSwipeableStackController> _ffSwipeableStackControllers = {};
  final Map<String, FlipCardController> _ffFlipCardControllers = {};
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
  bool pageOpen = false;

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
            Form(
              key: _ffFormKeys['9001'] ??= GlobalKey<FormState>(),
              autovalidateMode: AutovalidateMode.disabled,
              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  TextFormField(
                    initialValue: (_ffValues['90010'] ?? '').toString(),
                    focusNode: _ffFocus['90010'],
                    onChanged: (v) async {
safeSetState(() { _ffValues['90010'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Name',
                      labelStyle: AppTheme.of(context).labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: AppTheme.of(context).secondaryBackground,
                    ),
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  TextFormField(
                    initialValue: (_ffValues['90011'] ?? '').toString(),
                    focusNode: _ffFocus['90011'],
                    onChanged: (v) async {
safeSetState(() { _ffValues['90011'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Email',
                      labelStyle: AppTheme.of(context).labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: AppTheme.of(context).secondaryBackground,
                    ),
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  SizedBox(width: double.infinity, height: 40.0, child: ElevatedButton(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.of(context).primary,
                      foregroundColor: Color(0xFFFFFFFF),
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    child: Text('Submit', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
                  )),
                ].divide(SizedBox(height: 12.0)),
              ),
            ),
            Form(
              key: _ffFormKeys['9002'] ??= GlobalKey<FormState>(),
              autovalidateMode: AutovalidateMode.disabled,
              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  TextFormField(
                    initialValue: (_ffValues['90020'] ?? '').toString(),
                    focusNode: _ffFocus['90020'],
                    onChanged: (v) async {
safeSetState(() { _ffValues['90020'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Name',
                      labelStyle: AppTheme.of(context).labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: AppTheme.of(context).secondaryBackground,
                    ),
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  TextFormField(
                    initialValue: (_ffValues['90021'] ?? '').toString(),
                    focusNode: _ffFocus['90021'],
                    onChanged: (v) async {
safeSetState(() { _ffValues['90021'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Email',
                      labelStyle: AppTheme.of(context).labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: AppTheme.of(context).secondaryBackground,
                    ),
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  SizedBox(width: double.infinity, height: 40.0, child: ElevatedButton(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.of(context).primary,
                      foregroundColor: Color(0xFFFFFFFF),
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    child: Text('Submit', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
                  )),
                ],
              ),
            ),
            Form(
              key: _ffFormKeys['9003'] ??= GlobalKey<FormState>(),
              autovalidateMode: AutovalidateMode.disabled,
              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  TextFormField(
                    initialValue: (_ffValues['90030'] ?? '').toString(),
                    focusNode: _ffFocus['90030'],
                    onChanged: (v) async {
safeSetState(() { _ffValues['90030'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Name',
                      labelStyle: AppTheme.of(context).labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: AppTheme.of(context).secondaryBackground,
                    ),
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  TextFormField(
                    initialValue: (_ffValues['90031'] ?? '').toString(),
                    focusNode: _ffFocus['90031'],
                    onChanged: (v) async {
safeSetState(() { _ffValues['90031'] = v; });
},
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Email',
                      labelStyle: AppTheme.of(context).labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: AppTheme.of(context).secondaryBackground,
                    ),
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                  SizedBox(width: double.infinity, height: 40.0, child: ElevatedButton(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.of(context).primary,
                      foregroundColor: Color(0xFFFFFFFF),
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    child: Text('Submit', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
                  )),
                ].divide(SizedBox(height: (AppState().value).toDouble())),
              ),
            ),
            Form(
              key: _ffFormKeys['9004'] ??= GlobalKey<FormState>(),
              autovalidateMode: AutovalidateMode.disabled,
              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                ].divide(SizedBox(height: 7.5)),
              ),
            ),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                // ignore: unused_local_variable
                final formValid = _ffFormKeys['9001']?.currentState?.validate() ?? false;
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text('Button', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            [
              Container(),
              Container(),
            ][0],
            [
              Text('Yes',
                style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              ),
              Text('No',
                style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              ),
            ][AppState().flag ? 0 : 1],
            [
              Text('First',
                style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              ),
              Text('Second',
                style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              ),
              const SizedBox(),
              const SizedBox(),
            ][AppState().flag ? 0 : AppState().ready ? 1 : 2],
            [
              Text('Open',
                style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              ),
              Container(
                width: 100.0,
                height: 100.0,
                decoration: BoxDecoration(
                  color: AppTheme.of(context).secondaryBackground,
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
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            MouseRegion(cursor: SystemMouseCursors.grab, opaque: true,
              child:
                [
                  Text('Hover',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            MouseRegion(cursor: SystemMouseCursors.click, opaque: false,
              child:
                [
                  Text('Hover',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            MouseRegion(cursor: SystemMouseCursors.none, opaque: false,
              child:
                const SizedBox(),
            ),
            MouseRegion(cursor: MouseCursor.defer, opaque: AppState().flag,
              child:
                [
                  Text('Hover',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                );
              return Draggable<int>(data: 7,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                );
              return Draggable<double>(data: 2.50,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                );
              return Draggable<bool>(data: true,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                );
              return Draggable<String>(data: 'card',
                feedback: Material(color: Colors.transparent, child: draggableChild),
                childWhenDragging:
                  Text('Ghost',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                child: draggableChild,
              );
            }),
            Draggable<String>(data: 'card',
              feedback: Material(color: Colors.transparent, child:
                Text('Dragged',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
              ),
              childWhenDragging:
                Text('Ghost',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
              child:
                Text('Card',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
            ),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                );
              return Draggable<int>(data: 0,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                );
              return Draggable<String>(data: AppState().name,
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            Builder(builder: (context) {
              final draggableChild =
                Text('Card',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                );
              return Draggable<String>(data: 'it\'s',
                feedback: Material(color: Colors.transparent, child: draggableChild),
                child: draggableChild,
              );
            }),
            DragTarget<Object>(
              onAcceptWithDetails: (details) {},
              builder: (context, candidates, rejected) =>
                Container(height: 100.0, decoration: BoxDecoration(border: Border.all(color: AppTheme.of(context).primary), borderRadius: BorderRadius.circular(12.0))),
            ),
            DragTarget<Object>(
              onAcceptWithDetails: (details) {},
              builder: (context, candidates, rejected) =>
                [
                  Text('Drop',
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                Container(height: (AppState().value).toDouble(), decoration: BoxDecoration(border: Border.all(color: AppState().tint), borderRadius: BorderRadius.circular((AppState().value).toDouble()))),
            ),
            Expanded(flex: 1, child:
              FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _ffSwipeableStackControllers['9501'] ??= FullSwipeableStackController(), children:
                [
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: AppTheme.of(context).secondaryBackground,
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
                    color: AppTheme.of(context).secondaryBackground,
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
                    color: AppTheme.of(context).secondaryBackground,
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
              FullSwipeableStack(height: 280.0, loop: true, direction: 'Vertical', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _ffSwipeableStackControllers['9502'] ??= FullSwipeableStackController(), children:
                [
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: AppTheme.of(context).secondaryBackground,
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
                    color: AppTheme.of(context).secondaryBackground,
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
                    color: AppTheme.of(context).secondaryBackground,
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
              FullSwipeableStack(height: 320.0, loop: false, direction: 'All', displayCount: 5, nextCardScale: 0.80, maxAngle: 20.0, threshold: 0.30, backCardOffset: const Offset(4.0, -8.0), cardPadding: EdgeInsetsDirectional.fromSTEB(4.0, 8.0, 4.0, 8.0), controller: _ffSwipeableStackControllers['9503'] ??= FullSwipeableStackController(), children:
                [
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: AppTheme.of(context).secondaryBackground,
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
                    color: AppTheme.of(context).secondaryBackground,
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
                    color: AppTheme.of(context).secondaryBackground,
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
              FullSwipeableStack(height: (AppState().value).toDouble(), loop: AppState().flag, direction: AppState().name, displayCount: (AppState().count).round(), nextCardScale: (AppState().value).toDouble(), maxAngle: (AppState().value).toDouble(), threshold: (AppState().value).toDouble(), backCardOffset: Offset((AppState().value).toDouble(), (AppState().value).toDouble()), controller: _ffSwipeableStackControllers['9504'] ??= FullSwipeableStackController(), children:
                [
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: AppTheme.of(context).secondaryBackground,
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
                    color: AppTheme.of(context).secondaryBackground,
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
                    color: AppTheme.of(context).secondaryBackground,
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
              FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _ffSwipeableStackControllers['9505'] ??= FullSwipeableStackController(), children:
                (() {
                  final items9505 = ((AppState().names) as List? ?? const []).take(2).toList();
                  return List<Widget>.generate(items9505.length, (nameIndex) {
                    // ignore: unused_local_variable
                    final name = items9505[nameIndex];
                    return [
                      Text('Card',
                        style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                      ),
                    ].first;
                  });
                })(),
              ),
            ),
            Expanded(flex: 1, child:
              FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 1, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _ffSwipeableStackControllers['9506'] ??= FullSwipeableStackController(), children:
                [
                ],
              ),
            ),
            SizedBox(
              width: 100.0,
              height: 100.0,
              child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _ffFlipCardControllers['9601'] ??= FlipCardController(),
                front:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).primary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Front',
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
                back:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).secondary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Back',
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
              ),
            ),
            SizedBox(
              width: 100.0,
              height: 100.0,
              child: FlipCard(flipOnTouch: false, direction: FlipDirection.VERTICAL, speed: 800, controller: _ffFlipCardControllers['9602'] ??= FlipCardController(),
                front:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).primary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Front',
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
                back:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).secondary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Back',
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
              ),
            ),
            SizedBox(
              width: 100.0,
              height: 100.0,
              child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _ffFlipCardControllers['9603'] ??= FlipCardController(),
                front:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).primary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Front',
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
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
              child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _ffFlipCardControllers['9604'] ??= FlipCardController(),
                front:
                  const SizedBox(),
                back:
                  const SizedBox(),
              ),
            ),
            SizedBox(
              width: 100.0,
              height: 100.0,
              child: FlipCard(flipOnTouch: AppState().flag, direction: FlipDirection.HORIZONTAL, speed: (AppState().count).toInt(), controller: _ffFlipCardControllers['9605'] ??= FlipCardController(),
                front:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).primary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Front',
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
                back:
                  [
                    Container(
                      width: double.infinity,
                      height: double.infinity,
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).secondary,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Text('Back',
                          style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                        ),
                    ),
                  ][0],
              ),
            ),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                _ffSwipeableStackControllers['9501']?.swipeRight();
                _ffSwipeableStackControllers['9502']?.reset();
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text('Button', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                await _ffFlipCardControllers['9601']?.toggleCard();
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
          ],
        ),
        ),
      ),
    );
  }
}
