import 'package:chewie/chewie.dart';
import 'package:flutter/material.dart';
import 'package:video_player/video_player.dart';

/// Video Player (right/videoplayer): video_player with chewie's controls.
class FullVideoPlayer extends StatefulWidget {
  const FullVideoPlayer({super.key, required this.path, this.isAsset = false, this.width, this.height, this.aspectRatio, this.autoPlay = false, this.looping = true, this.showControls = true, this.allowFullScreen = true, this.allowPlaybackSpeedChanging = false, this.pauseOnNavigate = true, this.lazyLoad = false});
  final String path;
  final bool isAsset;
  final double? width;
  final double? height;
  final double? aspectRatio;
  final bool autoPlay;
  final bool looping;
  final bool showControls;
  final bool allowFullScreen;
  final bool allowPlaybackSpeedChanging;
  /// Pause on Forward Navigation: pauses when a page opens over this one.
  final bool pauseOnNavigate;
  /// Load on Page Load off: the video loads (and plays) when its play button is pressed.
  final bool lazyLoad;

  @override
  State<FullVideoPlayer> createState() => _FullVideoPlayerState();
}

class _FullVideoPlayerState extends State<FullVideoPlayer> {
  late final VideoPlayerController video = widget.isAsset ? VideoPlayerController.asset(widget.path) : VideoPlayerController.networkUrl(Uri.parse(widget.path));
  ChewieController? chewie;
  bool loading = false;
  Animation<double>? covered;

  @override
  void initState() {
    super.initState();
    if (!widget.lazyLoad) load(widget.autoPlay);
  }

  void load(bool autoPlay) {
    loading = true;
    video.initialize().then((_) {
      if (!mounted) return;
      setState(() => chewie = ChewieController(
            videoPlayerController: video,
            autoPlay: autoPlay,
            looping: widget.looping,
            showControls: widget.showControls,
            allowFullScreen: widget.allowFullScreen,
            allowPlaybackSpeedChanging: widget.allowPlaybackSpeedChanging,
            aspectRatio: widget.aspectRatio ?? video.value.aspectRatio,
          ));
    });
  }

  // A page opening over this one runs the route's secondary animation forward.
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final route = ModalRoute.of(context)?.secondaryAnimation;
    if (route != covered) {
      covered?.removeStatusListener(coveredChanged);
      covered = route?..addStatusListener(coveredChanged);
    }
  }

  void coveredChanged(AnimationStatus status) {
    if (widget.pauseOnNavigate && status == AnimationStatus.forward && video.value.isInitialized) video.pause();
  }

  @override
  void dispose() {
    covered?.removeStatusListener(coveredChanged);
    chewie?.dispose();
    video.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: chewie != null
            ? Chewie(controller: chewie!)
            : loading
                ? const Center(child: CircularProgressIndicator())
                : Center(child: IconButton(iconSize: 56, icon: const Icon(Icons.play_circle_fill), onPressed: () => setState(() => load(true)))),
      );
}
