import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import 'package:flutter/material.dart';

class HeaderOnBoarding extends StatefulWidget {
  const HeaderOnBoarding({super.key});


  @override
  State<HeaderOnBoarding> createState() => _HeaderOnBoardingState();
}

class _HeaderOnBoardingState extends State<HeaderOnBoarding> {
  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() { super.initState(); variableServices.addListener(_variableChanged); for (final node in _focus.values) { node.addListener(_variableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: 40.0,
      decoration: BoxDecoration(
        color: Colors.transparent,
      ),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.center,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.end,
                    children: <Widget>[
                      Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                        Container(
                          width: MediaQuery.sizeOf(context).width * 0.90,
                          height: 30.0,
                          decoration: BoxDecoration(
                            color: Colors.transparent,
                          ),
                          alignment: AlignmentDirectional(-1.0, -1.0),
                          child:
                            LinearPercentIndicator(percent: 0.10, lineHeight: 7.0, animation: true, animateFromLastPercent: true, progressColor: AppTheme.of(context).tertiary, backgroundColor: Color(0xFF747474), barRadius: Radius.circular(3.5), padding: EdgeInsets.zero),
                        ),
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ],
        ),
    );
  }
}
