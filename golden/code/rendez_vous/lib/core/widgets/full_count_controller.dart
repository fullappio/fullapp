import 'package:flutter/material.dart';

class FullCountController extends StatefulWidget {
  const FullCountController({super.key, required this.count, required this.updateCount, this.stepSize = 1, this.minimum, this.maximum, this.decrementIcon = Icons.remove_rounded, this.incrementIcon = Icons.add_rounded, this.iconSize = 24, this.incrementIconSize, this.decrementColor, this.incrementColor, this.disabledColor, this.textStyle, this.textAlign, this.overflow, this.contentPadding = const EdgeInsets.symmetric(horizontal: 12.0)});
  final int count;
  final void Function(int) updateCount;
  final int stepSize;
  final int? minimum;
  final int? maximum;
  final IconData decrementIcon;
  final IconData incrementIcon;
  final double iconSize;
  final double? incrementIconSize;
  final Color? decrementColor;
  final Color? incrementColor;
  final Color? disabledColor;
  final TextStyle? textStyle;
  final TextAlign? textAlign;
  final TextOverflow? overflow;
  final EdgeInsetsGeometry contentPadding;

  @override
  State<FullCountController> createState() => _FullCountControllerState();
}

class _FullCountControllerState extends State<FullCountController> {
  late int count = widget.count;

  bool get canDecrement => widget.minimum == null || count - widget.stepSize >= widget.minimum!;
  bool get canIncrement => widget.maximum == null || count + widget.stepSize <= widget.maximum!;

  void _set(int v) {
    setState(() => count = v);
    widget.updateCount(v);
  }

  // The icons as they are, the count in its padding, spread evenly across the box.
  @override
  Widget build(BuildContext context) => Row(mainAxisAlignment: MainAxisAlignment.spaceEvenly, children: [
        InkWell(onTap: canDecrement ? () => _set(count - widget.stepSize) : null, child: Icon(widget.decrementIcon, size: widget.iconSize, color: canDecrement ? widget.decrementColor : widget.disabledColor)),
        Padding(padding: widget.contentPadding, child: Text('$count', style: widget.textStyle, textAlign: widget.textAlign, overflow: widget.overflow)),
        InkWell(onTap: canIncrement ? () => _set(count + widget.stepSize) : null, child: Icon(widget.incrementIcon, size: widget.incrementIconSize ?? widget.iconSize, color: canIncrement ? widget.incrementColor : widget.disabledColor)),
      ]);
}
