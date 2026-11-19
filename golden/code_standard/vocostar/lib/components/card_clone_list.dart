import '/core/app_theme.dart';
import '/core/widgets.dart';
import '/l10n/app_localizations.dart';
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
  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: double.infinity,
      height: 90.0,
      decoration: BoxDecoration(
        color: context.appColors.primaryBackground,
        borderRadius: BorderRadius.circular(10.0),
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            _buildContainer2(context),
            Expanded(flex: 1, child:
              [
                _buildNameColumn(context),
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
              ][0],
            ),
          ],
        ),
    );
  }

  Widget _buildContainer2(BuildContext context) {
    return Container(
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
    );
  }

  Widget _buildNameColumn(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0), child:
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
                Row(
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
                    Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 5.0, 5.0), child:
                      Icon(Icons.more_vert_outlined, color: context.appColors.primaryText, size: 24.0),
                    ),
                  ],
                ),
            ),
          ),
        ],
      ),
    );
  }
}
