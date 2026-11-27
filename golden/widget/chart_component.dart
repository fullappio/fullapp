import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class Charts extends StatefulWidget {
  const Charts({super.key});


  @override
  State<Charts> createState() => _ChartsState();
}

class _ChartsState extends State<Charts> {
  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() { super.initState(); variableServices.addListener(_variableChanged); for (final node in _focus.values) { node.addListener(_variableChanged); } }
  @override
  Widget build(BuildContext context) {
    final points = context.select<AppState, (List<double>,)>((s) => (s.points,)).$1;

    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Container(width: 370.0, height: 230.0, color: null, child: Stack(children: [LineChart(LineChartData(lineTouchData: const LineTouchData(enabled: false), backgroundColor: context.appColors.secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: FlTitlesData(bottomTitles: AxisTitles(sideTitles: SideTitles(showTitles: true, interval: 10.0, reservedSize: 32.0, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: context.appTextStyles.bodyMedium.override()))), leftTitles: AxisTitles(sideTitles: const SideTitles(showTitles: false)), topTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)), rightTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false))), lineBarsData: [LineChartBarData(spots: [FlSpot(0, 2.00), FlSpot(1, 3.60), FlSpot(2, 0.00), FlSpot(3, 4.10), FlSpot(4, 6.10), FlSpot(5, 6.60), FlSpot(6, 9.20), FlSpot(7, 10.00), FlSpot(8, 7.10), FlSpot(9, 3.40)], isCurved: true, preventCurveOverShooting: false, color: context.appColors.primary, barWidth: 2.0, dashArray: null, dotData: FlDotData(show: false), belowBarData: BarAreaData(show: true, color: context.appColors.accent1)), LineChartBarData(spots: [...List.generate((points).length, (i) => FlSpot(i.toDouble(), (points)[i].toDouble()))], isCurved: true, preventCurveOverShooting: false, color: context.appColors.primary, barWidth: 2.0, dashArray: null, dotData: FlDotData(show: false), belowBarData: BarAreaData(show: true, color: context.appColors.accent1))])), Align(alignment: const AlignmentDirectional(1.0, 1.0), child: Container(width: 100.0, height: 50.0, padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0), decoration: BoxDecoration(borderRadius: BorderRadius.circular(0.0), border: Border.all(color: Color(0xFF000000), width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: context.appColors.primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('Mine', style: context.appTextStyles.bodyMedium))]), Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: context.appColors.primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('Legend 2', style: context.appTextStyles.bodyMedium))])])))])),
        Container(width: 370.0, height: 230.0, color: context.appColors.secondaryBackground, child: PieChart(PieChartData(pieTouchData: PieTouchData(enabled: false), sections: [PieChartSectionData(value: 1.00, color: context.appColors.primary.withAlpha(255), title: '1'), PieChartSectionData(value: 2.00, color: context.appColors.primary.withAlpha(225), title: '2')]))),
      ],
    );
  }
}
