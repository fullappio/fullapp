import '/core/app_theme.dart';
import '/core/util.dart';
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
                            Material(
                              color: Colors.transparent,
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                              clipBehavior: Clip.antiAlias,
                              child: InkWell(
                                onTap: () async {
                                },
                                child: SizedBox(width: 50.0, height: 50.0, child: Center(child: Icon(Icons.person_remove_alt_1, color: Color(0xFFFFFFFF), size: 30.0))),
                              ),
                            ),
                            Material(
                              color: Colors.transparent,
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                              clipBehavior: Clip.antiAlias,
                              child: InkWell(
                                onTap: () async {
                                },
                                child: SizedBox(width: 50.0, height: 50.0, child: Center(child: Icon(Icons.person_add_alt_1, color: Color(0xFFFFFFFF), size: 30.0))),
                              ),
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
                SizedBox(width: 90.0, height: 35.0, child: ElevatedButton(
                  onPressed: () async {
                  },
                  style: ElevatedButton.styleFrom(
                    backgroundColor: (((widget.menu ?? 'video') == 'video') ? AppTheme.of(context).primary : AppTheme.of(context).secondaryBackground),
                    foregroundColor: (((widget.menu ?? 'video') == 'audio') ? AppTheme.of(context).alternate : AppTheme.of(context).secondaryText),
                    elevation: 0.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                  ),
                  child: Text(AppLocalizations.of(context).getText('txt_85186a61e0d55bac', fallback: 'Video', variables: {}), style: AppTheme.of(context).titleSmall.override(color: (((widget.menu ?? 'video') == 'audio') ? AppTheme.of(context).alternate : AppTheme.of(context).secondaryText), fontSize: 14.0)),
                )),
                SizedBox(width: 90.0, height: 35.0, child: ElevatedButton(
                  onPressed: () async {
                  },
                  style: ElevatedButton.styleFrom(
                    backgroundColor: (((widget.menu ?? 'video') == 'audio') ? AppTheme.of(context).primary : AppTheme.of(context).secondaryBackground),
                    foregroundColor: (((widget.menu ?? 'video') == 'audio') ? AppTheme.of(context).alternate : AppTheme.of(context).secondaryText),
                    elevation: 0.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                  ),
                  child: Text(AppLocalizations.of(context).getText('txt_08e6bd98452e6bb9', fallback: 'Audio', variables: {}), style: AppTheme.of(context).titleSmall.override(color: (((widget.menu ?? 'video') == 'audio') ? AppTheme.of(context).alternate : AppTheme.of(context).secondaryText), fontSize: 14.0)),
                )),
                SizedBox(width: 90.0, height: 35.0, child: ElevatedButton(
                  onPressed: () async {
                  },
                  style: ElevatedButton.styleFrom(
                    backgroundColor: (((widget.menu ?? 'video') == 'text') ? AppTheme.of(context).primary : AppTheme.of(context).secondaryBackground),
                    foregroundColor: (((widget.menu ?? 'video') == 'text') ? AppTheme.of(context).alternate : AppTheme.of(context).secondaryText),
                    elevation: 0.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                  ),
                  child: Text(AppLocalizations.of(context).getText('txt_2492f5fb1b05b45e', fallback: 'Text', variables: {}), style: AppTheme.of(context).titleSmall.override(color: (((widget.menu ?? 'video') == 'text') ? AppTheme.of(context).alternate : AppTheme.of(context).secondaryText), fontSize: 14.0)),
                )),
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
                  SizedBox(width: 100.0, height: 40.0, child: ElevatedButton.icon(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.of(context).primary,
                      foregroundColor: AppTheme.of(context).alternate,
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                    ),
                    icon: Icon(Icons.play_arrow, color: AppTheme.of(context).alternate, size: 40.0),
                    label: Text('', style: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).alternate, fontSize: 16.0)),
                  )),
                ],
              ),
          ),
        ),
      ],
    );
  }
}
