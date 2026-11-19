import 'package:flutter/material.dart';

class FullCalendar extends StatefulWidget {
  const FullCalendar({super.key, this.color, this.iconColor, this.rangeSelection = false, this.weekView = false, this.startOnMonday = false, this.rowHeight = 40, this.showHeader = true, this.monthsShown = 1, this.cellRadius = 8, this.showOutsideDays = true, this.fixedWeeks = false, this.showNavigation = true, this.showWeekNumbers = false, this.bookedDates = const [], this.initialDate, this.titleStyle, this.dayOfWeekStyle, this.dateStyle, this.selectedDateStyle, this.todayDateStyle, this.bookedDateStyle, this.inactiveDateStyle, this.onChange, this.classic = false});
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
  State<FullCalendar> createState() => _FullCalendarState();
}

class _FullCalendarState extends State<FullCalendar> {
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

  /// ISO 8601 week number, on UTC days (a local date's daylight saving hour would cut a day off `inDays`).
  int _week(DateTime d) {
    final day = DateTime.utc(d.year, d.month, d.day);
    final thursday = day.add(Duration(days: 4 - day.weekday));
    final firstThursday = DateTime.utc(thursday.year, 1, 4);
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
