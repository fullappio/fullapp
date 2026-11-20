import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/custom_code/actions/index.dart' as actions;
import '/pages/user_clone/user_clone.dart';
import '/pages/user_record_text/user_record_text.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import '/core/navigation.dart';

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
    InkWell(
      onTap: () async {
        if (((() { final dynamic vJob = (widget.job ?? false); final dynamic computed = ((vJob).toString() == ('true').toString()); return computed; })()) == true) {
          context.pushNamed(UserRecordText.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'vocalName': (widget.name ?? ''), 'vocalAuVi': (widget.audio ?? ''), 'vocalImage': (widget.image ?? ''), 'vocalType': (widget.vocalType ?? ''), 'vocalID': (widget.vocalID ?? ''), 'vocalAuAu': (widget.audio ?? ''), 'vocalAuTx': (widget.audio ?? ''), 'vocalAuUn': (widget.unaudio ?? '')});
        }
      },
      child:
      Container(
        width: double.infinity,
        height: 90.0,
        decoration: BoxDecoration(
          color: context.appColors.primaryBackground,
          borderRadius: BorderRadius.circular(10.0),
        ),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          _buildNameRow2(context),
      ),
    );
  }

  Widget _buildNameRow2(BuildContext context) {
    return Row(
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
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            Stack(
              alignment: const AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                Container(
                  width: 90.0,
                  height: 90.0,
                  decoration: BoxDecoration(
                    color: context.appColors.secondaryBackground,
                    borderRadius: BorderRadius.circular(10.0),
                  ),
                  alignment: const AlignmentDirectional(-1.0, -1.0),
                  child:
                    Padding(padding: const EdgeInsets.all(2.0), child:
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
          _buildNameConditionalBuilder(context),
        ),
      ],
    );
  }

  Widget _buildNameConditionalBuilder(BuildContext context) {
    return [
      Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0), child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Expanded(flex: 1, child:
              Container(
                decoration: BoxDecoration(
                  color: context.appColors.secondaryBackground,
                  borderRadius: BorderRadius.circular(10.0),
                  border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 1.0)),
                ),
                alignment: const AlignmentDirectional(-1.0, -1.0),
                child:
                  _buildNameRow(context),
              ),
            ),
          ],
        ),
      ),
      Container(
        decoration: BoxDecoration(
          color: context.appColors.secondaryBackground,
          borderRadius: BorderRadius.circular(10.0),
        ),
        padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.spaceEvenly,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Text(AppLocalizations.of(context)!.processing,
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primary, fontSize: 16.0, fontWeight: FontWeight.w600),
                ),
                LinearPercentIndicator(percent: ((widget.progress ?? 0.0)).toDouble(), lineHeight: 20.0, animation: true, animateFromLastPercent: true, progressColor: context.appColors.tertiary, backgroundColor: context.appColors.primaryBackground, barRadius: const Radius.circular(10.0), padding: EdgeInsets.zero),
              ],
            ),
          ),
      ),
    ][0];
  }

  Widget _buildNameRow(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 0.0, 0.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Flexible(flex: 1, child:
                Text((widget.name ?? ''),
                  style: context.appTextStyles.labelMedium.override(color: context.appColors.primaryText, fontSize: 15.0, fontWeight: FontWeight.w600),
                ),
              ),
              Flexible(flex: 1, child:
                Text(AppLocalizations.of(context)!.createdAt,
                  style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText, fontSize: 13.0),
                ),
              ),
            ],
          ),
        ),
        InkWell(
          onTap: () async {
            var confirmDialogResponse = await showDialog<bool>(
              context: context,
              builder: (alertDialogContext) => AlertDialog(
                title: Text(AppLocalizations.of(context)!.tyString10),
                content: Text(AppLocalizations.of(context)!.tyString12),
                actions: [
                  TextButton(onPressed: () => Navigator.pop(alertDialogContext, false), child: Text(AppLocalizations.of(context)!.tyString5)),
                  TextButton(onPressed: () => Navigator.pop(alertDialogContext, true), child: Text(AppLocalizations.of(context)!.tyString4)),
                ],
              ),
            ) ?? false;
            if (confirmDialogResponse == true) {
              await actions.userCleanManager(variableServices.authToken, 'vocals', (widget.vocalID ?? ''));
              if (!context.mounted) return;
              context.goNamed(UserClone.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)));
            }
          },
          child:
          Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 5.0, 5.0), child:
            Icon(Icons.more_vert_outlined, color: context.appColors.primaryText, size: 24.0),
          ),
        ),
      ],
    );
  }
}
