import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/header_media.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class UserRecordText extends StatefulWidget {
  const UserRecordText({super.key, this.vocalName, this.vocalAuVi, this.vocalImage, this.vocalType, this.vocalID, this.vocalAuAu, this.vocalAuTx, this.vocalAuUn});
  final String? vocalName;
  final String? vocalAuVi;
  final String? vocalImage;
  final String? vocalType;
  final String? vocalID;
  final String? vocalAuAu;
  final String? vocalAuTx;
  final String? vocalAuUn;


  static String routeName = 'UserRecordText';
  static String routePath = '/userRecordText';

  @override
  State<UserRecordText> createState() => _UserRecordTextState();
}

class _UserRecordTextState extends State<UserRecordText> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _values = {'469': ''};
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
  bool isPlayVocal = false;
  bool isSend = false;
  bool view = false;
  String text = '';
  int textCredits = 0;
  int textCount = 0;
  int textLength = 0;

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    context.watch<AppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: AppTheme.of(context).primaryBackground,
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderMedia(vocalImage: (widget.vocalImage ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), menu: AppLocalizations.of(context).getText('txt_fa04f4ef1995407e', fallback: 'text', variables: {}), vocalName: (widget.vocalName ?? ''), vocalType: (widget.vocalType ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), headerType: 'recorder', vocalAuTx: (widget.vocalAuTx ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? '')),
            Container(
              width: MediaQuery.sizeOf(context).width * 0.95,
              height: 120.0,
              decoration: BoxDecoration(
                color: AppTheme.of(context).primaryBackground,
                borderRadius: BorderRadius.circular(10.0),
              ),
              padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                  Container(width: 100.0, height: 100.0, child:
                    custom_widgets.TextArea(width: 100.0, height: 100.0, minLines: 7, maxLines: 8, maxLength: null, initialValue: 'Enter the text to transform into speech', fontSize: 14.0, fontColor: null, fillColor: null, borderColor: null, borderWidth: 2.0, borderRadius: 10.0,
                      onChange: null,
                      onCountChange: null,
                    ),
                  ),
                ),
            ),
            Expanded(flex: 1, child:
              Align(alignment: AlignmentDirectional(0.0, -1.0), child:
                Container(
                  width: MediaQuery.sizeOf(context).width * 0.95,
                  height: 50.0,
                  decoration: BoxDecoration(
                    color: AppTheme.of(context).secondaryBackground,
                  ),
                  padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0),
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  child:
                    DropdownButtonFormField<String>(
                      hint: Text(AppLocalizations.of(context).getText('txt_d8bb09f23d25d567', fallback: 'language...', variables: {})),
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                      elevation: 2,
                      icon: Icon(Icons.keyboard_arrow_down_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
                      items: [
                        DropdownMenuItem(value: 'ar', child: Text(AppLocalizations.of(context).getText('txt_b884fa76bfc55429', fallback: 'Arabic', variables: {}))),
                        DropdownMenuItem(value: 'zh', child: Text(AppLocalizations.of(context).getText('txt_0e44968489e076a8', fallback: 'Chinese', variables: {}))),
                        DropdownMenuItem(value: 'da', child: Text(AppLocalizations.of(context).getText('txt_d9c21e5f60d6bdd8', fallback: 'Danish', variables: {}))),
                        DropdownMenuItem(value: 'nl', child: Text(AppLocalizations.of(context).getText('txt_95d56e58f816d211', fallback: 'Dutch', variables: {}))),
                        DropdownMenuItem(value: 'en', child: Text(AppLocalizations.of(context).getText('txt_4caed5b7a7e5d89b', fallback: 'English', variables: {}))),
                        DropdownMenuItem(value: 'fi', child: Text(AppLocalizations.of(context).getText('txt_c98b103772de63f4', fallback: 'Finnish', variables: {}))),
                        DropdownMenuItem(value: 'fr', child: Text(AppLocalizations.of(context).getText('txt_75a27f43413e02c5', fallback: 'French', variables: {}))),
                        DropdownMenuItem(value: 'de', child: Text(AppLocalizations.of(context).getText('txt_63e71d20d1eaca93', fallback: 'German', variables: {}))),
                        DropdownMenuItem(value: 'el', child: Text(AppLocalizations.of(context).getText('txt_cf00d48fd5953a03', fallback: 'Greek', variables: {}))),
                        DropdownMenuItem(value: 'he', child: Text(AppLocalizations.of(context).getText('txt_6b61f8abf89586be', fallback: 'Hebrew', variables: {}))),
                        DropdownMenuItem(value: 'hi', child: Text(AppLocalizations.of(context).getText('txt_b6b268120592dc53', fallback: 'Hindi', variables: {}))),
                        DropdownMenuItem(value: 'it', child: Text(AppLocalizations.of(context).getText('txt_d48cc52117f4d68b', fallback: 'Italian', variables: {}))),
                        DropdownMenuItem(value: 'ja', child: Text(AppLocalizations.of(context).getText('txt_dd35b688281b6dea', fallback: 'Japanese', variables: {}))),
                        DropdownMenuItem(value: 'ko', child: Text(AppLocalizations.of(context).getText('txt_94d61907ee22a8c1', fallback: 'Korean', variables: {}))),
                        DropdownMenuItem(value: 'ms', child: Text(AppLocalizations.of(context).getText('txt_c7eb080b96e244df', fallback: 'Malay', variables: {}))),
                        DropdownMenuItem(value: 'no', child: Text(AppLocalizations.of(context).getText('txt_e0a782a8be8e018b', fallback: 'Norwegian', variables: {}))),
                        DropdownMenuItem(value: 'pl', child: Text(AppLocalizations.of(context).getText('txt_03f49e598ffb11cc', fallback: 'Polish', variables: {}))),
                        DropdownMenuItem(value: 'pt', child: Text(AppLocalizations.of(context).getText('txt_cf932840a69dbb7c', fallback: 'Portuguese', variables: {}))),
                        DropdownMenuItem(value: 'ru', child: Text(AppLocalizations.of(context).getText('txt_a30c12014e955946', fallback: 'Russian', variables: {}))),
                        DropdownMenuItem(value: 'es', child: Text(AppLocalizations.of(context).getText('txt_f1868dc19e3917bb', fallback: 'Spanish', variables: {}))),
                        DropdownMenuItem(value: 'sw', child: Text(AppLocalizations.of(context).getText('txt_be90de083557ef3e', fallback: 'Swahili', variables: {}))),
                        DropdownMenuItem(value: 'sv', child: Text(AppLocalizations.of(context).getText('txt_ae185e6af80ec81e', fallback: 'Swedish', variables: {}))),
                        DropdownMenuItem(value: 'tr', child: Text(AppLocalizations.of(context).getText('txt_9d2d00982edafabb', fallback: 'Turkish', variables: {}))),
                      ],
                      onChanged: (val) async {
safeSetState(() { _values['469'] = val; });
},
                      decoration: InputDecoration(
                        filled: true,
                        fillColor: AppTheme.of(context).secondaryBackground,
                        contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                        enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).accent1, width: 0.0), borderRadius: BorderRadius.circular(10.0)),
                        focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).accent1, width: 1.0), borderRadius: BorderRadius.circular(10.0)),
                      ),
                    ),
                ),
              ),
            ),
            Container(
              decoration: BoxDecoration(
                color: Colors.transparent,
              ),
              alignment: AlignmentDirectional(-1.0, -1.0),
              child:
                Padding(padding: EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 20.0), child:
                  SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton.icon(
                    onPressed: () async {
                    },
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.of(context).primary,
                      foregroundColor: AppTheme.of(context).alternate,
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    icon: Icon(Icons.auto_awesome, color: AppTheme.of(context).alternate, size: 23.0),
                    label: Text(AppLocalizations.of(context).getText('txt_45cb501abd43ba52', fallback: 'Generate', variables: {}), style: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).alternate)),
                  )),
                ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}
