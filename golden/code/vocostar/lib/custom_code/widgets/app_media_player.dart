// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/widgets/index.dart'; // Imports other custom widgets
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom widget code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

import 'dart:async';

import 'package:cached_video_player_plus/cached_video_player_plus.dart';
import 'package:flutter_spinkit/flutter_spinkit.dart';
import 'package:just_audio/just_audio.dart';
import 'package:video_player/video_player.dart';

class AppMediaPlayer extends StatefulWidget {
  const AppMediaPlayer({
    super.key,
    this.width,
    this.height,
    required this.path,
    required this.isVideo,
    this.image = '',
    this.autoPlay = true,
    this.looping = false,
    this.player = true,
    this.onPlayStateChanged,
    this.onProgressUpdate,
    this.onPositionUpdate,
    this.onTotalUpdate,
  });

  final double? width;
  final double? height;
  final String path;
  final bool isVideo;
  final String image;
  final bool autoPlay;
  final bool looping;

  /// true = play, false = pause.
  final bool player;

  final Future<dynamic> Function(bool isPlaying)? onPlayStateChanged;
  final Future<dynamic> Function(double progress)? onProgressUpdate;
  final Future<dynamic> Function(String position)? onPositionUpdate;
  final Future<dynamic> Function(String total)? onTotalUpdate;

  @override
  State<AppMediaPlayer> createState() => _AppMediaPlayerState();
}

