import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:google_mobile_ads/google_mobile_ads.dart';

InterstitialAd? _interstitialAd;
Completer<bool>? _interstitialLoaded;
bool _initialized = false;

/// The original's admob util (loadInterstitialAd, showInterstitialAd).
void loadInterstitialAd(String androidAdUnitId, String iosAdUnitId, bool showTestAds) {
  if (kIsWeb) return;
  final loaded = Completer<bool>();
  _interstitialLoaded = loaded;
  final adUnitId = showTestAds
      ? (defaultTargetPlatform == TargetPlatform.iOS ? 'ca-app-pub-3940256099942544/4411468910' : 'ca-app-pub-3940256099942544/1033173712')
      : (defaultTargetPlatform == TargetPlatform.iOS ? iosAdUnitId : androidAdUnitId);
  Future<void>(() async {
    if (!_initialized) {
      await MobileAds.instance.initialize();
      _initialized = true;
    }
    await InterstitialAd.load(
      adUnitId: adUnitId,
      request: const AdRequest(),
      adLoadCallback: InterstitialAdLoadCallback(
        onAdLoaded: (ad) {
          _interstitialAd = ad;
          loaded.complete(true);
        },
        onAdFailedToLoad: (error) {
          debugPrint('Interstitial ad failed to load: $error');
          loaded.complete(false);
        },
      ),
    );
  });
}

Future<bool> showInterstitialAd() async {
  final loaded = await (_interstitialLoaded?.future ?? Future.value(false));
  final ad = _interstitialAd;
  if (!loaded || ad == null) {
    return false;
  }
  _interstitialAd = null;
  await ad.show();
  return true;
}
