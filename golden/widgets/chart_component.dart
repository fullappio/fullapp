import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class ChartsWidget extends StatefulWidget {
  const ChartsWidget({super.key});


  @override
  State<ChartsWidget> createState() => _ChartsWidgetState();
}

class _ChartsWidgetState extends State<ChartsWidget> {
  final Map<String, dynamic> _ffValues = {};
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    ffVariableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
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
        Container(width: 370.0, height: 230.0, color: null, child: Stack(children: [LineChart(LineChartData(lineTouchData: const LineTouchData(enabled: false), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: FlTitlesData(bottomTitles: AxisTitles(sideTitles: SideTitles(showTitles: true, interval: 10.0, reservedSize: 32.0, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: FlutterFlowTheme.of(context).bodyMedium.override()))), leftTitles: AxisTitles(sideTitles: const SideTitles(showTitles: false)), topTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)), rightTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false))), lineBarsData: [LineChartBarData(spots: [FlSpot(0, 4.00), FlSpot(1, 7.00), FlSpot(2, 3.00), FlSpot(3, 8.00), FlSpot(4, 6.00), FlSpot(5, 9.00)], isCurved: true, preventCurveOverShooting: false, color: FlutterFlowTheme.of(context).primary, barWidth: 2.0, dashArray: null, dotData: FlDotData(show: false), belowBarData: BarAreaData(show: true, color: FlutterFlowTheme.of(context).accent1)), LineChartBarData(spots: [...List.generate((FFAppState().points).length, (i) => FlSpot(i.toDouble(), (FFAppState().points)[i].toDouble()))], isCurved: true, preventCurveOverShooting: false, color: FlutterFlowTheme.of(context).primary, barWidth: 2.0, dashArray: null, dotData: FlDotData(show: false), belowBarData: BarAreaData(show: true, color: FlutterFlowTheme.of(context).accent1))])), Align(alignment: const AlignmentDirectional(1.0, -1.0), child: Container(padding: const EdgeInsets.all(5.0), decoration: BoxDecoration(border: Border.all(color: Colors.black, width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: FlutterFlowTheme.of(context).primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('Mine'))]), Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: FlutterFlowTheme.of(context).primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text(''))])])))])),
        Container(width: 370.0, height: 230.0, color: FlutterFlowTheme.of(context).secondaryBackground, child: PieChart(PieChartData(pieTouchData: PieTouchData(enabled: false), sections: [PieChartSectionData(value: 1.00, color: FlutterFlowTheme.of(context).primary.withAlpha(255), title: '1'), PieChartSectionData(value: 2.00, color: FlutterFlowTheme.of(context).primary.withAlpha(225), title: '2')]))),
      ],
    );
  }
}
