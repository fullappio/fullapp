//! Dart helpers of the specialised widgets, written into flutter_flow_widgets.dart only when a
//! project uses the widget (their packages come with them). Settings follow the live captures
//! (evidence/original-screens20261113/right/<widget>/, widget_specs.rs).

pub const VIDEO_HELPER: &str = r#"
/// Video Player (right/videoplayer): video_player with chewie's controls.
class FFVideoPlayer extends StatefulWidget {
  const FFVideoPlayer({super.key, required this.path, this.isAsset = false, this.width, this.height, this.aspectRatio, this.autoPlay = false, this.looping = true, this.showControls = true, this.allowFullScreen = true, this.allowPlaybackSpeedChanging = false, this.pauseOnNavigate = true, this.lazyLoad = false});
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
  State<FFVideoPlayer> createState() => _FFVideoPlayerState();
}

class _FFVideoPlayerState extends State<FFVideoPlayer> {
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
"#;

pub const AUDIO_HELPER: &str = r#"
/// Audio Player (right/audioplayer): assets_audio_player with a play button and a seek bar.
class FFAudioPlayer extends StatefulWidget {
  const FFAudioPlayer({super.key, required this.url, this.isAsset = false, this.title = '', this.titleStyle, this.fillColor, this.playbackButtonColor, this.activeTrackColor, this.inactiveTrackColor, this.elevation = 0, this.durationTextStyle, this.titleAlign, this.titleOverflow, this.pauseOnNavigate = true, this.playInBackground = 'disabledRestoreOnForeground'});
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
  State<FFAudioPlayer> createState() => _FFAudioPlayerState();
}

class _FFAudioPlayerState extends State<FFAudioPlayer> {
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
"#;

/// The Lottie Animation actions (Play, Pause, Stop) on a Lottie: FFLottieAnimation gives the Lottie an
/// AnimationController (its own ticker) that FFLottieController drives.
pub const LOTTIE_HELPER: &str = r#"
/// The Lottie Animation actions on a Lottie: Play (looping or once, as its Animation Type), Pause, Stop (back to the start).
class FFLottieController {
  AnimationController? _animation;
  bool _repeat = true;
  void play() {
    final animation = _animation;
    if (animation == null || animation.duration == null) return;
    _repeat ? animation.repeat() : animation.forward();
  }

  void pause() => _animation?.stop();
  void stop() {
    _animation?.stop();
    _animation?.reset();
  }
}

/// A Lottie (`builder`) played by its controller: Auto Animate plays it once loaded.
class FFLottieAnimation extends StatefulWidget {
  const FFLottieAnimation({super.key, required this.controller, required this.builder, this.animate = true, this.repeat = true});
  final FFLottieController controller;
  final Widget Function(AnimationController animation, void Function(LottieComposition composition) onLoaded) builder;
  final bool animate;
  final bool repeat;

  @override
  State<FFLottieAnimation> createState() => _FFLottieAnimationState();
}

class _FFLottieAnimationState extends State<FFLottieAnimation> with SingleTickerProviderStateMixin {
  late final AnimationController animation = AnimationController(vsync: this);

  @override
  void initState() {
    super.initState();
    widget.controller._animation = animation;
    widget.controller._repeat = widget.repeat;
  }

  void loaded(LottieComposition composition) {
    animation.duration = composition.duration;
    if (widget.animate) widget.controller.play();
  }

  @override
  void dispose() {
    if (widget.controller._animation == animation) widget.controller._animation = null;
    animation.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.builder(animation, loaded);
}
"#;

pub const YOUTUBE_HELPER: &str = r#"
/// YouTube Player (right/youtubeplayer): youtube_player_iframe.
class FFYoutubePlayer extends StatefulWidget {
  const FFYoutubePlayer({super.key, required this.url, this.width, this.height, this.mute = false, this.showControls = true, this.showFullScreen = true, this.strictRelatedVideos = true, this.pauseOnNavigate = true});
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
  State<FFYoutubePlayer> createState() => _FFYoutubePlayerState();
}

class _FFYoutubePlayerState extends State<FFYoutubePlayer> {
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
"#;

pub const WEBVIEW_HELPER: &str = r#"
/// WebView (right/webview): webview_flutter, a URL or HTML, optional forced scrolling.
class FFWebView extends StatefulWidget {
  const FFWebView({super.key, required this.url, this.html, this.width, this.height, this.verticalScroll = false, this.horizontalScroll = false, this.bypass = false});
  final String url;
  /// Bypass Domain Restrictions: the page is loaded as it is (no third-party proxy). On the web, a site that refuses to
  /// be embedded can't be shown without a proxy of your own: put its address in front of the URL below.
  final bool bypass;
  final String? html;
  final double? width;
  final double? height;
  final bool verticalScroll;
  final bool horizontalScroll;

