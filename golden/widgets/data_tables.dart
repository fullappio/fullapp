import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/table_card_widget.dart';
import '/flutter_flow/flutter_flow_data_table.dart';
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

  final Map<String, dynamic> _ffValues = {};
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, FlutterFlowDataTableController<dynamic>> _ffDataTableControllers = {};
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
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9901'] ??= FlutterFlowDataTableController<dynamic>(),
              data: List.generate(4, (index) => index),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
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
                  Text('Edit Column 1',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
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
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9902'] ??= FlutterFlowDataTableController<dynamic>(),
              data: ((FFAppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                  onSort: onSortChanged,
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                  fixedWidth: 120.0,
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged != null ? (val) { onSelectChanged(val); safeSetState(() {}); } : null,
                cells: [
                  Text('Edit Column 1',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                ].map((c) => DataCell(c)).toList(),
              ),
              paginated: false,
              selectable: true,
              hidePaginator: true,
              showFirstLastButtons: true,
              headingRowHeight: 56.0,
              dataRowHeight: 48.0,
              columnSpacing: 20.0,
              headingRowColor: FlutterFlowTheme.of(context).primary,
              sortIconColor: FlutterFlowTheme.of(context).primary,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: FlutterFlowTheme.of(context).secondaryBackground,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: false,
              checkboxUnselectedFillColor: Color(0x00000000),
              checkboxSelectedFillColor: Color(0x00000000),
              checkboxCheckColor: Color(0x8A000000),
              checkboxUnselectedBorderColor: Color(0x8A000000),
              checkboxSelectedBorderColor: Color(0x8A000000),
            ),
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9903'] ??= FlutterFlowDataTableController<dynamic>(),
              data: List.generate(25, (index) => index),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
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
                  Text('Edit Column 1',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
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
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9904'] ??= FlutterFlowDataTableController<dynamic>(),
              data: ((FFAppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                ].map((c) => DataCell(c)).toList(),
              ),
              paginated: true,
              selectable: false,
              hidePaginator: false,
              showFirstLastButtons: false,
              width: 600.0,
              height: MediaQuery.sizeOf(context).height * 0.5000,
              minWidth: double.infinity,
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
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9905'] ??= FlutterFlowDataTableController<dynamic>(),
              data: ((FFAppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                  onSort: onSortChanged,
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).secondaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                ].map((c) => DataCell(c)).toList(),
              ),
              paginated: true,
              selectable: true,
              hidePaginator: false,
              showFirstLastButtons: false,
              headingRowHeight: 56.0,
              dataRowHeight: 48.0,
              columnSpacing: 20.0,
              headingRowColor: null,
              sortIconColor: null,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: null,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: true,
              verticalDividerColor: null,
              verticalDividerThickness: 1.0,
              checkboxUnselectedFillColor: null,
              checkboxSelectedFillColor: null,
              checkboxCheckColor: null,
              checkboxUnselectedBorderColor: null,
              checkboxSelectedBorderColor: null,
            ),
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9906'] ??= FlutterFlowDataTableController<dynamic>(),
              data: ((FFAppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? FlutterFlowTheme.of(context).primaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                ].map((c) => DataCell(c)).toList(),
              ),
              paginated: true,
              selectable: false,
              hidePaginator: false,
              showFirstLastButtons: false,
              headingRowHeight: 64.0,
              dataRowHeight: 40.5,
              columnSpacing: 12.0,
              headingRowColor: Color(0xFF123456),
              borderRadius: BorderRadius.circular(0.0),
              addHorizontalDivider: false,
              addTopAndBottomDivider: true,
              hideDefaultHorizontalDivider: false,
              horizontalDividerColor: FlutterFlowTheme.of(context).secondaryBackground,
              horizontalDividerThickness: 0.5,
              addVerticalDivider: true,
              verticalDividerColor: FlutterFlowTheme.of(context).alternate,
              verticalDividerThickness: 2.0,
            ),
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9907'] ??= FlutterFlowDataTableController<dynamic>(),
              data: ((FFAppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => List.generate(
                (FFAppState().count).toInt(),
                (columnIndex) => DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text(((columnIndex).toString())?.toString() ?? '',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                  onSort: onSortChanged,
                ),
              ),
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: List.generate(
                  (FFAppState().count).toInt(),
                  (columnIndex) => DataCell(
                    Text(((columnIndex).toString())?.toString() ?? '',
                      style: FlutterFlowTheme.of(context).bodyMedium,
                    ),
                  ),
                ),
              ),
              paginated: true,
              selectable: false,
              hidePaginator: false,
              showFirstLastButtons: false,
              headingRowHeight: 56.0,
              dataRowHeight: 48.0,
              columnSpacing: 20.0,
              headingRowColor: FlutterFlowTheme.of(context).primary,
              sortIconColor: FlutterFlowTheme.of(context).primary,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: FlutterFlowTheme.of(context).secondaryBackground,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: false,
            ),
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9908'] ??= FlutterFlowDataTableController<dynamic>(),
              data: ((FFAppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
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
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9909'] ??= FlutterFlowDataTableController<dynamic>(),
              data: ((FFAppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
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
            FlutterFlowDataTable<dynamic>(
              controller: _ffDataTableControllers['9910'] ??= FlutterFlowDataTableController<dynamic>(),
              data: ((FFAppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      const SizedBox(),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: FlutterFlowTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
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
            Text((((_ffDataTableControllers['9902']?.selectedRows.toList() ?? <int>[])).toString())?.toString() ?? '',
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
            FFButtonWidget(
              onPressed: () async {
                _ffDataTableControllers['9902']?.updateSort(columnIndex: 1, ascending: true,);
              },
              text: 'Button',
              options: FFButtonOptions(
                iconPadding: EdgeInsets.all(0.0),
                height: 40.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                color: FlutterFlowTheme.of(context).primary,
                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                elevation: 0.0,
                borderRadius: BorderRadius.circular(8.0),
              ),
            ),
            DataTable(
              columns: [DataColumn(label: Text('Name')), DataColumn(label: Text('Role')), DataColumn(label: Text('Status'))],
              rows: List.generate(3, (i) => DataRow(cells: List.generate(3, (j) => DataCell(Text(j == 0 ? 'Row ${i + 1}' : 'Value $j'))))),
            ),
            DataTable(
              columns: [DataColumn(label: Text('Id')), DataColumn(label: Text('It\'s'))],
              rows: List.generate(7, (i) => DataRow(cells: List.generate(2, (j) => DataCell(Text(j == 0 ? 'Row ${i + 1}' : 'Value $j'))))),
            ),
            DataTable(
              columns: [],
              rows: List.generate(1, (i) => DataRow(cells: List.generate(1, (j) => DataCell(Text(j == 0 ? 'Row ${i + 1}' : 'Value $j'))))),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
