import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/core/widgets/full_focus_indicator.dart';
import '/core/widgets/full_styled_border.dart';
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

  final Map<String, dynamic> _ffValues = {'9201': '', '9202': '', '9203': '', '9204': '', '9211': '', '9212': '', '9213': '', '9214': '', '9221': '', '9222': '', '9223': '', '9224': ''};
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
            SizedBox(width: 200.0, child: DropdownButtonFormField<String>(
              hint: Text('Select...'),
              style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              elevation: 2,
              icon: Icon(Icons.keyboard_arrow_down_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
              items: [
                DropdownMenuItem(value: 'Option 1', child: Text('Option 1')),
                DropdownMenuItem(value: 'Option 2', child: Text('Option 2')),
                DropdownMenuItem(value: 'Option 3', child: Text('Option 3')),
              ],
              onChanged: (val) async {
safeSetState(() { _ffValues['9201'] = val; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Picked'), duration: Duration(milliseconds: 4000)),
);
},
              decoration: InputDecoration(
                filled: true,
                fillColor: AppTheme.of(context).secondaryBackground,
                contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 0.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 1.0), borderRadius: BorderRadius.circular(8.0)),
              ),
            )),
            FullDropDown<String>(
              options: ['Red', 'It\'s'],
              onChanged: (val) async {
safeSetState(() { _ffValues['9202'] = val; });
context.safePop();
},
              width: 200.0,
              hintText: 'Select...',
              fillColor: AppTheme.of(context).accent1,
              borderColor: AppTheme.of(context).secondary,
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
              icon: Icon(Icons.expand_more, color: AppTheme.of(context).primary, size: 18.0),
              optionLabels: ['Rouge', 'C\'est'],
              textOverflow: TextOverflow.ellipsis,
              textStyle: AppTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]),
            ),
            FullDropDown<String>(
              options: AppState().names,
              onChanged: (val) async {
safeSetState(() { _ffValues['9203'] = val; });
},
              width: (AppState().value).toDouble(),
              hintText: AppState().name,
              fillColor: AppState().tint,
              borderColor: AppState().tint,
              borderRadius: (AppState().value).toDouble(),
              initialOption: AppState().name,
              searchable: true, searchHintText: AppState().name,
              elevation: (AppState().value).toDouble(),
              borderWidth: (AppState().value).toDouble(),
              margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              focusBorderColor: AppState().tint,
              menuOffset: const Offset(0.0, 8.0),
              icon: Icon(Icons.keyboard_arrow_down_rounded, color: AppState().tint, size: (AppState().value).toDouble()),
              textStyle: AppTheme.of(context).bodyMedium.override(color: AppState().tint, fontSize: (AppState().value).toDouble()),
            ),
            SizedBox(width: 200.0, child: DropdownButtonFormField<String>(
              hint: Text(''),
              style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
              elevation: 2,
              items: [
                DropdownMenuItem(value: 'Option 1', child: Text('Option 1')),
                DropdownMenuItem(value: 'Option 2', child: Text('Option 2')),
                DropdownMenuItem(value: 'Option 3', child: Text('Option 3')),
              ],
              onChanged: (val) async {
safeSetState(() { _ffValues['9204'] = val; });
},
              decoration: InputDecoration(
                filled: true,
                fillColor: Colors.transparent,
                contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 0.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 1.0), borderRadius: BorderRadius.circular(8.0)),
              ),
            )),
            FullRadioButton(options: ['Option 1', 'Option 2', 'Option 3'].toList(), onChanged: (val) async {
safeSetState(() { _ffValues['9211'] = val; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Chosen'), duration: Duration(milliseconds: 4000)),
);
}, radioButtonColor: AppTheme.of(context).primary, direction: Axis.vertical, initialValue: 'Option 1', textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary), selectedTextStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText), inactiveRadioButtonColor: AppTheme.of(context).secondaryText, optionHeight: 32.0, margin: EdgeInsets.all(0.0), alignment: WrapAlignment.start, buttonOnRight: false,),
            FullRadioButton(options: AppState().names.toList(), onChanged: (val) async {
safeSetState(() { _ffValues['9212'] = val; });
context.safePop();
}, radioButtonColor: AppTheme.of(context).secondary, direction: Axis.horizontal, focusBorder: Border.all(color: AppTheme.of(context).primary, width: 2.0), focusBorderRadius: BorderRadius.circular(8.0), focusBorderPadding: EdgeInsets.all(4.0), showBorderAroundRadioButtonAndText: false, textStyle: AppTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), optionHeight: 40.0, optionWidth: 120.0, spacing: 6.0, margin: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), alignment: WrapAlignment.center, buttonOnRight: true, toggleable: true, isDisabled: true,),
            FullRadioButton(options: ['It\'s', 'B'].toList(), onChanged: (val) async {
safeSetState(() { _ffValues['9213'] = val; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Sized'), duration: Duration(milliseconds: 4000)),
);
}, radioButtonColor: AppTheme.of(context).primary, direction: Axis.vertical, initialValue: 'It\'s', focusBorder: Border.all(color: AppTheme.of(context).secondary, width: 1.0), focusBorderRadius: BorderRadius.circular(4.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary), selectedTextStyle: AppTheme.of(context).titleSmall.override(fontSize: 17.0, color: Color(0x80112233)), inactiveRadioButtonColor: AppTheme.of(context).secondaryText, optionHeight: 32.0, margin: EdgeInsets.all(0.0), alignment: WrapAlignment.end, buttonOnRight: false,),
            FullRadioButton(options: ['Option 1', 'Option 2', 'Option 3'].toList(), onChanged: (val) async {
safeSetState(() { _ffValues['9214'] = val; });
}, radioButtonColor: AppState().tint, direction: Axis.vertical, initialValue: 'Option 1', textStyle: AppTheme.of(context).bodyMedium.override(color: AppState().tint, fontSize: (AppState().value).toDouble()), selectedTextStyle: AppTheme.of(context).bodyMedium.override(color: AppState().tint), inactiveRadioButtonColor: AppState().tint, optionHeight: 32.0, margin: EdgeInsets.all(0.0), alignment: WrapAlignment.start, buttonOnRight: false,),
            FullChoiceChips(options: [FullChipData('Option 1'), FullChipData('Option 2'), FullChipData('Option 3')], onChanged: (val) async {
safeSetState(() { _ffValues['9221'] = val; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Chip'), duration: Duration(milliseconds: 4000)),
);
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: ['Option 1'], alignment: WrapAlignment.start, selectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).primary, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).info)), unselectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: AppTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText))),
            FullChoiceChips(options: AppState().names.map((label) => FullChipData(label)).toList(), onChanged: null, chipSpacing: (AppState().value).toDouble(), rowSpacing: (AppState().value).toDouble(), multiselect: false, requireSelection: AppState().flag, initiallySelected: [AppState().name], alignment: WrapAlignment.spaceEvenly, selectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).primary, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).info)), unselectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: AppTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText))),
            FullChoiceChips(options: [FullChipData('It\'s', Icons.star), FullChipData(AppState().name), FullChipData('Three', Icons.favorite)], onChanged: (val) async {
safeSetState(() { _ffValues['9223'] = val; });
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: true, requireSelection: false, initiallySelected: null, alignment: WrapAlignment.center, selectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).primary, iconColor: AppTheme.of(context).info, iconSize: 16.0, elevation: 2.5, borderColor: AppTheme.of(context).primary, borderWidth: 2.0, borderRadius: BorderRadius.circular(16.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).info, fontSize: 13.0, fontWeight: FontWeight.w600)), unselectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: AppTheme.of(context).alternate, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText))),
            FullChoiceChips(options: [FullChipData('Option 1'), FullChipData('Option 2'), FullChipData('Option 3')], onChanged: (val) async {
safeSetState(() { _ffValues['9224'] = val; });
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: ['Option 1'], alignment: WrapAlignment.start, selectedChipStyle: FullChipStyle(backgroundColor: AppState().tint, iconColor: AppState().tint, iconSize: AppState().value, elevation: AppState().value, borderColor: AppState().tint, borderWidth: AppState().value, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).info)), unselectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).secondaryBackground, iconColor: AppState().tint, iconSize: AppState().value, elevation: AppState().value, borderColor: AppState().tint, borderWidth: AppState().value, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText))),
            FullCheckboxGroup(options: ['Option 1', 'Option 2', 'Option 3'], initiallySelected: [], disabled: false, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary), uncheckedTextStyle: AppTheme.of(context).bodyMedium, activeColor: AppTheme.of(context).primary, checkboxBorderColor: AppTheme.of(context).secondaryText, checkColor: AppTheme.of(context).info, onChanged: (vals) => safeSetState(() { _ffValues['9231'] = vals; })),
            FullCheckboxGroup(options: AppState().names, initiallySelected: ['Option 1', 'It\'s'], disabled: true, itemPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 2.0, 8.0, 2.0), borderRadius: 8.5, textStyle: AppTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), uncheckedTextStyle: AppTheme.of(context).labelLarge.override(fontSize: 15.0, color: AppTheme.of(context).error), activeColor: AppTheme.of(context).secondary, checkboxBorderColor: Color(0x80112233), onChanged: (vals) => safeSetState(() { _ffValues['9232'] = vals; })),
            FullCheckboxGroup(options: ['Option 1', 'Option 2', 'Option 3'], initiallySelected: [], disabled: AppState().flag, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: (AppState().value).toDouble(), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary, fontSize: (AppState().value).toDouble()), uncheckedTextStyle: AppTheme.of(context).bodyMedium.override(color: AppState().tint), activeColor: AppState().tint, checkboxBorderColor: AppState().tint, checkColor: AppState().tint, onChanged: (vals) => safeSetState(() { _ffValues['9233'] = vals; })),
          ],
        ),
        ),
      ),
    );
  }
}