  @override
  State<FFWebView> createState() => _FFWebViewState();
}

class _FFWebViewState extends State<FFWebView> {
  late final WebViewController controller = WebViewController()..setJavaScriptMode(JavaScriptMode.unrestricted);

  @override
  void initState() {
    super.initState();
    final html = widget.html;
    if (html != null && html.isNotEmpty) {
      controller.loadHtmlString(html);
    } else {
      controller.loadRequest(Uri.parse(widget.url));
    }
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: WebViewWidget(controller: controller, gestureRecognizers: {
          if (widget.verticalScroll) Factory<VerticalDragGestureRecognizer>(() => VerticalDragGestureRecognizer()),
          if (widget.horizontalScroll) Factory<HorizontalDragGestureRecognizer>(() => HorizontalDragGestureRecognizer()),
        }),
      );
}
"#;

/// Calendar (right/calendar): a month grid with the captured settings (no table_calendar
/// package offline). Always present in flutter_flow_widgets.dart (no package).
pub const CALENDAR_HELPER: &str = r#"
class FFCalendar extends StatefulWidget {
  const FFCalendar({super.key, this.color, this.iconColor, this.rangeSelection = false, this.weekView = false, this.startOnMonday = false, this.rowHeight = 40, this.showHeader = true, this.monthsShown = 1, this.cellRadius = 8, this.showOutsideDays = true, this.fixedWeeks = false, this.showNavigation = true, this.showWeekNumbers = false, this.bookedDates = const [], this.initialDate, this.titleStyle, this.dayOfWeekStyle, this.dateStyle, this.selectedDateStyle, this.todayDateStyle, this.bookedDateStyle, this.inactiveDateStyle, this.onChange, this.classic = false});
  final bool classic;
  final Color? color;
  final Color? iconColor;
  final bool rangeSelection;
  final bool weekView;
  final bool startOnMonday;
  final double rowHeight;
  final bool showHeader;
  final int monthsShown;
  final double cellRadius;
  final bool showOutsideDays;
  final bool fixedWeeks;
  final bool showNavigation;
  final bool showWeekNumbers;
  final List<DateTime> bookedDates;
  final DateTime? initialDate;
  final TextStyle? titleStyle;
  final TextStyle? dayOfWeekStyle;
  final TextStyle? dateStyle;
  final TextStyle? selectedDateStyle;
  final TextStyle? todayDateStyle;
  final TextStyle? bookedDateStyle;
  final TextStyle? inactiveDateStyle;
  final void Function(List<DateTime>)? onChange;

  @override
  State<FFCalendar> createState() => _FFCalendarState();
}

class _FFCalendarState extends State<FFCalendar> {
  static const months = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
  static const days = ['S', 'M', 'T', 'W', 'T', 'F', 'S'];
  late DateTime focused = widget.initialDate ?? DateTime.now();
  DateTime? start;
  DateTime? end;

  bool _same(DateTime a, DateTime? b) => b != null && a.year == b.year && a.month == b.month && a.day == b.day;

  bool _selected(DateTime d) {
    if (_same(d, start) || _same(d, end)) return true;
    return start != null && end != null && d.isAfter(start!) && d.isBefore(end!);
  }

  bool _booked(DateTime d) => widget.bookedDates.any((b) => _same(d, b));

  /// ISO 8601 week number.
  int _week(DateTime d) {
    final thursday = d.add(Duration(days: 4 - d.weekday));
    final firstThursday = DateTime(thursday.year, 1, 4);
    return 1 + thursday.difference(firstThursday.add(Duration(days: 4 - firstThursday.weekday))).inDays ~/ 7;
  }

  void _tap(DateTime d) {
    if (_booked(d)) return;
    setState(() {
      if (!widget.rangeSelection || start == null || end != null) {
        start = d;
        end = null;
      } else if (d.isBefore(start!)) {
        start = d;
      } else {
        end = d;
      }
      focused = d;
    });
    widget.onChange?.call([if (start != null) start!, if (end != null) end!]);
  }

