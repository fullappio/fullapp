import '/core/app_theme.dart';
import '/core/util.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/header_media.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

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
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: context.appColors.primaryBackground,
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            HeaderMedia(vocalImage: (widget.vocalImage ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), menu: AppLocalizations.of(context)!.text5, vocalName: (widget.vocalName ?? ''), vocalType: (widget.vocalType ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), headerType: 'recorder', vocalAuTx: (widget.vocalAuTx ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? '')),
            Container(
              width: MediaQuery.sizeOf(context).width * 0.95,
              height: 120.0,
              decoration: BoxDecoration(
                color: context.appColors.primaryBackground,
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
                    color: context.appColors.secondaryBackground,
                  ),
                  padding: EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0),
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  child:
                    DropdownButtonFormField<String>(
                      hint: Text(AppLocalizations.of(context)!.language),
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      elevation: 2,
                      icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText, size: 24.0),
                      items: [
                        DropdownMenuItem(value: 'ar', child: Text(AppLocalizations.of(context)!.arabic)),
                        DropdownMenuItem(value: 'zh', child: Text(AppLocalizations.of(context)!.chinese)),
                        DropdownMenuItem(value: 'da', child: Text(AppLocalizations.of(context)!.danish)),
                        DropdownMenuItem(value: 'nl', child: Text(AppLocalizations.of(context)!.dutch)),
                        DropdownMenuItem(value: 'en', child: Text(AppLocalizations.of(context)!.english)),
                        DropdownMenuItem(value: 'fi', child: Text(AppLocalizations.of(context)!.finnish)),
                        DropdownMenuItem(value: 'fr', child: Text(AppLocalizations.of(context)!.french)),
                        DropdownMenuItem(value: 'de', child: Text(AppLocalizations.of(context)!.german)),
                        DropdownMenuItem(value: 'el', child: Text(AppLocalizations.of(context)!.greek)),
                        DropdownMenuItem(value: 'he', child: Text(AppLocalizations.of(context)!.hebrew)),
                        DropdownMenuItem(value: 'hi', child: Text(AppLocalizations.of(context)!.hindi)),
                        DropdownMenuItem(value: 'it', child: Text(AppLocalizations.of(context)!.italian)),
                        DropdownMenuItem(value: 'ja', child: Text(AppLocalizations.of(context)!.japanese)),
                        DropdownMenuItem(value: 'ko', child: Text(AppLocalizations.of(context)!.korean)),
                        DropdownMenuItem(value: 'ms', child: Text(AppLocalizations.of(context)!.malay)),
                        DropdownMenuItem(value: 'no', child: Text(AppLocalizations.of(context)!.norwegian)),
                        DropdownMenuItem(value: 'pl', child: Text(AppLocalizations.of(context)!.polish)),
                        DropdownMenuItem(value: 'pt', child: Text(AppLocalizations.of(context)!.portuguese)),
                        DropdownMenuItem(value: 'ru', child: Text(AppLocalizations.of(context)!.russian)),
                        DropdownMenuItem(value: 'es', child: Text(AppLocalizations.of(context)!.spanish)),
                        DropdownMenuItem(value: 'sw', child: Text(AppLocalizations.of(context)!.swahili)),
                        DropdownMenuItem(value: 'sv', child: Text(AppLocalizations.of(context)!.swedish)),
                        DropdownMenuItem(value: 'tr', child: Text(AppLocalizations.of(context)!.turkish)),
                      ],
                      onChanged: (val) async {
safeSetState(() { _values['469'] = val; });
},
                      decoration: InputDecoration(
                        filled: true,
                        fillColor: context.appColors.secondaryBackground,
                        contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                        enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.accent1, width: 0.0), borderRadius: BorderRadius.circular(10.0)),
                        focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.accent1, width: 1.0), borderRadius: BorderRadius.circular(10.0)),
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
                      backgroundColor: context.appColors.primary,
                      foregroundColor: context.appColors.alternate,
                      elevation: 0.0,
                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    icon: Icon(Icons.auto_awesome, color: context.appColors.alternate, size: 23.0),
                    label: Text(AppLocalizations.of(context)!.generate, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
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
