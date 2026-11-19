import 'package:flutter/material.dart';
import 'package:youtube_player_iframe/youtube_player_iframe.dart';

/// YouTube Player (right/youtubeplayer): youtube_player_iframe.
class FullYoutubePlayer extends StatefulWidget {
  const FullYoutubePlayer({super.key, required this.url, this.width, this.height, this.mute = false, this.showControls = true, this.showFullScreen = true, this.strictRelatedVideos = true, this.pauseOnNavigate = true});
  final String url;
  final double? width;
  final double? height;
  final bool mute;
  final bool showControls;
  final bool showFullScreen;
  final bool strictRelatedVideos;
  /// Pause on Forward Navigation: pauses when a page opens over this one.
  final bool pauseOnNavigate;

  @override
  State<FullYoutubePlayer> createState() => _FullYoutubePlayerState();
}

class _FullYoutubePlayerState extends State<FullYoutubePlayer> {
  late final YoutubePlayerController controller = YoutubePlayerController.fromVideoId(
    videoId: YoutubePlayerController.convertUrlToId(widget.url) ?? '',
    params: YoutubePlayerParams(mute: widget.mute, showControls: widget.showControls, showFullscreenButton: widget.showFullScreen, strictRelatedVideos: widget.strictRelatedVideos),
  );

  Animation<double>? covered;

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
    if (widget.pauseOnNavigate && status == AnimationStatus.forward) controller.pauseVideo();
  }

  @override
  void dispose() {
    covered?.removeStatusListener(coveredChanged);
    controller.close();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => SizedBox(width: widget.width, height: widget.height, child: YoutubePlayer(controller: controller, aspectRatio: 16 / 9));
}