  Widget _month(DateTime month, bool first) {
    final firstDay = DateTime(month.year, month.month, 1);
    final count = DateTime(month.year, month.month + 1, 0).day;
    final offset = widget.startOnMonday ? (firstDay.weekday + 6) % 7 : firstDay.weekday % 7;
    var weeks = ((offset + count) / 7).ceil();
    if (widget.fixedWeeks) weeks = 6;
    var startCell = 0;
    if (widget.weekView) {
      startCell = ((focused.day - 1 + offset) ~/ 7) * 7;
      weeks = 1;
    }
    final labels = widget.startOnMonday ? [...days.sublist(1), days.first] : days;
    return Column(mainAxisSize: MainAxisSize.min, children: [
      if (widget.showHeader)
        Row(children: [
          if (widget.showNavigation && first) IconButton(icon: Icon(Icons.chevron_left, color: widget.iconColor), onPressed: () => setState(() => focused = DateTime(focused.year, focused.month - 1, 1))),
          Expanded(child: Text('${months[month.month - 1]} ${month.year}', textAlign: TextAlign.center, style: widget.titleStyle)),
          if (widget.showNavigation && first) IconButton(icon: Icon(Icons.chevron_right, color: widget.iconColor), onPressed: () => setState(() => focused = DateTime(focused.year, focused.month + 1, 1))),
        ]),
      Row(children: [
        if (widget.showWeekNumbers) const SizedBox(width: 28),
        for (final l in labels) Expanded(child: Center(child: Text(l, style: widget.dayOfWeekStyle))),
      ]),
      for (var w = 0; w < weeks; w++)
        Row(children: [
          if (widget.showWeekNumbers)
            SizedBox(width: 28, child: Center(child: Text('${_week(DateTime(month.year, month.month, 1 + startCell + w * 7 - offset + 3))}', style: widget.dayOfWeekStyle))),
          for (var i = 0; i < 7; i++)
            Expanded(child: Builder(builder: (context) {
              final day = DateTime(month.year, month.month, 1 + startCell + w * 7 + i - offset);
              final inMonth = day.month == month.month;
              if (!inMonth && !widget.showOutsideDays) return SizedBox(height: widget.rowHeight);
              final selected = _selected(day);
              // A range's ends are filled; the days between it on a lighter band.
              final edge = _same(day, start) || _same(day, end);
              final today = _same(day, DateTime.now());
              final booked = _booked(day);
              return GestureDetector(
                onTap: () => _tap(day),
                child: Container(
                  height: widget.rowHeight,
                  margin: const EdgeInsets.all(2),
                  // Classic: round marks and today in a lighter one; Modern: the Cell Radius.
                  decoration: BoxDecoration(
                    color: edge ? widget.color : (selected ? (widget.color ?? Colors.blue).withOpacity(0.25) : (widget.classic && today ? (widget.color ?? Colors.blue).withOpacity(0.45) : null)),
                    border: !widget.classic && today && !selected ? Border.all(color: widget.color ?? Colors.blue) : null,
                    shape: widget.classic ? BoxShape.circle : BoxShape.rectangle,
                    borderRadius: widget.classic ? null : BorderRadius.circular(widget.cellRadius),
                  ),
                  child: Center(child: booked ? Text('${day.day}', style: widget.bookedDateStyle ?? (widget.dateStyle ?? const TextStyle()).copyWith(decoration: TextDecoration.lineThrough, color: Colors.grey)) : Text('${day.day}', style: edge ? widget.selectedDateStyle : (!inMonth ? (widget.inactiveDateStyle ?? widget.dateStyle?.copyWith(color: Colors.grey)) : (_same(day, DateTime.now()) ? (widget.todayDateStyle ?? widget.dateStyle) : widget.dateStyle)))),
                ),
              );
            })),
        ]),
    ]);
  }

  @override
  Widget build(BuildContext context) => Column(mainAxisSize: MainAxisSize.min, children: [
        for (var m = 0; m < widget.monthsShown; m++) _month(DateTime(focused.year, focused.month + m, 1), m == 0),
      ]);
}
"#;

pub const GOOGLE_MAP_HELPER: &str = r##"
/// Google Map (right/googlemap): google_maps_flutter with the panel's settings; the map styles
/// are the original's (Silver, Retro, Dark, Night, Aubergine).
class FFGoogleMap extends StatefulWidget {
  const FFGoogleMap({super.key, required this.lat, required this.lng, this.zoom = 14.0, this.mapType = gm.MapType.normal, this.style, this.width, this.height, this.interactive = true, this.zooming = true, this.zoomButtons = true, this.gesturePreference = false, this.myLocation = false, this.compass = false, this.toolbar = false, this.traffic = false, this.markers = const <LatLng>[], this.markerHue = gm.BitmapDescriptor.hueViolet, this.markerImage, this.centerOnMarkerTap = true, this.onCameraIdle});
  final double lat;
  final double lng;
  final double zoom;
  final gm.MapType mapType;
  final String? style;
  final double? width;
  final double? height;
  final bool interactive;
  final bool zooming;
  final bool zoomButtons;
  final bool gesturePreference;
  final bool myLocation;
  final bool compass;
  final bool toolbar;
  final bool traffic;
  final List<LatLng> markers;
  final double markerHue;
  /// Marker Icon "Asset": the markers' picture (an asset of the app); the hue's default marker until it is loaded.
  final String? markerImage;
  final bool centerOnMarkerTap;
  final VoidCallback? onCameraIdle;

