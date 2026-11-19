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

class SpecialD extends StatefulWidget {
  const SpecialD({super.key});


  @override
  State<SpecialD> createState() => _SpecialDState();
}

class _SpecialDState extends State<SpecialD> {
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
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
        FullVideoPlayer(path: AppState().name, isAsset: false, width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
        FullAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: 'component', titleStyle: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: AppTheme.of(context).labelMedium, fillColor: AppTheme.of(context).secondaryBackground, playbackButtonColor: AppTheme.of(context).primary, activeTrackColor: AppTheme.of(context).primary, inactiveTrackColor: AppTheme.of(context).alternate),
        FullYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
        FullVideoPlayer(path: 'https://example.com/clip.mp4', isAsset: false, width: 300.0, height: 300.0, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
        FullWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
        FullPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: true),
      ],
    );
  }
}
