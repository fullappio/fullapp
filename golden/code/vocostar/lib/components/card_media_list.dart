import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/custom_code/actions/index.dart' as actions;
import '/pages/user_player_media/user_player_media.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import '/core/navigation.dart';

class CardMediaList extends StatefulWidget {
  const CardMediaList({super.key, required this.mediaID, required this.vocalID, required this.output, required this.mediaType, required this.createdAt, required this.job, required this.progress, required this.vocalType, required this.name, required this.image});

  final String? mediaID;
  final String? vocalID;
  final dynamic output;
  final String? mediaType;
  final DateTime? createdAt;
  final bool? job;
  final double? progress;
  final String? vocalType;
  final String? name;
  final String? image;

  @override
  State<CardMediaList> createState() => _CardMediaListState();
}

class _CardMediaListState extends State<CardMediaList> {
  dynamic index;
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
    Visibility(visible: (() { final dynamic vImage = (widget.image ?? ''); return (((((((((vImage).toString() != ('').toString())).toString() == 'true') && ((((vImage).toString() != ('null').toString())).toString() == 'true'))).toString() == 'true') && ((((vImage).toString() != ('[]').toString())).toString() == 'true'))); })(), child:
      InkWell(
        onTap: () async {
          if (((widget.job ?? false)) == true) {
            index = await actions.userMediaIndex((widget.mediaID ?? ''), variableServices.authToken);
            if (!context.mounted) return;
            context.pushNamed(UserPlayerMedia.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 0)), arguments: {'mediaID': (widget.mediaID ?? ''), 'mediaType': (widget.mediaType ?? ''), 'vocalID': (widget.vocalID ?? ''), 'mediaIndex': (() { final dynamic computed = index; return computed; })(), 'nameV': (widget.name ?? ''), 'imageV': (widget.image ?? ''), 'imageUrl': 'img'});
          }
        },
        child:
        Container(
          width: double.infinity,
          height: 90.0,
          decoration: BoxDecoration(
            color: context.appColors.primaryBackground,
            borderRadius: BorderRadius.circular(10.0),
            border: Border.all(color: context.appColors.primaryBackground),
          ),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            _buildNameRow(context),
        ),
      ),
    );
  }

  Widget _buildNameRow(BuildContext context) {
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
            border: Border.all(color: context.appColors.primaryBackground),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            Stack(
              alignment: const AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                Padding(padding: const EdgeInsets.all(2.0), child:
                  ClipRRect(borderRadius: BorderRadius.circular(10.0), child: Image(image: ((widget.image ?? '')).startsWith('http') ? NetworkImage((widget.image ?? '')) : AssetImage((widget.image ?? '')) as ImageProvider,
                    width: 90.0,
                    height: 90.0,
                    fit: BoxFit.cover,
                  )),
                ),
                if ((() { final dynamic vJob = (widget.job ?? false); return (((vJob).toString() != ('true').toString())); })())
                Lottie.asset('assets/files/voiceanim_3efc8447dcd939c4_c5138b54d3cea8bc.json', width: 90.0, height: 90.0, fit: BoxFit.contain, animate: true),
              ],
            ),
        ),
        Expanded(flex: 1, child:
          Container(
            decoration: BoxDecoration(
              color: context.appColors.secondaryBackground,
              borderRadius: BorderRadius.circular(10.0),
              border: Border.fromBorderSide(BorderSide(color: context.appColors.accent1, width: 2.0)),
            ),
            padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0),
            alignment: const AlignmentDirectional(-1.0, -1.0),
            child:
              _buildNameConditionalBuilder(context),
          ),
        ),
      ],
    );
  }

  Widget _buildNameConditionalBuilder(BuildContext context) {
    return [
      Row(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.start,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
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
                      style: context.appTextStyles.labelMedium.override(color: context.appColors.primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
                    ),
                  ],
                ),
                const _CreatedatRow(),
              ],
            ),
          ),
          const Expanded(flex: 1, child:
            _Column2(),
          ),
        ],
      ),
      Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.spaceEvenly,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Text(AppLocalizations.of(context)!.processing,
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primary, fontSize: 18.0, fontWeight: FontWeight.w600),
            ),
            Stack(
              alignment: const AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                LinearPercentIndicator(percent: ((widget.progress ?? 0.0)).toDouble(), width: 120.0, lineHeight: 20.0, animation: true, animateFromLastPercent: true, progressColor: context.appColors.primary, backgroundColor: const Color(0x00000000), barRadius: const Radius.circular(10.0), padding: EdgeInsets.zero),
              ],
            ),
          ],
        ),
      ),
    ][0];
  }
}

class _CreatedatRow extends StatelessWidget {
  const _CreatedatRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.spaceEvenly,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        [
          Container(
            width: 20.0,
            height: 25.0,
            decoration: const BoxDecoration(
              color: Colors.transparent,
            ),
            alignment: const AlignmentDirectional(-1.0, 0.0),
            child:
              Icon(FontAwesomeIcons.camera.data, color: context.appColors.primaryText, size: 16.0),
          ),
          Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
            Container(
              width: 20.0,
              height: 25.0,
              decoration: const BoxDecoration(
                color: Colors.transparent,
              ),
              alignment: const AlignmentDirectional(-1.0, 0.0),
              child:
                Icon(FontAwesomeIcons.microphone.data, color: context.appColors.primaryText, size: 16.0),
            ),
          ),
          Container(
            width: 20.0,
            height: 25.0,
            decoration: const BoxDecoration(
              color: Colors.transparent,
            ),
            alignment: const AlignmentDirectional(-1.0, 0.0),
            child:
              Icon(Icons.text_snippet_rounded, color: context.appColors.primaryText, size: 16.0),
          ),
        ][0],
        Text(AppLocalizations.of(context)!.createdAt,
          style: context.appTextStyles.labelMedium.override(color: context.appColors.primaryText, fontSize: 12.0),
        ),
      ],
    );
  }
}

class _Column2 extends StatelessWidget {
  const _Column2();

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.center,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 10.0, 0.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.end,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Container(
                width: 25.0,
                height: 25.0,
                decoration: BoxDecoration(
                  color: context.appColors.primaryText,
                  borderRadius: BorderRadius.circular(24.0),
                ),
                alignment: const AlignmentDirectional(-1.0, -1.0),
                child:
                  Icon(Icons.play_arrow, color: context.appColors.secondaryBackground, size: 18.0),
              ),
            ],
          ),
        ),
      ],
    );
  }
}
