import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_d.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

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
  void initState() {
    super.initState();
    variableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: AppTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: AppTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            FullVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FullVideoPlayer(path: 'assets/videos/it\'s.mp4', isAsset: true, width: null, height: null, aspectRatio: 1.780, autoPlay: true, looping: false, showControls: false, allowFullScreen: false, allowPlaybackSpeedChanging: true, pauseOnNavigate: false, lazyLoad: true),
            FullVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: 320.0, height: double.infinity, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FullVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: MediaQuery.sizeOf(context).width * 0.80, height: MediaQuery.sizeOf(context).height * 0.40, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FullVideoPlayer(path: '', isAsset: false, width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FullVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: null, height: null, aspectRatio: 0.562, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FullVideoPlayer(path: AppState().name, isAsset: false, width: (AppState().value).toDouble(), height: (AppState().count).toDouble(), aspectRatio: null, autoPlay: AppState().flag, looping: AppState().flag, showControls: AppState().flag, allowFullScreen: AppState().flag, allowPlaybackSpeedChanging: AppState().flag, pauseOnNavigate: AppState().flag),
            FullAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: AppTheme.of(context).labelMedium, fillColor: AppTheme.of(context).secondaryBackground, playbackButtonColor: AppTheme.of(context).primary, activeTrackColor: AppTheme.of(context).primary, inactiveTrackColor: AppTheme.of(context).alternate),
            FullAudioPlayer(url: 'assets/audios/morning.mp3', isAsset: true, title: 'It\'s on', titleStyle: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText), elevation: 4.0, durationTextStyle: AppTheme.of(context).labelMedium, fillColor: Color(0xFF123456), playbackButtonColor: AppTheme.of(context).secondary, activeTrackColor: AppTheme.of(context).tertiary, inactiveTrackColor: Color(0x8000FF00), pauseOnNavigate: false, playInBackground: 'enabled'),
            FullAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: AppTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), elevation: 0.0, durationTextStyle: AppTheme.of(context).labelMedium, fillColor: AppTheme.of(context).secondaryBackground, playbackButtonColor: AppTheme.of(context).primary, activeTrackColor: AppTheme.of(context).primary, inactiveTrackColor: AppTheme.of(context).alternate, titleAlign: TextAlign.center, titleOverflow: TextOverflow.ellipsis),
            FullAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: AppTheme.of(context).titleLarge.override(fontWeight: FontWeight.w600), elevation: 0.0, durationTextStyle: AppTheme.of(context).labelMedium, fillColor: AppTheme.of(context).secondaryBackground, playbackButtonColor: AppTheme.of(context).primary, activeTrackColor: AppTheme.of(context).primary, inactiveTrackColor: AppTheme.of(context).alternate),
            FullAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: AppTheme.of(context).bodySmall.override(fontSize: 13.0, color: AppTheme.of(context).primary), fillColor: AppTheme.of(context).secondaryBackground, playbackButtonColor: AppTheme.of(context).primary, activeTrackColor: AppTheme.of(context).primary, inactiveTrackColor: AppTheme.of(context).alternate),
            FullAudioPlayer(url: '', isAsset: false, title: '', titleStyle: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: AppTheme.of(context).labelMedium),
            FullAudioPlayer(url: AppState().name, isAsset: false, title: AppState().name, titleStyle: AppTheme.of(context).titleLarge.override(color: AppState().tint, fontSize: (AppState().value).toDouble(), letterSpacing: (AppState().value).toDouble(), lineHeight: (AppState().value).toDouble()), elevation: (AppState().value).toDouble(), durationTextStyle: AppTheme.of(context).labelMedium.override(fontSize: (AppState().value).toDouble(), color: AppState().tint), fillColor: AppState().tint, playbackButtonColor: AppState().tint, activeTrackColor: AppState().tint, inactiveTrackColor: AppState().tint, pauseOnNavigate: AppState().flag),
            FullYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
            FullYoutubePlayer(url: 'https://youtu.be/it\'s', width: null, height: null, mute: true, showControls: false, showFullScreen: false, strictRelatedVideos: false, pauseOnNavigate: false),
            FullYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: double.infinity, height: 220.0, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
            FullYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: MediaQuery.sizeOf(context).width * 0.90, height: MediaQuery.sizeOf(context).height * 0.30, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
            FullYoutubePlayer(url: '', width: null, height: null, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
            FullYoutubePlayer(url: AppState().name, width: (AppState().value).toDouble(), height: (AppState().value).toDouble(), mute: AppState().flag, showControls: AppState().flag, showFullScreen: AppState().flag, strictRelatedVideos: AppState().flag, pauseOnNavigate: AppState().flag),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/7/600', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(16.0), child: CachedNetworkImage(imageUrl: 'https://example.com/it\'s.jpg', width: 240.0, height: 180.0, fit: BoxFit.contain)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.fill)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.fitWidth)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.fitHeight)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.none)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.asset('assets/images/photo.png', width: 300.0, height: 300.0, fit: BoxFit.scaleDown)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/7/600', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            FullVideoPlayer(path: 'https://example.com/clip.mp4', isAsset: false, width: 300.0, height: 300.0, aspectRatio: 1.500, autoPlay: true, looping: false, showControls: false, allowFullScreen: false, allowPlaybackSpeedChanging: true, pauseOnNavigate: false),
            FullVideoPlayer(path: 'https://example.com/Clip.MOV?token=1', isAsset: false, width: 300.0, height: 300.0, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FullVideoPlayer(path: 'assets/videos/loop.webm', isAsset: true, width: 300.0, height: 300.0, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            FullVideoPlayer(path: 'https://example.com/live.m3u8', isAsset: false, width: 300.0, height: 300.0, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://picsum.photos/seed/7/600', width: 300.0, height: 300.0, fit: BoxFit.cover)),
            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/7/600', width: MediaQuery.sizeOf(context).width * 0.50, height: double.infinity, fit: BoxFit.cover)),
            FullVideoPlayer(path: 'https://example.com/clip.mp4', isAsset: false, width: MediaQuery.sizeOf(context).width * 0.50, height: MediaQuery.sizeOf(context).height * 0.25, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
            ClipRRect(borderRadius: BorderRadius.circular((AppState().value).toDouble()), child: Image.network(AppState().name, width: (AppState().value).toDouble(), height: (AppState().count).toDouble(), fit: BoxFit.cover)),
            FullVideoPlayer(path: AppState().name, isAsset: false, width: (AppState().value).toDouble(), height: (AppState().value).toDouble(), aspectRatio: null, autoPlay: AppState().flag, looping: AppState().flag, showControls: AppState().flag, allowFullScreen: AppState().flag, allowPlaybackSpeedChanging: AppState().flag, pauseOnNavigate: AppState().flag),
            FullWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FullWebView(url: 'https://flutter.dev', html: '<h1>Hello</h1>\n<p>It\'s here</p>', width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FullWebView(url: 'https://flutter.dev', html: AppState().name, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FullWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FullWebView(url: 'https://example.com/it\'s', html: null, width: null, height: 500.0, verticalScroll: true, horizontalScroll: true, bypass: true),
            FullWebView(url: 'https://flutter.dev', html: null, width: 360.0, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FullWebView(url: 'https://flutter.dev', html: null, width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 0.60, verticalScroll: false, horizontalScroll: false),
            FullWebView(url: '', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
            FullWebView(url: AppState().name, html: null, width: (AppState().value).toDouble(), height: (AppState().value).toDouble(), verticalScroll: AppState().flag, horizontalScroll: AppState().flag, bypass: AppState().flag),
            FullPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false),
            FullPdfViewer(path: 'assets/pdfs/it\'s.pdf', isAsset: true, width: null, height: 300.0, horizontal: true, useProxy: false),
            FullPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false, proxyUrl: 'https://proxy.example/?url='),
            FullPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false),
            FullPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false),
            FullPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: double.infinity, height: MediaQuery.sizeOf(context).height * 0.70, horizontal: false),
            FullPdfViewer(path: '', isAsset: false, width: null, height: 300.0, horizontal: false),
            FullPdfViewer(path: AppState().name, isAsset: false, width: (AppState().value).toDouble(), height: (AppState().value).toDouble(), horizontal: AppState().flag, proxyUrl: AppState().name),
          ],
        ),
        ),
      ),
    );
  }
}