  @override
  State<FFGoogleMap> createState() => _FFGoogleMapState();
}

class _FFGoogleMapState extends State<FFGoogleMap> {
  gm.GoogleMapController? _controller;
  gm.BitmapDescriptor? _markerImage;

  @override
  void initState() {
    super.initState();
    _loadMarkerImage();
  }

  @override
  void didUpdateWidget(FFGoogleMap oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.markerImage != widget.markerImage) _loadMarkerImage();
  }

  void _loadMarkerImage() {
    final image = widget.markerImage;
    _markerImage = null;
    if (image == null) return;
    gm.BitmapDescriptor.asset(const ImageConfiguration(size: Size.square(48)), image).then((icon) {
      if (mounted && widget.markerImage == image) setState(() => _markerImage = icon);
    });
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: gm.GoogleMap(
          onMapCreated: (controller) => _controller = controller,
          initialCameraPosition: gm.CameraPosition(target: gm.LatLng(widget.lat, widget.lng), zoom: widget.zoom),
          mapType: widget.mapType,
          style: widget.style == null ? null : kFFMapStyles[widget.style],
          markers: {
            for (var i = 0; i < widget.markers.length; i++)
              gm.Marker(
                markerId: gm.MarkerId('marker_$i'),
                position: gm.LatLng(widget.markers[i].latitude, widget.markers[i].longitude),
                icon: _markerImage ?? gm.BitmapDescriptor.defaultMarkerWithHue(widget.markerHue),
                onTap: widget.centerOnMarkerTap ? () => _controller?.animateCamera(gm.CameraUpdate.newLatLng(gm.LatLng(widget.markers[i].latitude, widget.markers[i].longitude))) : null,
              ),
          },
          scrollGesturesEnabled: widget.interactive,
          rotateGesturesEnabled: widget.interactive,
          tiltGesturesEnabled: widget.interactive,
          zoomGesturesEnabled: widget.interactive && widget.zooming,
          zoomControlsEnabled: widget.zoomButtons,
          myLocationEnabled: widget.myLocation,
          myLocationButtonEnabled: widget.myLocation,
          compassEnabled: widget.compass,
          mapToolbarEnabled: widget.toolbar,
          trafficEnabled: widget.traffic,
          onCameraIdle: widget.onCameraIdle,
          gestureRecognizers: widget.gesturePreference
              ? <Factory<OneSequenceGestureRecognizer>>{Factory<OneSequenceGestureRecognizer>(() => EagerGestureRecognizer())}
              : const <Factory<OneSequenceGestureRecognizer>>{},
        ),
      );
}

const Map<String, String> kFFMapStyles = {
  'Silver': r'''[{"elementType":"geometry","stylers":[{"color":"#f5f5f5"}]},{"elementType":"labels.icon","stylers":[{"visibility":"off"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#616161"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#f5f5f5"}]},{"featureType":"administrative.land_parcel","elementType":"labels.text.fill","stylers":[{"color":"#bdbdbd"}]},{"featureType":"poi","elementType":"geometry","stylers":[{"color":"#eeeeee"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"featureType":"poi.park","elementType":"geometry","stylers":[{"color":"#e5e5e5"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#9e9e9e"}]},{"featureType":"road","elementType":"geometry","stylers":[{"color":"#ffffff"}]},{"featureType":"road.arterial","elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#dadada"}]},{"featureType":"road.highway","elementType":"labels.text.fill","stylers":[{"color":"#616161"}]},{"featureType":"road.local","elementType":"labels.text.fill","stylers":[{"color":"#9e9e9e"}]},{"featureType":"transit.line","elementType":"geometry","stylers":[{"color":"#e5e5e5"}]},{"featureType":"transit.station","elementType":"geometry","stylers":[{"color":"#eeeeee"}]},{"featureType":"water","elementType":"geometry","stylers":[{"color":"#c9c9c9"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#9e9e9e"}]}]''',
  'Retro': r'''[{"elementType":"geometry","stylers":[{"color":"#ebe3cd"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#523735"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#f5f1e6"}]},{"featureType":"administrative","elementType":"geometry.stroke","stylers":[{"color":"#c9b2a6"}]},{"featureType":"administrative.land_parcel","elementType":"geometry.stroke","stylers":[{"color":"#dcd2be"}]},{"featureType":"administrative.land_parcel","elementType":"labels.text.fill","stylers":[{"color":"#ae9e90"}]},{"featureType":"landscape.natural","elementType":"geometry","stylers":[{"color":"#dfd2ae"}]},{"featureType":"poi","elementType":"geometry","stylers":[{"color":"#dfd2ae"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#93817c"}]},{"featureType":"poi.park","elementType":"geometry.fill","stylers":[{"color":"#a5b076"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#447530"}]},{"featureType":"road","elementType":"geometry","stylers":[{"color":"#f5f1e6"}]},{"featureType":"road.arterial","elementType":"geometry","stylers":[{"color":"#fdfcf8"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#f8c967"}]},{"featureType":"road.highway","elementType":"geometry.stroke","stylers":[{"color":"#e9bc62"}]},{"featureType":"road.highway.controlled_access","elementType":"geometry","stylers":[{"color":"#e98d58"}]},{"featureType":"road.highway.controlled_access","elementType":"geometry.stroke","stylers":[{"color":"#db8555"}]},{"featureType":"road.local","elementType":"labels.text.fill","stylers":[{"color":"#806b63"}]},{"featureType":"transit.line","elementType":"geometry","stylers":[{"color":"#dfd2ae"}]},{"featureType":"transit.line","elementType":"labels.text.fill","stylers":[{"color":"#8f7d77"}]},{"featureType":"transit.line","elementType":"labels.text.stroke","stylers":[{"color":"#ebe3cd"}]},{"featureType":"transit.station","elementType":"geometry","stylers":[{"color":"#dfd2ae"}]},{"featureType":"water","elementType":"geometry.fill","stylers":[{"color":"#b9d3c2"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#92998d"}]}]''',
  'Night': r'''[{"elementType":"geometry","stylers":[{"color":"#242f3e"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#746855"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#242f3e"}]},{"featureType":"administrative.locality","elementType":"labels.text.fill","stylers":[{"color":"#d59563"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#d59563"}]},{"featureType":"poi.park","elementType":"geometry","stylers":[{"color":"#263c3f"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#6b9a76"}]},{"featureType":"road","elementType":"geometry","stylers":[{"color":"#38414e"}]},{"featureType":"road","elementType":"geometry.stroke","stylers":[{"color":"#212a37"}]},{"featureType":"road","elementType":"labels.text.fill","stylers":[{"color":"#9ca5b3"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#746855"}]},{"featureType":"road.highway","elementType":"geometry.stroke","stylers":[{"color":"#1f2835"}]},{"featureType":"road.highway","elementType":"labels.text.fill","stylers":[{"color":"#f3d19c"}]},{"featureType":"transit","elementType":"geometry","stylers":[{"color":"#2f3948"}]},{"featureType":"transit.station","elementType":"labels.text.fill","stylers":[{"color":"#d59563"}]},{"featureType":"water","elementType":"geometry","stylers":[{"color":"#17263c"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#515c6d"}]},{"featureType":"water","elementType":"labels.text.stroke","stylers":[{"color":"#17263c"}]}]''',
  'Dark': r'''[{"elementType":"geometry","stylers":[{"color":"#212121"}]},{"elementType":"labels.icon","stylers":[{"visibility":"off"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#212121"}]},{"featureType":"administrative","elementType":"geometry","stylers":[{"color":"#757575"}]},{"featureType":"administrative.country","elementType":"labels.text.fill","stylers":[{"color":"#9e9e9e"}]},{"featureType":"administrative.land_parcel","stylers":[{"visibility":"off"}]},{"featureType":"administrative.locality","elementType":"labels.text.fill","stylers":[{"color":"#bdbdbd"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"featureType":"poi.park","elementType":"geometry","stylers":[{"color":"#181818"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#616161"}]},{"featureType":"poi.park","elementType":"labels.text.stroke","stylers":[{"color":"#1b1b1b"}]},{"featureType":"road","elementType":"geometry.fill","stylers":[{"color":"#2c2c2c"}]},{"featureType":"road","elementType":"labels.text.fill","stylers":[{"color":"#8a8a8a"}]},{"featureType":"road.arterial","elementType":"geometry","stylers":[{"color":"#373737"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#3c3c3c"}]},{"featureType":"road.highway.controlled_access","elementType":"geometry","stylers":[{"color":"#4e4e4e"}]},{"featureType":"road.local","elementType":"labels.text.fill","stylers":[{"color":"#616161"}]},{"featureType":"transit","elementType":"labels.text.fill","stylers":[{"color":"#757575"}]},{"featureType":"water","elementType":"geometry","stylers":[{"color":"#000000"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#3d3d3d"}]}]''',
  'Aubergine': r'''[{"elementType":"geometry","stylers":[{"color":"#1d2c4d"}]},{"elementType":"labels.text.fill","stylers":[{"color":"#8ec3b9"}]},{"elementType":"labels.text.stroke","stylers":[{"color":"#1a3646"}]},{"featureType":"administrative.country","elementType":"geometry.stroke","stylers":[{"color":"#4b6878"}]},{"featureType":"administrative.land_parcel","elementType":"labels.text.fill","stylers":[{"color":"#64779e"}]},{"featureType":"administrative.province","elementType":"geometry.stroke","stylers":[{"color":"#4b6878"}]},{"featureType":"landscape.man_made","elementType":"geometry.stroke","stylers":[{"color":"#334e87"}]},{"featureType":"landscape.natural","elementType":"geometry","stylers":[{"color":"#023e58"}]},{"featureType":"poi","elementType":"geometry","stylers":[{"color":"#283d6a"}]},{"featureType":"poi","elementType":"labels.text.fill","stylers":[{"color":"#6f9ba5"}]},{"featureType":"poi","elementType":"labels.text.stroke","stylers":[{"color":"#1d2c4d"}]},{"featureType":"poi.park","elementType":"geometry.fill","stylers":[{"color":"#023e58"}]},{"featureType":"poi.park","elementType":"labels.text.fill","stylers":[{"color":"#3C7680"}]},{"featureType":"road","elementType":"geometry","stylers":[{"color":"#304a7d"}]},{"featureType":"road","elementType":"labels.text.fill","stylers":[{"color":"#98a5be"}]},{"featureType":"road","elementType":"labels.text.stroke","stylers":[{"color":"#1d2c4d"}]},{"featureType":"road.highway","elementType":"geometry","stylers":[{"color":"#2c6675"}]},{"featureType":"road.highway","elementType":"geometry.stroke","stylers":[{"color":"#255763"}]},{"featureType":"road.highway","elementType":"labels.text.fill","stylers":[{"color":"#b0d5ce"}]},{"featureType":"road.highway","elementType":"labels.text.stroke","stylers":[{"color":"#023e58"}]},{"featureType":"transit","elementType":"labels.text.fill","stylers":[{"color":"#98a5be"}]},{"featureType":"transit","elementType":"labels.text.stroke","stylers":[{"color":"#1d2c4d"}]},{"featureType":"transit.line","elementType":"geometry.fill","stylers":[{"color":"#283d6a"}]},{"featureType":"transit.station","elementType":"geometry","stylers":[{"color":"#3a4762"}]},{"featureType":"water","elementType":"geometry","stylers":[{"color":"#0e1626"}]},{"featureType":"water","elementType":"labels.text.fill","stylers":[{"color":"#4e6d70"}]}]'''
};
"##;

/// lib/flutter_flow/lat_lng.dart: the project's LatLng type (written for the rebuild).
pub const LAT_LNG_FILE: &str = r#"/// A point on the map: latitude and longitude in degrees.
class LatLng {
  const LatLng(this.latitude, this.longitude);

