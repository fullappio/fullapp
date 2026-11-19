import 'package:flutter_animate/flutter_animate.dart';
import '/backend/api_requests/api_calls.dart';
import 'dart:async';
import 'dart:convert';
import 'package:flutter/material.dart';
export 'dart:convert' show jsonDecode;

dynamic ffQueryPath(dynamic value, String path) {
  for (final key in path.replaceFirst(RegExp(r'^\$\.?'), '').replaceAll('[', '.').replaceAll(']', '').split('.').where((s) => s.isNotEmpty)) {
    if (value is Map) { value = value[key]; }
    else if (value is List) { final i = int.tryParse(key) ?? -1; value = i >= 0 && i < value.length ? value[i] : null; }
    else { return null; }
  }
  return value;
}
int ffQueryLimit(Map<String,dynamic> q, int pageLimit) {
  final limit = (q['limit'] as num?)?.toInt() ?? 0;
  if (q['infinite_scroll'] != true) return limit;
  return limit > 0 && limit < pageLimit ? limit : pageLimit;
}

String ffQueryRequestKey(String id, Map<String,dynamic> values, Object owner, bool appLevel) =>
  '${appLevel ? 'app' : identityHashCode(owner)}:$id:${jsonEncode(values, toEncodable: (value) => value.toString())}';
final Map<String, dynamic> _ffQueryCache = {};
void ffClearQueryCache() => _ffQueryCache.clear();
/// Clear Query Cache: forget the cached results of one named query, or only those of
/// one unique key when given.
void ffClearQueryCacheNamed(String id, {String? uniqueKey}) =>
  _ffQueryCache.removeWhere((key, _) => key.contains(':$id:') && (uniqueKey == null || key.contains(uniqueKey)));

class FFBackendQuery extends StatefulWidget {
  const FFBackendQuery({super.key, required this.requestKey, required this.stream, required this.builder,
    this.loading = const Center(child: CircularProgressIndicator()), this.empty,
    this.cache = false, this.overrideCache = false, this.hideIfEmpty = false,
    this.pageSize = 0, this.maxItems = 0});
  final String requestKey;
  final Stream<dynamic> Function(int) stream;
  final Widget Function(BuildContext,dynamic) builder;
  final Widget loading;
  final Widget? empty;
  final bool cache, overrideCache, hideIfEmpty;
  final int pageSize, maxItems;
  @override State<FFBackendQuery> createState() => _FFBackendQueryState();
}
class _FFBackendQueryState extends State<FFBackendQuery> {
  late Stream<dynamic> _stream;
  int _limit = 0;
  bool _hasMore = true;
  bool _loadingMore = false;
  @override void initState() { super.initState(); _reset(); }
  @override void didUpdateWidget(FFBackendQuery old) {
    super.didUpdateWidget(old);
    if (old.requestKey != widget.requestKey || old.pageSize != widget.pageSize ||
        (!old.overrideCache && widget.overrideCache)) _reset();
  }
  void _reset() { _limit = widget.pageSize; _hasMore = true; _subscribe(); }
  void _subscribe() {
    final cacheKey = '${widget.requestKey}:$_limit';
    if (widget.overrideCache) _ffQueryCache.remove(cacheKey);
    if (widget.cache && !widget.overrideCache && _ffQueryCache.containsKey(cacheKey)) {
      _stream = Stream.value(_ffQueryCache[cacheKey]); return;
    }
    _loadingMore = true;
    _stream = Stream<dynamic>.multi((sink) {
      StreamSubscription<dynamic>? subscription;
      try {
        subscription = widget.stream(_limit).listen((data) {
          if (widget.cache) _ffQueryCache[cacheKey] = data;
          _loadingMore = false;
          if (data is List && widget.pageSize > 0) _hasMore = data.length >= _limit && (widget.maxItems <= 0 || data.length < widget.maxItems);
          sink.add(data);
        }, onError: (Object error, StackTrace stack) { _loadingMore = false; sink.addError(error,stack); }, onDone: sink.close);
      } catch (error, stack) { _loadingMore = false; sink.addError(error,stack); sink.close(); }
      sink.onCancel = () => subscription?.cancel();
    });
  }
  @override Widget build(BuildContext context) => NotificationListener<ScrollNotification>(
    onNotification: (notification) {
      if (widget.pageSize > 0 && _hasMore && !_loadingMore && notification.metrics.extentAfter < 100) {
        setState(() { _limit += widget.pageSize; _subscribe(); });
      }
      return false;
    }, child: StreamBuilder<dynamic>(stream: _stream, builder: (context,snapshot) {
      if (snapshot.hasError) return Text('Query failed: ${snapshot.error}', style: TextStyle(color:Theme.of(context).colorScheme.error));
      if (snapshot.connectionState == ConnectionState.waiting && !snapshot.hasData) return widget.loading;
      final data = snapshot.data;
      if (data == null || (data is List && data.isEmpty)) {
        if (widget.hideIfEmpty) return const SizedBox.shrink();
        if (widget.empty != null) return widget.empty!;
      }
      return widget.builder(context,data);
    }));
}

