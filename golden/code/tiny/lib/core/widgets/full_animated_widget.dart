import 'package:flutter/material.dart';
import 'package:flutter_animate/flutter_animate.dart';

const double radiansPerDegree = 0.017453292519943295;

// radiansPerDegree is emitted by inspector_export from the recovered constant.
final Map<String, Set<void Function(String)>> _animationHandlers = {};
void runWidgetAnimation(String id, String action) {
  for (final handler in _animationHandlers[id]?.toList() ?? <void Function(String)>[]) { handler(action); }
}
class FullAnimatedWidget extends StatefulWidget {
  const FullAnimatedWidget({super.key, required this.id, required this.effects, required this.options, required this.child});
  final String id;
  final List<Map<String,dynamic>> effects;
  final List options;
  final Widget child;
  @override State<FullAnimatedWidget> createState() => _FullAnimatedWidgetState();
}
class _FullAnimatedWidgetState extends State<FullAnimatedWidget> with TickerProviderStateMixin {
  late final List<AnimationController> _controllers = [AnimationController(vsync:this), AnimationController(vsync:this)];
  late final void Function(String) _handler = _action;
  // animateOnActionTrigger: without Apply Initial State, the plain widget until the first trigger.
  bool _triggered = false;
  @override void initState() { super.initState(); (_animationHandlers[widget.id] ??= {}).add(_handler); }
  @override void didUpdateWidget(FullAnimatedWidget old) {
    super.didUpdateWidget(old);
    if (old.id != widget.id) { _animationHandlers[old.id]?.remove(_handler); (_animationHandlers[widget.id] ??= {}).add(_handler); }
  }
  @override void dispose() { _animationHandlers[widget.id]?.remove(_handler); for (final c in _controllers) { c.dispose(); } super.dispose(); }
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
      case 'Shake': return ShakeEffect(duration:duration,delay:delay,curve:curve,hz:v('hz',10),offset:Offset(v('offsetX',0),v('offsetY',0)),rotation:v('rotation',5) * radiansPerDegree);
      case 'Blur': return BlurEffect(duration:duration,delay:delay,curve:curve,begin:begin,end:end);
      case 'Saturate': return SaturateEffect(duration:duration,delay:delay,curve:curve,begin:v('begin',0)/100,end:v('end',100)/100);
      case 'Shimmer': return ShimmerEffect(duration:duration,delay:delay,curve:curve,color:e['color'] as Color?,angle:v('angle',30) * radiansPerDegree);
      case 'Tint':
        final percent = e['originalUnits'] == true;
        return TintEffect(duration:duration,delay:delay,curve:curve,color:e['color'] as Color? ?? (percent ? Colors.black : Colors.white),
          begin:v('begin',0)/(percent ? 100 : 1),end:v('end',percent ? 100 : 1)/(percent ? 100 : 1));
      case 'Flip':
        if (e['originalUnits'] == true) {
          // Original FullFlipEffect: one flip is 180 degrees, not a full turn.
          return FlipEffect(duration:duration,delay:delay,curve:curve,begin:v('begin',1),end:v('end',2));
        }
        return CustomEffect(duration:duration,delay:delay,curve:curve,begin:0,end:1,builder:(context,t,child) => Transform(
          alignment:Alignment.center,transform:Matrix4.identity()..setEntry(3,2,0.001)
            ..rotateX((begin.dx+(end.dx-begin.dx)*t)*radiansPerDegree)
            ..rotateY((begin.dy+(end.dy-begin.dy)*t)*radiansPerDegree),child:child));
      // A two-axis tilt/flip is represented with the same perspective
      // transform rather than reducing it to a single-axis package effect.
      default: return CustomEffect(duration:duration,delay:delay,curve:curve,begin:0,end:1,builder:(context,t,child) => Transform(
        alignment:Alignment.center, transform:Matrix4.identity()..setEntry(3,2,0.001)
          ..rotateX((begin.dx + (end.dx-begin.dx)*t) * radiansPerDegree)
          ..rotateY((begin.dy + (end.dy-begin.dy)*t) * radiansPerDegree),child:child));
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