  final double latitude;
  final double longitude;

  @override
  bool operator ==(Object other) => other is LatLng && other.latitude == latitude && other.longitude == longitude;

  @override
  int get hashCode => Object.hash(latitude, longitude);

  @override
  String toString() => 'LatLng(lat: $latitude, lng: $longitude)';
}

/// A LatLng from a LatLng, "lat, lng" text, a map with lat / lng, or an object with latitude / longitude (a Firestore
/// GeoPoint: a document's LatLng field); null otherwise.
LatLng? ffLatLngOf(dynamic value) {
  if (value == null) return null;
  if (value is LatLng) return value;
  if (value is String) {
    final parts = value.split(',').map((s) => double.tryParse(s.trim())).toList();
    if (parts.length == 2 && parts[0] != null && parts[1] != null) return LatLng(parts[0]!, parts[1]!);
    return null;
  }
  if (value is Map) {
    final lat = value['lat'] ?? value['latitude'];
    final lng = value['lng'] ?? value['longitude'];
    if (lat is num && lng is num) return LatLng(lat.toDouble(), lng.toDouble());
    return null;
  }
  if (value is num || value is bool || value is Iterable) return null;
  try {
    final lat = value.latitude;
    final lng = value.longitude;
    if (lat is num && lng is num) return LatLng(lat.toDouble(), lng.toDouble());
  } on NoSuchMethodError {
    // Not a point.
  }
  return null;
}
"#;

/// Place Picker (right/placepicker, round19/code/PlacePicker.dart: FlutterFlowPlacePicker): the panel's button opens a
/// search of Google's Places API (New), called over HTTP by the app with the project's Google Maps API key of the
/// platform; the place chosen goes to onSelect and its name becomes the button's text.
pub const PLACE_PICKER_HELPER: &str = r#"
/// A place chosen with a Place Picker: its point, name and address.
class FFPlace {
  const FFPlace({this.latLng = const LatLng(0.0, 0.0), this.name = '', this.address = '', this.city = '', this.state = '', this.country = '', this.zipCode = ''});
  final LatLng latLng;
  final String name;
  final String address;
  final String city;
  final String state;
  final String country;
  final String zipCode;

