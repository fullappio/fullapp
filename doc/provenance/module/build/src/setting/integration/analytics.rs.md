# module/build/src/setting/integration/analytics.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
INTEGRATIONS › Google Analytics as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/
flutterflow/06-integrations/05-google-analytics): « Enable Google Analytics », then the folding « Automatically
Log Events » card and its four switches, each with its ⓘ.

The settings are `ga.enabled`, `ga.page_view`, `ga.action_start`, `ga.actions` and `ga.auth`; turning Analytics off
keeps the four, as the original. The exported app logs with firebase_analytics (`export_*`): a screen_view per
page shown (the navigator's observer), « WIDGET_TRIGGER » when a widget's actions start, « WIDGET_ACTION » for each
action, the authentication events.
```