class _AppMediaPlayerState extends State<AppMediaPlayer>
    with WidgetsBindingObserver {
  CachedVideoPlayerPlus? _video;
  bool _videoLoading = false;
  bool _videoError = false;
  String? _loadedVideoUrl;

  AudioPlayer? _audio;
  bool _audioLoading = false;
  String? _loadedAudioUrl;

  StreamSubscription<Duration?>? _audioDurationSub;

  Duration _audioDuration = Duration.zero;
  bool _userPaused = false;
  bool? _lastPlayState;

  Timer? _ticker;
  Timer? _autoplayRetryTimer;

  static const Color _brand = Color(0xFFFFC800);

  bool get _shouldAutoPlay => widget.autoPlay && widget.player && !_userPaused;
  bool get _canPlayByPlayer => widget.player && !_userPaused;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);

    debugPrint(
      '[AMP] init path=${widget.path} isVideo=${widget.isVideo} '
      'autoPlay=${widget.autoPlay} player=${widget.player}',
    );

    _loadMedia();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _autoplayRetryTimer?.cancel();
    _releaseVideo();
    _releaseAudio();
    _stopTicker();
    super.dispose();
  }

  @override
  void didUpdateWidget(AppMediaPlayer old) {
    super.didUpdateWidget(old);

    debugPrint(
      '[AMP] update oldPath=${old.path} newPath=${widget.path} '
      'oldVideo=${old.isVideo} newVideo=${widget.isVideo} '
      'oldAuto=${old.autoPlay} newAuto=${widget.autoPlay} '
      'oldPlayer=${old.player} newPlayer=${widget.player}',
    );

    final mediaChanged =
        old.path != widget.path || old.isVideo != widget.isVideo;

    if (mediaChanged) {
      _userPaused = false;
      _autoplayRetryTimer?.cancel();
      _releaseVideo();
      _releaseAudio();
      _stopTicker();
      _loadMedia();
      return;
    }

    if (old.looping != widget.looping) {
      _applyLooping();
    }

    if (old.player != widget.player) {
      if (widget.player) {
        _userPaused = false;
        _playCurrent(reason: 'player=true');
      } else {
        _userPaused = true;
        _pauseCurrent(reason: 'player=false');
      }
      return;
    }

    if (old.autoPlay != widget.autoPlay) {
      if (widget.autoPlay && widget.player) {
        _userPaused = false;
        _playCurrent(reason: 'autoPlay=true');
      } else if (!widget.autoPlay) {
        _pauseCurrent(reason: 'autoPlay=false');
      }
    }
  }

  void _loadMedia() {
    if (widget.path.isEmpty) {
      debugPrint('[AMP] empty path');
      return;
    }

    if (widget.isVideo) {
      _initVideo(widget.path);
    } else {
      _initAudio(widget.path);
    }
  }

  Future<void> _applyLooping() async {
    try {
      await _video?.controller.setLooping(widget.looping);
    } catch (_) {}

    try {
      await _audio?.setLoopMode(widget.looping ? LoopMode.one : LoopMode.off);
    } catch (_) {}
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    debugPrint('[AMP] lifecycle=$state');

    if (state == AppLifecycleState.paused ||
        state == AppLifecycleState.inactive ||
        state == AppLifecycleState.detached) {
      _pauseCurrent(reason: 'lifecycle');
      return;
    }

    if (state == AppLifecycleState.resumed && _shouldAutoPlay) {
      _playCurrent(reason: 'resumed');
    }
  }

  void _emitPlayState(bool isPlaying, {bool force = false}) {
    if (!force && _lastPlayState == isPlaying) return;
    _lastPlayState = isPlaying;
    debugPrint('[AMP] callback playState=$isPlaying');
    widget.onPlayStateChanged?.call(isPlaying);
  }

  Future<void> _pauseCurrent({required String reason}) async {
    debugPrint('[AMP] pause reason=$reason');

    _autoplayRetryTimer?.cancel();

    try {
      await _video?.controller.pause();
    } catch (_) {}

    try {
      await _audio?.pause();
    } catch (_) {}

    _emitPlayState(false, force: true);

    if (mounted) setState(() {});
  }

  Future<void> _playCurrent({required String reason}) async {
    debugPrint(
      '[AMP] play reason=$reason isVideo=${widget.isVideo} '
      'autoPlay=${widget.autoPlay} player=${widget.player} userPaused=$_userPaused',
    );

    if (!_canPlayByPlayer) {
      debugPrint(
          '[AMP] play blocked player=${widget.player} userPaused=$_userPaused');
      return;
    }

    if (widget.isVideo) {
      if (_video == null) {
        if (!_videoLoading && widget.path.isNotEmpty) {
          await _initVideo(widget.path);
        }
        return;
      }

      try {
        await _video!.controller.play();
        _emitPlayState(true, force: true);
      } catch (e) {
        debugPrint('[AMP] video play error: $e');
      }
    } else {
      if (_audio == null) {
        if (!_audioLoading && widget.path.isNotEmpty) {
          await _initAudio(widget.path);
        }
        return;
      }

      _playAudioWithRetries(_audio!, reason: reason);
    }

    if (mounted) setState(() {});
  }

  void _playAudioWithRetries(AudioPlayer player, {required String reason}) {
    if (!mounted || widget.isVideo || _audio != player) return;
    if (!_canPlayByPlayer) return;

    debugPrint(
      '[AMP] audio play start reason=$reason '
      'playing=${player.playing} pos=${player.position}',
    );

    player.play().then((_) {
      debugPrint(
          '[AMP] audio play future done reason=$reason playing=${player.playing}');
    }).catchError((e) {
      debugPrint('[AMP] audio play error reason=$reason error=$e');
    });

    _emitPlayState(true, force: true);
    _scheduleAudioRetries(player);
  }

  void _scheduleAudioRetries(AudioPlayer player) {
    _autoplayRetryTimer?.cancel();

    var attempts = 0;
    _autoplayRetryTimer = Timer.periodic(
      const Duration(milliseconds: 400),
      (timer) {
        if (!mounted || widget.isVideo || _audio != player) {
          timer.cancel();
          return;
        }

        if (!_canPlayByPlayer) {
          timer.cancel();
          return;
        }

        attempts += 1;

        debugPrint(
          '[AMP] audio retry#$attempts playing=${player.playing} '
          'processing=${player.processingState} pos=${player.position}',
        );

        if (player.playing) {
          timer.cancel();
          return;
        }

        player.play().catchError((e) {
          debugPrint('[AMP] audio retry error: $e');
        });

        _emitPlayState(true);

        if (attempts >= 10) {
          timer.cancel();
        }
      },
    );
  }

  void _releaseVideo() {
    debugPrint('[AMP] release video');

    final v = _video;
    _video = null;
    _loadedVideoUrl = null;
    _videoLoading = false;
    _videoError = false;

    if (v != null) {
      try {
        v.controller.removeListener(_onVideoUpdate);
      } catch (_) {}

      try {
        v.dispose();
      } catch (_) {}
    }
  }

  void _onVideoUpdate() {
    if (mounted) setState(() {});
  }

  Future<void> _initVideo(String url) async {
    if (_loadedVideoUrl == url && (_videoLoading || _video != null)) return;

    debugPrint('[AMP] init video $url');

    _loadedVideoUrl = url;
    _videoLoading = true;
    _videoError = false;

    if (mounted) setState(() {});

    final p = CachedVideoPlayerPlus.networkUrl(
      Uri.parse(url),
      invalidateCacheIfOlderThan: const Duration(days: 30),
      videoPlayerOptions: VideoPlayerOptions(mixWithOthers: true),
    );

    try {
      await p.initialize();
      await p.controller.setLooping(widget.looping);
    } catch (e) {
      debugPrint('[AMP] video init error: $e');

      try {
        p.dispose();
      } catch (_) {}

      if (mounted && widget.path == url && widget.isVideo) {
        setState(() {
          _videoLoading = false;
          _videoError = true;
          _loadedVideoUrl = null;
        });
      }
      return;
    }

    if (!mounted || widget.path != url || !widget.isVideo) {
      try {
        p.dispose();
      } catch (_) {}
      return;
    }

    p.controller.addListener(_onVideoUpdate);

    _video = p;
    _videoLoading = false;

    if (mounted) setState(() {});

    _startTicker();

    if (_shouldAutoPlay) {
      try {
        debugPrint('[AMP] video autoplay');
        await p.controller.play();
        _emitPlayState(true, force: true);
      } catch (e) {
        debugPrint('[AMP] video autoplay error: $e');
      }
    }
  }

  void _releaseAudio() {
    debugPrint('[AMP] release audio');

    _autoplayRetryTimer?.cancel();

    _audioDurationSub?.cancel();
    _audioDurationSub = null;

    _audioDuration = Duration.zero;

    final a = _audio;
    _audio = null;
    _loadedAudioUrl = null;
    _audioLoading = false;

    if (a != null) {
      try {
        a.stop();
      } catch (_) {}

      try {
        a.dispose();
      } catch (_) {}
    }
  }

  Future<void> _initAudio(String url) async {
    if (_loadedAudioUrl == url && (_audioLoading || _audio != null)) return;

    debugPrint('[AMP] init audio $url');

    _releaseAudio();

    _loadedAudioUrl = url;
    _audioLoading = true;

    if (mounted) setState(() {});

    final a = AudioPlayer();
    _audio = a;

    _audioDurationSub = a.durationStream.listen((duration) {
      if (duration != null && duration > Duration.zero) {
        _audioDuration = duration;
        debugPrint('[AMP] audio duration=$_audioDuration');
        _emitProgressTick();
      }
    });

    try {
      debugPrint('[AMP] audio setUrl before');
      await a.setUrl(url);
      debugPrint('[AMP] audio setUrl after duration=${a.duration}');

      await a.setLoopMode(widget.looping ? LoopMode.one : LoopMode.off);
      await a.setVolume(1.0);
    } catch (e) {
      debugPrint('[AMP] audio setUrl error: $e');

      if (_audio == a) {
        _releaseAudio();
      } else {
        try {
          a.dispose();
        } catch (_) {}
      }
      return;
    }

    if (!mounted || widget.path != url || widget.isVideo || _audio != a) {
      debugPrint('[AMP] audio init cancelled');
      try {
        a.dispose();
      } catch (_) {}
      return;
    }

    final d = a.duration;
    if (d != null && d > Duration.zero) {
      _audioDuration = d;
    }

    _audioLoading = false;

    if (mounted) setState(() {});

    _startTicker();
    _emitProgressTick();

    if (_shouldAutoPlay) {
      debugPrint('[AMP] DIRECT AUDIO AUTOPLAY');
      _playAudioWithRetries(a, reason: 'init-autoplay');

      Future.microtask(() {
        if (mounted && _audio == a && _shouldAutoPlay) {
          _playAudioWithRetries(a, reason: 'microtask-autoplay');
        }
      });

      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted && _audio == a && _shouldAutoPlay) {
          _playAudioWithRetries(a, reason: 'post-frame-autoplay');
        }
      });
    } else {
      debugPrint(
        '[AMP] audio autoplay skipped autoPlay=${widget.autoPlay} '
        'player=${widget.player} userPaused=$_userPaused',
      );
    }
  }

  void _startTicker() {
    _stopTicker();

    _ticker = Timer.periodic(
      const Duration(milliseconds: 300),
      (_) => _emitProgressTick(),
    );

    _emitProgressTick();
  }

  void _stopTicker() {
    _ticker?.cancel();
    _ticker = null;
  }

  void _emitProgressTick() {
    if (!mounted) return;

    Duration position = Duration.zero;
    Duration total = Duration.zero;

    if (widget.isVideo) {
      final v = _video;
      if (v == null) return;

      position = v.controller.value.position;
      total = v.controller.value.duration;
    } else {
      final a = _audio;
      if (a == null) return;

      position = a.position;
      final d = a.duration;
      total = d != null && d > Duration.zero ? d : _audioDuration;
    }

    final progress = total.inMilliseconds > 0
        ? (position.inMilliseconds / total.inMilliseconds).clamp(0.0, 1.0)
        : 0.0;

    debugPrint(
      '[AMP] tick ${widget.isVideo ? 'VIDEO' : 'AUDIO'} '
      'playing=${_audio?.playing} position=${_fmt(position)} '
      'total=${_fmt(total)} progress=$progress',
    );

    widget.onProgressUpdate?.call(progress);
    widget.onPositionUpdate?.call(_fmt(position));
    widget.onTotalUpdate?.call(_fmt(total));
  }

  String _fmt(Duration d) {
    final m = d.inMinutes;
    final s = d.inSeconds % 60;
    return '$m:${s.toString().padLeft(2, '0')}';
  }

  Future<void> _onTap() async {
    if (widget.isVideo) {
      final v = _video;
      if (v == null) return;

      if (v.controller.value.isPlaying) {
        _userPaused = true;
        await v.controller.pause();
        _emitPlayState(false, force: true);
      } else {
        _userPaused = false;
        await v.controller.play();
        _emitPlayState(true, force: true);
      }
    } else {
      final a = _audio;
      if (a == null) return;

      if (a.playing) {
        _userPaused = true;
        await a.pause();
        _emitPlayState(false, force: true);
      } else {
        _userPaused = false;
        _playAudioWithRetries(a, reason: 'tap');
      }
    }

    if (mounted) setState(() {});
  }

  @override
  Widget build(BuildContext context) {
    final w = widget.width ?? MediaQuery.sizeOf(context).width;
    final h = widget.height ?? MediaQuery.sizeOf(context).height;

    return widget.isVideo ? _buildVideo(w, h) : _buildAudio(w, h);
  }

  Widget _buildVideo(double w, double h) {
    if (_videoError) {
      return _videoPlaceholder(
        w,
        h,
        child: const Icon(Icons.error_outline, color: Colors.white38, size: 48),
      );
    }

    if (_videoLoading || _video == null) {
      return _videoPlaceholder(
        w,
        h,
        child: SpinKitRipple(
          color: FlutterFlowTheme.of(context).tertiary,
          size: 50,
        ),
      );
    }

    final ctrl = _video!.controller;
    final size = ctrl.value.size;

    if (size.width == 0 || size.height == 0) {
      return SizedBox(
        width: w,
        height: h,
        child: const ColoredBox(color: Colors.black),
      );
    }

    return GestureDetector(
      onTap: _onTap,
      behavior: HitTestBehavior.opaque,
      child: SizedBox(
        width: w,
        height: h,
        child: Stack(
          alignment: Alignment.center,
          children: [
            Positioned.fill(
              child: ColoredBox(
                color: Colors.black,
                child: ClipRect(
                  child: FittedBox(
                    fit: BoxFit.cover,
                    child: SizedBox(
                      width: size.width,
                      height: size.height,
                      child: VideoPlayer(ctrl),
                    ),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _videoPlaceholder(double w, double h, {required Widget child}) {
    return SizedBox(
      width: w,
      height: h,
      child: ColoredBox(
        color: Colors.black,
        child: Center(child: child),
      ),
    );
  }

  Widget _buildImage() {
    if (widget.image.isEmpty) {
      return const Icon(Icons.music_note, color: Colors.white38, size: 48);
    }

    return Image.network(
      widget.image,
      fit: BoxFit.cover,
      errorBuilder: (_, __, ___) =>
          const Icon(Icons.music_note, color: Colors.white38, size: 48),
    );
  }

  Widget _buildAudio(double w, double h) {
    return GestureDetector(
      onTap: _onTap,
      behavior: HitTestBehavior.opaque,
      child: SizedBox(
        width: w,
        height: h,
        child: Column(
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: [
            Padding(
              padding: const EdgeInsets.only(top: 200),
              child: Container(
                width: 300,
                height: 300,
                decoration: BoxDecoration(
                  color: const Color(0xFF1E1E1E),
                  borderRadius: BorderRadius.circular(10),
                  boxShadow: [
                    BoxShadow(
                      color: _brand.withOpacity(0.18),
                      blurRadius: 24,
                      offset: const Offset(0, 8),
                    ),
                  ],
                ),
                clipBehavior: Clip.antiAlias,
                child: _buildImage(),
              ),
            ),
            if (_audioLoading || _audio == null)
              Padding(
                padding: const EdgeInsets.only(top: 24),
                child: SpinKitRipple(
                  color: FlutterFlowTheme.of(context).tertiary,
                  size: 40,
                ),
              ),
          ],
        ),
      ),
    );
  }
}