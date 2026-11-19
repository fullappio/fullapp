import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/table_card.dart';
import '/core/widgets/full_data_table.dart';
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

  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, FullDataTableController<dynamic>> _ffDataTableControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_ffVariableChanged);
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
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9901'] ??= FullDataTableController<dynamic>(),
              data: List.generate(4, (index) => index),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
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
                  Text('Edit Column 1',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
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
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9902'] ??= FullDataTableController<dynamic>(),
              data: ((AppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                  onSort: onSortChanged,
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                  fixedWidth: 120.0,
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? AppTheme.of(context).secondaryBackground : AppTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged != null ? (val) { onSelectChanged(val); safeSetState(() {}); } : null,
                cells: [
                  Text('Edit Column 1',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: AppTheme.of(context).bodyMedium,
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
              headingRowColor: AppTheme.of(context).primary,
              sortIconColor: AppTheme.of(context).primary,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: AppTheme.of(context).secondaryBackground,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: false,
              checkboxUnselectedFillColor: Color(0x00000000),
              checkboxSelectedFillColor: Color(0x00000000),
              checkboxCheckColor: Color(0x8A000000),
              checkboxUnselectedBorderColor: Color(0x8A000000),
              checkboxSelectedBorderColor: Color(0x8A000000),
            ),
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9903'] ??= FullDataTableController<dynamic>(),
              data: List.generate(25, (index) => index),
              numRows: 25,
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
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
                  Text('Edit Column 1',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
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
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9904'] ??= FullDataTableController<dynamic>(),
              data: ((AppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? AppTheme.of(context).secondaryBackground : AppTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: AppTheme.of(context).bodyMedium,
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
              headingRowColor: AppTheme.of(context).primary,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: AppTheme.of(context).secondaryBackground,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: false,
            ),
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9905'] ??= FullDataTableController<dynamic>(),
              data: ((AppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                  onSort: onSortChanged,
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? AppTheme.of(context).secondaryBackground : AppTheme.of(context).secondaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: AppTheme.of(context).bodyMedium,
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
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9906'] ??= FullDataTableController<dynamic>(),
              data: ((AppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? AppTheme.of(context).primaryBackground : AppTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: AppTheme.of(context).bodyMedium,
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
              horizontalDividerColor: AppTheme.of(context).secondaryBackground,
              horizontalDividerThickness: 0.5,
              addVerticalDivider: true,
              verticalDividerColor: AppTheme.of(context).alternate,
              verticalDividerThickness: 2.0,
            ),
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9907'] ??= FullDataTableController<dynamic>(),
              data: ((AppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => List.generate(
                (AppState().count).toInt(),
                (columnIndex) => DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text(((columnIndex).toString())?.toString() ?? '',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                  onSort: onSortChanged,
                ),
              ),
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? AppTheme.of(context).secondaryBackground : AppTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: List.generate(
                  (AppState().count).toInt(),
                  (columnIndex) => DataCell(
                    Text(((columnIndex).toString())?.toString() ?? '',
                      style: AppTheme.of(context).bodyMedium,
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
              headingRowColor: AppTheme.of(context).primary,
              sortIconColor: AppTheme.of(context).primary,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: AppTheme.of(context).secondaryBackground,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: false,
            ),
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9908'] ??= FullDataTableController<dynamic>(),
              data: ((AppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? AppTheme.of(context).secondaryBackground : AppTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  const SizedBox(),
                  const SizedBox(),
                  const SizedBox(),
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
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9909'] ??= FullDataTableController<dynamic>(),
              data: ((AppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? AppTheme.of(context).secondaryBackground : AppTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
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
            FullDataTable<dynamic>(
              controller: _ffDataTableControllers['9910'] ??= FullDataTableController<dynamic>(),
              data: ((AppState().items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: AppTheme.of(context).labelLarge,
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
                        style: AppTheme.of(context).labelLarge,
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: MaterialStateProperty.all(itemIndex % 2 == 0 ? AppTheme.of(context).secondaryBackground : AppTheme.of(context).primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: AppTheme.of(context).bodyMedium,
                  ),
                  Text('Edit Column 3',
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
            Text((((_ffDataTableControllers['9902']?.selectedRows.toList() ?? <int>[])).toString())?.toString() ?? '',
              style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
            ),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                _ffDataTableControllers['9902']?.updateSort(columnIndex: 1, ascending: true,);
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
            DataTable(
              columns: [DataColumn(label: Text('Name')), DataColumn(label: Text('Role')), DataColumn(label: Text('Status'))],
              rows: List.generate(3, (i) => DataRow(cells: List.generate(3, (j) => DataCell(Text(j == 0 ? 'Row ${i + 1}' : 'Value $j'))))),
            ),
            DataTable(
              columns: [DataColumn(label: Text('Id')), DataColumn(label: Text('It\'s'))],
              rows: List.generate(7, (i) => DataRow(cells: List.generate(2, (j) => DataCell(Text(j == 0 ? 'Row ${i + 1}' : 'Value $j'))))),
            ),
            const SizedBox(),
          ],
        ),
        ),
      ),
    );
  }
}
