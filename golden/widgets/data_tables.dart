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

  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  final Map<String, FullDataTableController<dynamic>> _dataTableControllers = {};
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
    final items = context.select<AppState, (List<String>,)>((s) => (s.items,)).$1;
    final count = context.select<AppState, int>((s) => s.count);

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
            FullDataTable<dynamic>(
              controller: _dataTableControllers['9901'] ??= FullDataTableController<dynamic>(),
              data: List.generate(4, (index) => index),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(index % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 3',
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
            FullDataTable<dynamic>(
              controller: _dataTableControllers['9902'] ??= FullDataTableController<dynamic>(),
              data: ((items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                  onSort: onSortChanged,
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                  fixedWidth: 120.0,
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(itemIndex % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged != null ? (val) { onSelectChanged(val); safeSetState(() {}); } : null,
                cells: [
                  Text('Edit Column 1',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: context.appTextStyles.bodyMedium,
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
              headingRowColor: context.appColors.primary,
              sortIconColor: context.appColors.primary,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: context.appColors.secondaryBackground,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: false,
              checkboxUnselectedFillColor: Color(0x00000000),
              checkboxSelectedFillColor: Color(0x00000000),
              checkboxCheckColor: Color(0x8A000000),
              checkboxUnselectedBorderColor: Color(0x8A000000),
              checkboxSelectedBorderColor: Color(0x8A000000),
            ),
            FullDataTable<dynamic>(
              controller: _dataTableControllers['9903'] ??= FullDataTableController<dynamic>(),
              data: List.generate(25, (index) => index),
              numRows: 25,
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(index % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 3',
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
            FullDataTable<dynamic>(
              controller: _dataTableControllers['9904'] ??= FullDataTableController<dynamic>(),
              data: ((items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(itemIndex % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: context.appTextStyles.bodyMedium,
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
              headingRowColor: context.appColors.primary,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: context.appColors.secondaryBackground,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: false,
            ),
            FullDataTable<dynamic>(
              controller: _dataTableControllers['9905'] ??= FullDataTableController<dynamic>(),
              data: ((items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                  onSort: onSortChanged,
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(itemIndex % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.secondaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: context.appTextStyles.bodyMedium,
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
              controller: _dataTableControllers['9906'] ??= FullDataTableController<dynamic>(),
              data: ((items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(itemIndex % 2 == 0 ? context.appColors.primaryBackground : context.appColors.primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 3',
                    style: context.appTextStyles.bodyMedium,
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
              horizontalDividerColor: context.appColors.secondaryBackground,
              horizontalDividerThickness: 0.5,
              addVerticalDivider: true,
              verticalDividerColor: context.appColors.alternate,
              verticalDividerThickness: 2.0,
            ),
            FullDataTable<dynamic>(
              controller: _dataTableControllers['9907'] ??= FullDataTableController<dynamic>(),
              data: ((items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => List.generate(
                (count).toInt(),
                (columnIndex) => DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text(((columnIndex).toString())?.toString() ?? '',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                  onSort: onSortChanged,
                ),
              ),
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(itemIndex % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: List.generate(
                  (count).toInt(),
                  (columnIndex) => DataCell(
                    Text(((columnIndex).toString())?.toString() ?? '',
                      style: context.appTextStyles.bodyMedium,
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
              headingRowColor: context.appColors.primary,
              sortIconColor: context.appColors.primary,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: context.appColors.secondaryBackground,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: false,
            ),
            FullDataTable<dynamic>(
              controller: _dataTableControllers['9908'] ??= FullDataTableController<dynamic>(),
              data: ((items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 3',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(itemIndex % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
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
              headingRowColor: context.appColors.primary,
              borderRadius: BorderRadius.circular(8.0),
              addHorizontalDivider: true,
              addTopAndBottomDivider: false,
              hideDefaultHorizontalDivider: true,
              horizontalDividerColor: context.appColors.secondaryBackground,
              horizontalDividerThickness: 1.0,
              addVerticalDivider: false,
            ),
            FullDataTable<dynamic>(
              controller: _dataTableControllers['9909'] ??= FullDataTableController<dynamic>(),
              data: ((items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 2',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(itemIndex % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 2',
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
            FullDataTable<dynamic>(
              controller: _dataTableControllers['9910'] ??= FullDataTableController<dynamic>(),
              data: ((items) as List? ?? const []),
              columnsBuilder: (onSortChanged) => [
                DataColumn2(
                  label: DefaultTextStyle.merge(
                    softWrap: true,
                    child:
                      Text('Edit Header 1',
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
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
                        style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
                      ),
                  ),
                ),
              ],
              dataRowBuilder: (item, itemIndex, selected, onSelectChanged) => DataRow(
                color: WidgetStateProperty.all(itemIndex % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
                selected: selected,
                onSelectChanged: onSelectChanged,
                cells: [
                  Text('Edit Column 1',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 2',
                    style: context.appTextStyles.bodyMedium,
                  ),
                  Text('Edit Column 3',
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
            Text((((_dataTableControllers['9902']?.selectedRows.toList() ?? <int>[])).toString())?.toString() ?? '',
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                _dataTableControllers['9902']?.updateSort(columnIndex: 1, ascending: true,);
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
