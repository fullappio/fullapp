import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/header_media.dart';
import '/pages/user_upload/user_upload.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/navigation.dart';
import '/core/widgets/full_button.dart';
import '/core/widgets/full_drop_down.dart';

class UserRecordText extends StatefulWidget {
  const UserRecordText({super.key, this.vocalName, this.vocalImage, this.vocalAuAu, this.vocalID, this.vocalAuVi, this.vocalAuTx, this.vocalAuUn, this.vocalType});
  final String? vocalName;
  final String? vocalImage;
  final String? vocalAuAu;
  final String? vocalID;
  final String? vocalAuVi;
  final String? vocalAuTx;
  final String? vocalAuUn;
  final String? vocalType;


  static String routeName = 'UserRecordText';
  static String routePath = '/userRecordText';

  @override
  State<UserRecordText> createState() => _UserRecordTextState();
}

class _UserRecordTextState extends State<UserRecordText> {
  final Map<String, dynamic> _values = {'469': ''};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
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
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      final appState = context.read<AppState>();
      if ((appState.userPremium) == true) {
        textLength = 2000;
        safeSetState(() {});
      } else {
        textLength = 250;
        safeSetState(() {});
      }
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
        backgroundColor: context.appColors.primaryBackground,
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 2.0,
          toolbarHeight: 0.0,
        )),
        body:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderMedia(vocalName: (widget.vocalName ?? ''), vocalImage: (widget.vocalImage ?? ''), vocalAuVi: (widget.vocalAuVi ?? ''), vocalID: (widget.vocalID ?? ''), vocalAuAu: (widget.vocalAuAu ?? ''), vocalAuUn: (widget.vocalAuUn ?? ''), vocalAuTx: (widget.vocalAuTx ?? ''), menu: AppLocalizations.of(context)!.text5, headerType: 'recorder', vocalType: (widget.vocalType ?? '')),
            _buildText2(context),
            Expanded(flex: 1, child:
              _buildDrop(context),
            ),
            _buildButton(context),
          ],
        ),
      ),
    );
  }

  Widget _buildText2(BuildContext context) {
    return Container(
      width: MediaQuery.sizeOf(context).width * 0.95,
      height: 120.0,
      decoration: BoxDecoration(
        color: context.appColors.primaryBackground,
        borderRadius: BorderRadius.circular(10.0),
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
          SizedBox(width: 100.0, height: 100.0, child:
            custom_widgets.TextArea(width: 100.0, height: 100.0, minLines: 7, maxLines: 8, maxLength: textLength, initialValue: 'Enter the text to transform into speech', fontSize: 14.0, fontColor: null, fillColor: null, borderColor: null, borderWidth: 2.0, borderRadius: 10.0,
              onChange: (value) async {
                logFirebaseEvent('CustomWidget_CALLBACK_1');
                logFirebaseEvent('CustomWidget_update_page_state');
                text = (() { final dynamic computed = value; return computed; })();
                safeSetState(() {});
              },
              onCountChange: (count) async {
                logFirebaseEvent('CustomWidget_CALLBACK_2');
                logFirebaseEvent('CustomWidget_update_page_state');
                logFirebaseEvent('CustomWidget_update_page_state');
                textCount = (() { final dynamic computed = count; return computed; })();
                safeSetState(() {});
                logFirebaseEvent('CustomWidget_update_page_state');
                textCredits = (() { final dynamic computed = count; return computed; })();
                safeSetState(() {});
              },
            ),
          ),
        ),
    );
  }

  Widget _buildDrop(BuildContext context) {
    return Align(alignment: const AlignmentDirectional(0.0, -1.0), child:
                    Container(
                      width: MediaQuery.sizeOf(context).width * 0.95,
                      height: 50.0,
                      decoration: BoxDecoration(
                        color: context.appColors.secondaryBackground,
                      ),
                      padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0),
                      alignment: const AlignmentDirectional(-1.0, -1.0),
                      child:
                        SizedBox(height: 20.0, child: FullDropDown<String>(
                          options: const ['ar', 'zh', 'da', 'nl', 'en', 'fi', 'fr', 'de', 'el', 'he', 'hi', 'it', 'ja', 'ko', 'ms', 'no', 'pl', 'pt', 'ru', 'es', 'sw', 'sv', 'tr'],
                          onChanged: (val) async {
    safeSetState(() { _values['469'] = val; });
    },
                          hintText: AppLocalizations.of(context)!.language,
                          fillColor: context.appColors.secondaryBackground,
                          borderColor: context.appColors.accent1,
                          borderRadius: 10.0,
                          elevation: 2.0,
                          borderWidth: 0.0,
                          margin: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                          icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText, size: 24.0),
                          optionLabels: [AppLocalizations.of(context)!.arabic, AppLocalizations.of(context)!.chinese, AppLocalizations.of(context)!.danish, AppLocalizations.of(context)!.dutch, AppLocalizations.of(context)!.english, AppLocalizations.of(context)!.finnish, AppLocalizations.of(context)!.french, AppLocalizations.of(context)!.german, AppLocalizations.of(context)!.greek, AppLocalizations.of(context)!.hebrew, AppLocalizations.of(context)!.hindi, AppLocalizations.of(context)!.italian, AppLocalizations.of(context)!.japanese, AppLocalizations.of(context)!.korean, AppLocalizations.of(context)!.malay, AppLocalizations.of(context)!.norwegian, AppLocalizations.of(context)!.polish, AppLocalizations.of(context)!.portuguese, AppLocalizations.of(context)!.russian, AppLocalizations.of(context)!.spanish, AppLocalizations.of(context)!.swahili, AppLocalizations.of(context)!.swedish, AppLocalizations.of(context)!.turkish],
                          textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                        )),
                    ),
                  );
  }

  Widget _buildButton(BuildContext context) {
    return Container(
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 20.0), child:
          SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: FullButton(
            onPressed: () async {
              logFirebaseEvent('Button_ON_TAP');
              logFirebaseEvent('Button_conditional');
              if (((text).isEmpty) || ((textCount) < 50)) {
                logFirebaseEvent('Button_informational_dialog');
                await showDialog(
                  context: context,
                  builder: (alertDialogContext) => AlertDialog(title: Text(AppLocalizations.of(context)!.tyString6), content: Text(AppLocalizations.of(context)!.tyString15), actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text(((() { final dynamic vLanguage = AppLocalizations.of(context)!.localeName; final dynamic computed = (vLanguage.toString().split('_').first == 'fr' ? 'OK' : (vLanguage.toString().split('_').first == 'es' ? 'OK' : (vLanguage.toString().split('_').first == 'pt' ? 'OK' : (vLanguage.toString().split('_').first == 'de' ? 'OK' : (vLanguage.toString().split('_').first == 'ja' ? 'OK' : (vLanguage.toString().split('_').first == 'ko' ? 'OK' : 'OK')))))); return computed; })()).toString()))]),
                );
              } else {
                logFirebaseEvent('Button_custom_action');
                final creditcheck = await actions.userCreditsCheck(variableServices.authToken, textCount);
                logFirebaseEvent('Button_conditional');
                if (creditcheck == true) {
                  logFirebaseEvent('Button_action_block');
                  if (!context.mounted) return;
                  await action_blocks.initUp(context,);
                  logFirebaseEvent('Button_navigate_to');
                  if (!context.mounted) return;
                  context.goNamed(UserUpload.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'mediaPath': text, 'mediaType': 'text', 'mediaCredit': textCount, 'language': (() { final dynamic vDropDownValue = ((_values['469'] ?? ''))?.toString() ?? ''; final dynamic computed = vDropDownValue; return computed; })(), 'vocalType': (widget.vocalType ?? ''), 'vocalID': (widget.vocalID ?? '')});
                } else {
                  logFirebaseEvent('Button_play_sound');
                  soundPlayers['playUnlockText'] ??= AudioPlayer();
                  if (soundPlayers['playUnlockText']!.playing) { await soundPlayers['playUnlockText']!.stop(); }
                  soundPlayers['playUnlockText']!.setVolume(1);
                  soundPlayers['playUnlockText']!.setUrl(((widget.vocalAuUn ?? '')).toString()).then((_) => soundPlayers['playUnlockText']!.play());
                  logFirebaseEvent('Button_action_block');
                  if (!context.mounted) return;
                  await action_blocks.paywallR1(context,);
                }
              }
            },
            style: ElevatedButton.styleFrom(
              backgroundColor: context.appColors.primary,
              foregroundColor: context.appColors.alternate,
              elevation: 0.0,
              padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            ),
            icon: Icon(Icons.auto_awesome, color: context.appColors.alternate, size: 23.0),
            loadingColor: context.appColors.alternate,
            child: Text(AppLocalizations.of(context)!.generate, style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate)),
          )),
        ),
    );
  }
}
