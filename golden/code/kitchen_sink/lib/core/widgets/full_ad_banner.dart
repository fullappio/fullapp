import 'dart:io' show Platform;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart' show SchedulerBinding;
import 'package:google_mobile_ads/google_mobile_ads.dart';

/// Where AdMob runs: Android and iOS.
bool get adMobSupported => !kIsWeb && (Platform.isAndroid || Platform.isIOS);

/// Starts the Mobile Ads SDK with the project's AdMob settings (Child-directed setting, Users under the age of
/// consent, Ad content filtering, the GDPR consent dialog at launch); nothing where AdMob doesn't run.
void adMobInitialize({bool childDirected = false, bool underAgeOfConsent = false, String? maxAdContentRating, bool showConsentAtLaunch = false}) {
  if (!adMobSupported) return;
  MobileAds.instance.updateRequestConfiguration(RequestConfiguration(
    tagForChildDirectedTreatment: childDirected ? TagForChildDirectedTreatment.yes : null,
    tagForUnderAgeOfConsent: underAgeOfConsent ? TagForUnderAgeOfConsent.yes : null,
    maxAdContentRating: maxAdContentRating,
  ));
  if (showConsentAtLaunch) {
    // Google's consent form (UMP), shown to the users it applies to (the EU).
    ConsentInformation.instance.requestConsentInfoUpdate(
      ConsentRequestParameters(),
      () => ConsentForm.loadAndShowConsentFormIfRequired((error) {}),
      (error) {},
    );
  }
  MobileAds.instance.initialize();
}

/// AdBanner: an AdMob banner (Google's test banner while showsTestAd).
class FullAdBanner extends StatefulWidget {
  const FullAdBanner({
    super.key,
    this.width,
    this.height,
    required this.showsTestAd,
    this.iOSAdUnitID,
    this.androidAdUnitID,
  });

  final double? width;
  final double? height;
  final bool showsTestAd;
  final String? iOSAdUnitID;
  final String? androidAdUnitID;

  @override
  State<FullAdBanner> createState() => _FullAdBannerState();
}

class _FullAdBannerState extends State<FullAdBanner> {
  static const AdRequest request = AdRequest();

  BannerAd? _anchoredBanner;
  AdWidget? adWidget;

  /// This platform's ad unit: Google's test banner while showsTestAd, else the widget's (null while unset).
  String? get adUnitId {
    final isAndroid = Platform.isAndroid;
    if (widget.showsTestAd) {
      return isAndroid ? 'ca-app-pub-3940256099942544/6300978111' : 'ca-app-pub-3940256099942544/2934735716';
    }
    final id = isAndroid ? widget.androidAdUnitID : widget.iOSAdUnitID;
    return id == null || id.isEmpty ? null : id;
  }

  @override
  void initState() {
    super.initState();
    if (!adMobSupported || adUnitId == null) return;
    SchedulerBinding.instance.addPostFrameCallback((_) {
      _createAnchoredBanner(context);
    });
  }

  @override
  void dispose() {
    super.dispose();
    _anchoredBanner?.dispose();
  }

  @override
  Widget build(BuildContext context) {
    if (!adMobSupported) {
      return SizedBox(width: widget.width, height: widget.height);
    }
    var loadingText = 'Ad Loading... \n\n';
    if (adUnitId == null) {
      loadingText = 'Set the ${Platform.isAndroid ? 'Android' : 'iOS'} Ad Unit ID of this AdBanner, or turn on Show Test Ads in Settings > AdMob.';
    } else if (widget.showsTestAd) {
      loadingText +=
          'If this takes a long time, you may have to check whether the ad is '
          'being covered from a parent widget. For example, a larger width than '
          'the device screen size or a large border radius encompassing the ad banner '
          'may stop ads from loading.\n\n'
          'If a full-width banner is desired for your app, leave the width and '
          'height of the AdBanner widget empty. AdBanner will automatically '
          'match the size of the banner to the device screen.';
    }

    return SizedBox(
      width: widget.width,
      height: widget.height,
      child: _anchoredBanner != null && adWidget != null
          ? Container(
              alignment: Alignment.center,
              width: _anchoredBanner!.size.width.toDouble(),
              height: _anchoredBanner!.size.height.toDouble(),
              child: adWidget,
            )
          : Container(
              color: Colors.black,
              alignment: Alignment.center,
              child: Padding(
                padding: const EdgeInsets.all(8.0),
                child: Text(
                  loadingText,
                  style: const TextStyle(
                    fontSize: 10.0,
                    color: Colors.white,
                  ),
                ),
              ),
            ),
    );
  }

  Future _createAnchoredBanner(BuildContext context) async {
    // A side the widget doesn't fix (unset, or across the room: infinite) is the adaptive banner's.
    final width = widget.width != null && widget.width!.isFinite ? widget.width : null;
    final height = widget.height != null && widget.height!.isFinite ? widget.height : null;
    final AdSize? size = width != null && height != null
        ? AdSize(
            height: height.toInt(),
            width: width.toInt(),
          )
        : await AdSize.getLargeAnchoredAdaptiveBannerAdSizeWithOrientation(
            Orientation.portrait,
            (width ?? MediaQuery.sizeOf(context).width).truncate(),
          );

    if (size == null) {
      debugPrint('Unable to get size of anchored banner.');
      return;
    }

    final BannerAd banner = BannerAd(
      size: size,
      request: request,
      adUnitId: adUnitId!,
      listener: BannerAdListener(
        onAdLoaded: (ad) {
          debugPrint('$BannerAd loaded.');
          if (mounted) {
            setState(() => _anchoredBanner = ad as BannerAd);
          }
        },
        onAdFailedToLoad: (ad, error) {
          debugPrint('$BannerAd failedToLoad: $error');
          ad.dispose();
        },
        onAdOpened: (Ad ad) => debugPrint('$BannerAd onAdOpened.'),
        onAdClosed: (Ad ad) => debugPrint('$BannerAd onAdClosed.'),
      ),
    );
    await banner.load();

    adWidget = AdWidget(ad: banner);
    if (mounted) {
      setState(() {});
    }
    return;
  }
}
