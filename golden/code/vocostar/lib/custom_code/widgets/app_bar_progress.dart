// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/widgets/index.dart'; // Imports other custom widgets
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom widget code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

import '/custom_code/widgets/index.dart';
import '/custom_code/actions/index.dart';

class AppBarProgress extends StatefulWidget {
  const AppBarProgress({
    super.key,
    this.width,
    this.height,
    required this.progressColor,
    required this.backgroundColor,
    required this.value,
  });

  final double? width;
  final double? height;
  final Color progressColor;
  final Color backgroundColor;
  final double value;

  @override
  State<AppBarProgress> createState() => _AppBarProgressState();
}

class _AppBarProgressState extends State<AppBarProgress>
    with SingleTickerProviderStateMixin {
  late final AnimationController _ctrl;

  @override
  void initState() {
    super.initState();
    _ctrl = AnimationController(
      vsync: this,
      value: widget.value.clamp(0.0, 1.0),
      // Pas de duration globale — on la passe à chaque animateTo()
    );
  }

  @override
  void didUpdateWidget(AppBarProgress old) {
    super.didUpdateWidget(old);
    final target = widget.value.clamp(0.0, 1.0);
    if ((target - _ctrl.value).abs() < 0.001) return;

    if (target < _ctrl.value) {
      // Recul (changement de média) → saut instantané sans animation
      _ctrl.value = target;
    } else {
      // Avance → 550ms linéaire pour couvrir l'intervalle de 500ms exactement
      _ctrl.animateTo(
        target,
        duration: const Duration(milliseconds: 550),
        curve: Curves.linear,
      );
    }
  }

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final h = widget.height ?? 4.0;

    return AnimatedBuilder(
      animation: _ctrl,
      builder: (context, _) {
        return Container(
          width: widget.width,
          height: h,
          decoration: BoxDecoration(
            color: widget.backgroundColor,
            borderRadius: BorderRadius.circular(h / 2),
          ),
          clipBehavior: Clip.antiAlias,
          child: Align(
            alignment: Alignment.centerLeft,
            child: FractionallySizedBox(
              widthFactor: _ctrl.value,
              heightFactor: 1.0,
              child: ColoredBox(color: widget.progressColor),
            ),
          ),
        );
      },
    );
  }
}