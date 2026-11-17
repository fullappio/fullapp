# Porte T6 · Canevas de référence

Pour chaque cas (un widget, un réglage), l'image que Flutter dessine (`flutter test`, golden) est comparée à l'image
du canevas Rust, à la même taille logique et au même rapport de pixels. Phase 5 de PLAN_MIGRATION.md. Objectif : 100 %.

## Ce que contient ce dossier

| Chemin | Rôle | Gardé dans git |
|---|---|---|
| `test/canvas_test.dart` | dessine chaque cas avec Flutter et l'écrit dans `refs/` | oui |
| `refs/<widget>/<cas>.png` | les références (480 × 320 px pour la plupart : 240 × 160 dp à ×2) | oui |
| `pubspec.yaml` | celui du code généré, plus `flutter_test` et `test_fonts/` | oui (réécrit à l'export, identique) |
| `run.sh` | toutes les étapes | oui |
| `lib/` | le code généré par l'application pour le projet des cas (+ `lib/t6_cases.dart`, la liste) | non, réécrit |
| `test_fonts/` | les polices de google_fonts, voir plus bas | non, réécrit |

Les cas sont écrits en Rust : `cases()` dans `src/canvas_t6.rs`. Chaque cas est une page d'un même projet (pas
d'app bar, pas de zone sûre), sa racine est le widget du cas. La référence est donc **ce que l'application exportée
montre** : la page générée par le générateur de code (`codegen::all_files`), dans un `MaterialApp` au thème clair comme
le `main.dart` généré, avec son `FFAppState`.

## Lancer

```sh
golden/canvas/run.sh              # export des cas, polices, flutter test --update-goldens, comparaison
golden/canvas/run.sh --compare    # comparaison seulement (références déjà là)
```

Variables : `FLUTTER` (défaut `~/development/flutter/bin/flutter`, testé avec 3.38.9), `PUB_CACHE`, `T6_OUT` (dossier
de sortie, défaut `target/t6`). Les étapes, une par une :

1. `cargo test canvas_t6_export -- --ignored` : écrit `lib/` et `pubspec.yaml`.
2. Polices dans `test_fonts/` (run.sh) : le code généré écrit `GoogleFonts.inter(…)` (styles Body / Label) et
   `GoogleFonts.interTight(…, w600)` (Display / Headline / Title). google_fonts les prend dans les assets quand
   `allowRuntimeFetching = false`, par nom de fichier. `Inter-{Regular,SemiBold,Bold}.ttf` viennent de `assets/` :
   ce sont les polices du canevas, et leurs SHA-256 sont exactement ceux que google_fonts 6.3.3 télécharge.
   `InterTight-{Regular,SemiBold,Bold}.ttf` n'existent pas dans `assets/` : run.sh les télécharge à l'adresse de
   google_fonts 6.3.3 (`fonts.gstatic.com/s/a/<sha256>.ttf`) et vérifie l'empreinte. Aucun texte n'est dessiné avec la
   police de test (Ahem).
3. `cd golden/canvas && flutter pub get && flutter test --update-goldens` : écrit `refs/`. Le rendu est
   déterministe (un `flutter test` sans `--update-goldens` repasse au vert). Deux réglages du banc de test : l'image est
   prise au rapport de pixels de la vue (`RenderRepaintBoundary.toImage(pixelRatio: 2)`, un `Finder` donnerait du ×1)
   et `debugDisableShadows = false` (flutter_test dessine sinon les ombres pleines, sans flou).
4. `T6_OUT=… cargo test canvas_t6::tests::canvas_t6 -- --ignored --exact --nocapture` : dessine chaque page avec le
   canevas, compare, imprime les tableaux. (`cargo test canvas_t6 -- --ignored --nocapture` fait l'export et la
   comparaison ensemble.)

Le canevas est dessiné comme l'éditeur le dessine : `screen::draw_screen` avec cadre, barre d'état et zone sûre
coupés, sur un écran de la taille logique du cas (type bureau : coins carrés), `Renderer` à l'échelle 1, egui à
`pixels_per_point = 2`, puis les maillages egui rastérisés sur le CPU (`audit::rasterize`, le même que les captures
d'audit). Ce rastériseur arrondit par troncature : le fond du canevas a des pixels à ±1, sans effet sous la tolérance.

Sorties dans `$T6_OUT` : `canvas/<widget>/<cas>.png` (images du canevas), `diff/<widget>/<cas>.png` (carte des
différences), `t6.md` (les deux tableaux ci-dessous).

## Lire les scores

- **Pixels** : % des pixels identiques à 16 près (sur 255, par canal), sur toute l'image.
- **Contenu** : le même calcul, seulement sur les pixels qui ne sont pas le fond de la page (`Primary Background`)
  dans l'une ou l'autre image. Bien plus sévère : un texte décalé d'un pixel y tombe presque à 0.
- **Mise en page** : les couleurs de la référence qui couvrent au moins 40 pixels (aplats, cœurs des glyphes) ;
  chaque pixel des deux images va à la plus proche (à 24 près) ou au fond ; pour chaque couleur, les régions
  (morceaux à ≤ 10 px en largeur et ≤ 2 px en hauteur réunis : les lettres d'un mot ensemble, les lignes séparées) et
  leurs boîtes ; chaque boîte cherche sa meilleure IoU dans l'autre image, pondérée par sa surface, dans les deux
  sens. Insensible à l'anticrénelage, sensible aux positions et tailles : un texte décalé de 3 px garde ≈ 70 %.

Carte des différences : référence | canevas | différences. Dans la troisième, la référence pâlie, en rouge les pixels
au-delà de la tolérance (plus saturé = plus loin), en vert les boîtes de la référence, en magenta celles du canevas.

## Chiffres de départ (17/11/2026, canevas de `dedae41`)

| Widget | Cas | Pixels | Contenu | Mise en page |
|---|---:|---:|---:|---:|
| container | 9 | 99.3 | 97.4 | 98.5 |
| common (Padding, Align) | 4 | 93.4 | 27.1 | 41.9 |
| row | 8 | 100.0 | 100.0 | 100.0 |
| column | 7 | 98.3 | 94.7 | 92.7 |
| stack | 3 | 100.0 | 100.0 | 100.0 |
| text | 10 | 93.9 | 25.4 | 41.7 |
| **tous** | 41 | 97.4 | 73.2 | 78.5 |

| Widget | Cas | Pixels | Contenu | Mise en page |
|---|---|---:|---:|---:|
| container | size | 100.0 | 100.0 | 100.0 |
| container | fill_custom | 100.0 | 100.0 | 100.0 |
| container | radius | 99.9 | 99.6 | 100.0 |
| container | border | 100.0 | 100.0 | 100.0 |
| container | border_radius | 99.8 | 99.2 | 100.0 |
| container | padding_child | 100.0 | 100.0 | 100.0 |
| container | align_child | 100.0 | 100.0 | 100.0 |
| container | shadow | 100.0 | 100.0 | 86.9 |
| container | circle | 94.2 | 77.8 | 100.0 |
| common | padding_text | 98.6 | 8.5 | 67.6 |
| common | padding_row | 100.0 | 100.0 | 100.0 |
| common | align_center | 87.5 | 0.0 | 0.0 |
| common | align_end | 87.5 | 0.0 | 0.0 |
| row | main_start | 100.0 | 100.0 | 100.0 |
| row | main_center | 100.0 | 100.0 | 100.0 |
| row | main_space_between | 100.0 | 100.0 | 100.0 |
| row | main_space_evenly | 100.0 | 100.0 | 100.0 |
| row | cross_start | 100.0 | 100.0 | 100.0 |
| row | cross_end | 100.0 | 100.0 | 100.0 |
| row | spacing | 100.0 | 100.0 | 100.0 |
| row | expanded | 99.9 | 99.8 | 99.7 |
| column | main_start | 100.0 | 100.0 | 100.0 |
| column | main_center | 100.0 | 100.0 | 100.0 |
| column | main_space_around | 99.8 | 98.3 | 98.3 |
| column | cross_center | 100.0 | 100.0 | 100.0 |
| column | cross_end | 100.0 | 100.0 | 100.0 |
| column | spacing | 100.0 | 100.0 | 100.0 |
| column | expanded | 88.1 | 64.4 | 50.6 |
| stack | top_left | 100.0 | 100.0 | 100.0 |
| stack | center | 100.0 | 100.0 | 100.0 |
| stack | bottom_end | 100.0 | 100.0 | 100.0 |
| text | body_medium | 98.7 | 8.7 | 69.4 |
| text | label_small | 98.5 | 8.5 | 30.4 |
| text | title_large | 97.4 | 15.4 | 49.1 |
| text | headline_medium | 93.4 | 20.3 | 36.3 |
| text | sizes | 95.4 | 10.0 | 39.4 |
| text | weights | 91.2 | 7.8 | 24.4 |
| text | align_center | 90.6 | 5.0 | 17.3 |
| text | align_end | 90.4 | 4.1 | 17.6 |
| text | wrap | 90.4 | 85.3 | 62.6 |
| text | max_lines_ellipsis | 92.8 | 89.0 | 70.8 |

## Les plus grands écarts

Mesures en pixels physiques (×2) sauf mention, lignes d'encre relevées sur les images.

1. **Texte : hauteur de ligne et espacement des lettres (tous les textes).** Les styles du thème généré sont des
   `GoogleFonts.inter(…)` avec `inherit: true` : sous le `Material` du `Scaffold`, ils héritent du `DefaultTextStyle`
   de Material 3, `bodyMedium` = `height: 1.43, letterSpacing: 0.25`. Relevé dans le test (style effectif du
   `RichText`) : `Inter_regular size=14 height=1.43 ls=0.25`, paragraphe de 78.3 × 20.0 dp pour « Hello World ». Le
   canevas pose les lignes à la hauteur de la police (Inter : (2728 + 680) / 2816 = 1.21, soit 17 dp à 14 px) et sans
   espacement : `text/wrap`, haut des lignes 9 / 49 / 89 / 129 dans Flutter, 6 / 40 / 74 / 108 dans le canevas (pas de
   40 contre 34) ; la première ligne est plus haute de 3 px, les suivantes dérivent. L'espacement change aussi les
   coupures : `text/align_center` coupe après « over » dans Flutter, après « the » dans le canevas. C'est la
   première cause des scores texte ; à décider : le canevas reproduit l'héritage Material 3 (c'est ce que l'app
   montre), ou le code généré cesse d'hériter.
2. **Texte : police des titres.** Display / Headline / Title sont `GoogleFonts.interTight(fontWeight: w600)` dans le
   code ; le canevas n'a pas Inter Tight (ni dans `assets/`, ni chargée) et dessine Inter Bold. `text/headline_medium`
   : encre de 3 à 444 dans Flutter, de 3 à 473 dans le canevas (≈ 15 dp de plus sur 15 lettres), plus grasse.
3. **Texte : Max Lines et Ellipsis ignorés.** `text/max_lines_ellipsis` : 2 lignes et « dog,… » dans Flutter, les 4
   lignes entières dans le canevas.
4. **Texte : alignement dans une colonne étirée.** `text/align_center`, `text/align_end` : Flutter donne au texte la
   largeur de la colonne (`CrossAxisAlignment.stretch`) et centre / aligne à droite chaque ligne (lignes de 23–457,
   37–442, 100–379) ; le canevas laisse les lignes à gauche (0–473, 1–419, 1–189).
5. **Texte : graisse par-dessus un style du thème (côté code généré, pas canevas) — corrigé.** Dans la première
   référence, « SemiBold 600 », « Bold 700 » et le réglage Bold restaient en Regular : `override(fontWeight: …)` du
   thème généré était un `copyWith` qui gardait la famille `Inter_regular`, où google_fonts n'a chargé qu'une graisse.
   Confirmé dans une app macOS (`flutter build macos`, google_fonts en ligne) : seuls `Inter_regular` et
   `InterTight_600` étaient téléchargés, w500 / w600 / w700 / Bold dessinés en Regular, Title Large w700 et w300 en
   SemiBold. Le `override` généré repasse maintenant par `GoogleFonts.getFont` quand la graisse, le style ou la
   famille change (FlutterFlow passe `font: GoogleFonts.inter(fontWeight: …)` pour la même chose). La référence
   `text/weights` montre désormais SemiBold et Bold (Inter-SemiBold.ttf, Inter-Bold.ttf) ; son score passe de
   91.2 / 7.8 / 24.4 à 90.6 / 6.6 / 25.0 (le canevas les dessinait déjà en gras ; l'écart restant est celui de
   l'interligne, point 1).
6. **Flex : Expanded dans une Column.** `column/expanded` (30 dp fixe, puis flex 1 et flex 2, hauteur 100 chacun) :
   Flutter partage les 130 dp libres 1 : 2 (bleu-vert de 30 à 73 dp, orange de 73 à 160) ; le canevas garde la hauteur
   propre du premier (30 → 130) et donne le reste au second (130 → 160). Dans une Row, le même cas est juste
   (`row/expanded` 99.7).
7. **Align autour d'un widget dans une Column de largeur Auto.** `common/align_center`, `common/align_end` : l'`Align`
   prend toute la largeur offerte, la Column devient aussi large que la page et la boîte se centre (ou va à droite) ;
   le canevas mesure l'Align à la taille de son enfant, rien ne bouge (score 0). Le placement dans une Column plus
   large est déjà juste (`Renderer::draw`, colonne : `align_self`) ; c'est la mesure qui manque.
8. **Container : forme cercle ignorée.** `container/circle` : disque dans Flutter, carré dans le canevas.
9. Petits écarts : l'ombre (`container/shadow`, tous les pixels sous la tolérance, mais l'ombre du canevas est plus
   ramassée, boîtes à 87 %) ; les bords à une position non entière (`column/main_space_around`, 6.67 dp) que Flutter
   anticrénèle et que le canevas arrondit.

Conteneurs, Row, Stack, Padding : exacts au pixel près (hors anticrénelage des coins). L'écart se concentre sur le
texte (métriques et police), puis sur deux règles de mise en page (Expanded en colonne, Align qui s'étend).
