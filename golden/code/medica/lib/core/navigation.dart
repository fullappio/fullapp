
class TransitionInfo {
  const TransitionInfo({required this.hasTransition, this.transitionType = PageTransitionType.fade, this.duration = const Duration(milliseconds: 300)});
  final bool hasTransition;
  final PageTransitionType transitionType;
  final Duration duration;
}

enum PageTransitionType { fade, rightToLeft, leftToRight, topToBottom, bottomToTop, scale }
