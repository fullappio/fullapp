import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import 'package:flutter/material.dart';

class CardCloneList extends StatefulWidget {
  const CardCloneList({super.key, required this.vocalType, required this.name, required this.job, required this.vocalID, required this.image, required this.progress, required this.createdAt, required this.audio, required this.unaudio});

  final String? vocalType;
  final String? name;
  final bool? job;
  final String? vocalID;
  final String? image;
  final double? progress;
  final DateTime? createdAt;
  final String? audio;
  final String? unaudio;

  @override
  State<CardCloneList> createState() => _CardCloneListState();
}

class _CardCloneListState extends State<CardCloneList> {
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
      width: double.infinity,
      height: 90.0,
      decoration: BoxDecoration(
        color: AppTheme.of(context).primaryBackground,
        borderRadius: BorderRadius.circular(10.0),
      ),
      alignment: AlignmentDirectional(-1.0, -1.0),
      child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Container(
              width: 90.0,
              height: 90.0,
              decoration: BoxDecoration(
                color: Colors.transparent,
                borderRadius: BorderRadius.circular(10.0),
              ),
              alignment: AlignmentDirectional(0.0, 0.0),
              child:
                Stack(
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  children: <Widget>[
                    Container(
                      width: 90.0,
                      height: 90.0,
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).secondaryBackground,
                        borderRadius: BorderRadius.circular(10.0),
                      ),
                      alignment: AlignmentDirectional(-1.0, -1.0),
                      child:
                        Padding(padding: EdgeInsets.all(2.0), child:
                          ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image(image: ((widget.image ?? '')).startsWith('http') ? NetworkImage((widget.image ?? '')) : AssetImage((widget.image ?? '')) as ImageProvider,
                            width: 90.0,
                            height: 90.0,
                            fit: BoxFit.cover,
                          )),
                        ),
                    ),
                    if ((widget.job ?? false))
                    Lottie.asset('assets/files/voiceanim_16ddc3493e6dd8f6_4875c2739d2f9a5d.json', width: 90.0, height: 90.0, fit: BoxFit.contain, animate: true),
                  ],
                ),
            ),
            Expanded(flex: 1, child:
              [
                Padding(padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Expanded(flex: 1, child:
                        Container(
                          decoration: BoxDecoration(
                            color: AppTheme.of(context).secondaryBackground,
                            borderRadius: BorderRadius.circular(10.0),
                            border: Border.fromBorderSide(BorderSide(color: AppTheme.of(context).accent1, width: 1.0)),
                          ),
                          alignment: AlignmentDirectional(-1.0, -1.0),
                          child:
                            Row(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.spaceBetween,
                              crossAxisAlignment: CrossAxisAlignment.center,
                              children: <Widget>[
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 0.0, 0.0), child:
                                  Column(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.center,
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: <Widget>[
                                      Flexible(flex: 1, child:
                                        Text((widget.name ?? ''),
                                          style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).primaryText, fontSize: 15.0, fontWeight: FontWeight.w600),
                                        ),
                                      ),
                                      Flexible(flex: 1, child:
                                        Text(AppLocalizations.of(context).getText('txt_e5b2b88af6123e52', fallback: '[createdAt]', variables: {}),
                                          style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText, fontSize: 13.0),
                                        ),
                                      ),
                                    ],
                                  ),
                                ),
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 5.0, 5.0), child:
                                  Icon(Icons.more_vert_outlined, color: AppTheme.of(context).primaryText, size: 24.0),
                                ),
                              ],
                            ),
                        ),
                      ),
                    ],
                  ),
                ),
                Container(
                  decoration: BoxDecoration(
                    color: AppTheme.of(context).secondaryBackground,
                    borderRadius: BorderRadius.circular(10.0),
                  ),
                  padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0),
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  child:
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                      Column(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Text(AppLocalizations.of(context).getText('txt_635294187a8510e6', fallback: 'PROCESSING', variables: {}),
                            style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary, fontSize: 16.0, fontWeight: FontWeight.w600),
                          ),
                          LinearPercentIndicator(percent: ((widget.progress ?? 0.0)).toDouble(), lineHeight: 20.0, animation: true, animateFromLastPercent: true, progressColor: AppTheme.of(context).tertiary, backgroundColor: AppTheme.of(context).primaryBackground, barRadius: Radius.circular(10.0), padding: EdgeInsets.zero),
                        ],
                      ),
                    ),
                ),
              ][0],
            ),
          ],
        ),
    );
  }
}
