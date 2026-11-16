import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/flutter_flow/flutter_flow_data_table.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class TableCardWidget extends StatefulWidget {
  const TableCardWidget({super.key});


  @override
  State<TableCardWidget> createState() => _TableCardWidgetState();
}

class _TableCardWidgetState extends State<TableCardWidget> {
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
  void initState() { super.initState(); ffVariableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        FlutterFlowDataTable<dynamic>(
          controller: _ffDataTableControllers['9942'] ??= FlutterFlowDataTableController<dynamic>(),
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
      ],
    );
  }
}
