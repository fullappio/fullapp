import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/pages/confirmation_page/confirmation_page.dart';
import '/core/widgets/full_data_table.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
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
          automaticallyImplyLeading: true,
          leading: IconButton(icon: Icon(Icons.arrow_back), onPressed: () => context.safePop()),
          iconTheme: IconThemeData(color: Color(0xFFFFFFFF)),
          title: Text(AppLocalizations.of(context)!.nouveauRendezVous, style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
                Text(AppLocalizations.of(context)!.text1ChoisissezUnService,
                  style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              SizedBox(width: double.infinity, child: DropdownButtonFormField<String>(
                hint: Text(AppLocalizations.of(context)!.selectionnezUnService),
                style: context.appTextStyles.bodyMedium,
                elevation: 2,
                icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText, size: 24.0),
                items: [
                  DropdownMenuItem(value: AppLocalizations.of(context)!.consultation30Min, child: Text(AppLocalizations.of(context)!.consultation30Min)),
                  DropdownMenuItem(value: AppLocalizations.of(context)!.bilanComplet60Min, child: Text(AppLocalizations.of(context)!.bilanComplet60Min)),
                  DropdownMenuItem(value: AppLocalizations.of(context)!.urgence15Min, child: Text(AppLocalizations.of(context)!.urgence15Min)),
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
                Text(AppLocalizations.of(context)!.text2ChoisissezUneDate,
                  style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: context.appTextStyles.titleMedium, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.titleSmall.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() { _values['24'] = range; })),
              FullTimer(initialTime: 60000, style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _timerControllers['597'] ??= FullTimerController()),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 8.0), child:
                Text(AppLocalizations.of(context)!.text3ChoisissezUnCreneau,
                  style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText, fontWeight: FontWeight.w600),
                ),
              ),
              FullChoiceChips(options: [FullChipData(AppLocalizations.of(context)!.text0900), FullChipData(AppLocalizations.of(context)!.text0930), FullChipData(AppLocalizations.of(context)!.text1000), FullChipData(AppLocalizations.of(context)!.text1100), FullChipData(AppLocalizations.of(context)!.text1400), FullChipData(AppLocalizations.of(context)!.text1530), FullChipData(AppLocalizations.of(context)!.text1630), FullChipData(AppLocalizations.of(context)!.text1700)], onChanged: (val) async {
safeSetState(() { _values['28'] = val; });
}, chipSpacing: 0.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: null, alignment: WrapAlignment.start, selectedChipStyle: FullChipStyle(backgroundColor: Colors.transparent, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.info)), unselectedChipStyle: FullChipStyle(backgroundColor: context.appColors.secondaryBackground, elevation: 0.0, borderColor: context.appColors.alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText))),
              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 20.0, 0.0, 8.0), child:
                Text(AppLocalizations.of(context)!.text4VosCoordonnees,
                  style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText, fontWeight: FontWeight.w600),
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
                    labelText: AppLocalizations.of(context)!.nomComplet,
                    labelStyle: context.appTextStyles.labelMedium,
                    hintText: AppLocalizations.of(context)!.exMarieDupont,
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: context.appTextStyles.bodyMedium,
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
                    labelText: AppLocalizations.of(context)!.telephone,
                    labelStyle: context.appTextStyles.labelMedium,
                    hintText: AppLocalizations.of(context)!.ex061234,
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: context.appTextStyles.bodyMedium,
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
                    labelText: AppLocalizations.of(context)!.email,
                    labelStyle: context.appTextStyles.labelMedium,
                    hintText: AppLocalizations.of(context)!.exMarieExempleFr,
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: context.appTextStyles.bodyMedium,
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
                    labelText: AppLocalizations.of(context)!.notesOptionnel,
                    labelStyle: context.appTextStyles.labelMedium,
                    hintText: AppLocalizations.of(context)!.motifPrecisions,
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.transparent, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 0.0), borderRadius: BorderRadius.circular(0.0)),
                    filled: true,
                    fillColor: Colors.transparent,
                  ),
                  style: context.appTextStyles.bodyMedium,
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
                label: Text(AppLocalizations.of(context)!.confirmerLeRendezVous, style: context.appTextStyles.bodyMedium.override(color: Colors.transparent)),
              )),
              ClipRect(child: Signature(controller: _signatures['580'] ??= SignatureController(penStrokeWidth: 2.0, penColor: context.appColors.primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: context.appColors.secondaryBackground, height: 180.0,),),
              Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: context.appColors.alternate, width: 2.0)), child:
                FullCountController(count: (_values['581'] as int?) ?? 0, updateCount: (c) async {
safeSetState(() { _values['581'] = c; });
}, stepSize: 1, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: 24.0, decrementColor: context.appColors.secondaryText, incrementColor: context.appColors.primary, disabledColor: context.appColors.alternate, textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primary), contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
              ),
              FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: context.appTextStyles.bodyMedium, borderType: 'Outline', filled: true, fillColor: context.appColors.secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
              Lottie.network('https://example.com/animation.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
              FullDataTable<dynamic>(
                controller: _dataTableControllers['586'] ??= FullDataTableController<dynamic>(),
                data: List.generate(4, (index) => index),
                columnsBuilder: (onSortChanged) => [
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(AppLocalizations.of(context)!.name,
                          style: context.appTextStyles.labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(AppLocalizations.of(context)!.role,
                          style: context.appTextStyles.labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(AppLocalizations.of(context)!.status,
                          style: context.appTextStyles.labelLarge,
                        ),
                    ),
                  ),
                ],
                dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
                  color: MaterialStateProperty.all(index % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
                  selected: selected,
                  onSelectChanged: onSelectChanged,
                  cells: [
                    Text(AppLocalizations.of(context)!.editColumn1,
                      style: context.appTextStyles.bodyMedium,
                    ),
                    Text(AppLocalizations.of(context)!.editColumn2,
                      style: context.appTextStyles.bodyMedium,
                    ),
                    Text(AppLocalizations.of(context)!.editColumn3,
                      style: context.appTextStyles.bodyMedium,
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
                headingRowColor: context.appColors.primary,
                borderRadius: BorderRadius.circular(8.0),
                addHorizontalDivider: true,
                addTopAndBottomDivider: false,
                hideDefaultHorizontalDivider: true,
                horizontalDividerColor: context.appColors.secondaryBackground,
                horizontalDividerThickness: 1.0,
                addVerticalDivider: false,
              ),
              HtmlWidget(AppLocalizations.of(context)!.h2HelloH2P),
              FullChat(ai: true, hintText: 'Ask me anything...', bubbleColor: context.appColors.primary, height: 420.0),
              ListTile(leading: CircleAvatar(child: Text('S')), title: Text(AppLocalizations.of(context)!.sam, style: context.appTextStyles.titleMedium), subtitle: Text(AppLocalizations.of(context)!.seeYouTomorrow), trailing: const Text('12:30'), tileColor: context.appColors.secondaryBackground),
              FullCheckboxGroup(options: [AppLocalizations.of(context)!.option1, AppLocalizations.of(context)!.option2, AppLocalizations.of(context)!.option3], initiallySelected: [], disabled: false, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primary), uncheckedTextStyle: context.appTextStyles.bodyMedium, activeColor: context.appColors.primary, checkboxBorderColor: context.appColors.secondaryText, checkColor: context.appColors.info, onChanged: (vals) => safeSetState(() { _values['590'] = vals; })),
              FullTimer(initialTime: 60000, style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _timerControllers['593'] ??= FullTimerController()),
              AlignedTooltip(
                content: Padding(padding: const EdgeInsets.all(4.0), child: Text(AppLocalizations.of(context)!.tooltipMessage, style: context.appTextStyles.bodyMedium)),
                triggerMode: TooltipTriggerMode.tap,
                preferredDirection: AxisDirection.down,
                backgroundColor: context.appColors.secondaryBackground,
                elevation: 4.0,
                borderRadius: BorderRadius.circular(8.0),
                offset: 4.0,
                tailBaseWidth: 24.0,
                tailLength: 12.0,
                waitDuration: const Duration(milliseconds: 100),
                showDuration: const Duration(milliseconds: 1500),
                child:
                  FullTimer(initialTime: 60000, style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _timerControllers['595'] ??= FullTimerController()),
              ),
              FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: context.appTextStyles.bodyMedium, borderType: 'Outline', filled: true, fillColor: context.appColors.secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
              FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: context.appTextStyles.titleMedium, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.titleSmall.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() { _values['592'] = range; })),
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
