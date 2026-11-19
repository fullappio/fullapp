import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';

class HeaderMedia extends StatefulWidget {
  const HeaderMedia({super.key, required this.vocalImage, required this.vocalAuUn, required this.menu, required this.vocalName, required this.vocalType, required this.vocalAuVi, required this.headerType, required this.vocalAuTx, required this.vocalID, required this.vocalAuAu});

  final String? vocalImage;
  final String? vocalAuUn;
  final String? menu;
  final String? vocalName;
  final String? vocalType;
  final String? vocalAuVi;
  final String? headerType;
  final String? vocalAuTx;
  final String? vocalID;
  final String? vocalAuAu;

  @override
  State<HeaderMedia> createState() => _HeaderMediaState();
}

class _HeaderMediaState extends State<HeaderMedia> {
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
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: 60.0,
          decoration: BoxDecoration(
            color: AppTheme.of(context).alternate,
          ),
          alignment: AlignmentDirectional(-1.0, -1.0),
          child:
            Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Container(
                        width: 50.0,
                        decoration: BoxDecoration(
                          color: Colors.transparent,
                        ),
                        alignment: AlignmentDirectional(-1.0, -1.0),
                        child:
                          [
                            FullIconButton(
                              borderRadius: 8.0,
                              buttonSize: 50.0,
                              fillColor: Colors.transparent,
                              icon: Icon(Icons.person_remove_alt_1, color: Color(0xFFFFFFFF), size: 30.0),
                              onPressed: () async {
                              },
                            ),
                            FullIconButton(
                              borderRadius: 8.0,
                              buttonSize: 50.0,
                              fillColor: Colors.transparent,
                              icon: Icon(Icons.person_add_alt_1, color: Color(0xFFFFFFFF), size: 30.0),
                              onPressed: () async {
                              },
                            ),
                          ][0],
                      ),
                    ],
                  ),
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Text((widget.vocalName ?? 'name'),
                        textAlign: TextAlign.center,
                        style: AppTheme.of(context).headlineSmall.override(color: Color(0xFFFFFFFF), fontSize: 18.0),
                      ),
                    ],
                  ),
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.end,
                    children: <Widget>[
                      Container(
                        width: 50.0,
                        decoration: BoxDecoration(
                          color: Colors.transparent,
                        ),
                        alignment: AlignmentDirectional(1.0, 0.0),
                        child:
                          Icon(FontAwesomeIcons.solidWindowClose.data, color: Color(0xFFFFFFFF), size: 24.0),
                      ),
                    ],
                  ),
                ],
              ),
            ),
        ),
        Container(
          width: MediaQuery.sizeOf(context).width * 0.80,
          height: 45.0,
          decoration: BoxDecoration(
            color: AppTheme.of(context).secondaryBackground,
            borderRadius: BorderRadius.circular(10.0),
          ),
          padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0),
          alignment: AlignmentDirectional(-1.0, -1.0),
          child:
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.spaceEvenly,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                FullButton(
                  onPressed: () async {
                  },
                  text: AppLocalizations.of(context).getText('txt_85186a61e0d55bac', fallback: 'Video', variables: {}),
                  options: FullButtonOptions(
                    iconPadding: EdgeInsets.all(0.0),
                    width: 90.0,
                    height: 35.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    color: (((widget.menu ?? 'video') == 'video') ? AppTheme.of(context).primary : AppTheme.of(context).secondaryBackground),
                    textStyle: AppTheme.of(context).titleSmall.override(color: (((widget.menu ?? 'video') == 'audio') ? AppTheme.of(context).alternate : AppTheme.of(context).secondaryText), fontSize: 14.0),
                    elevation: 0.0,
                    borderRadius: BorderRadius.circular(10.0),
                  ),
                ),
                FullButton(
                  onPressed: () async {
                  },
                  text: AppLocalizations.of(context).getText('txt_08e6bd98452e6bb9', fallback: 'Audio', variables: {}),
                  options: FullButtonOptions(
                    iconPadding: EdgeInsets.all(0.0),
                    width: 90.0,
                    height: 35.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    color: (((widget.menu ?? 'video') == 'audio') ? AppTheme.of(context).primary : AppTheme.of(context).secondaryBackground),
                    textStyle: AppTheme.of(context).titleSmall.override(color: (((widget.menu ?? 'video') == 'audio') ? AppTheme.of(context).alternate : AppTheme.of(context).secondaryText), fontSize: 14.0),
                    elevation: 0.0,
                    borderRadius: BorderRadius.circular(10.0),
                  ),
                ),
                FullButton(
                  onPressed: () async {
                  },
                  text: AppLocalizations.of(context).getText('txt_2492f5fb1b05b45e', fallback: 'Text', variables: {}),
                  options: FullButtonOptions(
                    iconPadding: EdgeInsets.all(0.0),
                    width: 90.0,
                    height: 35.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    color: (((widget.menu ?? 'video') == 'text') ? AppTheme.of(context).primary : AppTheme.of(context).secondaryBackground),
                    textStyle: AppTheme.of(context).titleSmall.override(color: (((widget.menu ?? 'video') == 'text') ? AppTheme.of(context).alternate : AppTheme.of(context).secondaryText), fontSize: 14.0),
                    elevation: 0.0,
                    borderRadius: BorderRadius.circular(10.0),
                  ),
                ),
              ],
            ),
        ),
        Align(alignment: AlignmentDirectional(0.0, 0.0), child:
          Container(
            width: MediaQuery.sizeOf(context).width * 1.00,
            height: 120.0,
            decoration: BoxDecoration(
              color: Colors.transparent,
            ),
            alignment: AlignmentDirectional(-1.0, -1.0),
            child:
              Stack(
                alignment: AlignmentDirectional(0.0, 1.0),
                children: <Widget>[
                  Align(alignment: AlignmentDirectional(0.0, 0.0), child:
                    Container(
                      decoration: BoxDecoration(
                        color: AppTheme.of(context).primary,
                        borderRadius: BorderRadius.circular(100.0),
                      ),
                      alignment: AlignmentDirectional(-1.0, -1.0),
                      child:
                        Padding(padding: EdgeInsets.all(4.0), child:
                          ClipRRect(borderRadius: BorderRadius.circular(96.0), child: Image(image: ((widget.vocalImage ?? 'https://')).startsWith('http') ? NetworkImage((widget.vocalImage ?? 'https://')) : AssetImage((widget.vocalImage ?? 'https://')) as ImageProvider,
                            width: 100.0,
                            height: 100.0,
                            fit: BoxFit.cover,
                          )),
                        ),
                    ),
                  ),
                  FullButton(
                    onPressed: () async {
                    },
                    text: '',
                    icon: Icon(Icons.play_arrow, size: 40.0),
                    options: FullButtonOptions(
                      iconColor: AppTheme.of(context).alternate,
                      iconPadding: EdgeInsets.all(0.0),
                      width: 100.0,
                      height: 40.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      color: AppTheme.of(context).primary,
                      textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).alternate, fontSize: 16.0),
                      elevation: 0.0,
                      borderRadius: BorderRadius.circular(10.0),
                    ),
                  ),
                ],
              ),
          ),
        ),
      ],
    );
  }
}
