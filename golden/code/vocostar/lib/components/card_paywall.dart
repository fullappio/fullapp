import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class CardPaywall extends StatelessWidget {
  const CardPaywall({super.key, this.selected, this.badge, required this.title, required this.sub1, required this.sub2, required this.sub3, required this.textBadge, required this.number, required this.credits});

  final bool? selected;
  final bool? badge;
  final String? title;
  final String? sub1;
  final String? sub2;
  final String? sub3;
  final String? textBadge;
  final String? number;
  final String? credits;

  @override
  Widget build(BuildContext context) {
    return
    Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: 90.0,
      decoration: BoxDecoration(
        color: (((selected ?? false) == true) ? const Color(0xFFFFF1CB) : context.appColors.secondaryBackground),
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: context.appColors.primaryBackground, width: 2.0)),
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(10.0, 0.0, 10.0, 0.0), child:
          Row(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Expanded(flex: 1, child:
                _buildTitleColumn(context),
              ),
              Expanded(flex: 1, child:
                _buildBadgeColumn(context),
              ),
            ],
          ),
        ),
    );
  }

  Widget _buildTitleColumn(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.center,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text((title ?? ''),
          style: context.appTextStyles.titleMedium.override(color: (((selected ?? false) == true) ? context.appColors.alternate : context.appColors.primaryText), fontSize: 18.0),
        ),
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Text((number ?? ''),
              style: context.appTextStyles.bodySmall.override(color: (((selected ?? false) == true) ? context.appColors.alternate : context.appColors.primaryText), fontSize: 12.0),
            ),
            Text((credits ?? ''),
              style: context.appTextStyles.bodyMedium.override(color: (((selected ?? false) == true) ? context.appColors.alternate : context.appColors.primaryText), fontSize: 12.0),
            ),
          ].divide(const SizedBox(width: 4.0)),
        ),
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Text((sub1 ?? ''),
              style: context.appTextStyles.bodySmall.override(color: (((selected ?? false) == true) ? context.appColors.alternate : context.appColors.primaryText), fontSize: 12.0),
            ),
            Text((sub2 ?? ''),
              style: context.appTextStyles.bodyMedium.override(color: (((selected ?? false) == true) ? context.appColors.alternate : context.appColors.primaryText), fontSize: 12.0),
            ),
            Text((sub3 ?? ''),
              style: context.appTextStyles.bodyMedium.override(color: (((selected ?? false) == true) ? context.appColors.alternate : context.appColors.primaryText), fontSize: 12.0),
            ),
          ].divide(const SizedBox(width: 4.0)),
        ),
      ].divide(const SizedBox(height: 3.0)),
    );
  }

  Widget _buildBadgeColumn(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      mainAxisAlignment: MainAxisAlignment.center,
      crossAxisAlignment: CrossAxisAlignment.end,
      children: <Widget>[
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.end,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            if ((() { final dynamic vSelected = (selected ?? false); return (((vSelected).toString() == ('true').toString())); })())
            Expanded(flex: 1, child:
              Container(
                height: 30.0,
                decoration: BoxDecoration(
                  color: (((selected ?? false) == true) ? context.appColors.tertiary : context.appColors.primaryBackground),
                  borderRadius: BorderRadius.circular(10.0),
                ),
                alignment: const AlignmentDirectional(0.0, 0.0),
                child:
                  Text((textBadge ?? ''),
                    style: context.appTextStyles.bodyMedium.override(color: (((selected ?? false) == true) ? context.appColors.alternate : context.appColors.primaryText), fontSize: 12.0, fontWeight: FontWeight.w600),
                  ),
              ),
            ),
            Stack(
              alignment: const AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                Container(
                  width: 25.0,
                  height: 25.0,
                  decoration: BoxDecoration(
                    color: (((selected ?? false) == true) ? context.appColors.alternate : context.appColors.primaryBackground),
                    borderRadius: BorderRadius.circular(24.0),
                    border: Border.fromBorderSide(BorderSide(color: context.appColors.primaryBackground, width: 3.0)),
                  ),
                ),
                if ((() { final dynamic vSelected = (selected ?? false); return (((vSelected).toString() == ('true').toString())); })())
                Icon(Icons.check_circle, color: context.appColors.tertiary, size: 25.0),
              ],
            ),
          ].divide(const SizedBox(width: 10.0)),
        ),
      ],
    );
  }
}