final Map<String, dynamic> ffBackendConfigurations = (jsonDecode('{"425":{"kind":"Api","source":"get User Vocals","single":false,"limit":0,"single_time":false,"filters":[],"orders":[],"filter_any":false,"ignore_empty":false,"filter_null":false,"hide_if_empty":false,"infinite_scroll":false,"page_size":25,"listen_for_changes":false,"arguments":{},"reference":{"ty":"String","value":"","variable":null},"search":{"ty":"String","value":"","variable":null},"cache":{"enabled":false,"scope":"Page Level","name":"","unique_key":{"ty":"String","value":"","variable":null},"override_cache":{"ty":"Boolean","value":"false","variable":null}},"loading":{"kind":"Default","image_type":"Network","image":"","component":0,"width":100.0,"padding":0.0,"center":true,"view_in_builder":false},"show_empty":false,"empty":{"kind":"Default","image_type":"Network","image":"","component":0,"width":100.0,"padding":0.0,"center":true,"view_in_builder":false}}}') as Map).cast<String, dynamic>();

const double ffRadiansPerDegree = 0.017453292519943295;

// ffRadiansPerDegree is emitted by inspector_export from the recovered constant.
final Map<String, Set<void Function(String)>> _ffAnimationHandlers = {};
void ffRunWidgetAnimation(String id, String action) {
  for (final handler in _ffAnimationHandlers[id]?.toList() ?? <void Function(String)>[]) { handler(action); }
}
class FFAnimatedWidget extends StatefulWidget {
  const FFAnimatedWidget({super.key, required this.id, required this.effects, required this.options, required this.child});
  final String id;
  final List<Map<String,dynamic>> effects;
  final List options;
  final Widget child;
  @override State<FFAnimatedWidget> createState() => _FFAnimatedWidgetState();
}
class _FFAnimatedWidgetState extends State<FFAnimatedWidget> with TickerProviderStateMixin {
  late final List<AnimationController> _controllers = [AnimationController(vsync:this), AnimationController(vsync:this)];
  late final void Function(String) _handler = _action;
  // FlutterFlow's animateOnActionTrigger: without Apply Initial State, the plain widget until the first trigger.
  bool _triggered = false;
  @override void initState() { super.initState(); (_ffAnimationHandlers[widget.id] ??= {}).add(_handler); }
  @override void didUpdateWidget(FFAnimatedWidget old) {
    super.didUpdateWidget(old);
    if (old.id != widget.id) { _ffAnimationHandlers[old.id]?.remove(_handler); (_ffAnimationHandlers[widget.id] ??= {}).add(_handler); }
  }
  @override void dispose() { _ffAnimationHandlers[widget.id]?.remove(_handler); for (final c in _controllers) { c.dispose(); } super.dispose(); }
  void _action(String action) {
    final c = _controllers[1];
    if (action == 'Reset') { c.reset(); return; }
    if (!_triggered) setState(() => _triggered = true);
    c.forward(from:0);
    final options = widget.options[1] as Map;
    if (options['looping'] == true) c.repeat(reverse:options['reverse'] == true);
  }
  Curve _curve(String curve) => switch(curve) { 'Linear' => Curves.linear, 'Ease In' => Curves.easeIn, 'Ease Out' => Curves.easeOut,
    'Bounce' => Curves.bounceOut, 'Elastic' => Curves.elasticOut, 'Ease In Out Quint' => Curves.easeInOutQuint, _ => Curves.easeInOut };
  Effect _effect(Map<String,dynamic> e) {
    double v(String key, double fallback) => (e[key] as num?)?.toDouble() ?? fallback;
    final duration = Duration(milliseconds:v('duration',600).round().clamp(1,600000));
    final delay = Duration(milliseconds:v('delay',0).round().clamp(0,600000));
    final curve = _curve(e['curve'] as String);
    final begin = Offset(v('beginX',0),v('beginY',0)); final end = Offset(v('endX',0),v('endY',0));
    switch(e['effect']) {
      case 'Fade': return FadeEffect(duration:duration,delay:delay,curve:curve,begin:v('begin',0),end:v('end',1));
      case 'Move': return MoveEffect(duration:duration,delay:delay,curve:curve,begin:begin,end:end);
      case 'Scale': return ScaleEffect(duration:duration,delay:delay,curve:curve,begin:begin,end:end);
      case 'Rotate': return RotateEffect(duration:duration,delay:delay,curve:curve,begin:v('begin',0),end:v('end',1));
      case 'Shake': return ShakeEffect(duration:duration,delay:delay,curve:curve,hz:v('hz',10),offset:Offset(v('offsetX',0),v('offsetY',0)),rotation:v('rotation',5) * ffRadiansPerDegree);
      case 'Blur': return BlurEffect(duration:duration,delay:delay,curve:curve,begin:begin,end:end);
      case 'Saturate': return SaturateEffect(duration:duration,delay:delay,curve:curve,begin:v('begin',0)/100,end:v('end',100)/100);
      case 'Shimmer': return ShimmerEffect(duration:duration,delay:delay,curve:curve,color:e['color'] as Color?,angle:v('angle',30) * ffRadiansPerDegree);
      case 'Tint':
        final percent = e['originalUnits'] == true;
        return TintEffect(duration:duration,delay:delay,curve:curve,color:e['color'] as Color? ?? (percent ? Colors.black : Colors.white),
          begin:v('begin',0)/(percent ? 100 : 1),end:v('end',percent ? 100 : 1)/(percent ? 100 : 1));
      case 'Flip':
        if (e['originalUnits'] == true) {
          // Original FFFlipEffect: one flip is 180 degrees, not a full turn.
          return FlipEffect(duration:duration,delay:delay,curve:curve,begin:v('begin',1),end:v('end',2));
        }
        return CustomEffect(duration:duration,delay:delay,curve:curve,begin:0,end:1,builder:(context,t,child) => Transform(
          alignment:Alignment.center,transform:Matrix4.identity()..setEntry(3,2,0.001)
            ..rotateX((begin.dx+(end.dx-begin.dx)*t)*ffRadiansPerDegree)
            ..rotateY((begin.dy+(end.dy-begin.dy)*t)*ffRadiansPerDegree),child:child));
      // FlutterFlow's two-axis tilt/flip is represented with the same perspective
      // transform rather than reducing it to a single-axis package effect.
      default: return CustomEffect(duration:duration,delay:delay,curve:curve,begin:0,end:1,builder:(context,t,child) => Transform(
        alignment:Alignment.center, transform:Matrix4.identity()..setEntry(3,2,0.001)
          ..rotateX((begin.dx + (end.dx-begin.dx)*t) * ffRadiansPerDegree)
          ..rotateY((begin.dy + (end.dy-begin.dy)*t) * ffRadiansPerDegree),child:child));
    }
  }
  @override Widget build(BuildContext context) {
    Widget child = widget.child;
    for (var trigger=0; trigger<2; trigger++) {
      final effects = widget.effects.where((e) => e['trigger'] == trigger).toList();
      if (effects.isEmpty) continue;
      final options = widget.options[trigger] as Map; final c = _controllers[trigger];
      if (trigger == 1 && options['apply_initial'] == false && !_triggered) continue;
      child = Animate(controller:c, autoPlay:trigger == 0, effects:effects.map(_effect).toList(), child:child,
        onPlay:(c) { if (options['looping'] == true) c.repeat(reverse:options['reverse'] == true); },
        onComplete:(c) { if (options['reverse'] == true && options['looping'] != true) c.reverse(); });
      if (options['hide_before'] == true) {
        final animated = child;
        final delay = effects.map((e) => (e['delay'] as num?)?.toDouble() ?? 0.0).reduce((a,b)=>a<b?a:b);
        final isAction = trigger == 1;
        child = AnimatedBuilder(animation:c,builder:(context,_) => Opacity(opacity:(isAction && c.isDismissed) || c.value * (c.duration?.inMilliseconds ?? 1) < delay ? 0 : 1,child:animated));
      }
    }
    return child;
  }
}

Stream<dynamic> ffBackendStream(String id, Map<String, dynamic> values, int pageLimit) {
  switch (id) {
    case '425':
      return Stream.fromFuture(GetUserVocalsCall.call(bearerAuth: values['arg.BearerAuth']).then((response) { if (!response.succeeded) throw StateError('API returned HTTP ${response.statusCode}'); return response.jsonBody; }));
    default: return Stream.error(StateError('Unknown backend query: $id'));
  }
}
