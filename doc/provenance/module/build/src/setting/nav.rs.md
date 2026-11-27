# module/build/src/setting/nav.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::*;`

```text
The « App Settings » column, as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
00-colonne): the title, the « Search App Settings... » field with its clear button, then the pages grouped under
GENERAL, PROJECT SETUP, APP SETTINGS, DYNAMIC LINKS, IN APP PURCHASES & SUBSCRIPTIONS and INTEGRATIONS, each group
folded by a click on its title. Only the list scrolls, with a fade where it runs under an edge.

The search keeps the original's rules: case-insensitive substring of the page name (the part found in bold) or of
one of the page's hidden keywords (« fire » finds Firebase and Links); group titles are not searched; a space is
a character like the others. The fold of a group belongs to the group: the original attached it to the position
of the group in the list shown, so a search could show another group folded (a defect not kept).
```

## ligne 34 — `pub const PAGES: &[(&str, &str, char, &[&str])] = &[`

```text
Every page of the column in the original's order (« Best practices » and « Live Activities » take their place
as soon as their section exists), with its Lucide icon (Lucide300.ttf codepoints, matched on the captures) and
the hidden keywords the original's search also looks in (inventory.json, mots_cles_caches; « No results found »
for key, theme, api, android, camera, location, pubspec, lint, member, locale, onboarding, tour, fcm, apns,
testflight, apple, paypal, widget, dart, flutter, branch, general, setting; verification-finale.json: also for gemini,
openai, llm, mapbox and custom code, while « ai » also finds Best practices and OneSignal, « agent » Best practices,
and crashlytics, app check, performance and remote config find Firebase).
```

## ligne 306 — `assert_eq!(names("ai"), ["App Details", "Best practices", "Web Deployment", "Setup", "Braintree", "OneSignal"]…`

```text
verification-finale.json (captures 43 to 54).
```
