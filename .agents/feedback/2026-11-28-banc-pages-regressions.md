---
date: 2026-11-28
type: bogue
cible: golden/page (banc des pages), rendu du canevas
statut: fait
---

## Observation

`golden/page/run.sh --compare` donne 88,8 % des boîtes (2 657/2 992) ; la base `main` en a 100 % sur les pages de
`baseline.tsv`. 20 pages par appareil reculent. Le résultat est le même à `bd5259cd` : la vague 5 n'y est pour rien.

## Contexte

Validation finale de la refonte (vague 5) : le banc des pages ne tournait plus depuis le 27/11 au soir (portes réduites
pendant les lots).

## Causes vues (non corrigées)

- Libellé de TextField dessiné avec la police de repli `FlutterTest` au lieu d'Inter : hauteur 48 au lieu de 53
  (ai_small/yes, tasks, rendez_vous) et tout ce qui suit descend (travel_app, sample : ListView 9 à 25 dp plus haut).
- Nœuds absents du canevas : colonnes racines (online_actions, custom_sample), ComponentRef et ConditionalBuilder
  (vocostar index, onboard05, SettingsUser, UserLibrary, UserUpload, UserClone).
- vocostar UserRecord* : 20 dp de plus en hauteur (zone sûre ou barre de navigation).
- vocostar UserVocals : une ListView horizontale de 40 dp devenue 382 dp.
- Les identifiants des projets intégrés (sample, custom_sample) sont décalés d'environ 20 par rapport aux références :
  plus d'identifiants sont pris avant de construire le projet.

## Action proposée

Bissecter entre b8226b72 et bd5259cd (`golden/page/run.sh --compare`, `PAGES_ONLY=tasks,custom_sample`) pour trouver
le lot de chaque cause, corriger, puis revérifier contre `baseline.tsv` sans la réécrire.

## Critère de vérification

`golden/page/run.sh --compare` redonne les chiffres de `baseline.tsv` (100 % sur ces pages).

## Résultat (28/11)

La refonte n'y est pour rien : la base `main` b8226b72 donne déjà 88,8 % (2 657/2 992), exactement comme ff55457c ;
7400dabc, 2bb50bdc et 56dfe841 aussi. Les références (`golden/page/ref/`) dataient du 19/11 (8e179fe9) ; depuis, sur
`main`, les projets de test, l'export et le canevas ont changé sans que le banc soit relancé. Cause de chaque recul :

- **Colonnes racines absentes (online_actions), identifiants décalés (custom_sample, sample), ComponentRef absents,
  vocostar UserRecord\* (+20 dp), UserVocals (ListView 40 → 382)** : références d'un autre projet.
  `online_actions.json` (fff17f67, 21/11) et `vocostar.json` (b0ab0827, d085073e, c35efb96, 20-21/11) ont été refaits,
  `kitchen_sink` prend plus d'identifiants. Corrigé : références refaites par l'app actuelle.
- **Banc cassé par l'export de `main`** (`gate/pages_bench.rs`) : `pagesBenchApp()` enveloppait chaque ligne de
  `main()` même dans un bloc (vocostar ne compilait plus : `try { }; }`) ; l'écran de démarrage (4 s, sans Navigator)
  et `FirebaseAnalyticsObserver` (lève sans app Firebase) empêchaient d'ouvrir les pages ; `logFirebaseEvent` levait
  dans On Page Load ; la feuille Markdown (`ThemeData(useMaterial3: false)` sans géométrie de texte) échouait sur
  l'assertion de flutter_markdown avant l'erreur de mise en page attendue de kitchen_sink. Corrigé dans la copie du banc.
- **TextField 48 au lieu de 53** (ai_small, tasks, rendez_vous, online_actions, puis tout ce qui suit dans travel_app et
  sample), **ChoiceChips 4 à 14 dp plus bas** (travel_app, sample, rendez_vous), **TabBar 46 au lieu de 48**
  (online_actions) : changements voulus du canevas sur `main` — 1cb61618 et cf52e714 (parité « Widgets ») dessinent
  le canevas exact comme celui de FlutterFlow (densité compacte -8, puces 4/2 sans cible de 48, TabBar Material 2 quand
  Material 3 est éteint), test `the_canvas_lays_fields_and_tiles_out_in_material_2`. L'app exportée, elle, a sur un
  téléphone la densité standard et Material 3. Non corrigé : décision ouverte,
  `2026-11-28-canevas-compact-contre-app.md`. La police `FlutterTest` du libellé n'y est pour rien (Roboto des deux
  côtés).
- **vocostar** : ses actions et états importés le 21/11, `2026-11-28-banc-pages-vocostar-actions.md`.

Avec les corrections du banc et les références refaites : medica, tiny, kitchen_sink et custom_sample sont aux chiffres
de `baseline.tsv` ; avec en plus les trois réglages du canevas (essayés puis retirés), les dix projets autres que
vocostar y étaient tous (2 022/2 022).
