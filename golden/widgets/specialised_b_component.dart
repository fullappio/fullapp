import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class SpecialB extends StatefulWidget {
  const SpecialB({super.key});


  @override
  State<SpecialB> createState() => _SpecialBState();
}

class _SpecialBState extends State<SpecialB> {
  final Map<String, dynamic> _values = {'98020': '', '98021': ''};
  final Map<String, FocusNode> _focus = {'98020': FocusNode(), '98021': FocusNode()};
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
  @override
  void initState() { super.initState(); variableServices.addListener(_variableChanged); for (final node in _focus.values) { node.addListener(_variableChanged); } }
  @override
  Widget build(BuildContext context) {
    final ready = context.select<AppState, bool>((s) => s.ready);

    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Form(
          key: _formKeys['9802'] ??= GlobalKey<FormState>(),
          autovalidateMode: AutovalidateMode.disabled,
          child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              TextFormField(
                initialValue: (_values['98020'] ?? '').toString(),
                focusNode: _focus['98020'],
                onChanged: (v) async {
safeSetState(() { _values['98020'] = v; });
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
                initialValue: (_values['98021'] ?? '').toString(),
                focusNode: _focus['98021'],
                onChanged: (v) async {
safeSetState(() { _values['98021'] = v; });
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
        MouseRegion(cursor: SystemMouseCursors.help, opaque: false,
          child:
            [
              Text('Hover',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
            ][0],
        ),
        Builder(builder: (context) {
          final draggableChild =
            Text('Card',
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            );
          return Draggable<double>(data: 1.00,
            feedback: Material(color: Colors.transparent, child: draggableChild),
            child: draggableChild,
          );
        }),
        [
          Container(),
          Container(),
        ][ready ? 0 : 1],
        DragTarget<Object>(
          onAcceptWithDetails: (details) {},
          builder: (context, candidates, rejected) =>
            Container(height: 100.0, decoration: BoxDecoration(border: Border.all(color: context.appColors.primary), borderRadius: BorderRadius.circular(12.0))),
        ),
        Expanded(flex: 1, child:
          FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _swipeableStackControllers['9807'] ??= FullSwipeableStackController(), children:
            [
              Card(
                clipBehavior: Clip.antiAliasWithSaveLayer,
                color: context.appColors.secondaryBackground,
                elevation: 4.0,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                child:
                  ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/71/600',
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
                  ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/73/600',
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
                  ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/75/600',
                    width: double.infinity,
                    height: double.infinity,
                    fit: BoxFit.cover,
                  )),
              ),
            ],
          ),
        ),
        SizedBox(
          width: 100.0,
          height: 100.0,
          child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _flipCardControllers['9808'] ??= FlipCardController(),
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
      ],
    );
  }
}
