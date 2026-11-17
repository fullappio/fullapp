import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_d_widget.dart';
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
            FFVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FFVideoPlayer(path: 'assets/videos/it\'s.mp4', isAsset: true, width: null, height: null, aspectRatio: 1.780, autoPlay: true, looping: false, showControls: false, allowFullScreen: false, allowPlaybackSpeedChanging: true, pauseOnNavigate: false, lazyLoad: true),
            FFVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: 320.0, height: double.infinity, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FFVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: MediaQuery.sizeOf(context).width * 0.80, height: MediaQuery.sizeOf(context).height * 0.40, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FFVideoPlayer(path: '', isAsset: false, width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FFVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: null, height: null, aspectRatio: 0.562, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            SizedBox(width: (FFAppState().value).toDouble(), height: (FFAppState().count).toDouble(), child:
              FFVideoPlayer(path: FFAppState().name, isAsset: false, width: (FFAppState().value).toDouble(), height: (FFAppState().count).toDouble(), aspectRatio: null, autoPlay: FFAppState().flag, looping: FFAppState().flag, showControls: FFAppState().flag, allowFullScreen: FFAppState().flag, allowPlaybackSpeedChanging: FFAppState().flag, pauseOnNavigate: FFAppState().flag),
            ),
            FFAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: FlutterFlowTheme.of(context).labelMedium, fillColor: FlutterFlowTheme.of(context).secondaryBackground, playbackButtonColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate),
            FFAudioPlayer(url: 'assets/audios/morning.mp3', isAsset: true, title: 'It\'s on', titleStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText), elevation: 4.0, durationTextStyle: FlutterFlowTheme.of(context).labelMedium, fillColor: Color(0xFF123456), playbackButtonColor: FlutterFlowTheme.of(context).secondary, activeTrackColor: FlutterFlowTheme.of(context).tertiary, inactiveTrackColor: Color(0x8000FF00), pauseOnNavigate: false, playInBackground: 'enabled'),
            FFAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), elevation: 0.0, durationTextStyle: FlutterFlowTheme.of(context).labelMedium, fillColor: FlutterFlowTheme.of(context).secondaryBackground, playbackButtonColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate, titleAlign: TextAlign.center, titleOverflow: TextOverflow.ellipsis),
            FFAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: FlutterFlowTheme.of(context).titleLarge.override(fontWeight: FontWeight.w600), elevation: 0.0, durationTextStyle: FlutterFlowTheme.of(context).labelMedium, fillColor: FlutterFlowTheme.of(context).secondaryBackground, playbackButtonColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate),
            FFAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: FlutterFlowTheme.of(context).bodySmall.override(fontSize: 13.0, color: FlutterFlowTheme.of(context).primary), fillColor: FlutterFlowTheme.of(context).secondaryBackground, playbackButtonColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate),
            FFAudioPlayer(url: '', isAsset: false, title: '', titleStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: FlutterFlowTheme.of(context).labelMedium),
            FFAudioPlayer(url: FFAppState().name, isAsset: false, title: FFAppState().name, titleStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()), elevation: (FFAppState().value).toDouble(), durationTextStyle: FlutterFlowTheme.of(context).labelMedium.override(color: FFAppState().tint), fillColor: FFAppState().tint, playbackButtonColor: FFAppState().tint, activeTrackColor: FFAppState().tint, inactiveTrackColor: FFAppState().tint, pauseOnNavigate: FFAppState().flag),
            FFYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
            FFYoutubePlayer(url: 'https://youtu.be/it\'s', width: null, height: null, mute: true, showControls: false, showFullScreen: false, strictRelatedVideos: false, pauseOnNavigate: false),
            FFYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: double.infinity, height: 220.0, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
            FFYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: MediaQuery.sizeOf(context).width * 0.90, height: MediaQuery.sizeOf(context).height * 0.30, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
            FFYoutubePlayer(url: '', width: null, height: null, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
            SizedBox(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), child:
              FFYoutubePlayer(url: FFAppState().name, width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), mute: FFAppState().flag, showControls: FFAppState().flag, showFullScreen: FFAppState().flag, strictRelatedVideos: FFAppState().flag, pauseOnNavigate: FFAppState().flag),
            ),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/7/600', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(16.0), child: CachedNetworkImage(imageUrl: 'https://example.com/it\'s.jpg', width: 240.0, height: 180.0, fit: BoxFit.contain)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.fill)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.fitWidth)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.fitHeight)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.none)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.scaleDown)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/7/600', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            FFVideoPlayer(path: 'https://example.com/clip.mp4', isAsset: false, width: 300.0, height: 300.0, aspectRatio: 1.500, autoPlay: true, looping: false, showControls: false, allowFullScreen: false, allowPlaybackSpeedChanging: true, pauseOnNavigate: false),
            FFVideoPlayer(path: 'https://example.com/Clip.MOV?token=1', isAsset: false, width: 300.0, height: 300.0, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FFVideoPlayer(path: 'assets/videos/loop.webm', isAsset: true, width: 300.0, height: 300.0, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FFVideoPlayer(path: 'https://example.com/live.m3u8', isAsset: false, width: 300.0, height: 300.0, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://picsum.photos/seed/7/600', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/7/600', width: MediaQuery.sizeOf(context).width * 0.50, height: double.infinity, fit: BoxFit.cover)),
            FFVideoPlayer(path: 'https://example.com/clip.mp4', isAsset: false, width: MediaQuery.sizeOf(context).width * 0.50, height: MediaQuery.sizeOf(context).height * 0.25, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            SizedBox(width: (FFAppState().value).toDouble(), height: (FFAppState().count).toDouble(), child:
              ClipRRect(borderRadius: BorderRadius.circular((FFAppState().value).toDouble()), child: Image.network(FFAppState().name, width: (FFAppState().value).toDouble(), height: (FFAppState().count).toDouble(), fit: BoxFit.cover)),
            ),
            SizedBox(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), child:
              FFVideoPlayer(path: FFAppState().name, isAsset: false, width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), aspectRatio: null, autoPlay: FFAppState().flag, looping: FFAppState().flag, showControls: FFAppState().flag, allowFullScreen: FFAppState().flag, allowPlaybackSpeedChanging: FFAppState().flag, pauseOnNavigate: FFAppState().flag),
            ),
            FFWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FFWebView(url: 'https://flutter.dev', html: '<h1>Hello</h1>\n<p>It\'s here</p>', width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FFWebView(url: 'https://flutter.dev', html: FFAppState().name, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FFWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FFWebView(url: 'https://example.com/it\'s', html: null, width: null, height: 500.0, verticalScroll: true, horizontalScroll: true, bypass: true),
            FFWebView(url: 'https://flutter.dev', html: null, width: 360.0, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FFWebView(url: 'https://flutter.dev', html: null, width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 0.60, verticalScroll: false, horizontalScroll: false),
            FFWebView(url: '', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            SizedBox(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), child:
              FFWebView(url: FFAppState().name, html: null, width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), verticalScroll: FFAppState().flag, horizontalScroll: FFAppState().flag, bypass: FFAppState().flag),
            ),
            FFPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false),
            FFPdfViewer(path: 'assets/pdfs/it\'s.pdf', isAsset: true, width: null, height: 300.0, horizontal: true, useProxy: false),
            FFPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false, proxyUrl: 'https://proxy.example/?url='),
            FFPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false),
            FFPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false),
            FFPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: double.infinity, height: MediaQuery.sizeOf(context).height * 0.70, horizontal: false),
            FFPdfViewer(path: '', isAsset: false, width: null, height: 300.0, horizontal: false),
            SizedBox(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), child:
              FFPdfViewer(path: FFAppState().name, isAsset: false, width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), horizontal: FFAppState().flag, proxyUrl: FFAppState().name),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
