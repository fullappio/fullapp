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

class SpecialDWidget extends StatefulWidget {
  const SpecialDWidget({super.key});


  @override
  State<SpecialDWidget> createState() => _SpecialDWidgetState();
}

class _SpecialDWidgetState extends State<SpecialDWidget> {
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
        FFVideoPlayer(path: FFAppState().name, isAsset: false, width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
        FFAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: 'component', titleStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: FlutterFlowTheme.of(context).labelMedium, fillColor: FlutterFlowTheme.of(context).secondaryBackground, playbackButtonColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate),
        FFYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
        FFVideoPlayer(path: 'https://example.com/clip.mp4', isAsset: false, width: 300.0, height: 300.0, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
        FFWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
        FFPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: true, proxyUrl: '<region proxy>'),
      ],
    );
  }
}
