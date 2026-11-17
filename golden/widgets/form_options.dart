import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/flutter_flow/flutter_flow_focusable_action_detector.dart';
import '/flutter_flow/flutter_flow_styled_border.dart';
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

  final Map<String, dynamic> _ffValues = {'9201': '', '9202': '', '9203': '', '9204': '', '9211': '', '9212': '', '9213': '', '9214': '', '9221': '', '9222': '', '9223': '', '9224': ''};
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
            FlutterFlowDropDown<String>(
              options: ['Option 1', 'Option 2', 'Option 3'],
              onChanged: (val) async {
safeSetState(() { _ffValues['9201'] = val; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Picked'), duration: Duration(milliseconds: 4000)),
);
},
              width: 200.0,
              hintText: 'Select...',
              fillColor: FlutterFlowTheme.of(context).secondaryBackground,
              borderColor: FlutterFlowTheme.of(context).alternate,
              borderRadius: 8.0,
              elevation: 2.0,
              borderWidth: 0.0,
              margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              icon: Icon(Icons.keyboard_arrow_down_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
              textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
            FlutterFlowDropDown<String>(
              options: ['Red', 'It\'s'],
              onChanged: (val) async {
safeSetState(() { _ffValues['9202'] = val; });
context.safePop();
},
              width: 200.0,
              hintText: 'Select...',
              fillColor: FlutterFlowTheme.of(context).accent1,
              borderColor: FlutterFlowTheme.of(context).secondary,
              borderRadius: 12.0,
              initialOption: 'Red',
              disabled: true,
              multiSelect: true,
              onMultiChanged: (vals) async {
safeSetState(() { _ffValues['9202'] = vals; });
context.safePop();
},
              searchable: true, searchHintText: 'Find…',
              maxHeight: 240.0,
              elevation: 6.5,
              borderWidth: 1.5,
              margin: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0),
              hidesUnderline: true,
              isOverButton: false,
              focusBorderColor: Color(0xFFE53935),
              menuOffset: const Offset(4.0, 0.0),
              icon: Icon(Icons.expand_more, color: FlutterFlowTheme.of(context).primary, size: 18.0),
              optionLabels: ['Rouge', 'C\'est'],
              textOverflow: TextOverflow.ellipsis,
              textStyle: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]),
            ),
            SizedBox(width: (FFAppState().value).toDouble(), height: null, child:
              FlutterFlowDropDown<String>(
                options: FFAppState().names,
                onChanged: (val) async {
safeSetState(() { _ffValues['9203'] = val; });
},
                width: (FFAppState().value).toDouble(),
                hintText: FFAppState().name,
                fillColor: FFAppState().tint,
                borderColor: FFAppState().tint,
                borderRadius: (FFAppState().value).toDouble(),
                initialOption: FFAppState().name,
                searchable: true, searchHintText: FFAppState().name,
                elevation: (FFAppState().value).toDouble(),
                borderWidth: (FFAppState().value).toDouble(),
                margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                focusBorderColor: FFAppState().tint,
                menuOffset: const Offset(0.0, 8.0),
                icon: Icon(Icons.keyboard_arrow_down_rounded, color: FFAppState().tint, size: (FFAppState().value).toDouble()),
                textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble()),
              ),
            ),
            FlutterFlowDropDown<String>(
              options: ['Option 1', 'Option 2', 'Option 3'],
              onChanged: (val) async {
safeSetState(() { _ffValues['9204'] = val; });
},
              width: 200.0,
              hintText: '',
              fillColor: Colors.transparent,
              borderColor: FlutterFlowTheme.of(context).alternate,
              borderRadius: 8.0,
              elevation: 2.0,
              borderWidth: 0.0,
              margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              optionLabels: [],
              textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
            FlutterFlowRadioButton(options: ['Option 1', 'Option 2', 'Option 3'].toList(), onChanged: (val) async {
safeSetState(() { _ffValues['9211'] = val; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Chosen'), duration: Duration(milliseconds: 4000)),
);
}, radioButtonColor: FlutterFlowTheme.of(context).primary, direction: Axis.vertical, initialValue: 'Option 1', textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), selectedTextStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText), inactiveRadioButtonColor: FlutterFlowTheme.of(context).secondaryText, optionHeight: 32.0, margin: EdgeInsets.all(0.0), alignment: WrapAlignment.start, buttonOnRight: false,),
            FlutterFlowRadioButton(options: FFAppState().names.toList(), onChanged: (val) async {
safeSetState(() { _ffValues['9212'] = val; });
context.safePop();
}, radioButtonColor: FlutterFlowTheme.of(context).secondary, direction: Axis.horizontal, focusBorder: Border.all(color: FlutterFlowTheme.of(context).primary, width: 2.0), focusBorderRadius: BorderRadius.circular(8.0), focusBorderPadding: EdgeInsets.all(4.0), showBorderAroundRadioButtonAndText: false, textStyle: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), optionHeight: 40.0, optionWidth: 120.0, spacing: 6.0, margin: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), alignment: WrapAlignment.center, buttonOnRight: true, toggleable: true, isDisabled: true,),
            FlutterFlowRadioButton(options: ['It\'s', 'B'].toList(), onChanged: (val) async {
safeSetState(() { _ffValues['9213'] = val; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Sized'), duration: Duration(milliseconds: 4000)),
);
}, radioButtonColor: FlutterFlowTheme.of(context).primary, direction: Axis.vertical, initialValue: 'It\'s', focusBorder: Border.all(color: FlutterFlowTheme.of(context).secondary, width: 1.0), focusBorderRadius: BorderRadius.circular(4.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), selectedTextStyle: FlutterFlowTheme.of(context).titleSmall.override(fontSize: 17.0, color: Color(0x80112233)), inactiveRadioButtonColor: FlutterFlowTheme.of(context).secondaryText, optionHeight: 32.0, margin: EdgeInsets.all(0.0), alignment: WrapAlignment.end, buttonOnRight: false,),
            FlutterFlowRadioButton(options: ['Option 1', 'Option 2', 'Option 3'].toList(), onChanged: (val) async {
safeSetState(() { _ffValues['9214'] = val; });
}, radioButtonColor: FFAppState().tint, direction: Axis.vertical, initialValue: 'Option 1', textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble()), selectedTextStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint), inactiveRadioButtonColor: FFAppState().tint, optionHeight: 32.0, margin: EdgeInsets.all(0.0), alignment: WrapAlignment.start, buttonOnRight: false,),
            FlutterFlowChoiceChips(options: [ChipData('Option 1'), ChipData('Option 2'), ChipData('Option 3')], onChanged: (val) async {
safeSetState(() { _ffValues['9221'] = val; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Chip'), duration: Duration(milliseconds: 4000)),
);
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: ['Option 1'], alignment: WrapAlignment.start, selectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).primary, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).info)), unselectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: FlutterFlowTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText))),
            FlutterFlowChoiceChips(options: FFAppState().names.map((label) => ChipData(label)).toList(), onChanged: null, chipSpacing: (FFAppState().value).toDouble(), rowSpacing: (FFAppState().value).toDouble(), multiselect: false, requireSelection: FFAppState().flag, initiallySelected: [FFAppState().name], alignment: WrapAlignment.spaceEvenly, selectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).primary, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).info)), unselectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: FlutterFlowTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText))),
            FlutterFlowChoiceChips(options: [ChipData('It\'s', Icons.star), ChipData(FFAppState().name), ChipData('Three', Icons.favorite)], onChanged: (val) async {
safeSetState(() { _ffValues['9223'] = val; });
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: true, requireSelection: false, initiallySelected: null, alignment: WrapAlignment.center, selectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).info, iconSize: 16.0, elevation: 2.5, borderColor: FlutterFlowTheme.of(context).primary, borderWidth: 2.0, borderRadius: BorderRadius.circular(16.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).info, fontSize: 13.0, fontWeight: FontWeight.w600)), unselectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: FlutterFlowTheme.of(context).alternate, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText))),
            FlutterFlowChoiceChips(options: [ChipData('Option 1'), ChipData('Option 2'), ChipData('Option 3')], onChanged: (val) async {
safeSetState(() { _ffValues['9224'] = val; });
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: ['Option 1'], alignment: WrapAlignment.start, selectedChipStyle: ChipStyle(backgroundColor: FFAppState().tint, iconColor: FFAppState().tint, iconSize: FFAppState().value, elevation: FFAppState().value, borderColor: FFAppState().tint, borderWidth: FFAppState().value, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).info)), unselectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, iconColor: FFAppState().tint, iconSize: FFAppState().value, elevation: FFAppState().value, borderColor: FFAppState().tint, borderWidth: FFAppState().value, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText))),
            FFCheckboxGroup(options: ['Option 1', 'Option 2', 'Option 3'], initiallySelected: [], disabled: false, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), uncheckedTextStyle: FlutterFlowTheme.of(context).bodyMedium, activeColor: FlutterFlowTheme.of(context).primary, checkboxBorderColor: FlutterFlowTheme.of(context).secondaryText, checkColor: FlutterFlowTheme.of(context).info, onChanged: (vals) => safeSetState(() { _ffValues['9231'] = vals; })),
            FFCheckboxGroup(options: FFAppState().names, initiallySelected: ['Option 1', 'It\'s'], disabled: true, itemPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 2.0, 8.0, 2.0), borderRadius: 8.5, textStyle: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), uncheckedTextStyle: FlutterFlowTheme.of(context).labelLarge.override(fontSize: 15.0, color: FlutterFlowTheme.of(context).error), activeColor: FlutterFlowTheme.of(context).secondary, checkboxBorderColor: Color(0x80112233), onChanged: (vals) => safeSetState(() { _ffValues['9232'] = vals; })),
            FFCheckboxGroup(options: ['Option 1', 'Option 2', 'Option 3'], initiallySelected: [], disabled: FFAppState().flag, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: (FFAppState().value).toDouble(), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary, fontSize: (FFAppState().value).toDouble()), uncheckedTextStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint), activeColor: FFAppState().tint, checkboxBorderColor: FFAppState().tint, checkColor: FFAppState().tint, onChanged: (vals) => safeSetState(() { _ffValues['9233'] = vals; })),
          ],
        ),
        ),
      ),
    );
  }
}
