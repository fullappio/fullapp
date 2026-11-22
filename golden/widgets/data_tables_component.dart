import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/core/widgets/full_data_table.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class TableCard extends StatefulWidget {
  const TableCard({super.key});


  @override
  State<TableCard> createState() => _TableCardState();
}

class _TableCardState extends State<TableCard> {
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
  void initState() { super.initState(); variableServices.addListener(_variableChanged); for (final node in _focus.values) { node.addListener(_variableChanged); } }
  @override
  Widget build(BuildContext context) {
    final items = context.select<AppState, (List<String>,)>((s) => (s.items,)).$1;

    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        FullDataTable<dynamic>(
          controller: _dataTableControllers['9942'] ??= FullDataTableController<dynamic>(),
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
      ],
    );
  }
}
