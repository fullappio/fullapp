import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/pages/confirmation_page/confirmation_page.dart';
import '/core/widgets/full_data_table.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/widgets/full_calendar.dart';
import '/core/widgets/full_chat.dart';
import '/core/widgets/full_checkbox_group.dart';
import '/core/widgets/full_choice_chips.dart';
import '/core/widgets/full_count_controller.dart';
import '/core/widgets/full_credit_card_form.dart';
import '/core/widgets/full_timer.dart';

class PriseRendezVousPage extends StatefulWidget {
  const PriseRendezVousPage({super.key});


  static String routeName = 'PriseRendezVousPage';
  static String routePath = '/priseRendezVous';

  @override
  State<PriseRendezVousPage> createState() => _PriseRendezVousPageState();
}

class _PriseRendezVousPageState extends State<PriseRendezVousPage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _values = {'20': '', '28': '', '32': '', '34': '', '36': '', '38': '', '581': 0};
  final Map<String, FocusNode> _focus = {'32': FocusNode(), '34': FocusNode(), '36': FocusNode(), '38': FocusNode()};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  final Map<String, FullDataTableController<dynamic>> _dataTableControllers = {};
  final Map<String, FullTimerController> _timerControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    for (final controller in _dataTableControllers.values) { controller.dispose(); }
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
    context.watch<AppState>();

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
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text(AppLocalizations.of(context).getText('txt_7b2bc77ef679636e', fallback: 'Nouveau rendez-vous', variables: {}), style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
                Text(AppLocalizations.of(context).getText('txt_2056cbfbb09c3050', fallback: '1. Choisissez un service', variables: {}),
                  style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              SizedBox(width: double.infinity, child: DropdownButtonFormField<String>(
                hint: Text(AppLocalizations.of(context).getText('txt_7faca0a36ba047d3', fallback: 'Sélectionnez un service', variables: {})),
                style: AppTheme.of(context).bodyMedium,
                elevation: 2,
                icon: Icon(Icons.keyboard_arrow_down_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
                items: [
                  DropdownMenuItem(value: AppLocalizations.of(context).getText('txt_1929a600a0a29a3a', fallback: 'Consultation (30 min)', variables: {}), child: Text(AppLocalizations.of(context).getText('txt_1929a600a0a29a3a', fallback: 'Consultation (30 min)', variables: {}))),
                  DropdownMenuItem(value: AppLocalizations.of(context).getText('txt_e8bc9d5d54d92050', fallback: 'Bilan complet (60 min)', variables: {}), child: Text(AppLocalizations.of(context).getText('txt_e8bc9d5d54d92050', fallback: 'Bilan complet (60 min)', variables: {}))),
                  DropdownMenuItem(value: AppLocalizations.of(context).getText('txt_7e367b726b216cc9', fallback: 'Urgence (15 min)', variables: {}), child: Text(AppLocalizations.of(context).getText('txt_7e367b726b216cc9', fallback: 'Urgence (15 min)', variables: {}))),
                ],
                onChanged: (val) async {
safeSetState(() { _values['20'] = val; });
},
                decoration: InputDecoration(
                  filled: true,
                  fillColor: Colors.transparent,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 1.0), borderRadius: BorderRadius.circular(0.0)),
                ),
              )),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 8.0), child:
                Text(AppLocalizations.of(context).getText('txt_50395a0acd8b2739', fallback: '2. Choisissez une date', variables: {}),
                  style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, color: AppTheme.of(context).primary, iconColor: AppTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _values['24'] = range; })),
              FullTimer(initialTime: 60000, style: AppTheme.of(context).headlineSmall.override(color: AppTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _timerControllers['597'] ??= FullTimerController()),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 8.0), child:
                Text(AppLocalizations.of(context).getText('txt_bc10059b390b79f5', fallback: '3. Choisissez un créneau', variables: {}),
                  style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              FullChoiceChips(options: [FullChipData(AppLocalizations.of(context).getText('txt_24579260b47062c8', fallback: '09:00', variables: {})), FullChipData(AppLocalizations.of(context).getText('txt_24620460b4797903', fallback: '09:30', variables: {})), FullChipData(AppLocalizations.of(context).getText('txt_d982c6768ad79c4a', fallback: '10:00', variables: {})), FullChipData(AppLocalizations.of(context).getText('txt_6c07067f6a6d69ef', fallback: '11:00', variables: {})), FullChipData(AppLocalizations.of(context).getText('txt_e576665581966736', fallback: '14:00', variables: {})), FullChipData(AppLocalizations.of(context).getText('txt_77f0345e61231ea0', fallback: '15:30', variables: {})), FullChipData(AppLocalizations.of(context).getText('txt_d8714464e06ae467', fallback: '16:30', variables: {})), FullChipData(AppLocalizations.of(context).getText('txt_2458ba6d97a20a59', fallback: '17:00', variables: {}))], onChanged: (val) async {
safeSetState(() { _values['28'] = val; });
}, chipSpacing: 0.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: null, alignment: WrapAlignment.start, selectedChipStyle: FullChipStyle(backgroundColor: Colors.transparent, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).info)), unselectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: AppTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText))),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 8.0), child:
                Text(AppLocalizations.of(context).getText('txt_1227fe84d5200aff', fallback: '4. Vos coordonnées', variables: {}),
                  style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 12.0), child:
                TextFormField(
                  initialValue: (_values['32'] ?? '').toString(),
                  focusNode: _focus['32'],
                  onChanged: (v) async {
safeSetState(() { _values['32'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: AppLocalizations.of(context).getText('txt_102586e68d384e11', fallback: 'Nom complet', variables: {}),
                    labelStyle: AppTheme.of(context).labelMedium,
                    hintText: AppLocalizations.of(context).getText('txt_a6f032f3b43d1e42', fallback: 'Ex. : Marie Dupont', variables: {}),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: AppTheme.of(context).bodyMedium,
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 12.0), child:
                TextFormField(
                  initialValue: (_values['34'] ?? '').toString(),
                  focusNode: _focus['34'],
                  onChanged: (v) async {
safeSetState(() { _values['34'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: AppLocalizations.of(context).getText('txt_48dba5acac51701b', fallback: 'Téléphone', variables: {}),
                    labelStyle: AppTheme.of(context).labelMedium,
                    hintText: AppLocalizations.of(context).getText('txt_69e54cdedb237632', fallback: 'Ex. : 06 12 34 56 78', variables: {}),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: AppTheme.of(context).bodyMedium,
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 12.0), child:
                TextFormField(
                  initialValue: (_values['36'] ?? '').toString(),
                  focusNode: _focus['36'],
                  onChanged: (v) async {
safeSetState(() { _values['36'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: AppLocalizations.of(context).getText('txt_d1f44f1a8bc20e67', fallback: 'Email', variables: {}),
                    labelStyle: AppTheme.of(context).labelMedium,
                    hintText: AppLocalizations.of(context).getText('txt_cae8e52cccffb842', fallback: 'Ex. : marie@exemple.fr', variables: {}),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: AppTheme.of(context).bodyMedium,
                ),
              ),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 20.0), child:
                TextFormField(
                  initialValue: (_values['38'] ?? '').toString(),
                  focusNode: _focus['38'],
                  onChanged: (v) async {
safeSetState(() { _values['38'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: AppLocalizations.of(context).getText('txt_c9f8207ee4ad6ad1', fallback: 'Notes (optionnel)', variables: {}),
                    labelStyle: AppTheme.of(context).labelMedium,
                    hintText: AppLocalizations.of(context).getText('txt_232d5092c1676fd8', fallback: 'Motif, précisions…', variables: {}),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: AppTheme.of(context).bodyMedium,
                ),
              ),
              SizedBox(width: double.infinity, height: 52.0, child: ElevatedButton.icon(
                onPressed: () async {
                  context.pushNamed(ConfirmationPage.routeName);
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: Colors.transparent,
                  foregroundColor: Colors.transparent,
                  elevation: 0.0,
                  padding: EdgeInsets.all(0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                ),
                icon: Icon(Icons.check, size: 24.0),
                label: Text(AppLocalizations.of(context).getText('txt_5dd951c28f067d5f', fallback: 'Confirmer le rendez-vous', variables: {}), style: AppTheme.of(context).bodyMedium.override(color: Colors.transparent)),
              )),
              ClipRect(child: Signature(controller: _signatures['580'] ??= SignatureController(penStrokeWidth: 2.0, penColor: AppTheme.of(context).primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: AppTheme.of(context).secondaryBackground, height: 180.0,),),
              Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: AppTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: AppTheme.of(context).alternate, width: 2.0)), child:
                FullCountController(count: (_values['581'] as int?) ?? 0, updateCount: (c) async {
safeSetState(() { _values['581'] = c; });
}, stepSize: 1, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: 24.0, decrementColor: AppTheme.of(context).secondaryText, incrementColor: AppTheme.of(context).primary, disabledColor: AppTheme.of(context).alternate, textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary), contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
              ),
              FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: AppTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: AppTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
              Lottie.network('https://example.com/animation.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
              FullDataTable<dynamic>(
                controller: _dataTableControllers['586'] ??= FullDataTableController<dynamic>(),
                data: List.generate(4, (index) => index),
                columnsBuilder: (onSortChanged) => [
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(AppLocalizations.of(context).getText('txt_ef49aec68fd1dc66', fallback: 'Name', variables: {}),
                          style: AppTheme.of(context).labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(AppLocalizations.of(context).getText('txt_ca7fed2bef53cb99', fallback: 'Role', variables: {}),
                          style: AppTheme.of(context).labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(AppLocalizations.of(context).getText('txt_ad3e3c8146fc920f', fallback: 'Status', variables: {}),
                          style: AppTheme.of(context).labelLarge,
                        ),
                    ),
                  ),
                ],
                dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
                  color: MaterialStateProperty.all(index % 2 == 0 ? AppTheme.of(context).secondaryBackground : AppTheme.of(context).primaryBackground,),
                  selected: selected,
                  onSelectChanged: onSelectChanged,
                  cells: [
                    Text(AppLocalizations.of(context).getText('txt_422eefcc902aa54e', fallback: 'Edit Column 1', variables: {}),
                      style: AppTheme.of(context).bodyMedium,
                    ),
                    Text(AppLocalizations.of(context).getText('txt_422eeecc902aa39b', fallback: 'Edit Column 2', variables: {}),
                      style: AppTheme.of(context).bodyMedium,
                    ),
                    Text(AppLocalizations.of(context).getText('txt_422eedcc902aa1e8', fallback: 'Edit Column 3', variables: {}),
                      style: AppTheme.of(context).bodyMedium,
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
                headingRowColor: AppTheme.of(context).primary,
                borderRadius: BorderRadius.circular(8.0),
                addHorizontalDivider: true,
                addTopAndBottomDivider: false,
                hideDefaultHorizontalDivider: true,
                horizontalDividerColor: AppTheme.of(context).secondaryBackground,
                horizontalDividerThickness: 1.0,
                addVerticalDivider: false,
              ),
              HtmlWidget(AppLocalizations.of(context).getText('txt_2a0027959ce14785', fallback: '<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>', variables: {})),
              FullChat(ai: true, hintText: 'Ask me anything...', bubbleColor: AppTheme.of(context).primary, height: 420.0),
              ListTile(leading: CircleAvatar(child: Text('S')), title: Text(AppLocalizations.of(context).getText('txt_9836be19fa8f043c', fallback: 'Sam', variables: {}), style: AppTheme.of(context).titleMedium), subtitle: Text(AppLocalizations.of(context).getText('txt_c296940649d5a349', fallback: 'See you tomorrow!', variables: {})), trailing: const Text('12:30'), tileColor: AppTheme.of(context).secondaryBackground),
              FullCheckboxGroup(options: [AppLocalizations.of(context).getText('txt_cb9d8d82dc6a6857', fallback: 'Option 1', variables: {}), AppLocalizations.of(context).getText('txt_cb9d8e82dc6a6a0a', fallback: 'Option 2', variables: {}), AppLocalizations.of(context).getText('txt_cb9d8f82dc6a6bbd', fallback: 'Option 3', variables: {})], initiallySelected: [], disabled: false, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary), uncheckedTextStyle: AppTheme.of(context).bodyMedium, activeColor: AppTheme.of(context).primary, checkboxBorderColor: AppTheme.of(context).secondaryText, checkColor: AppTheme.of(context).info, onChanged: (vals) => safeSetState(() { _values['590'] = vals; })),
              FullTimer(initialTime: 60000, style: AppTheme.of(context).headlineSmall.override(color: AppTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _timerControllers['593'] ??= FullTimerController()),
              AlignedTooltip(
                content: Padding(padding: const EdgeInsets.all(4.0), child: Text(AppLocalizations.of(context).getText('txt_a2d1dc045ecac767', fallback: 'Tooltip message', variables: {}), style: AppTheme.of(context).bodyMedium)),
                triggerMode: TooltipTriggerMode.tap,
                preferredDirection: AxisDirection.down,
                backgroundColor: AppTheme.of(context).secondaryBackground,
                elevation: 4.0,
                borderRadius: BorderRadius.circular(8.0),
                offset: 4.0,
                tailBaseWidth: 24.0,
                tailLength: 12.0,
                waitDuration: const Duration(milliseconds: 100),
                showDuration: const Duration(milliseconds: 1500),
                child:
                  FullTimer(initialTime: 60000, style: AppTheme.of(context).headlineSmall.override(color: AppTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _timerControllers['595'] ??= FullTimerController()),
              ),
              FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: AppTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: AppTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
              FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, color: AppTheme.of(context).primary, iconColor: AppTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _values['592'] = range; })),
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
