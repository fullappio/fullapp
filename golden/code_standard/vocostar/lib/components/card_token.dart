import '/core/app_theme.dart';
import '/core/util.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class CardToken extends StatelessWidget {
  const CardToken({super.key, required this.amount, required this.bonus, required this.hasBonus, required this.isPopular, required this.price});

  final double? amount;
  final double? bonus;
  final bool? hasBonus;
  final bool? isPopular;
  final String? price;

  @override
  Widget build(BuildContext context) {
    return
    Container(
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
        borderRadius: BorderRadius.circular(10.0),
        border: Border.fromBorderSide(BorderSide(color: context.appColors.secondary, width: 2.0)),
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 7.0, 15.0, 7.0), child:
          Stack(
            alignment: const AlignmentDirectional(-1.0, -1.0),
            children: <Widget>[
              Column(
                mainAxisSize: MainAxisSize.min,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  const _BestValueRow(),
                  Row(
                    mainAxisSize: MainAxisSize.min,
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      Column(
                        mainAxisSize: MainAxisSize.min,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Text((price ?? ''),
                            style: context.appTextStyles.headlineMedium.override(color: context.appColors.primaryText, fontSize: 14.0, fontWeight: FontWeight.w400),
                          ),
                        ],
                      ),
                    ],
                  ),
                ],
              ),
              Opacity(opacity: 0.05, child:
                Align(alignment: const AlignmentDirectional(1.0, 0.0), child:
                  Icon(Icons.diamond_rounded, color: context.appColors.primary, size: 65.0),
                ),
              ),
            ],
          ),
        ),
    );
  }
}

class _BestValueRow extends StatelessWidget {
  const _BestValueRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Column(
          mainAxisSize: MainAxisSize.min,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(AppLocalizations.of(context)!.text,
              style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText, fontSize: 20.0, fontWeight: FontWeight.w600),
            ),
          ].divide(const SizedBox(height: 4.0)),
        ),
        Container(
          decoration: BoxDecoration(
            color: const Color(0x00000000),
            borderRadius: BorderRadius.circular(9999.0),
          ),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(16.0, 8.0, 16.0, 8.0), child:
              Text(AppLocalizations.of(context)!.bestValue,
                style: context.appTextStyles.labelSmall.override(color: context.appColors.primary),
              ),
            ),
        ),
      ],
    );
  }
}
