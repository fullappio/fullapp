import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/pages/home_page/home_page_widget.dart';
import '/pages/confirmation_page/confirmation_page_widget.dart';
import '/pages/mes_rendez_vous_page/mes_rendez_vous_page_widget.dart';
import '/flutter_flow/flutter_flow_data_table.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class PriseRendezVousPageWidget extends StatefulWidget {
  const PriseRendezVousPageWidget({super.key});


  static String routeName = 'PriseRendezVousPage';
  static String routePath = '/priseRendezVous';

  @override
  State<PriseRendezVousPageWidget> createState() => _PriseRendezVousPageWidgetState();
}

class _PriseRendezVousPageWidgetState extends State<PriseRendezVousPageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'20': '', '28': '', '32': '', '34': '', '36': '', '38': '', '581': 0};
  final Map<String, FocusNode> _ffFocus = {'32': FocusNode(), '34': FocusNode(), '36': FocusNode(), '38': FocusNode()};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, FlutterFlowDataTableController<dynamic>> _ffDataTableControllers = {};
  final Map<String, FlutterFlowTimerController> _ffTimerControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    ffVariableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    for (final controller in _ffDataTableControllers.values) { controller.dispose(); }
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
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text(FFLocalizations.of(context).getText('txt_7b2bc77ef679636e', fallback: 'Nouveau rendez-vous', variables: {}), style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 16.0, 16.0, 24.0), child:
          ListView(
            padding: EdgeInsets.zero,
            primary: false,
            shrinkWrap: true,
            scrollDirection: Axis.vertical,
            children: <Widget>[
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 8.0, 0.0, 8.0), child:
                Text(FFLocalizations.of(context).getText('txt_2056cbfbb09c3050', fallback: '1. Choisissez un service', variables: {}),
                  style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              FlutterFlowDropDown<String>(
                options: [FFLocalizations.of(context).getText('txt_1929a600a0a29a3a', fallback: 'Consultation (30 min)', variables: {}), FFLocalizations.of(context).getText('txt_e8bc9d5d54d92050', fallback: 'Bilan complet (60 min)', variables: {}), FFLocalizations.of(context).getText('txt_7e367b726b216cc9', fallback: 'Urgence (15 min)', variables: {})],
                onChanged: (val) async {
safeSetState(() { _ffValues['20'] = val; });
},
                width: double.infinity,
                hintText: FFLocalizations.of(context).getText('txt_7faca0a36ba047d3', fallback: 'Sélectionnez un service', variables: {}),
                fillColor: Colors.transparent,
                borderColor: Colors.transparent,
                borderRadius: 0.0,
                elevation: 2.0,
                borderWidth: 0.0,
                margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                icon: Icon(Icons.keyboard_arrow_down_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                textStyle: FlutterFlowTheme.of(context).bodyMedium,
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 8.0), child:
                Text(FFLocalizations.of(context).getText('txt_50395a0acd8b2739', fallback: '2. Choisissez une date', variables: {}),
                  style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['24'] = range; })),
              FlutterFlowTimer(initialTime: 60000, style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _ffTimerControllers['597'] ??= FlutterFlowTimerController()),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 8.0), child:
                Text(FFLocalizations.of(context).getText('txt_bc10059b390b79f5', fallback: '3. Choisissez un créneau', variables: {}),
                  style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              FlutterFlowChoiceChips(options: [ChipData(FFLocalizations.of(context).getText('txt_24579260b47062c8', fallback: '09:00', variables: {})), ChipData(FFLocalizations.of(context).getText('txt_24620460b4797903', fallback: '09:30', variables: {})), ChipData(FFLocalizations.of(context).getText('txt_d982c6768ad79c4a', fallback: '10:00', variables: {})), ChipData(FFLocalizations.of(context).getText('txt_6c07067f6a6d69ef', fallback: '11:00', variables: {})), ChipData(FFLocalizations.of(context).getText('txt_e576665581966736', fallback: '14:00', variables: {})), ChipData(FFLocalizations.of(context).getText('txt_77f0345e61231ea0', fallback: '15:30', variables: {})), ChipData(FFLocalizations.of(context).getText('txt_d8714464e06ae467', fallback: '16:30', variables: {})), ChipData(FFLocalizations.of(context).getText('txt_2458ba6d97a20a59', fallback: '17:00', variables: {}))], onChanged: (val) async {
safeSetState(() { _ffValues['28'] = val; });
}, chipSpacing: 0.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: null, alignment: WrapAlignment.start, selectedChipStyle: ChipStyle(backgroundColor: Colors.transparent, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).info)), unselectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: FlutterFlowTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText))),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 8.0), child:
                Text(FFLocalizations.of(context).getText('txt_1227fe84d5200aff', fallback: '4. Vos coordonnées', variables: {}),
                  style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 12.0), child:
                TextFormField(
                  initialValue: (_ffValues['32'] ?? '').toString(),
                  focusNode: _ffFocus['32'],
                  onChanged: (v) async {
safeSetState(() { _ffValues['32'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: FFLocalizations.of(context).getText('txt_102586e68d384e11', fallback: 'Nom complet', variables: {}),
                    labelStyle: FlutterFlowTheme.of(context).labelMedium,
                    hintText: FFLocalizations.of(context).getText('txt_a6f032f3b43d1e42', fallback: 'Ex. : Marie Dupont', variables: {}),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: FlutterFlowTheme.of(context).bodyMedium,
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 12.0), child:
                TextFormField(
                  initialValue: (_ffValues['34'] ?? '').toString(),
                  focusNode: _ffFocus['34'],
                  onChanged: (v) async {
safeSetState(() { _ffValues['34'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: FFLocalizations.of(context).getText('txt_48dba5acac51701b', fallback: 'Téléphone', variables: {}),
                    labelStyle: FlutterFlowTheme.of(context).labelMedium,
                    hintText: FFLocalizations.of(context).getText('txt_69e54cdedb237632', fallback: 'Ex. : 06 12 34 56 78', variables: {}),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: FlutterFlowTheme.of(context).bodyMedium,
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 12.0), child:
                TextFormField(
                  initialValue: (_ffValues['36'] ?? '').toString(),
                  focusNode: _ffFocus['36'],
                  onChanged: (v) async {
safeSetState(() { _ffValues['36'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: FFLocalizations.of(context).getText('txt_d1f44f1a8bc20e67', fallback: 'Email', variables: {}),
                    labelStyle: FlutterFlowTheme.of(context).labelMedium,
                    hintText: FFLocalizations.of(context).getText('txt_cae8e52cccffb842', fallback: 'Ex. : marie@exemple.fr', variables: {}),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: FlutterFlowTheme.of(context).bodyMedium,
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 20.0), child:
                TextFormField(
                  initialValue: (_ffValues['38'] ?? '').toString(),
                  focusNode: _ffFocus['38'],
                  onChanged: (v) async {
safeSetState(() { _ffValues['38'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: FFLocalizations.of(context).getText('txt_c9f8207ee4ad6ad1', fallback: 'Notes (optionnel)', variables: {}),
                    labelStyle: FlutterFlowTheme.of(context).labelMedium,
                    hintText: FFLocalizations.of(context).getText('txt_232d5092c1676fd8', fallback: 'Motif, précisions…', variables: {}),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: FlutterFlowTheme.of(context).bodyMedium,
                ),
              ),
              FFButtonWidget(
                onPressed: () async {
                  context.pushNamed(ConfirmationPageWidget.routeName);
                },
                text: FFLocalizations.of(context).getText('txt_5dd951c28f067d5f', fallback: 'Confirmer le rendez-vous', variables: {}),
                icon: Icon(Icons.check, size: 24.0),
                options: FFButtonOptions(
                  iconPadding: EdgeInsets.all(0.0),
                  width: double.infinity,
                  height: 52.0,
                  padding: EdgeInsets.all(0.0),
                  color: Colors.transparent,
                  textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: Colors.transparent),
                  elevation: 0.0,
                  borderRadius: BorderRadius.circular(12.0),
                ),
              ),
              ClipRect(child: Signature(controller: _ffSignatures['580'] ??= SignatureController(penStrokeWidth: 2.0, penColor: FlutterFlowTheme.of(context).primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, height: 180.0,),),
              Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: FlutterFlowTheme.of(context).alternate, width: 2.0)), child:
                FlutterFlowCountController(count: (_ffValues['581'] as int?) ?? 0, updateCount: (c) async {
safeSetState(() { _ffValues['581'] = c; });
}, stepSize: 1, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: 24.0, decrementColor: FlutterFlowTheme.of(context).secondaryText, incrementColor: FlutterFlowTheme.of(context).primary, disabledColor: FlutterFlowTheme.of(context).alternate, textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
              ),
              FFCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: FlutterFlowTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: FlutterFlowTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
              Lottie.network('https://example.com/animation.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
              FlutterFlowDataTable<dynamic>(
                controller: _ffDataTableControllers['586'] ??= FlutterFlowDataTableController<dynamic>(),
                data: List.generate(4, (index) => index),
                columnsBuilder: (onSortChanged) => [
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(FFLocalizations.of(context).getText('txt_ef49aec68fd1dc66', fallback: 'Name', variables: {}),
                          style: FlutterFlowTheme.of(context).labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(FFLocalizations.of(context).getText('txt_ca7fed2bef53cb99', fallback: 'Role', variables: {}),
                          style: FlutterFlowTheme.of(context).labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(FFLocalizations.of(context).getText('txt_ad3e3c8146fc920f', fallback: 'Status', variables: {}),
                          style: FlutterFlowTheme.of(context).labelLarge,
                        ),
                    ),
                  ),
                ],
                dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
                  color: MaterialStateProperty.all(index % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                  selected: selected,
                  onSelectChanged: onSelectChanged,
                  cells: [
                    Text(FFLocalizations.of(context).getText('txt_422eefcc902aa54e', fallback: 'Edit Column 1', variables: {}),
                      style: FlutterFlowTheme.of(context).bodyMedium,
                    ),
                    Text(FFLocalizations.of(context).getText('txt_422eeecc902aa39b', fallback: 'Edit Column 2', variables: {}),
                      style: FlutterFlowTheme.of(context).bodyMedium,
                    ),
                    Text(FFLocalizations.of(context).getText('txt_422eedcc902aa1e8', fallback: 'Edit Column 3', variables: {}),
                      style: FlutterFlowTheme.of(context).bodyMedium,
                    ),
                  ].map((c) => DataCell(c)).toList(),
                ),
                paginated: true,
                selectable: false,
                hidePaginator: false,
                showFirstLastButtons: false,
                headingRowHeight: 56.0,
                dataRowHeight: 48.0,
                columnSpacing: 20.0,
                headingRowColor: FlutterFlowTheme.of(context).primary,
                borderRadius: BorderRadius.circular(8.0),
                addHorizontalDivider: true,
                addTopAndBottomDivider: false,
                hideDefaultHorizontalDivider: true,
                horizontalDividerColor: FlutterFlowTheme.of(context).secondaryBackground,
                horizontalDividerThickness: 1.0,
                addVerticalDivider: false,
              ),
              HtmlWidget(FFLocalizations.of(context).getText('txt_2a0027959ce14785', fallback: '<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>', variables: {})),
              FFChat(ai: true, hintText: 'Ask me anything...', bubbleColor: FlutterFlowTheme.of(context).primary, height: 420.0),
              ListTile(leading: CircleAvatar(child: Text('S')), title: Text(FFLocalizations.of(context).getText('txt_9836be19fa8f043c', fallback: 'Sam', variables: {}), style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text(FFLocalizations.of(context).getText('txt_c296940649d5a349', fallback: 'See you tomorrow!', variables: {})), trailing: const Text('12:30'), tileColor: FlutterFlowTheme.of(context).secondaryBackground),
              FFCheckboxGroup(options: [FFLocalizations.of(context).getText('txt_cb9d8d82dc6a6857', fallback: 'Option 1', variables: {}), FFLocalizations.of(context).getText('txt_cb9d8e82dc6a6a0a', fallback: 'Option 2', variables: {}), FFLocalizations.of(context).getText('txt_cb9d8f82dc6a6bbd', fallback: 'Option 3', variables: {})], initiallySelected: [], disabled: false, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), uncheckedTextStyle: FlutterFlowTheme.of(context).bodyMedium, activeColor: FlutterFlowTheme.of(context).primary, checkboxBorderColor: FlutterFlowTheme.of(context).secondaryText, checkColor: FlutterFlowTheme.of(context).info, onChanged: (vals) => safeSetState(() { _ffValues['590'] = vals; })),
              FlutterFlowTimer(initialTime: 60000, style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _ffTimerControllers['593'] ??= FlutterFlowTimerController()),
              AlignedTooltip(
                content: Padding(padding: const EdgeInsets.all(4.0), child: Text(FFLocalizations.of(context).getText('txt_a2d1dc045ecac767', fallback: 'Tooltip message', variables: {}), style: FlutterFlowTheme.of(context).bodyMedium)),
                triggerMode: TooltipTriggerMode.tap,
                preferredDirection: AxisDirection.down,
                backgroundColor: FlutterFlowTheme.of(context).secondaryBackground,
                elevation: 4.0,
                borderRadius: BorderRadius.circular(8.0),
                offset: 4.0,
                tailBaseWidth: 24.0,
                tailLength: 12.0,
                waitDuration: const Duration(milliseconds: 100),
                showDuration: const Duration(milliseconds: 1500),
                child:
                  FlutterFlowTimer(initialTime: 60000, style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _ffTimerControllers['595'] ??= FlutterFlowTimerController()),
              ),
              FFCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: FlutterFlowTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: FlutterFlowTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
              FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['592'] = range; })),
              Container(width: 220.0, height: 100.0, child:
                custom_widgets.CustomWidget1(width: 220.0, height: 100.0),
              ),
            ],
          ),
        ),
        ),
      ),
    );
  }
}
