# module/build/src/setting/integration/admob.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
INTEGRATIONS › AdMob as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
06-integrations/07-admob): « Enable AdMob », the folding « Ad Requests » card (Show Test Ads, on by default; the
GDPR consent dialog at launch; child-directed; under the age of consent; Ad content filtering G / PG / T / MA)
and « API Keys » (the iOS and Android app keys).

The settings are `admob.*`; turning AdMob off keeps them, as the original. Where the original can't go back to
« Unset » once a rating is chosen, FullApp's box has a « × » that does. The exported app: google_mobile_ads, the
app keys in AndroidManifest.xml and Info.plist (admob_page::patch_admob), the request configuration and
the test ads in main.dart's adMobInitialize (widgets::embed), the consent form at launch.
```