  @override
  String toString() => name;
}

/// Place Picker (right/placepicker): its button searches Google's Places API (New) with the project's Google Maps
/// API key of the platform; the place chosen is given to onSelect and its name becomes the button's text.
class FFPlacePicker extends StatefulWidget {
  const FFPlacePicker({super.key, required this.iOSGoogleMapsApiKey, required this.androidGoogleMapsApiKey, required this.webGoogleMapsApiKey, required this.onSelect, required this.defaultText, this.icon, required this.buttonOptions});
  final String iOSGoogleMapsApiKey;
  final String androidGoogleMapsApiKey;
  final String webGoogleMapsApiKey;
  final Future Function(FFPlace place) onSelect;
  final String defaultText;
  final Widget? icon;
  final FFButtonOptions buttonOptions;

  @override
  State<FFPlacePicker> createState() => _FFPlacePickerState();
}

class _FFPlacePickerState extends State<FFPlacePicker> {
  String? _selected;

  String get _apiKey {
    if (kIsWeb) return widget.webGoogleMapsApiKey;
    switch (defaultTargetPlatform) {
      case TargetPlatform.iOS:
        return widget.iOSGoogleMapsApiKey;
      case TargetPlatform.android:
        return widget.androidGoogleMapsApiKey;
      default:
        return widget.webGoogleMapsApiKey;
    }
  }

