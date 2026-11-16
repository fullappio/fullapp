import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:material_palette/material_palette.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class ShadedWidget extends StatefulWidget {
  const ShadedWidget({super.key});


  @override
  State<ShadedWidget> createState() => _ShadedWidgetState();
}

class _ShadedWidgetState extends State<ShadedWidget> {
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
        IridescentLiquidShaderWrap(
          params: ShaderParams(values: {'repetition': 4.0, 'softness': 0.5, 'distortion': 0.3, 'contour': 0.5, 'angleDeg': 0.0, 'stripeDiagaBias': 1.0, 'stripeTwist': 0.2, 'stripeCount': 3.0, 'stripeThickness': 0.4, 'stripeOffset': 0.0, 'stripeFalloff': 0.0, 'stripeSpeed': 1.0, 'shiftRed': 0.2, 'shiftBlue': 0.2, 'edgeBandPx': 16.0, 'edgeSmoothness': 0.35, 'warpTimeScale': 0.05, 'warpFreqInner': 0.9, 'warpFreqMiddle': 0.6, 'warpFreqHigh': 0.3, 'fbmScaleFactor': 3.9, 'stripeRippleStrength': 0.5, 'bumpWarpWeight': 0.2, 'paletteStops': 3.0}, colors: {'colorBack': Color(0x00000000), 'colorTint': Color(0x00FFFFFF), 'passColor': Color(0x00000000), 'color0': Color(0xFF00004C), 'color1': Color(0xFF610000), 'color2': Color(0xFFFFBC4C), 'color3': Color(0xFF8C1F14), 'color4': Color(0xFFE56626), 'color5': Color(0xFFFFBF59), 'color6': Color(0xFFFFEB99), 'color7': Color(0xFFFFF7D9), 'color8': Color(0xFFB3CCFF), 'color9': Color(0xFF40598C)}),
          animationMode: ShaderAnimationMode.continuous,
          child:
            Text('In a component',
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
        ),
        LayoutBuilder(
          builder: (context, constraints) {
            return VoronoiGradientShaderFill(
              width: 200.0,
              height: 200.0,
              params: ShaderParams(values: {'gradientAngle': 84.68, 'gradientScale': 0.73, 'gradientOffset': 0.22, 'noiseIntensity': 0.12, 'ditherStrength': 0.0, 'ditherScale': 1.0, 'animSpeed': 0.5, 'cellScale': 20.3, 'cellJitter': 1.0, 'distanceType': 0.45, 'outputMode': 0.0, 'cellSmoothness': 0.54, 'colorCount': 3.0, 'softness': 1.0, 'exposure': 1.0, 'contrast': 1.0, 'bumpStrength': 0.19, 'lightDirX': 0.26, 'lightDirY': 0.5, 'lightDirZ': 1.0, 'lightIntensity': 1.0, 'ambient': 0.3, 'specular': 0.22, 'shininess': 40.0, 'metallic': 0.54, 'roughness': 0.83, 'edgeFade': 1.31, 'edgeFadeMode': 2.0}, colors: {'color0': Color(0xFFFBFFDC), 'color1': Color(0xFF4DE1CB), 'color2': Color(0xFF005357), 'color3': Color(0x00808080), 'color4': Color(0x00808080), 'color5': Color(0x00808080), 'color6': Color(0x00808080), 'color7': Color(0x00808080), 'color8': Color(0x00808080), 'color9': Color(0x00808080)}),
              animationMode: ShaderAnimationMode.continuous,
              cache: true,
            );
          },
        ),
      ],
    );
  }
}
