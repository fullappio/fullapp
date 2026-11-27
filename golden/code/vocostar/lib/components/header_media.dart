import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/pages/user_vocals/user_vocals.dart';
import '/pages/user_record_audio/user_record_audio.dart';
import '/pages/user_record_text/user_record_text.dart';
import '/pages/user_record_video/user_record_video.dart';
import 'package:provider/provider.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import '/core/navigation.dart';
import '/core/widgets/full_button.dart';

class HeaderMedia extends StatefulWidget {
  const HeaderMedia({super.key, required this.vocalName, required this.vocalImage, required this.vocalAuVi, required this.vocalID, required this.vocalAuAu, required this.vocalAuUn, required this.vocalAuTx, required this.menu, required this.headerType, required this.vocalType});

  final String? vocalName;
  final String? vocalImage;
  final String? vocalAuVi;
  final String? vocalID;
  final String? vocalAuAu;
  final String? vocalAuUn;
  final String? vocalAuTx;
  final String? menu;
  final String? headerType;
  final String? vocalType;

  @override
  State<HeaderMedia> createState() => _HeaderMediaState();
}

class _HeaderMediaState extends State<HeaderMedia> {
  Future test(BuildContext context, {dynamic data}) async {
  }

  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    super.dispose();
  }

  @override
  void initState() { super.initState(); variableServices.addListener(_variableChanged); }
  @override
  Widget build(BuildContext context) {
    return
    Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        _buildHead(context),
        if ((() { final dynamic vHeaderType = (widget.headerType ?? 'recorder'); return (((vHeaderType).toString() == ('recorder').toString())); })())
        Container(
          width: MediaQuery.sizeOf(context).width * 0.80,
          height: 45.0,
          decoration: BoxDecoration(
            color: context.appColors.secondaryBackground,
            borderRadius: BorderRadius.circular(10.0),
          ),
          padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            _buildVideoRow(context),
        ),
        _buildImg(context),
      ],
    );
  }

  Widget _buildHead(BuildContext context) {
    return Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: 60.0,
      decoration: BoxDecoration(
        color: context.appColors.alternate,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              _buildColumn2(context),
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Text((widget.vocalName ?? 'name'),
                    textAlign: TextAlign.center,
                    style: context.appTextStyles.headlineSmall.override(color: const Color(0xFFFFFFFF), fontSize: 18.0),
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
                    decoration: const BoxDecoration(
                      color: Colors.transparent,
                    ),
                    alignment: const AlignmentDirectional(1.0, 0.0),
                    child:
                      InkWell(
                        onTap: () async {
                          soundPlayers['playVocal']?.stop();
                          context.goNamed(UserVocals.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
                        },
                        child:
                        Icon(FontAwesomeIcons.solidRectangleXmark.data, color: const Color(0xFFFFFFFF), size: 24.0),
                      ),
                  ),
                ],
              ),
            ],
          ),
        ),
    );
  }

  Widget _buildColumn2(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.center,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 50.0,
          decoration: const BoxDecoration(
            color: Colors.transparent,
          ),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            [
              Material(
                color: Colors.transparent,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                clipBehavior: Clip.antiAlias,
                child: InkWell(
                  onTap: () async {
                    final appState = context.read<AppState>();
                    logFirebaseEvent('ButtonRemoveVocalRecordVideo_ON_TAP');
                    logFirebaseEvent('ButtonRemoveVocalRecordVideo_update_app_state');
                    logFirebaseEvent('ButtonRemoveVocalRecordVideo_update_app_state');
                    appState.userVocals = appState.userVocals.toList()..remove((widget.vocalID ?? 'id'));
                    logFirebaseEvent('ButtonRemoveVocalRecordVideo_custom_action');
                    await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, appState.userVocals, appState.userCategories);
                  },
                  child: const SizedBox(width: 50.0, height: 50.0, child: Center(child: Icon(Icons.person_remove_alt_1, color: Color(0xFFFFFFFF), size: 30.0))),
                ),
              ),
              Material(
                color: Colors.transparent,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                clipBehavior: Clip.antiAlias,
                child: InkWell(
                  onTap: () async {
                    final appState = context.read<AppState>();
                    logFirebaseEvent('ButtonAddVocalRecordVideo_ON_TAP');
                    logFirebaseEvent('ButtonAddVocalRecordVideo_update_app_state');
                    logFirebaseEvent('ButtonAddVocalRecordVideo_update_app_state');
                    appState.userVocals = appState.userVocals.toList()..add((widget.vocalID ?? 'id'));
                    logFirebaseEvent('ButtonAddVocalRecordVideo_custom_action');
                    await actions.userUpdateMe(variableServices.authToken, appState.userFcmToken, AppLocalizations.of(context)!.localeName, variableServices.authUserData?['operatingSystem'], appState.userBoardingView, appState.userVocals, appState.userCategories);
                  },
                  child: const SizedBox(width: 50.0, height: 50.0, child: Center(child: Icon(Icons.person_add_alt_1, color: Color(0xFFFFFFFF), size: 30.0))),
                ),
              ),
            ][0],
        ),
      ],
    );
  }

  Widget _buildVideoRow(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.spaceEvenly,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        _buildVideo(context),
        SizedBox(width: 90.0, height: 35.0, child: ElevatedButton(
          onPressed: () async {
            logFirebaseEvent('Audio_ON_TAP');
            logFirebaseEvent('Audio_conditional');
            if (((widget.menu ?? 'video')) == 'audio') {
            } else {
              logFirebaseEvent('Audio_stop_sound');
              soundPlayers['playVocal']?.stop();
              logFirebaseEvent('Audio_navigate_to');
              context.replaceNamed(UserRecordAudio.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'vocalName': (widget.vocalName ?? 'name'), 'vocalImage': (widget.vocalImage ?? 'https://'), 'vocalAuAu': (widget.vocalAuAu ?? 'https://'), 'vocalID': (widget.vocalID ?? 'id'), 'vocalAuVi': (widget.vocalAuVi ?? 'https://'), 'vocalAuTx': (widget.vocalAuTx ?? 'https://'), 'vocalAuUn': (widget.vocalAuUn ?? 'https://'), 'vocalType': (widget.vocalType ?? '')});
            }
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: (((widget.menu ?? 'video') == 'audio') ? context.appColors.primary : context.appColors.secondaryBackground),
            foregroundColor: (((widget.menu ?? 'video') == 'audio') ? context.appColors.alternate : context.appColors.secondaryText),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.audio, style: context.appTextStyles.titleSmall.override(color: (((widget.menu ?? 'video') == 'audio') ? context.appColors.alternate : context.appColors.secondaryText), fontSize: 14.0)),
        )),
        SizedBox(width: 90.0, height: 35.0, child: ElevatedButton(
          onPressed: () async {
            logFirebaseEvent('Text_ON_TAP');
            logFirebaseEvent('Text_conditional');
            if (((widget.menu ?? 'video')) == 'text') {
            } else {
              logFirebaseEvent('Text_stop_sound');
              soundPlayers['playVocal']?.stop();
              logFirebaseEvent('Text_navigate_to');
              context.replaceNamed(UserRecordText.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'vocalName': (widget.vocalName ?? 'name'), 'vocalImage': (widget.vocalImage ?? 'https://'), 'vocalAuAu': (widget.vocalAuAu ?? 'https://'), 'vocalID': (widget.vocalID ?? 'id'), 'vocalAuVi': (widget.vocalAuVi ?? 'https://'), 'vocalAuTx': (widget.vocalAuTx ?? 'https://'), 'vocalAuUn': (widget.vocalAuUn ?? 'https://'), 'vocalType': (widget.vocalType ?? '')});
            }
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: (((widget.menu ?? 'video') == 'text') ? context.appColors.primary : context.appColors.secondaryBackground),
            foregroundColor: (((widget.menu ?? 'video') == 'text') ? context.appColors.alternate : context.appColors.secondaryText),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text2, style: context.appTextStyles.titleSmall.override(color: (((widget.menu ?? 'video') == 'text') ? context.appColors.alternate : context.appColors.secondaryText), fontSize: 14.0)),
        )),
      ],
    );
  }

  Widget _buildVideo(BuildContext context) {
    return SizedBox(width: 90.0, height: 35.0, child: ElevatedButton(
      onPressed: () async {
        logFirebaseEvent('Video_ON_TAP');
        logFirebaseEvent('Video_conditional');
        if (((widget.menu ?? 'video')) == 'video') {
        } else {
          logFirebaseEvent('Video_stop_sound');
          soundPlayers['playVocal']?.stop();
          logFirebaseEvent('Video_navigate_to');
          context.replaceNamed(UserRecordVideo.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'vocalName': (widget.vocalName ?? 'name'), 'vocalImage': (widget.vocalImage ?? 'https://'), 'vocalAuAu': (widget.vocalAuVi ?? 'https://'), 'vocalID': (widget.vocalID ?? 'id'), 'vocalAuVi': (widget.vocalAuAu ?? 'https://'), 'vocalAuTx': (widget.vocalAuTx ?? 'https://'), 'vocalAuUn': (widget.vocalAuUn ?? 'https://'), 'vocalType': (widget.vocalType ?? '')});
        }
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: (((widget.menu ?? 'video') == 'video') ? context.appColors.primary : context.appColors.secondaryBackground),
        foregroundColor: (((widget.menu ?? 'video') == 'audio') ? context.appColors.alternate : context.appColors.secondaryText),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
      ),
      child: Text(AppLocalizations.of(context)!.video, style: context.appTextStyles.titleSmall.override(color: (((widget.menu ?? 'video') == 'audio') ? context.appColors.alternate : context.appColors.secondaryText), fontSize: 14.0)),
    ));
  }

  Widget _buildImg(BuildContext context) {
    return Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
      Container(
        width: MediaQuery.sizeOf(context).width * 1.00,
        height: 120.0,
        decoration: const BoxDecoration(
          color: Colors.transparent,
        ),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Stack(
            alignment: const AlignmentDirectional(0.0, 1.0),
            children: <Widget>[
              Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
                Container(
                  decoration: BoxDecoration(
                    color: context.appColors.primary,
                    borderRadius: BorderRadius.circular(100.0),
                  ),
                  alignment: const AlignmentDirectional(-1.0, -1.0),
                  child:
                    Padding(padding: const EdgeInsets.all(4.0), child:
                      ClipRRect(borderRadius: BorderRadius.circular(96.0), child: Image(image: ((widget.vocalImage ?? 'https://')).startsWith('http') ? NetworkImage((widget.vocalImage ?? 'https://')) : AssetImage((widget.vocalImage ?? 'https://')) as ImageProvider,
                        width: 100.0,
                        height: 100.0,
                        fit: BoxFit.cover,
                      )),
                    ),
                ),
              ),
              SizedBox(width: 100.0, height: 40.0, child: FullButton(
                onPressed: () async {
                  logFirebaseEvent('ButtonStartVocalTalk_ON_TAP');
                  logFirebaseEvent('ButtonStartVocalTalk_play_sound');
                  soundPlayers['playVocal'] ??= AudioPlayer();
                  if (soundPlayers['playVocal']!.playing) { await soundPlayers['playVocal']!.stop(); }
                  soundPlayers['playVocal']!.setVolume(1);
                  await soundPlayers['playVocal']!.setUrl(((() { final dynamic vMenu = (widget.menu ?? 'video'); final dynamic vVocalAuAu = (widget.vocalAuAu ?? 'https://'); final dynamic vVocalAuTx = (widget.vocalAuTx ?? 'https://'); final dynamic vVocalAuVi = (widget.vocalAuVi ?? 'https://'); final dynamic computed = (((((vMenu).toString() == ('audio').toString())).toString() == 'true') ? vVocalAuAu : (((((vMenu).toString() == ('text').toString())).toString() == 'true') ? vVocalAuTx : vVocalAuVi)); return computed; })()).toString());
                  await soundPlayers['playVocal']!.play();
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: context.appColors.primary,
                  foregroundColor: context.appColors.alternate,
                  elevation: 0.0,
                  padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
                ),
                icon: Icon(Icons.play_arrow, color: context.appColors.alternate, size: 40.0),
                loadingColor: context.appColors.alternate,
                child: Text('', style: context.appTextStyles.titleSmall.override(color: context.appColors.alternate, fontSize: 16.0)),
              )),
            ],
          ),
      ),
    );
  }
}
