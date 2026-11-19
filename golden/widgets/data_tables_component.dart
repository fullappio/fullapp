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
  void initState() { super.initState(); variableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        FullDataTable<dynamic>(
          controller: _ffDataTableControllers['9942'] ??= FullDataTableController<dynamic>(),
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
      ],
    );
  }
}
