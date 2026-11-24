import 'dart:async';
import 'package:flutter/material.dart';

/// MuxBroadcast's look: the camera's place, its start, flip camera and stop buttons, « Live » and the time on
/// air. Mux's live streaming isn't exported: nothing is sent anywhere.
class FullMuxBroadcast extends StatefulWidget {
  const FullMuxBroadcast({
    super.key,
    this.height,
    this.borderRadius = 0,
    this.latency = 'standard',
    this.audioChannel = 'stereo',
    this.startWidth = 160,
    this.startHeight = 50,
    required this.startColor,
    this.startElevation = 0,
    this.startBorderColor = Colors.transparent,
    this.startBorderWidth = 1,
    this.startRadius = 40,
    this.startText = 'Start Stream',
    this.startTextStyle,
    this.startIcon = Icons.play_arrow_rounded,
    this.startIconSize = 24,
    this.startIconColor = Colors.white,
    this.stopIcon = Icons.stop_rounded,
    this.stopIconSize = 30,
    this.stopIconColor = Colors.white,
    this.stopColor = const Color(0xFFE15334),
    this.flipIcon = Icons.flip_camera_android,
    this.flipIconSize = 24,
    this.flipIconColor = Colors.white,
    this.flipColor = Colors.black54,
    this.liveTextStyle,
    this.liveColor = Colors.black54,
    this.liveDotColor = const Color(0xFFE15334),
    this.durationTextStyle,
    this.durationColor = Colors.black54,
  });

  /// The broadcast's height; unset, the camera's place is 9:16 under the top.
  final double? height;
  final double borderRadius;
  /// Broadcast Latency ('standard', 'reduced', 'low') and Broadcast Audio Channel ('mono', 'stereo'): Mux's, online.
  final String latency;
  final String audioChannel;
  final double? startWidth;
  final double? startHeight;
  final Color startColor;
  final double startElevation;
  final Color startBorderColor;
  final double startBorderWidth;
  final double startRadius;
  final String startText;
  final TextStyle? startTextStyle;
  final IconData? startIcon;
  final double startIconSize;
  final Color startIconColor;
  final IconData? stopIcon;
  final double stopIconSize;
  final Color stopIconColor;
  final Color stopColor;
  final IconData? flipIcon;
  final double flipIconSize;
  final Color flipIconColor;
  final Color flipColor;
  final TextStyle? liveTextStyle;
  final Color liveColor;
  final Color liveDotColor;
  final TextStyle? durationTextStyle;
  final Color durationColor;

  @override
  State<FullMuxBroadcast> createState() => _FullMuxBroadcastState();
}

class _FullMuxBroadcastState extends State<FullMuxBroadcast> {
  static const red = Color(0xFFE15334);
  Timer? timer;
  int seconds = 0;
  bool streaming = false;
  bool front = false;

  @override
  void dispose() {
    timer?.cancel();
    super.dispose();
  }

  void start() {
    timer?.cancel();
    setState(() {
      streaming = true;
      seconds = 0;
    });
    timer = Timer.periodic(const Duration(seconds: 1), (_) => setState(() => seconds++));
  }

  void stop() {
    timer?.cancel();
    setState(() => streaming = false);
  }

  /// The time on air, hh:mm:ss.
  String get onAir {
    String two(int v) => v.toString().padLeft(2, '0');
    return '${two(seconds ~/ 3600)}:${two(seconds ~/ 60 % 60)}:${two(seconds % 60)}';
  }

  Widget tag(Color color, Widget child) => Container(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
        decoration: BoxDecoration(color: color, borderRadius: BorderRadius.circular(8)),
        child: child,
      );

  Widget round(double size, Color color, IconData? icon, double iconSize, Color iconColor, VoidCallback onTap) => InkWell(
        onTap: onTap,
        customBorder: const CircleBorder(),
        child: Container(
          width: size,
          height: size,
          decoration: BoxDecoration(color: color, shape: BoxShape.circle),
          child: icon == null ? null : Icon(icon, size: iconSize, color: iconColor),
        ),
      );

  @override
  Widget build(BuildContext context) {
    const camera = [Color(0xFF4F7D92), Color(0xFFC8CED1), Color(0xFF1C262B), Color(0xFF1A242A)];
    final w = widget;
    final liveStyle = const TextStyle(color: red, fontSize: 16, fontWeight: FontWeight.w500).merge(w.liveTextStyle);
    final durationStyle = const TextStyle(color: red, fontSize: 16, fontWeight: FontWeight.w500).merge(w.durationTextStyle);
    final startStyle = const TextStyle(color: Colors.white, fontSize: 16, fontWeight: FontWeight.w600).merge(w.startTextStyle);
    final view = Stack(fit: StackFit.expand, children: [
      DecoratedBox(
        decoration: BoxDecoration(
          gradient: LinearGradient(
            begin: front ? Alignment.bottomCenter : Alignment.topCenter,
            end: front ? Alignment.topCenter : Alignment.bottomCenter,
            colors: camera,
            stops: const [0.0, 0.42, 0.6, 1.0],
          ),
        ),
      ),
      if (streaming) ...[
        Positioned(
          left: 16,
          top: 16,
          child: tag(w.liveColor, Row(mainAxisSize: MainAxisSize.min, children: [
            Container(width: 10, height: 10, decoration: BoxDecoration(color: w.liveDotColor, shape: BoxShape.circle)),
            const SizedBox(width: 8),
            Text('Live', style: liveStyle),
          ])),
        ),
        Positioned(
          right: 16,
          top: 16,
          child: tag(w.durationColor, Text(onAir, style: durationStyle)),
        ),
        Positioned(left: 0, right: 0, bottom: 16, child: Center(child: round(64, w.stopColor, w.stopIcon, w.stopIconSize, w.stopIconColor, stop))),
      ] else ...[
        Positioned(left: 16, bottom: 16, child: round(48, w.flipColor, w.flipIcon, w.flipIconSize, w.flipIconColor, () => setState(() => front = !front))),
        Positioned(
          right: 16,
          bottom: 16,
          child: SizedBox(
            width: w.startWidth,
            height: w.startHeight,
            child: Material(
              color: w.startColor,
              elevation: w.startElevation,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(w.startRadius),
                side: w.startBorderWidth > 0 ? BorderSide(color: w.startBorderColor, width: w.startBorderWidth) : BorderSide.none,
              ),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                onTap: start,
                child: Center(
                  child: Row(mainAxisSize: MainAxisSize.min, children: [
                    if (w.startIcon != null) ...[Icon(w.startIcon, size: w.startIconSize, color: w.startIconColor), const SizedBox(width: 8)],
                    Text(w.startText, maxLines: 1, style: startStyle),
                  ]),
                ),
              ),
            ),
          ),
        ),
      ],
    ]);
    final clipped = ClipRRect(borderRadius: BorderRadius.circular(w.borderRadius), child: view);
    if (w.height != null) {
      return SizedBox(height: w.height, child: clipped);
    }
    return Align(alignment: Alignment.topCenter, child: AspectRatio(aspectRatio: 9 / 16, child: clipped));
  }
}