  Future _pick() async {
    final key = _apiKey.trim();
    if (key.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Place Picker: this platform has no Google Maps API key (Settings › Google Maps).')));
      return;
    }
    final place = await showModalBottomSheet<FFPlace>(context: context, isScrollControlled: true, builder: (context) => _FFPlaceSearch(apiKey: key));
    if (place == null || !mounted) return;
    setState(() => _selected = place.name);
    await widget.onSelect(place);
  }

  @override
  Widget build(BuildContext context) => FFButtonWidget(onPressed: _pick, text: _selected ?? widget.defaultText, icon: widget.icon, options: widget.buttonOptions);
}

class _FFPlaceSearch extends StatefulWidget {
  const _FFPlaceSearch({required this.apiKey});
  final String apiKey;

  @override
  State<_FFPlaceSearch> createState() => _FFPlaceSearchState();
}

class _FFPlaceSearchState extends State<_FFPlaceSearch> {
  List<Map> _suggestions = const [];
  String? _error;
  Timer? _debounce;
  int _request = 0;

  @override
  void dispose() {
    _debounce?.cancel();
    super.dispose();
  }

  void _search(String input) {
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 300), () => _autocomplete(input.trim()));
  }

  Future<void> _autocomplete(String input) async {
    final request = ++_request;
    if (input.isEmpty) {
      setState(() => _suggestions = const []);
      return;
    }
    try {
      final response = await http.post(Uri.https('places.googleapis.com', '/v1/places:autocomplete'),
          headers: {'Content-Type': 'application/json', 'X-Goog-Api-Key': widget.apiKey}, body: jsonEncode({'input': input}));
      final body = jsonDecode(response.body);
      if (!mounted || request != _request) return;
      if (response.statusCode != 200) {
        setState(() => _error = ffPlacesError(body, response.statusCode));
        return;
      }
      final suggestions = (body is Map ? body['suggestions'] as List? ?? const [] : const []).map((s) => s is Map ? s['placePrediction'] : null).whereType<Map>().toList();
      setState(() {
        _suggestions = suggestions;
        _error = null;
      });
    } catch (error) {
      if (mounted && request == _request) setState(() => _error = 'Google Places search failed: $error');
    }
  }

  Future<void> _choose(Map prediction) async {
    try {
      final response = await http.get(Uri.https('places.googleapis.com', '/v1/places/${prediction['placeId']}'),
          headers: {'X-Goog-Api-Key': widget.apiKey, 'X-Goog-FieldMask': 'displayName,formattedAddress,location,addressComponents'});
      final body = jsonDecode(response.body);
      if (!mounted) return;
      if (response.statusCode != 200 || body is! Map) {
        setState(() => _error = ffPlacesError(body, response.statusCode));
        return;
      }
      Navigator.of(context).pop(ffPlaceOf(body));
    } catch (error) {
      if (mounted) setState(() => _error = 'Google Places details failed: $error');
    }
  }

