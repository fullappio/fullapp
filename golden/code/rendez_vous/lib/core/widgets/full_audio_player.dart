import 'package:assets_audio_player/assets_audio_player.dart';
import 'package:flutter/material.dart';

/// Audio Player (right/audioplayer): assets_audio_player with a play button and a seek bar.
class FullAudioPlayer extends StatefulWidget {
  const FullAudioPlayer({super.key, required this.url, this.isAsset = false, this.title = '', this.titleStyle, this.fillColor, this.playbackButtonColor, this.activeTrackColor, this.inactiveTrackColor, this.elevation = 0, this.durationTextStyle, this.titleAlign, this.titleOverflow, this.pauseOnNavigate = true, this.playInBackground = 'disabledRestoreOnForeground'});
  final TextStyle? durationTextStyle;
  final TextAlign? titleAlign;
  final TextOverflow? titleOverflow;
  /// Pause on Forward Navigation: pauses when a page opens over this one.
  final bool pauseOnNavigate;
  /// Play in Background: a PlayInBackground's name (enabled, disabled, disabledRestoreOnForeground).
  final String playInBackground;
  final String url;
  final bool isAsset;
  final String title;
  final TextStyle? titleStyle;
  final Color? fillColor;
  final Color? playbackButtonColor;
  final Color? activeTrackColor;
  final Color? inactiveTrackColor;
  final double elevation;

  @override
  State<FullAudioPlayer> createState() => _FullAudioPlayerState();
}

class _FullAudioPlayerState extends State<FullAudioPlayer> {
  final player = AssetsAudioPlayer.newPlayer();
  Animation<double>? covered;

  @override
  void initState() {
    super.initState();
    final background = PlayInBackground.values.firstWhere((v) => v.name == widget.playInBackground, orElse: () => PlayInBackground.disabledRestoreOnForeground);
    player.open(widget.isAsset ? Audio(widget.url) : Audio.network(widget.url), autoStart: false, showNotification: false, playInBackground: background).catchError((_) => null);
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
    if (widget.pauseOnNavigate && status == AnimationStatus.forward) player.pause();
  }

  @override
  void dispose() {
    covered?.removeStatusListener(coveredChanged);
    player.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Material(
        color: widget.fillColor,
        elevation: widget.elevation,
        borderRadius: BorderRadius.circular(8),
        child: Padding(
          padding: const EdgeInsets.all(12),
          child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [
            if (widget.title.isNotEmpty) Text(widget.title, style: widget.titleStyle, textAlign: widget.titleAlign, overflow: widget.titleOverflow),
            Row(children: [
              StreamBuilder<bool>(
                stream: player.isPlaying,
                builder: (context, state) {
                  final playing = state.data ?? false;
                  return IconButton(
                    iconSize: 40,
                    icon: Icon(playing ? Icons.pause_circle_filled : Icons.play_circle_fill, color: widget.playbackButtonColor),
                    onPressed: player.playOrPause,
                  );
                },
              ),
              Expanded(
                child: StreamBuilder<Duration>(
                  stream: player.currentPosition,
                  builder: (context, position) {
                    final total = player.current.valueOrNull?.audio.duration ?? Duration.zero;
                    final max = total.inMilliseconds == 0 ? 1.0 : total.inMilliseconds.toDouble();
                    final value = (position.data ?? Duration.zero).inMilliseconds.toDouble().clamp(0.0, max);
                    String fmt(Duration d) => '${d.inMinutes.remainder(60).toString().padLeft(2, '0')}:${d.inSeconds.remainder(60).toString().padLeft(2, '0')}';
                    return Row(children: [
                      Expanded(child: Slider(value: value, max: max, activeColor: widget.activeTrackColor, inactiveColor: widget.inactiveTrackColor, onChanged: (v) => player.seek(Duration(milliseconds: v.round())))),
                      Text('${fmt(position.data ?? Duration.zero)} / ${fmt(total)}', style: widget.durationTextStyle),
                    ]);
                  },
                ),
              ),
            ]),
          ]),
        ),
      );
}
