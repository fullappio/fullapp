import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';

class CardMediaList extends StatefulWidget {
  const CardMediaList({super.key, required this.name, required this.mediaType, required this.job, required this.vocalID, required this.output, required this.image, required this.vocalType, required this.progress, required this.createdAt, required this.mediaID});

  final String? name;
  final String? mediaType;
  final bool? job;
  final String? vocalID;
  final dynamic output;
  final String? image;
  final String? vocalType;
  final double? progress;
  final DateTime? createdAt;
  final String? mediaID;

  @override
  State<CardMediaList> createState() => _CardMediaListState();
}

class _CardMediaListState extends State<CardMediaList> {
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
                    Padding(padding: EdgeInsets.all(2.0), child:
                      ClipRRect(borderRadius: BorderRadius.circular(10.0), child: Image(image: ((widget.image ?? '')).startsWith('http') ? NetworkImage((widget.image ?? '')) : AssetImage((widget.image ?? '')) as ImageProvider,
                        width: 90.0,
                        height: 90.0,
                        fit: BoxFit.cover,
                      )),
                    ),
                    Lottie.asset('assets/files/voiceanim_16ddc3493e6dd8f6_4875c2739d2f9a5d.json', width: 90.0, height: 90.0, fit: BoxFit.contain, animate: true),
                  ],
                ),
            ),
            Expanded(flex: 1, child:
              Container(
                decoration: BoxDecoration(
                  color: AppTheme.of(context).secondaryBackground,
                  borderRadius: BorderRadius.circular(10.0),
                  border: Border.fromBorderSide(BorderSide(color: AppTheme.of(context).accent1, width: 2.0)),
                ),
                padding: EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0),
                alignment: AlignmentDirectional(-1.0, -1.0),
                child:
                  [
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Padding(padding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.center,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Text((widget.name ?? ''),
                                    style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
                                  ),
                                ],
                              ),
                              Row(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  [
                                    Container(
                                      width: 20.0,
                                      height: 25.0,
                                      decoration: BoxDecoration(
                                        color: Colors.transparent,
                                      ),
                                      alignment: AlignmentDirectional(-1.0, 0.0),
                                      child:
                                        Icon(FontAwesomeIcons.camera.data, color: AppTheme.of(context).primaryText, size: 16.0),
                                    ),
                                    Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                                      Container(
                                        width: 20.0,
                                        height: 25.0,
                                        decoration: BoxDecoration(
                                          color: Colors.transparent,
                                        ),
                                        alignment: AlignmentDirectional(-1.0, 0.0),
                                        child:
                                          Icon(FontAwesomeIcons.microphone.data, color: AppTheme.of(context).primaryText, size: 16.0),
                                      ),
                                    ),
                                    Container(
                                      width: 20.0,
                                      height: 25.0,
                                      decoration: BoxDecoration(
                                        color: Colors.transparent,
                                      ),
                                      alignment: AlignmentDirectional(-1.0, 0.0),
                                      child:
                                        Icon(Icons.text_snippet_rounded, color: AppTheme.of(context).primaryText, size: 16.0),
                                    ),
                                  ][0],
                                  Text(AppLocalizations.of(context).getText('txt_e5b2b88af6123e52', fallback: '[createdAt]', variables: {}),
                                    style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).primaryText, fontSize: 12.0),
                                  ),
                                ],
                              ),
                            ],
                          ),
                        ),
                        Expanded(flex: 1, child:
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.center,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 10.0, 0.0), child:
                                Row(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.end,
                                  crossAxisAlignment: CrossAxisAlignment.center,
                                  children: <Widget>[
                                    Container(
                                      width: 25.0,
                                      height: 25.0,
                                      decoration: BoxDecoration(
                                        color: AppTheme.of(context).primaryText,
                                        borderRadius: BorderRadius.circular(24.0),
                                      ),
                                      alignment: AlignmentDirectional(-1.0, -1.0),
                                      child:
                                        Icon(Icons.play_arrow, color: AppTheme.of(context).secondaryBackground, size: 18.0),
                                    ),
                                  ],
                                ),
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
                      Column(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Text(AppLocalizations.of(context).getText('txt_635294187a8510e6', fallback: 'PROCESSING', variables: {}),
                            style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary, fontSize: 18.0, fontWeight: FontWeight.w600),
                          ),
                          Stack(
                            alignment: AlignmentDirectional(-1.0, -1.0),
                            children: <Widget>[
                              LinearPercentIndicator(percent: ((widget.progress ?? 0.0)).toDouble(), lineHeight: 20.0, animation: true, animateFromLastPercent: true, progressColor: AppTheme.of(context).primary, backgroundColor: Color(0x00000000), barRadius: Radius.circular(10.0), padding: EdgeInsets.zero),
                            ],
                          ),
                        ],
                      ),
                    ),
                  ][0],
              ),
            ),
          ],
        ),
    );
  }
}
