import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/shaded_widget.dart';
import 'package:material_palette/material_palette.dart';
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

  final Map<String, dynamic> _ffValues = {};
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, bool> _ffShaderAnimRunning = {};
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
            RippleShaderWrap(
              params: ShaderParams(values: {'frequency': 1.5, 'numWaves': 5.0, 'amplitude': 1.0, 'speed': 1.0, 'origin1X': 1.0, 'origin1Y': -1.0, 'origin2X': -1.0, 'origin2Y': 1.0, 'originScale': 1.5}, colors: {'bgColor': Color(0xFF202329)}),
              animationMode: (_ffShaderAnimRunning['9001'] ?? false) ? ShaderAnimationMode.continuous : ShaderAnimationMode.implicit,
              child:
                Text('Shaded',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
            ),
            RippleShaderWrap(
              params: ShaderParams(values: {'frequency': 1.5, 'numWaves': 5.0, 'amplitude': 1.0, 'speed': 1.0, 'origin1X': 1.0, 'origin1Y': -1.0, 'origin2X': -1.0, 'origin2Y': 1.0, 'originScale': 1.5}, colors: {'bgColor': Color(0xFF202329)}),
              animationMode: ShaderAnimationMode.continuous,
              child: Container(),
            ),
            BurnShaderWrap(
              params: ShaderParams(values: {'angle': 2.75, 'scale': 0.0, 'offset': 0.0, 'noiseScale': 8.85, 'edgeWidth': 0.18, 'glowIntensity': 3.56, 'speed': 0.3}, colors: {'fireColor': FlutterFlowTheme.of(context).primary}),
              animationMode: ShaderAnimationMode.continuous,
              child:
                Text('Burnt',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
            ),
            ClickableRippleShaderWrap(
              params: ShaderParams(values: {'amplitude': 0.07, 'frequency': 15.0, 'decay': 4.0, 'speed': 2.0, 'rippleDuration': 3.0}, colors: {'bgColor': Color(0xFF202329)}),
              animationMode: ShaderAnimationMode.explicit,
              animationConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (1500.0).round()), curve: Curves.bounceOut, delay: Duration(milliseconds: (250.0).round()), loop: true, reverse: true, invert: true, rangeStart: 0.10, rangeEnd: 0.82),
              interactive: false,
              persistTaps: true,
              tapConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (800.0).round()), curve: Curves.easeInOut, delay: Duration(milliseconds: (120.5).round()), reverse: true, invert: false, rangeStart: 0.20000000298023224, rangeEnd: 0.8999999761581421),
              child:
                ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/104/600',
                  width: 200.0,
                  height: 200.0,
                  fit: BoxFit.cover,
                )),
            ),
            TappableBurnShaderWrap(
              params: ShaderParams(values: {'frequency': 1.5, 'numWaves': 5.0, 'amplitude': 1.0, 'speed': 1.0, 'origin1X': 1.0, 'origin1Y': -1.0, 'origin2X': -1.0, 'origin2Y': 1.0, 'originScale': 1.5}, colors: {'bgColor': Color(0xFF202329)}),
              animationMode: ShaderAnimationMode.implicit,
              time: 0.50,
              interactive: true,
              tapConfig: ShaderAnimationConfig(rangeEnd: 0.5),
              child: Container(),
            ),
            PixelDissolveShaderWrap(
              params: ShaderParams(values: {'angle': 14.0, 'scale': 1.0, 'offset': 0.0, 'pixelSize': 5.11, 'edgeWidth': 0.35, 'scatter': 0.36, 'noiseAmount': 0.93, 'speed': 0.21}),
              animationMode: ShaderAnimationMode.continuous,
              cache: true,
              child: Container(),
            ),
            RippleShaderWrap(
              animationMode: ShaderAnimationMode.continuous,
              child: Container(),
            ),
            RippleShaderWrap(
              params: ShaderParams(values: {'gradientAngle': 110.41, 'gradientScale': 0.6, 'gradientOffset': -0.24, 'noiseDensity': 160.7, 'noiseIntensity': 0.65, 'stippleStrength': 0.0, 'ditherStrength': 3.66, 'ditherScale': 0.4, 'animSpeed': 0.0, 'colorCount': 2.0, 'softness': 0.0, 'exposure': 1.0, 'contrast': 1.0}, colors: {'color0': Color(0xFFEBC8D8), 'color1': Color(0xFF738CBF), 'color2': Color(0x00808080), 'color3': Color(0x00808080), 'color4': Color(0x00808080), 'color5': Color(0x00808080), 'color6': Color(0x00808080), 'color7': Color(0x00808080), 'color8': Color(0x00808080), 'color9': Color(0x00808080)}),
              animationMode: ShaderAnimationMode.continuous,
              child: Container(),
            ),
            KuwaharaShaderWrap(
              params: ShaderParams(values: {'kernelRadius': 6.0, 'sharpness': 25.0}),
              animationMode: ShaderAnimationMode.explicit,
              animationConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (2000.0).round()), delay: Duration(milliseconds: (0.0).round())),
              cache: false,
              child: Container(),
            ),
            ShaderWrap(
              shaderPath: 'assets/shaders/glow_e200f2dda051545f.frag',
              uniformsCallback: (uniforms, size, time) {
                uniforms
                  ..setSize(size)
                  ..setFloat(time)
                  ..setFloat(0.5)
                  ..setFloat(2.0);
              },
              animationMode: (_ffShaderAnimRunning['9010'] ?? false) ? ShaderAnimationMode.explicit : ShaderAnimationMode.implicit,
              animationConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (1500.0).round()), curve: Curves.bounceOut, delay: Duration(milliseconds: (250.0).round()), loop: true, reverse: true, invert: true, rangeStart: 0.10, rangeEnd: 0.82),
              cache: true,
              child:
                Text('Glowing',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
            ),
            ShaderWrap(
              shaderPath: 'assets/shaders/wave_lines_de98c063cd1fab6a.frag',
              uniformsCallback: (uniforms, size, time) {
                uniforms
                  ..setSize(size)
                  ..setFloat(time);
              },
              animationMode: ShaderAnimationMode.continuous,
              child: Container(),
            ),
            SmokeShaderWrap(
              params: ShaderParams(values: {'angle': 90.0, 'scale': 1.0, 'offset': 0.0, 'noiseScale': 6.0, 'edgeWidth': 0.25, 'glowIntensity': 2.5, 'speed': 0.2}, colors: {'smokeColor': Color(0xFFC8C8D2)}),
              animationMode: ShaderAnimationMode.continuous,
              child: Container(),
            ),
            Padding(padding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), child:
              TurbulenceShaderWrap(
                params: ShaderParams(values: {'octaves': 5.0, 'baseFrequency': 2.26, 'noiseScale': 16.26, 'animSpeed': 1.86, 'displacementStrength': 0.05}),
                animationMode: ShaderAnimationMode.continuous,
                child: Container(),
              ),
            ),
            LayoutBuilder(
              builder: (context, constraints) {
                return GrittyGradientShaderFill(
                  width: 200.0,
                  height: 200.0,
                  params: ShaderParams(values: {'gradientAngle': 110.41, 'gradientScale': 0.6, 'gradientOffset': -0.24, 'noiseDensity': 160.7, 'noiseIntensity': 0.65, 'stippleStrength': 0.0, 'ditherStrength': 3.66, 'ditherScale': 0.4, 'animSpeed': 0.0, 'colorCount': 2.0, 'softness': 0.0, 'exposure': 1.0, 'contrast': 1.0}, colors: {'color0': Color(0xFFEBC8D8), 'color1': Color(0xFF738CBF), 'color2': Color(0x00808080), 'color3': Color(0x00808080), 'color4': Color(0x00808080), 'color5': Color(0x00808080), 'color6': Color(0x00808080), 'color7': Color(0x00808080), 'color8': Color(0x00808080), 'color9': Color(0x00808080)}),
                  animationMode: (_ffShaderAnimRunning['9021'] ?? false) ? ShaderAnimationMode.continuous : ShaderAnimationMode.implicit,
                  cache: true,
                );
              },
            ),
            LayoutBuilder(
              builder: (context, constraints) {
                return GrittyGradientShaderFill(
                  width: 320.5,
                  height: constraints.maxHeight.isFinite ? constraints.maxHeight : 200.0,
                  params: ShaderParams(values: {'gradientAngle': 110.41, 'gradientScale': 0.6, 'gradientOffset': -0.24, 'noiseDensity': 160.7, 'noiseIntensity': 0.65, 'stippleStrength': 0.0, 'ditherStrength': 3.66, 'ditherScale': 0.4, 'animSpeed': 0.0, 'colorCount': 2.0, 'softness': 0.0, 'exposure': 1.0, 'contrast': 1.0}, colors: {'color0': Color(0xFFEBC8D8), 'color1': Color(0xFF738CBF), 'color2': Color(0x00808080), 'color3': Color(0x00808080), 'color4': Color(0x00808080), 'color5': Color(0x00808080), 'color6': Color(0x00808080), 'color7': Color(0x00808080), 'color8': Color(0x00808080), 'color9': Color(0x00808080)}),
                  animationMode: ShaderAnimationMode.continuous,
                  cache: true,
                );
              },
            ),
            LayoutBuilder(
              builder: (context, constraints) {
                return FurPlanarShaderFill(
                  width: 200.0,
                  height: 200.0,
                  params: ShaderParams(values: {'planeOffset': 0.0, 'furThickness': 0.3, 'furNoiseStrength': 0.1, 'furNoiseScale': 50.0, 'furWaveAmplitude': 0.04, 'furWaveFreqX': 4.0, 'furWaveFreqY': 15.0, 'furAnimationSpeed': 3.0, 'keyLightDirX': 1.28, 'keyLightDirY': -0.17, 'keyLightDirZ': -1.16, 'keyLightIntensity': 0.37, 'fillLightDirX': -0.8, 'fillLightDirY': -0.2, 'fillLightDirZ': -70.0, 'fillLightIntensity': 0.21, 'rimLightDirX': -0.69, 'rimLightDirY': -3.38, 'rimLightDirZ': 3.26, 'rimLightIntensity': 0.46, 'gradientEps': 0.07, 'waveletSpeed': 1.43, 'waveletFreq': 6.98, 'waveletAmplitude': 0.1, 'waveletDecay': 1.76, 'waveletWidth': 0.59}, colors: {'bgColor': Color(0xFF202329), 'keyLightColor': Color(0xFFFFF2E6), 'fillLightColor': Color(0xFFE6F2FF), 'rimLightColor': Color(0xFFFFFFFF), 'furColor': Color(0xFFFFE6CC)}),
                  animationMode: ShaderAnimationMode.implicit,
                  time: 7.12,
                  cache: true,
                  interactive: false,
                  persistTaps: true,
                  tapConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (800.0).round()), curve: Curves.easeInOut, delay: Duration(milliseconds: (120.5).round()), reverse: true, invert: false, rangeStart: 0.20000000298023224, rangeEnd: 0.8999999761581421),
                );
              },
            ),
            LayoutBuilder(
              builder: (context, constraints) {
                return MetalSmokeShaderFill(
                  width: 200.0,
                  height: 200.0,
                  params: ShaderParams(values: {'patternScale': 0.25, 'swirlTimeScale': 0.06, 'swirlDistortion': 0.18, 'swirlStrength': 0.25, 'swirlFreq': 0.86, 'swirlIterations': 10.0, 'seed': 0.0, 'shapeScale': 0.59, 'shapeProportion': 0.48, 'sampleEps': 0.0, 'ambientGain': 0.07, 'rimGain': 0.16, 'edgeGain': 19.77, 'paletteStops': 2.0}, colors: {'edgeTint': Colors.transparent, 'color0': Color(0x80123456), 'color1': Color(0xFF55A6C1), 'color2': Color(0xFF707227), 'color3': Color(0xFF996626), 'color4': Color(0xFF806B40), 'color5': Color(0xFF616161), 'color6': Color(0xFF475266), 'color7': Color(0xFF384D7A), 'color8': Color(0xFF1F336B), 'color9': Color(0xFF0A1438)}),
                  animationMode: ShaderAnimationMode.continuous,
                  cache: false,
                );
              },
            ),
            LayoutBuilder(
              builder: (context, constraints) {
                return PerlinGradientShaderFill(
                  width: 200.0,
                  height: 200.0,
                  params: ShaderParams(values: {'gradientAngle': 110.03, 'gradientScale': 0.85, 'gradientOffset': 0.01, 'noiseIntensity': 0.46, 'ditherStrength': 0.0, 'ditherScale': 1.0, 'animSpeed': 0.91, 'noiseScale': 15.28, 'noiseContrast': 3.0, 'colorCount': 2.0, 'softness': 0.74, 'exposure': 1.0, 'contrast': 1.0, 'bumpStrength': 0.0, 'lightDirX': 0.6, 'lightDirY': 0.4, 'lightDirZ': 1.0, 'lightIntensity': 1.1, 'ambient': 0.35, 'specular': 0.3, 'shininess': 24.0, 'metallic': 0.0, 'roughness': 0.5, 'edgeFade': 0.0, 'edgeFadeMode': 0.0}, colors: {'color0': Color(0xFF2592F4), 'color1': Color(0xFFF2FCFC), 'color2': Color(0xFF141885), 'color3': Color(0x00808080), 'color4': Color(0x00808080), 'color5': Color(0x00808080), 'color6': Color(0x00808080), 'color7': Color(0x00808080), 'color8': Color(0x00808080), 'color9': Color(0x00808080)}),
                  animationMode: ShaderAnimationMode.explicit,
                  animationConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (1500.0).round()), curve: Curves.bounceOut, delay: Duration(milliseconds: (250.0).round()), loop: true, reverse: true, invert: true, rangeStart: 0.10, rangeEnd: 0.82),
                );
              },
            ),
            LayoutBuilder(
              builder: (context, constraints) {
                return GrittyGradientShaderFill(
                  width: 200.0,
                  height: 200.0,
                  params: ShaderParams(values: {'frequency': 1.5, 'numWaves': 5.0, 'amplitude': 1.0, 'speed': 1.0, 'origin1X': 1.0, 'origin1Y': -1.0, 'origin2X': -1.0, 'origin2Y': 1.0, 'originScale': 1.5}, colors: {'bgColor': Color(0xFF202329)}),
                  animationMode: ShaderAnimationMode.continuous,
                  cache: true,
                );
              },
            ),
            LayoutBuilder(
              builder: (context, constraints) {
                return ShaderFill(
                  width: 200.0,
                  height: 90.0,
                  shaderPath: 'assets/shaders/glow_e200f2dda051545f.frag',
                  uniformsCallback: (shader, size, time) {
                    var idx = 0;
                    shader.setFloat(idx++, size.width);
                    shader.setFloat(idx++, size.height);
                    shader.setFloat(idx++, time);
                    shader.setFloat(idx++, 1.5);
                  },
                  animationMode: ShaderAnimationMode.continuous,
                  cache: true,
                );
              },
            ),
            LayoutBuilder(
              builder: (context, constraints) {
                return ShaderFill(
                  width: 200.0,
                  height: 200.0,
                  shaderPath: 'assets/shaders/noise_caadfdad0c921696.frag',
                  uniformsCallback: (shader, size, time) {
                    var idx = 0;
                    shader.setFloat(idx++, size.width);
                    shader.setFloat(idx++, size.height);
                    shader.setFloat(idx++, time);
                  },
                  animationMode: ShaderAnimationMode.implicit,
                  time: 3.00,
                  cache: true,
                );
              },
            ),
            SizedBox(width: null, height: (FFAppState().value).toDouble(), child:
              LayoutBuilder(
                builder: (context, constraints) {
                  return LiquidPatinaShaderFill(
                    width: 50.0,
                    height: 200.0,
                    params: ShaderParams(values: {'rotAngle': 0.78, 'patternScale': 1.2, 'timeScale': 0.05, 'warpFreqInner': 3.0, 'warpFreqMiddle': 2.0, 'warpFreqHigh': 1.3, 'seed': 19.37, 'sampleEps': 0.003, 'ambientGain': 0.1, 'rimGain': 0.0, 'edgeGain': 3.11, 'paletteStops': 4.0}, colors: {'edgeTint': Color(0xFFFFC099), 'color0': Color(0xFF00008A), 'color1': Color(0xFFA70000), 'color2': Color(0xFF000000), 'color3': Color(0xFFFCAA25), 'color4': Color(0xFFE66626), 'color5': Color(0xFFFFBF59), 'color6': Color(0xFFFFEB99), 'color7': Color(0xFFFFF7D9), 'color8': Color(0xFFB3CCFF), 'color9': Color(0xFF40598C)}),
                    animationMode: ShaderAnimationMode.continuous,
                    cache: true,
                  );
                },
              ),
            ),
            FFButtonWidget(
              onPressed: () async {
                safeSetState(() => _ffShaderAnimRunning['9001'] = true);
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
            FFButtonWidget(
              onPressed: () async {
                safeSetState(() => _ffShaderAnimRunning['9021'] = false);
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
            FFButtonWidget(
              onPressed: () async {
                safeSetState(() => _ffShaderAnimRunning['9010'] = false);
                SchedulerBinding.instance.addPostFrameCallback((_) {
                  safeSetState(() => _ffShaderAnimRunning['9010'] = true);
                });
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
          ],
        ),
        ),
      ),
    );
  }
}
