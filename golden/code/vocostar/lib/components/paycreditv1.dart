import '/components/card_token.dart';
import '/core/app_theme.dart';
import '/core/util.dart';
import '/pages/privacy_policy/privacy_policy.dart';
import '/pages/terms_of_use/terms_of_use.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import '/core/navigation.dart';

class Paycreditv1 extends StatelessWidget {
  const Paycreditv1({super.key});


  @override
  Widget build(BuildContext context) {
    return
    const Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(flex: 1, child:
          _YourBalance1Container2(),
        ),
        _ContinueContainer(),
      ],
    );
  }
}

class _YourBalance1Container2 extends StatelessWidget {
  const _YourBalance1Container2();

  @override
  Widget build(BuildContext context) {
    return Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      decoration: BoxDecoration(
        color: context.appColors.primaryBackground,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Stack(
              alignment: const AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                Container(
                  height: 150.0,
                  decoration: BoxDecoration(
                    color: context.appColors.tertiary,
                  ),
                  alignment: const AlignmentDirectional(-1.0, -1.0),
                  child:
                    const Stack(
                      alignment: AlignmentDirectional(-1.0, -1.0),
                      children: <Widget>[
                        Opacity(opacity: 0.1, child:
                          Align(alignment: AlignmentDirectional(1.5, -0.5), child:
                            Icon(Icons.diamond_rounded, color: Color(0xFF000000), size: 240.0),
                          ),
                        ),
                        _YourBalance1Container(),
                      ],
                    ),
                ),
              ],
            ),
            const _SelectAPackageContainer(),
          ],
        ),
    );
  }
}

class _YourBalance1Container extends StatelessWidget {
  const _YourBalance1Container();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsets.all(24.0), child:
          Column(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Container(
                decoration: BoxDecoration(
                  color: const Color(0x33000000),
                  borderRadius: BorderRadius.circular(20.0),
                ),
                alignment: const AlignmentDirectional(-1.0, -1.0),
                child:
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(24.0, 8.0, 24.0, 8.0), child:
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Icon(Icons.diamond_rounded, color: context.appColors.primary, size: 16.0),
                        Text(AppLocalizations.of(context)!.yourBalance1250,
                          style: context.appTextStyles.labelLarge.override(color: context.appColors.primary),
                        ),
                      ].divide(const SizedBox(width: 4.0)),
                    ),
                  ),
              ),
              Text(AppLocalizations.of(context)!.getMoreCredits,
                style: context.appTextStyles.headlineMedium.override(color: context.appColors.primary, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.unlockPremiumFeaturesAnd,
                textAlign: TextAlign.center,
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primary),
              ),
            ].divide(const SizedBox(height: 5.0)),
          ),
        ),
    );
  }
}

class _SelectAPackageContainer extends StatelessWidget {
  const _SelectAPackageContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: const BoxDecoration(
        color: Colors.transparent,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 15.0, 15.0, 0.0), child:
          Column(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 15.0), child:
                Text(AppLocalizations.of(context)!.selectAPackage,
                  style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                ),
              ),
              CardToken(amount: 500000.0, bonus: 1.0, hasBonus: true, isPopular: false, price: AppLocalizations.of(context)!.text4999),
              CardToken(amount: 100000.0, bonus: 750.0, hasBonus: true, isPopular: false, price: AppLocalizations.of(context)!.text2499),
              CardToken(amount: 50000.0, bonus: 200.0, hasBonus: true, isPopular: true, price: AppLocalizations.of(context)!.text999),
              CardToken(amount: 10000.0, bonus: 0.0, hasBonus: false, isPopular: false, price: AppLocalizations.of(context)!.text499),
            ],
          ),
        ),
    );
  }
}

class _ContinueContainer extends StatelessWidget {
  const _ContinueContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: MediaQuery.sizeOf(context).height * 0.15,
      decoration: BoxDecoration(
        color: context.appColors.primaryBackground,
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 0.0), child:
          Column(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.spaceEvenly,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 60.0, child: ElevatedButton(
                onPressed: () async {
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: context.appColors.tertiary,
                  foregroundColor: context.appColors.primary,
                  elevation: 0.0,
                  padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                ),
                child: Text(AppLocalizations.of(context)!.continueText, style: context.appTextStyles.titleSmall.override(color: context.appColors.primary)),
              )),
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  InkWell(
                    onTap: () async {
                      context.pushNamed(TermsOfUse.routeName, transition: const TransitionInfo(hasTransition: false, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
                    },
                    child:
                    Text(AppLocalizations.of(context)!.termsOfService,
                      style: context.appTextStyles.labelSmall.override(color: context.appColors.secondaryText),
                    ),
                  ),
                  InkWell(
                    onTap: () async {
                      context.pushNamed(PrivacyPolicy.routeName, transition: const TransitionInfo(hasTransition: false, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
                    },
                    child:
                    Text(AppLocalizations.of(context)!.privacyPolicy,
                      style: context.appTextStyles.labelSmall.override(color: context.appColors.secondaryText),
                    ),
                  ),
                ].divide(const SizedBox(width: 24.0)),
              ),
            ],
          ),
        ),
    );
  }
}
