import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_card_widget.dart';
import '/flutter_flow/flutter_flow_focusable_action_detector.dart';
import '/flutter_flow/flutter_flow_styled_border.dart';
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

  final Map<String, dynamic> _ffValues = {'82041': ''};
  final Map<String, FocusNode> _ffFocus = {'82041': FocusNode()};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, FlutterFlowTimerController> _ffTimerControllers = {};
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
            CircularPercentIndicator(percent: 0.50, radius: 60.0, lineWidth: 12.0, animation: true, animateFromLastPercent: true, center: Text('50%', style: FlutterFlowTheme.of(context).headlineSmall), progressColor: FlutterFlowTheme.of(context).primary, backgroundColor: FlutterFlowTheme.of(context).accent4),
            LinearPercentIndicator(percent: 0.30, lineHeight: 8.0, animation: false, center: Text('50%', style: FlutterFlowTheme.of(context).headlineSmall), progressColor: Color(0xFF123456), backgroundColor: FlutterFlowTheme.of(context).secondary, barRadius: Radius.circular(4.0), padding: EdgeInsets.zero),
            CircularPercentIndicator(percent: 0.50, radius: MediaQuery.sizeOf(context).width * 0.2000, lineWidth: 12.0, animation: true, animateFromLastPercent: true, startAngle: 90.0, center: Text('50%', style: FlutterFlowTheme.of(context).titleMedium.override(fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis), progressColor: Color(0xFFFF5722), backgroundColor: FlutterFlowTheme.of(context).accent4),
            CircularPercentIndicator(percent: 0.50, radius: 32.0, lineWidth: 12.0, animation: true, animateFromLastPercent: true, center: Text('50%', style: FlutterFlowTheme.of(context).headlineSmall.override(fontWeight: FontWeight.w600)), progressColor: FlutterFlowTheme.of(context).primary, backgroundColor: FlutterFlowTheme.of(context).accent4),
            CircularPercentIndicator(percent: 0.50, radius: 60.0, lineWidth: 12.0, animation: false, progressColor: FlutterFlowTheme.of(context).primary, backgroundColor: FlutterFlowTheme.of(context).accent4),
            SizedBox(width: null, height: (FFAppState().value).toDouble(), child:
              CircularPercentIndicator(percent: (FFAppState().value).toDouble(), radius: (FFAppState().value) / 2, lineWidth: (FFAppState().value).toDouble(), animation: FFAppState().flag, animateFromLastPercent: true, startAngle: FFAppState().value, center: Text(FFAppState().name, style: FlutterFlowTheme.of(context).headlineSmall.override(fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble())), progressColor: FFAppState().tint, backgroundColor: FFAppState().tint),
            ),
            SizedBox(width: null, height: (FFAppState().value).toDouble(), child:
              LinearPercentIndicator(percent: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble(), animation: FFAppState().flag, animateFromLastPercent: true, center: Text((FFAppState().count).toString(), style: FlutterFlowTheme.of(context).headlineSmall), progressColor: FFAppState().tint, backgroundColor: FFAppState().tint, barRadius: Radius.circular((FFAppState().value).toDouble() / 2), padding: EdgeInsets.zero),
            ),
            FlutterFlowTimer(initialTime: 60000, style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _ffTimerControllers['8101'] ??= FlutterFlowTimerController()),
            FlutterFlowTimer(initialTime: 90500, style: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), countUp: true, format: 'HH:mm:ss', updateInterval: 16, controller: _ffTimerControllers['8102'] ??= FlutterFlowTimerController(), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis),
            FlutterFlowTimer(initialTime: 60000, style: FlutterFlowTheme.of(context).headlineSmall.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()), countUp: false, format: 'ss', updateInterval: 1000, controller: _ffTimerControllers['8103'] ??= FlutterFlowTimerController()),
            FFButtonWidget(
              onPressed: () async {
                _ffTimerControllers['8101']?.start();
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
            AlignedTooltip(
              content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Message...', style: FlutterFlowTheme.of(context).bodyLarge)),
              triggerMode: TooltipTriggerMode.tap,
              preferredDirection: AxisDirection.down,
              backgroundColor: FlutterFlowTheme.of(context).secondaryBackground,
              elevation: 4.0,
              borderRadius: BorderRadius.circular(8.0),
              offset: 4.0,
              tailBaseWidth: 24.0,
              tailLength: 12.0,
              waitDuration: const Duration(milliseconds: 100),
              showDuration: const Duration(milliseconds: 1500),
              child:
                Text('Hover me',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
            ),
            AlignedTooltip(
              content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Message...', style: FlutterFlowTheme.of(context).bodyLarge)),
              triggerMode: TooltipTriggerMode.tap,
              preferredDirection: AxisDirection.down,
              backgroundColor: FlutterFlowTheme.of(context).secondaryBackground,
              elevation: 4.0,
              borderRadius: BorderRadius.circular(8.0),
              offset: 4.0,
              tailBaseWidth: 24.0,
              tailLength: 12.0,
              waitDuration: const Duration(milliseconds: 100),
              showDuration: const Duration(milliseconds: 1500),
              child: const SizedBox(),
            ),
            AlignedTooltip(
              content: Padding(padding: const EdgeInsets.all(4.0), child: Text('It\'s here', style: FlutterFlowTheme.of(context).bodyLarge)),
              triggerMode: TooltipTriggerMode.longPress,
              preferredDirection: AxisDirection.up,
              backgroundColor: Color(0xFF123456),
              elevation: 2.0,
              borderRadius: BorderRadius.circular(4.0),
              offset: 6.0,
              tailBaseWidth: 30.0,
              tailLength: 10.0,
              waitDuration: const Duration(milliseconds: 200),
              showDuration: const Duration(milliseconds: 3000),
              child:
                Text('Press',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
            
enableFeedback: true,
),
            FFTooltipOnFocus(builder: (tooltipController) =>
            AlignedTooltip(
              controller: tooltipController,
              content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Message...', style: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis)),
              triggerMode: TooltipTriggerMode.manual,
              preferredDirection: AxisDirection.down,
              backgroundColor: Colors.black87,
              elevation: 4.0,
              borderRadius: BorderRadius.circular(8.0),
              offset: 4.0,
              tailBaseWidth: 24.0,
              tailLength: 12.0,
              waitDuration: const Duration(milliseconds: 100),
              showDuration: const Duration(milliseconds: 1500),
              child:
                TextFormField(
                  initialValue: (_ffValues['82041'] ?? '').toString(),
                  focusNode: _ffFocus['82041'],
                  onChanged: (v) async {
safeSetState(() { _ffValues['82041'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: 'Label here...',
                    labelStyle: FlutterFlowTheme.of(context).labelMedium,
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    filled: true,
                    fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                  ),
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
            ),
            ),
            AlignedTooltip(
              content: Padding(padding: const EdgeInsets.all(4.0), child: Text(FFAppState().name, style: FlutterFlowTheme.of(context).bodyLarge.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble()))),
              triggerMode: TooltipTriggerMode.tap,
              preferredDirection: AxisDirection.down,
              backgroundColor: FFAppState().tint,
              elevation: (FFAppState().value).toDouble(),
              borderRadius: BorderRadius.circular((FFAppState().value).toDouble()),
              offset: (FFAppState().value).toDouble(),
              tailBaseWidth: (FFAppState().value).toDouble(),
              tailLength: (FFAppState().value).toDouble(),
              waitDuration: Duration(milliseconds: (FFAppState().value).toInt()),
              showDuration: Duration(milliseconds: (FFAppState().value).toInt()),
              child:
                Text('Bound',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
            ),
            AlignedTooltip(
              content: Padding(padding: const EdgeInsets.all(4.0), child: Text((FFAppState().count).toString(), style: FlutterFlowTheme.of(context).bodyLarge)),
              triggerMode: TooltipTriggerMode.tap,
              preferredDirection: AxisDirection.down,
              backgroundColor: FlutterFlowTheme.of(context).secondaryBackground,
              elevation: 4.0,
              borderRadius: BorderRadius.circular(8.0),
              offset: 4.0,
              tailBaseWidth: 24.0,
              tailLength: 12.0,
              waitDuration: const Duration(milliseconds: 100),
              showDuration: const Duration(milliseconds: 1500),
              child: const SizedBox(),
            ),
            FFFocusIndicator(
              onTap: () async {
                context.safePop();
              },
              border: Border.all(color: FlutterFlowTheme.of(context).primary, width: 2.0),
              borderRadius: BorderRadius.circular(8.0),
              child:
              AlignedTooltip(
                content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Message...', style: FlutterFlowTheme.of(context).bodyLarge)),
                triggerMode: TooltipTriggerMode.tap,
                preferredDirection: AxisDirection.down,
                backgroundColor: FlutterFlowTheme.of(context).secondaryBackground,
                elevation: 4.0,
                borderRadius: BorderRadius.circular(8.0),
                offset: 4.0,
                tailBaseWidth: 24.0,
                tailLength: 12.0,
                waitDuration: const Duration(milliseconds: 100),
                showDuration: const Duration(milliseconds: 1500),
                child:
                  Text('Tap',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
              ),
            ),
            AspectRatio(aspectRatio: 1.000,
              child:
                [
                  Container(
                    width: 100.0,
                    height: 100.0,
                    decoration: BoxDecoration(
                      color: FlutterFlowTheme.of(context).secondaryBackground,
                    ),
                  ),
                ][0],
            ),
            AspectRatio(aspectRatio: 1.000,
              child:
                const SizedBox(),
            ),
            AspectRatio(aspectRatio: 1.778,
              child:
                [
                  Text('Wide',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            AspectRatio(aspectRatio: (FFAppState().value).toDouble(),
              child:
                const SizedBox(),
            ),
            ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: 4.0, sigmaY: 4.0),
              child:
                [
                  Text('Blurred',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            [
              Text('Clear',
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
            ][0],
            ClipRRect(borderRadius: BorderRadius.circular(12.0), child: BackdropFilter(
              filter: ImageFilter.blur(sigmaX: 10.0, sigmaY: 2.5),
              child: Container(color: Color(0x3CFFFFFF),
                child:
                  [
                    Text('Frosted',
                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                    ),
                  ][0],
              ),
            )),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: BackdropFilter(
              filter: ImageFilter.blur(sigmaX: 4.0, sigmaY: 4.0),
              child: Container(color: FlutterFlowTheme.of(context).primary,
                child:
                  const SizedBox(),
              ),
            )),
            ClipRRect(borderRadius: BorderRadius.circular((FFAppState().value).toDouble()), child: BackdropFilter(
              filter: ImageFilter.blur(sigmaX: (FFAppState().value).toDouble(), sigmaY: (FFAppState().value).toDouble()),
              child: Container(color: FFAppState().tint,
                child:
                  const SizedBox(),
              ),
            )),
            ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: (FFAppState().value).toDouble(), sigmaY: 0.5),
              child:
                const SizedBox(),
            ),
            Transform.rotate(angle: 0.00000,
              child:
                [
                  Text('Moved',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            AnimatedRotation(turns: 0.1250, duration: const Duration(milliseconds: 300), alignment: Alignment.topLeft,
              child:
                [
                  Text('Moved',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            Transform.rotate(angle: -0.52360, alignment: Alignment.bottomRight,
              child:
                [
                  Text('Moved',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            AnimatedScale(scale: 1.50, duration: const Duration(milliseconds: 300), alignment: Alignment.centerLeft,
              child:
                [
                  Text('Moved',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            Transform.scale(scale: 0.75,
              child:
                [
                  Text('Moved',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            Transform.translate(offset: const Offset(12.0, -4.0),
              child:
                [
                  Text('Moved',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            Transform.scale(scale: 2.00,
              child:
                [
                  Text('Moved',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            Transform.rotate(angle: 0.00000,
              child:
                [
                  Text('Moved',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            Transform.translate(offset: Offset((FFAppState().value).toDouble(), (FFAppState().value).toDouble()),
              child:
                [
                  Text('Moved',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ][0],
            ),
            Transform.scale(scale: 3.00,
              child:
                const SizedBox(),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