  @override
  Widget build(BuildContext context) => Padding(
        padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
        child: SizedBox(
          height: MediaQuery.sizeOf(context).height * 0.6,
          child: Column(children: [
            Padding(
              padding: const EdgeInsets.all(16),
              child: TextField(autofocus: true, onChanged: _search, decoration: const InputDecoration(hintText: 'Search places', prefixIcon: Icon(Icons.search))),
            ),
            if (_error != null)
              Padding(padding: const EdgeInsets.symmetric(horizontal: 16), child: Text(_error!, style: TextStyle(color: Theme.of(context).colorScheme.error))),
            Expanded(
              child: ListView(children: [
                for (final p in _suggestions)
                  ListTile(
                    leading: const Icon(Icons.place),
                    title: Text('${(p['structuredFormat'] as Map?)?['mainText']?['text'] ?? (p['text'] as Map?)?['text'] ?? ''}'),
                    subtitle: Text('${(p['structuredFormat'] as Map?)?['secondaryText']?['text'] ?? ''}'),
                    onTap: () => _choose(p),
                  ),
              ]),
            ),
          ]),
        ),
      );
}

/// Google Places' error message, with its HTTP status.
String ffPlacesError(dynamic body, int status) {
  final error = body is Map ? body['error'] : null;
  final message = error is Map ? error['message'] : null;
  return 'Google Places returned HTTP $status${message == null ? '' : ': $message'}';
}

/// An FFPlace from a Place of Google's Places API (New).
FFPlace ffPlaceOf(Map place) {
  String part(String type) {
    for (final c in place['addressComponents'] as List? ?? const []) {
      if (c is Map && (c['types'] as List? ?? const []).contains(type)) return '${c['longText'] ?? ''}';
    }
    return '';
  }
  final location = place['location'] is Map ? place['location'] as Map : const {};
  final lat = location['latitude'];
  final lng = location['longitude'];
  return FFPlace(
    latLng: LatLng(lat is num ? lat.toDouble() : 0.0, lng is num ? lng.toDouble() : 0.0),
    name: '${(place['displayName'] as Map?)?['text'] ?? ''}',
    address: '${place['formattedAddress'] ?? ''}',
    city: part('locality'),
    state: part('administrative_area_level_1'),
    country: part('country'),
    zipCode: part('postal_code'),
  );
}
"#;

pub const TOOLTIP_FOCUS_HELPER: &str = r#"
/// Show Tooltip on Focus: an AlignedTooltipController shown while the tooltip's child has focus.
class FFTooltipOnFocus extends StatefulWidget {
  const FFTooltipOnFocus({super.key, required this.builder});
  final Widget Function(AlignedTooltipController controller) builder;

  @override
  State<FFTooltipOnFocus> createState() => _FFTooltipOnFocusState();
}

class _FFTooltipOnFocusState extends State<FFTooltipOnFocus> {
  final _controller = AlignedTooltipController();

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Focus(
        canRequestFocus: false,
        skipTraversal: true,
        onFocusChange: (focused) => focused ? _controller.showTooltip() : _controller.hideTooltip(),
        child: widget.builder(_controller),
      );
}
"#;

pub const PDF_HELPER: &str = r#"
/// PDF Viewer (right/pdfviewer): pdfx's PdfViewPinch on the network file (internet_file) or the
/// asset; Horizontal Scroll turns the pages sideways. On the web, with Use Proxy, the file's URL
/// goes after a proxy: the custom one, else FlutterFlow's proxy of the app user's region (from the
/// device's time zone offset: the Americas, Asia and Oceania, the rest EMEA).
class FFPdfViewer extends StatefulWidget {
  const FFPdfViewer({super.key, required this.path, this.isAsset = false, this.width, this.height, this.horizontal = false, this.useProxy = true, this.proxyUrl});
  final String path;
  final bool isAsset;
  final double? width;
  final double? height;
  final bool horizontal;
  final bool useProxy;
  final String? proxyUrl;

  @override
  State<FFPdfViewer> createState() => _FFPdfViewerState();
}

class _FFPdfViewerState extends State<FFPdfViewer> {
  static const regionalProxies = [/*FF_CORS_PROXIES*/];

  String get proxy {
    final custom = widget.proxyUrl ?? '';
    if (custom.isNotEmpty) return custom;
    final hours = DateTime.now().timeZoneOffset.inHours;
    return regionalProxies[hours <= -3 ? 0 : hours >= 5 ? 2 : 1];
  }

  late final PdfControllerPinch controller = PdfControllerPinch(
    document: widget.isAsset
        ? PdfDocument.openAsset(widget.path)
        : PdfDocument.openData(InternetFile.get(kIsWeb && widget.useProxy ? '$proxy${Uri.encodeComponent(widget.path)}' : widget.path)),
  );

  @override
  void dispose() {
    controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: PdfViewPinch(controller: controller, scrollDirection: widget.horizontal ? Axis.horizontal : Axis.vertical),
      );
}
"#;
