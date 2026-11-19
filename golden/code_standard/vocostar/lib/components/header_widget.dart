import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class HeaderWidget extends StatefulWidget {
  const HeaderWidget({super.key, required this.clean, required this.menuVIew});

  final bool? clean;
  final bool? menuVIew;

  @override
  State<HeaderWidget> createState() => _HeaderWidgetState();
}

class _HeaderWidgetState extends State<HeaderWidget> {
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
    Align(alignment: AlignmentDirectional(0.0, 0.0), child:
      Container(
        width: MediaQuery.sizeOf(context).width * 1.00,
        height: 60.0,
        decoration: BoxDecoration(
          color: AppTheme.of(context).alternate,
        ),
        alignment: AlignmentDirectional(-1.0, -1.0),
        child:
          Align(alignment: AlignmentDirectional(-1.0, -1.0), child:
            Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Container(
                    width: 45.0,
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
                          [
                            Container(
                              width: 35.0,
                              decoration: BoxDecoration(
                                color: Colors.transparent,
                              ),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
                                Icon(Icons.notes, color: Color(0xFFFFFFFF), size: 35.0),
                            ),
                            Container(
                              width: 35.0,
                              decoration: BoxDecoration(
                                color: Colors.transparent,
                              ),
                              alignment: AlignmentDirectional(-1.0, -1.0),
                              child:
                                InkWell(
                                  onTap: () async {
                                    context.safePop();
                                  },
                                  child:
                                  Icon(Icons.chevron_left_rounded, color: AppTheme.of(context).secondary, size: 35.0),
                                ),
                            ),
                          ][0],
                        ],
                      ),
                  ),
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.asset('assets/images/logo_vocostar_f3c93ff6012d42d2_f8bc764f50c53894.png',
                        width: 175.0,
                        fit: BoxFit.contain,
                      )),
                    ],
                  ),
                  Container(
                    width: 45.0,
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
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 5.0, 0.0, 0.0), child:
                            Icon(const IconData(0xe801, fontFamily: 'MyFlutterApp'), color: AppTheme.of(context).tertiary, size: 35.0),
                          ),
                        ],
                      ),
                  ),
                ],
              ),
            ),
          ),
      ),
    );
  }
}
