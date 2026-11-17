import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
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

  final Map<String, dynamic> _ffValues = {'9501': 5, '9502': 2.5, '9503': 5, '9504': 5, '9505': 5, '9511': 3, '9512': 2.5, '9513': 3, '9521': 0, '9522': 3, '9523': 0, '9524': 0, '9525': 0};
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
            Slider(min: 0.0, max: 10.0, value: ((_ffValues['9501'] as num?)?.toDouble() ?? 5), activeColor: FlutterFlowTheme.of(context).primary, inactiveColor: FlutterFlowTheme.of(context).alternate, onChanged: (v) async {
v = double.parse(v.toStringAsFixed(2));
safeSetState(() { _ffValues['9501'] = v; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Slid'), duration: Duration(milliseconds: 4000)),
);
}),
            Slider.adaptive(min: -5.0, max: 20.0, value: ((_ffValues['9502'] as num?)?.toDouble() ?? 2.5), activeColor: FlutterFlowTheme.of(context).primary, inactiveColor: FlutterFlowTheme.of(context).alternate, divisions: 50, label: (((_ffValues['9502'] as num?)?.toDouble() ?? 2.5)).toStringAsFixed(1), onChanged: (v) async {
safeSetState(() { _ffValues['9502'] = v; });
context.safePop();
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Changed'), duration: Duration(milliseconds: 4000)),
);
}),
            SizedBox(width: 240.0, child: Slider(min: 0.0, max: 10.0, value: ((_ffValues['9503'] as num?)?.toDouble() ?? 5), activeColor: Color(0xFFFF5722), inactiveColor: Colors.transparent, divisions: 3, onChanged: null)),
            SizedBox(width: (FFAppState().value).toDouble(), height: null, child:
              SizedBox(width: (FFAppState().value).toDouble(), child: Slider(min: (FFAppState().value).toDouble(), max: (FFAppState().value).toDouble(), value: ((_ffValues['9504'] as num?)?.toDouble() ?? (FFAppState().value).toDouble()), activeColor: FFAppState().tint, inactiveColor: FFAppState().tint, label: (((_ffValues['9504'] as num?)?.toDouble() ?? (FFAppState().value).toDouble())).toStringAsFixed(2), onChanged: (v) => safeSetState(() { _ffValues['9504'] = double.parse(v.toStringAsFixed(2)); }))),
            ),
            SizedBox(width: MediaQuery.sizeOf(context).width * 0.50, child: Slider(min: 0.0, max: 10.0, value: ((_ffValues['9505'] as num?)?.toDouble() ?? 5), activeColor: FlutterFlowTheme.of(context).primary, inactiveColor: FlutterFlowTheme.of(context).alternate, onChanged: (v) async {
safeSetState(() { _ffValues['9505'] = v; });
},
secondaryTrackValue: 0.5,
)),
            RatingBar.builder(onRatingUpdate: (v) async {
safeSetState(() { _ffValues['9511'] = v; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Rated'), duration: Duration(milliseconds: 4000)),
);
}, itemBuilder: (context, index) => Icon(Icons.star_rounded, color: FlutterFlowTheme.of(context).primary), direction: Axis.horizontal, initialRating: ((_ffValues['9511'] as num?)?.toDouble() ?? 3), unratedColor: FlutterFlowTheme.of(context).accent1, itemCount: 5, itemSize: 24.0, glowColor: FlutterFlowTheme.of(context).primary,),
            RatingBar.builder(onRatingUpdate: (v) async {
safeSetState(() { _ffValues['9512'] = v; });
}, itemBuilder: (context, index) => Icon(Icons.favorite, color: Color(0xFFFF5722)), direction: Axis.vertical, initialRating: ((_ffValues['9512'] as num?)?.toDouble() ?? 2.5), unratedColor: Colors.transparent, itemCount: 7, itemSize: 32.0, glowColor: Color(0xFFFF5722), ignoreGestures: true, itemPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 4.0, 0.0),
allowHalfRating: true,
),
            RatingBar.builder(onRatingUpdate: (v) async {
safeSetState(() { _ffValues['9513'] = v; });
context.safePop();
}, itemBuilder: (context, index) => Icon(Icons.star_rounded, color: FFAppState().tint), direction: Axis.horizontal, initialRating: FFAppState().value, unratedColor: FFAppState().tint, itemCount: (FFAppState().count).toInt(), itemSize: (FFAppState().value).toDouble(), glowColor: FFAppState().tint, itemPadding: EdgeInsets.all(2.0),),
            Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: FlutterFlowTheme.of(context).alternate, width: 2.0)), child:
              FlutterFlowCountController(count: (_ffValues['9521'] as int?) ?? 0, updateCount: (c) async {
safeSetState(() { _ffValues['9521'] = c; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Counted'), duration: Duration(milliseconds: 4000)),
);
}, stepSize: 1, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: 24.0, decrementColor: FlutterFlowTheme.of(context).secondaryText, incrementColor: FlutterFlowTheme.of(context).primary, disabledColor: FlutterFlowTheme.of(context).alternate, textStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primary, fontWeight: FontWeight.w600), contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
            ),
            Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: FlutterFlowTheme.of(context).alternate, width: 2.0)), child:
              FlutterFlowCountController(count: (_ffValues['9522'] as int?) ?? 3, updateCount: (c) async {
safeSetState(() { _ffValues['9522'] = c; });
}, stepSize: 2, minimum: 1, maximum: 9, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: 24.0, decrementColor: FlutterFlowTheme.of(context).secondaryText, incrementColor: FlutterFlowTheme.of(context).primary, disabledColor: FlutterFlowTheme.of(context).alternate, textStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primary, fontWeight: FontWeight.w600), contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
            ),
            Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: FlutterFlowTheme.of(context).alternate, width: 2.0)), child:
              FlutterFlowCountController(count: (_ffValues['9523'] as int?) ?? 0, updateCount: (c) async {
safeSetState(() { _ffValues['9523'] = c; });
}, stepSize: 1, minimum: 2, maximum: 8, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: 24.0, decrementColor: FlutterFlowTheme.of(context).secondaryText, incrementColor: FlutterFlowTheme.of(context).primary, disabledColor: FlutterFlowTheme.of(context).alternate, textStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primary, fontWeight: FontWeight.w600), contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
            ),
            Container(width: 160.0, height: 48.0, decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(12.0), border: Border.all(color: Colors.transparent, width: 1.5), boxShadow: [BoxShadow(blurRadius: 6.0, color: Color(0x33000000), offset: Offset(0, 3.0))]), child:
              FlutterFlowCountController(count: (_ffValues['9524'] as int?) ?? 0, updateCount: (c) async {
safeSetState(() { _ffValues['9524'] = c; });
}, stepSize: 1, decrementIcon: Icons.arrow_back, incrementIcon: Icons.arrow_forward, iconSize: 18.0, decrementColor: Color(0xFFFF5722), incrementColor: FlutterFlowTheme.of(context).secondary, disabledColor: Colors.transparent, textStyle: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0x80112233), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis, contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 2.0, 8.0, 2.0)),
            ),
            SizedBox(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), child:
              Container(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), decoration: BoxDecoration(color: FFAppState().tint, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: FFAppState().tint, width: 2.0), boxShadow: [BoxShadow(blurRadius: (FFAppState().value).toDouble() * 2, color: Color(0x33000000), offset: Offset(0, (FFAppState().value).toDouble()))]), child:
                FlutterFlowCountController(count: (FFAppState().count).toInt(), updateCount: (c) async {
safeSetState(() { _ffValues['9525'] = c; });
context.safePop();
}, stepSize: 1, minimum: FFAppState().count, maximum: FFAppState().count, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: (FFAppState().value).toDouble(), decrementColor: FFAppState().tint, incrementColor: FFAppState().tint, disabledColor: FFAppState().tint, textStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble(), fontWeight: FontWeight.w600, letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()), contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
