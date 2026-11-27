# Porte T6 · Canevas de référence

Pour chaque cas (un widget, un réglage), l'image que Flutter dessine (`flutter test`, golden) est comparée à l'image
du canevas Rust, à la même taille logique et au même rapport de pixels, et la boîte de chaque widget que Flutter met en
page est comparée à celle du canevas (score **boîtes**, conception § 3.10). Phase 5 de PLAN_MIGRATION.md. Objectif :
100 % ; une famille de widgets n'est faite que lorsque ses cas sont à 100 % en boîtes (conception § 3.11).

## Ce que contient ce dossier

| Chemin | Rôle | Gardé dans git |
|---|---|---|
| `test/canvas_test.dart` | dessine chaque cas avec Flutter et l'écrit dans `ref/` | oui |
| `ref/<widget>/<cas>.png` | les références (480 × 320 px pour la plupart : 240 × 160 dp à ×2) | oui |
| `ref/<widget>/<cas>.boxes.json` | la boîte de chaque nœud dans Flutter (format plus bas) | oui |
| `pubspec.yaml` | celui du code généré, plus `flutter_test` et `test_font/` | oui (réécrit à l'export, identique) |
| `run.sh` | toutes les étapes | oui |
| `lib/` | le code généré par l'application pour le projet des cas (+ `lib/t6_cases.dart`, la liste) | non, réécrit |
| `test_font/` | les polices de google_fonts, voir plus bas | non, réécrit |

Les cas sont écrits en Rust : `cases()` dans `src/canvas_t6.rs`. Chaque cas est une page d'un même projet (pas
d'app bar, pas de zone sûre), sa racine est le widget du cas. La référence est donc **ce que l'application exportée
montre** : la page générée par le générateur de code (`codegen::all_files`), dans un `MaterialApp` au thème clair comme
le `main.dart` généré, avec son `FFAppState`.

Deux séries : la première (41 cas : container, common, row, column, stack, text), puis `layout_cases()`, 54 cas
**sans texte** de la famille 1 (Container, Row, Column, Flex, Stack, Wrap, Spacer, Divider, VerticalDivider), faits
de Containers colorés pour isoler la mise en page du moteur de texte :

| Groupe | Cas |
|---|---|
| `flex_row` | main_end, main_space_around, cross_center, cross_stretch, min_size (Main Axis Size min, centrée), flexible, flex_mix (Expanded et Flexible mêlés), spacing_between, align_self, intrinsic_stretch (IntrinsicHeight + stretch), nested |
| `flex_column` | main_end, main_space_between, main_space_evenly, cross_stretch, min_size, flexible, flex_mix, fill_width (largeur Fill), spacing_between, nested |
| `flex` | horizontal, vertical (le widget Flex) |
| `stack_align` | aligned_children (enfants placés par leur Align : l'export n'écrit pas de Positioned), sized (Stack de 200 × 120), fill_child |
| `wrap` | start, center, end, space_between, space_evenly, cross_center, cross_end, vertical |
| `box` | max_constraints, min_constraints, padding_align, border_padding (bordure + padding), fill_width, nested_padding, auto_in_row (Container sans taille dans une Row) |
| `divider` | in_column, in_column_indent (hauteur, épaisseur, retraits), in_row, in_row_line_width, vertical_in_row, vertical_in_column |
| `spacer` | in_row, row_flex, in_column, with_expanded |
| `scroll` | column, row (défilantes), nested (Row défilante dans une Column défilante) |

Les nœuds d'un cas sont numérotés de façon stable (le i-ième cas, compté de 0 : (i + 1) × 1000, puis + 1, + 2… parents
d'abord) et chacun a son id pour Testing Key : l'export l'entoure de `KeyedSubtree(key: ValueKey('<id>'))`, sans effet
sur l'image. Les nouveaux cas s'ajoutent à la fin pour garder les ids des autres.

**Plateforme** (décision 2 de la phase 5) : un cas dessiné sur un iPhone est rendu par Flutter avec
`TargetPlatform.iOS`, tous les autres avec Android (`debugDefaultTargetPlatformOverride`, écrit par cas dans
`lib/t6_cases.dart`). Tous les cas sont aujourd'hui dessinés sur l'appareil « T6 » de type bureau (taille du cas, coins
carrés, sans cadre) : tous sont Android, la plateforme par défaut de `flutter test`. Rendre la plateforme explicite n'a
changé aucune référence (les 41 images, identiques octet pour octet).

## Lancer

```sh
golden/canvas/run.sh              # export des cas, polices, flutter test --update-goldens, comparaison
golden/canvas/run.sh --check      # pareil, mais flutter test sans --update-goldens : les références doivent revenir
golden/canvas/run.sh --compare    # comparaison seulement (références déjà là)
```

Variables : `FLUTTER` (défaut `~/development/flutter/bin/flutter`, testé avec 3.38.9), `PUB_CACHE`, `T6_OUT` (dossier
de sortie, défaut `target/t6`) et `T6_DUMP` (boîtes écrites d'avance par `--layout-dump`, voir « Boîtes »). Les
étapes, une par une :

1. `cargo test -p fullapp-build canvas_t6_export -- --ignored` : écrit `lib/` et `pubspec.yaml`.
2. Polices dans `test_font/` (run.sh) : le code généré écrit `GoogleFonts.inter(…)` (styles Body / Label) et
   `GoogleFonts.interTight(…, w600)` (Display / Headline / Title). google_fonts les prend dans les assets quand
   `allowRuntimeFetching = false`, par nom de fichier. `Inter-{Regular,SemiBold,Bold}.ttf` viennent de `assets/` :
   ce sont les polices du canevas, et leurs SHA-256 sont exactement ceux que google_fonts 6.3.3 télécharge.
   `InterTight-{Regular,SemiBold,Bold}.ttf` n'existent pas dans `assets/` : run.sh les télécharge à l'adresse de
   google_fonts 6.3.3 (`fonts.gstatic.com/s/a/<sha256>.ttf`) et vérifie l'empreinte. Aucun texte n'est dessiné avec la
   police de test (Ahem). Emoji : `flutter test` n'a pas de police de secours ; run.sh télécharge
   `TwemojiMozilla.ttf` (Twemoji Mozilla 0.7.0, empreinte vérifiée) et le test la charge sous les noms de secours
   `Inter` et `InterTight` de `GoogleFonts.inter()` / `interTight()` : les emoji d'un texte du thème sont dessinés avec
   elle, et le canevas prend le même fichier dans le banc (cas `language_selector/flag`, `text/emoji`). Pourquoi pas
   Noto : celle de google_fonts est COLRv1 seulement, que le Skia de skia-safe ne peint pas (glyphes vides), et la
   CBDT n'est pas peinte par CoreText ; la COLRv0 l'est partout, donc les références sont les mêmes sur le Mac et
   sous Linux.
3. `cd golden/canvas && flutter pub get && flutter test --update-goldens` : écrit `ref/`, les images et les
   boîtes (`tester.getRect(find.byKey(ValueKey('<id>')))` pour chaque nœud). Le rendu est déterministe (un
   `flutter test` sans `--update-goldens` repasse au vert : il compare les images et le texte des `.boxes.json`). Deux réglages du banc de test : l'image est
   prise au rapport de pixels de la vue (`RenderRepaintBoundary.toImage(pixelRatio: 2)`, un `Finder` donnerait du ×1)
   et `debugDisableShadows = false` (flutter_test dessine sinon les ombres pleines, sans flou).
4. `T6_OUT=… cargo test -p fullapp-build gate::canvas_t6::tests::canvas_t6 -- --ignored --exact --nocapture` : dessine chaque page avec le
   canevas, compare, imprime les tableaux. (`cargo test -p fullapp-build canvas_t6 -- --ignored --nocapture` fait l'export et la
   comparaison ensemble.)

Le canevas est dessiné comme l'éditeur le dessine : `screen::draw_screen` avec cadre, barre d'état et zone sûre
coupés, sur un écran de la taille logique du cas (type bureau : coins carrés), `Renderer` à l'échelle 1, egui à
`pixels_per_point = 2`, puis les maillages egui rastérisés sur le CPU (`audit::rasterize`, le même que les captures
d'audit). Ce rastériseur arrondit par troncature : le fond du canevas a des pixels à ±1, sans effet sous la tolérance.

Sorties dans `$T6_OUT` : `canvas/<widget>/<cas>.png` (images du canevas), `diff/<widget>/<cas>.png` (carte des
différences), `boxes/<widget>/<cas>.json` (les boîtes du canevas, au format du dump), `t6.md` (les tableaux : par
famille, par widget, par cas, et les pires boîtes de chaque cas).

## Lire les scores

- **Boîtes** : boîtes du canevas à ±0,5 dp de celles de Flutter (x, y, largeur et hauteur), sur le nombre de nœuds ;
  « 92.9 (26/28) » = 26 nœuds sur 28. Voir « Boîtes » plus bas.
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

## Chiffres de départ (17/11/2026, canevas de `c057d9d`)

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

## Boîtes

### Format

Les références et les dumps du canevas ont le format de `layout/dump.rs` (conception § 3.10) : un tableau JSON, un
objet par boîte, rectangle en dp depuis le coin haut gauche de la page.

```json
[
  {"id": 85000, "kind": "Row", "rect": [0.0, 0.0, 240.0, 40.0]},
  {"id": 85002, "kind": "Divider", "rect": [40.0, 12.0, 0.0, 16.0]}
]
```

`id` = l'id du nœud (nombre, ou texte), `kind` = son `Kind` (`Container`, `Row`…), `rect` = `[x, y, largeur, hauteur]`
(ou un objet `{x, y, w, h}` / `{left, top, width, height}`), `role` (dump du canevas seulement) = `outer` (une enveloppe
de `Gen::node_inner` : Padding, Align…), `own` (la boîte du widget) ou `wrapper` (une boîte de sa composition). Côté
Flutter, la boîte d'un nœud est la première boîte de rendu sous son `KeyedSubtree` : avec l'Align, le Padding et le
SizedBox que l'export écrit autour du widget (Expanded n'est qu'une donnée du parent). Côté canevas, pour chaque id, la
plus grande des boîtes `outer` / `own` (elle contient les autres). Le comparateur (`parse_boxes`, `compare_boxes` dans
`src/canvas_t6.rs`) lit les deux.

### Source des boîtes du canevas

Depuis l'étape 8 (conception § 3.19), le canevas n'a plus qu'un moteur : ses boîtes sont le dump du moteur exact
(`layout::dump`, appelé par `exact_dump` dans `src/canvas_t6.rs`) ; un fichier `$T6_DUMP/<widget>/<cas>.json` (écrit
par `--layout-dump`) le remplace s'il existe. (Jusqu'à l'étape 7, sans `FULLAPP_EXACT_CANVAS=1`, c'étaient les
`Placed` de l'ancien canevas : les chiffres « interrupteur coupé » plus bas en viennent.)

```sh
golden/canvas/run.sh --compare                         # boîtes du moteur exact
T6_DUMP=<dossier> golden/canvas/run.sh --compare       # boîtes d'un dump écrit d'avance
```

### Chiffres de départ (17/11/2026, canevas de `646b2c1`, boîtes des `Placed`)

| Famille | Cas | Boîtes | Pixels | Contenu | Mise en page |
|---|---:|---:|---:|---:|---:|
| 1 (sans texte) | 84 | **79.9** (278/348) | 95.3 | 84.2 | 85.1 |
| avec texte | 11 | **17.4** (4/23) | 94.3 | 23.8 | 44.1 |

| Widget | Cas | Boîtes | Pixels | Contenu | Mise en page |
|---|---:|---:|---:|---:|---:|
| container | 9 | 100.0 (12/12) | 99.3 | 97.4 | 98.5 |
| common | 4 | 40.0 (4/10) | 93.4 | 27.1 | 41.9 |
| row | 8 | 100.0 (32/32) | 100.0 | 100.0 | 100.0 |
| column | 7 | 92.9 (26/28) | 98.3 | 94.7 | 92.7 |
| stack | 3 | 100.0 (9/9) | 100.0 | 100.0 | 100.0 |
| text | 10 | 19.0 (4/21) | 93.8 | 25.3 | 41.8 |
| flex_row | 11 | 85.5 (47/55) | 94.5 | 84.4 | 84.4 |
| flex_column | 10 | 94.0 (47/50) | 96.6 | 93.3 | 94.3 |
| flex | 2 | 50.0 (4/8) | 95.8 | 71.4 | 66.7 |
| stack_align | 3 | 60.0 (6/10) | 95.8 | 91.3 | 95.7 |
| wrap | 8 | 41.1 (23/56) | 83.4 | 57.7 | 58.9 |
| box | 7 | 52.9 (9/17) | 86.8 | 58.1 | 60.6 |
| divider | 6 | 83.3 (20/24) | 98.3 | 81.7 | 87.7 |
| spacer | 4 | 100.0 (18/18) | 100.0 | 99.9 | 99.9 |
| scroll | 3 | 100.0 (21/21) | 100.0 | 100.0 | 100.0 |
| **tous** | 95 | 76.0 (282/371) | 95.2 | 77.2 | 80.4 |

Les cas de la famille 1 sous 100 % en boîtes, et pourquoi (Flutter → canevas, x,y l × h en dp) :

1. **Align (`align_self`)** — `common/align_center`, `common/align_end`, `flex_row/align_self`,
   `stack_align/aligned_children`, `stack_align/sized` : l'Align prend toute la place offerte (240 × 40 dans la
   Column, 40 × 160 dans la Row, 240 × 160 dans la Stack, qui grandit avec lui) ; le canevas mesure l'Align à la
   taille de l'enfant, et le `Placed` n'en garde pas le gain.
2. **Stretch** — `flex_row/cross_stretch` : Flutter étire les enfants à 160 de haut, même ceux de hauteur fixe ; le
   canevas les laisse à 45. `flex_column/cross_stretch` : les enfants de largeur fixe passent à 240 dans Flutter, pas
   dans le canevas (40, 80).
3. **Wrap** — interligne (`runSpacing`) pris égal à l'espacement (Wrap de 88 de haut au lieu de 80, deuxième ligne à
   48 au lieu de 40) ; `alignment` (center, end, space_between, space_evenly), `crossAxisAlignment` et la direction
   verticale ignorés (`wrap/vertical` : 110 × 136 en deux colonnes dans Flutter, 224 × 88 en lignes dans le canevas).
4. **Container sans taille** — `box/max_constraints` : Flutter remplit ses contraintes (120 × 80), le canevas 0 × 0 ;
   `box/min_constraints` : minimum ignoré (100 × 160 → 40 × 20) ; `box/auto_in_row` : avec un enfant, son Align prend
   toute la hauteur de la Row (60 × 160, la Row 240 × 160), le canevas l'ajuste à l'enfant (60 × 60).
5. **Bordure + padding** — `box/border_padding` : Flutter ajoute la bordure au padding (enfant à 16,16 128 × 68), le
   canevas non (10,10 140 × 80).
6. **Divider dans une Row** — `divider/in_row` : largeur 0 dans Flutter (largeur non bornée) ; le canevas lui donne le
   reste de la Row (200) et pousse la boîte suivante au bord. Avec Line Width 60 (`in_row_line_width`), 60.
7. **Flex dans une Column** — `column/expanded` (vu plus haut) ; `flex_column/flexible` : un Flexible de 300 de haut est
   ramené à sa part (65) dans Flutter, pas dans le canevas.
8. **Flex vertical** — `flex/vertical` : la Flex verticale de Flutter prend toute la hauteur (40 × 160) et centre ses
   enfants (à partir de 20) ; le canevas lui donne la hauteur de son contenu (120) et les met en haut.

Avec texte : hauteurs de ligne et largeurs des paragraphes (héritage Material 3, voir plus haut), presque toutes les
boîtes `Text` sont fausses, et avec elles les boîtes qui les entourent.

## Étape 3, restes : dessin et texte du moteur commun (`paint_cases`, bloc 600)

Quinze cas dans `ref/paint/` : clips arrondi et ovale d'un Container (Clip Content), opacité de groupe (un Container
et son enfant à 50 %, un texte à 40 %), transformations (animations de chargement de page **au repos**, l'état de
l'app après `pumpAndSettle` : Rotate 1/8 de tour d'un Container et de son enfant, Scale 1,5 × 0,8, Move 30, 20, un
texte tourné), AutoSizeText (qui rétrécit, qui tient, sur deux lignes, bloqué au minimum) et GradientText (linéaire
gauche → droite, haut → bas, radial). Les images du canevas sont désormais dessinées en mode Exact (`preview: true`,
comme les boîtes), sans effet sur les cas des étapes précédentes (toujours 100,0 / 99,9 / 99,6).

| Cas | Boîtes avant (canevas actuel) | Boîtes | Pixels | Contenu | Mise en page |
|---|---:|---:|---:|---:|---:|
| clip_rrect | 100.0 (2/2) | 100.0 (2/2) | 100.0 | 100.0 | 100.0 |
| clip_oval | 100.0 (2/2) | 100.0 (2/2) | 100.0 | 100.0 | 100.0 |
| opacity_group | 100.0 (2/2) | 100.0 (2/2) | 100.0 | 100.0 | 100.0 |
| opacity_text | 50.0 (1/2) | 100.0 (2/2) | 100.0 | 100.0 | 100.0 |
| rotate | 33.3 (1/3) | 100.0 (3/3) | 100.0 | 100.0 | 100.0 |
| scale | 33.3 (1/3) | 100.0 (3/3) | 100.0 | 100.0 | 100.0 |
| move | 0.0 (0/1) | 100.0 (1/1) | 100.0 | 100.0 | 100.0 |
| rotate_text | 0.0 (0/2) | 100.0 (2/2) | 100.0 | 100.0 | 100.0 |
| autosize_shrinks | 50.0 (1/2) | 100.0 (2/2) | 100.0 | 100.0 | 99.9 |
| autosize_fits | 50.0 (1/2) | 100.0 (2/2) | 100.0 | 100.0 | 99.6 |
| autosize_lines | 50.0 (1/2) | 100.0 (2/2) | 100.0 | 100.0 | 100.0 |
| autosize_min | 100.0 (2/2) | 100.0 (2/2) | 100.0 | 100.0 | 99.9 |
| gradient_ltr | 0.0 (0/1) | 100.0 (1/1) | 100.0 | 100.0 | 97.3 |
| gradient_ttb | 50.0 (1/2) | 100.0 (2/2) | 100.0 | 100.0 | 96.6 |
| gradient_radial | 0.0 (0/1) | 100.0 (1/1) | 100.0 | 100.0 | 96.1 |
| **paint** | 51.7 (15/29), pixels 92.7 | **100.0 (29/29)** | **100.0** | **100.0** | **99.3** |

Interrupteur allumé, les 110 cas des étapes 3 et de ces restes : boîtes 100 % (400/400), pixels 100,0, contenu 99,9,
mise en page 99,6. La mise en page sous 100 des dégradés vient des bords des glyphes colorés (le score de mise en page
range chaque pixel à la couleur du thème la plus proche ; un dégradé passe par des couleurs intermédiaires).

## Étape 4 · famille 2 (`family2_cases`, bloc 200)

57 cas, un dossier par widget : Icon, IconButton, ToggleIcon, Button, Card, RichText, Badge, Image, CircleImage,
AspectRatio, Blur, Transform, Tooltip, MouseRegion, Draggable, DragTarget, Form (conception § 3.15).

| Groupe | Cas |
|---|---|
| `icon` | sizes (24, 40 avec padding, 16), row, centered |
| `icon_button` | default (40), large_border (64, bord 2, rayon 32), percent (25 % = 60), row |
| `toggle_icon` | on, off_small (icône éteinte de 18 : min 40, cible 48), large (40 : 56), row |
| `button` | default (largeur Auto), fixed (160 × 50), short (« OK » : min 64), fill, icon, icon_trailing (+ iconPadding), low (hauteur 30 < 48), padding (+ padding extérieur), elevation_border, in_row, long_text (deux lignes dans 140) |
| `card` | child, padding (+ rayon, élévation), stretch (Column étirée), in_row |
| `rich_text` | spans, styled (Title Large gras, italique souligné, taille 20), wrap_center, max_lines_spacing (Max Lines 2, espacement et interligne du RichText) |
| `badge` | alone, on_icon, top_start (position topStart, padding), hidden (Show Badge éteint) |
| `image` | fixed, natural (120 × 80), width_only, fill_width, tall_in_row (+ Contain de hauteur 40), too_big (dans 80 × 50), radius |
| `circle_image` | default (80), percent (30 % = 72) |
| `aspect_ratio` | in_column (2), in_row (0,75), sixteen_nine (16/9 écrit 1.778) |
| `blur` | backdrop, filtered (ImageFiltered), off (l'enfant seul) |
| `transform` | scale (1,5), rotate (30°) : la boîte de l'enfant est celle que mesure `getRect` après la transformation |
| `tooltip`, `mouse_region`, `draggable`, `drag_target`, `form` | child (et `drag_target/empty` : le Container de repli) |

Images : `golden/canvas/image/t6_wide.png` (120 × 80) et `t6_tall.png` (60 × 90), chemins relatifs à la caisse ;
l'export du banc les copie dans `assets/images/` (ignoré) et le test Flutter attend leur décodage (`precacheImage`).
Le test charge aussi `MaterialIcons-Regular.otf` du SDK (sans elle, flutter_test dessine un carré par glyphe ; aucune
référence existante ne change). Les spans d'un RichText ne sont pas des widgets : pas de clé ni de boîte.

Interrupteur coupé (canevas actuel, `Placed`) puis allumé (`FULLAPP_EXACT_CANVAS=1`, dump du moteur exact) ; les
colonnes d'image sont celles de l'interrupteur allumé :

| Widget | Cas | Boîtes (coupé → allumé) | Pixels | Contenu | Mise en page |
|---|---:|---:|---:|---:|---:|
| icon | 3 | 100.0 (10/10) → **100.0 (10/10)** | 99.8 | 84.2 | 90.1 |
| icon_button | 4 | 80.0 (8/10) → **100.0 (10/10)** | 99.7 | 96.9 | 98.5 |
| toggle_icon | 4 | 20.0 (2/10) → **100.0 (10/10)** | 99.9 | 87.4 | 73.2 |
| button | 11 | 39.1 (9/23) → **100.0 (23/23)** | 99.8 | 98.6 | 98.1 |
| card | 4 | 87.5 (14/16) → **100.0 (16/16)** | 99.8 | 98.9 | 95.0 |
| rich_text | 4 | 50.0 (4/8) → **100.0 (8/8)** | 100.0 | 100.0 | 98.3 |
| badge | 4 | 0.0 (0/11) → **100.0 (11/11)** | 99.5 | 82.2 | 99.8 |
| image | 7 | 93.3 (14/15) → **100.0 (15/15)** | 99.1 | 97.1 | 97.1 |
| circle_image | 2 | 25.0 (1/4) → **100.0 (4/4)** | 99.3 | 94.2 | 96.8 |
| aspect_ratio | 3 | 77.8 (7/9) → **100.0 (9/9)** | 100.0 | 100.0 | 100.0 |
| blur | 3 | 100.0 (9/9) → **100.0 (9/9)** | 97.8 | 88.2 | 72.8 |
| transform | 2 | 83.3 (5/6) → **100.0 (6/6)** | 96.1 | 61.4 | 55.3 |
| tooltip | 1 | 100.0 (3/3) → **100.0 (3/3)** | 100.0 | 100.0 | 100.0 |
| mouse_region | 1 | 100.0 (3/3) → **100.0 (3/3)** | 100.0 | 100.0 | 100.0 |
| draggable | 1 | 100.0 (3/3) → **100.0 (3/3)** | 100.0 | 100.0 | 100.0 |
| drag_target | 2 | 60.0 (3/5) → **100.0 (5/5)** | 98.0 | 50.5 | 50.0 |
| form | 1 | 50.0 (2/4) → **100.0 (4/4)** | 100.0 | 100.0 | 100.0 |
| **famille 2** | 57 | 65.1 (97/149) → **100.0 (149/149)** | 99.4 | 92.2 | 91.4 |

Pixels restants : le flou (Blur) et la transformation (Transform) ne sont pas dessinés par le canevas exact ; le glyphe
des icônes vient de la police de l'éditeur (décalé d'un pixel environ) ; l'ombre de l'élévation (Badge, Card) est
celle d'egui ; `drag_target/empty` montre dans l'image du canevas l'indice du builder (le banc dessine en mode
Builder, les boîtes viennent du mode Exact).

## Étape 5 · défilement (`scroll_cases()`, bloc 300)

28 cas, sans texte sauf les onglets du TabBar (conception § 3.16). Les widgets qui ont Flex 1 à l'ajout (GridView,
StaggeredView, PageView, TabBar) sont posés dans une Column, comme sur une page (l'`Expanded` de l'export hors d'un
Flex est une erreur de Flutter).

| Groupe | Cas |
|---|---|
| `list` | vertical, spacing, start_end_spacing, apply_to_start_end, horizontal, horizontal_in_container, in_column, expanded_no_shrink (Shrink Wrap off dans un Expanded), row_items, start_at_end (offset de départ non nul : l'export saute à la fin) |
| `grid` | two_columns, three_columns, end_spacing, horizontal, in_column (Flex 0, rétréci à son contenu) |
| `staggered` | two_columns, three_columns (MasonryGridView, flutter_staggered_grid_view 0.7.0) |
| `page_view` | default, initial_page (page 1 : offset non nul), no_margin_expanding (points ExpandingDots en haut), vertical |
| `tab_bar` | default, initial_bottom (onglet 1 au départ, barre en bas) |
| `carousel` | infinite (page 10000 + 1), centered_first (sans défilement infini, centré) ; sans agrandissement |
| `scroll_more` | column_in_expanded, row_in_column, list_in_scrolling_column |

Le banc : `canvas_test.dart` trouve aussi les clés hors scène (`skipOffstage: false`, un élément sorti de la vue mais
construit) ; `t6_cases.dart` ne liste que les nœuds dont l'export écrit la clé (pas les onglets d'un TabBar) et que
Flutter construit (pas les pages non montrées d'un PageView ou d'un TabBar, ni les éléments d'un Carousel hors de la
vue). Les 95 références d'avant reviennent octet pour octet ; `pubspec.yaml` gagne carousel_slider,
flutter_staggered_grid_view et smooth_page_indicator.

Chiffres (17/11/2026), interrupteur coupé (`Placed` de l'ancien canevas) → allumé (`FULLAPP_EXACT_CANVAS=1`, dump) :

| Widget | Cas | Boîtes avant | Boîtes après | Pixels avant | Pixels après |
|---|---:|---:|---:|---:|---:|
| list | 10 | 43.1 (25/58) | **100.0** (58/58) | 57.0 | 100.0 |
| grid | 5 | 27.3 (9/33) | **100.0** (33/33) | 46.8 | 99.6 |
| staggered | 2 | 60.0 (9/15) | **100.0** (15/15) | 90.0 | 99.8 |
| page_view | 4 | 77.8 (14/18) | **100.0** (18/18) | 78.1 | 100.0 |
| tab_bar | 2 | 40.0 (4/10) | **100.0** (10/10) | 62.8 | 65.6 |
| carousel | 2 | 50.0 (6/12) | **100.0** (12/12) | 85.9 | 100.0 |
| scroll_more | 3 | 86.4 (19/22) | **100.0** (22/22) | 82.5 | 100.0 |
| **étape 5** | 28 | 51.2 (86/168) | **100.0** (168/168) | 65.8 | 97.5 |

Tous les cas (123) avec l'interrupteur : 100 % (539/539). `tab_bar/initial_bottom` reste bas en pixels : l'image du
canevas est dessinée en mode Builder, où un TabBar montre l'onglet actif de l'éditeur (0, comme l'ancien canevas) et
non l'Initial Tab Index ; ses boîtes (dump, mode Exact) sont justes.

## Étape 7 · le reste des widgets (`rest_cases()`, bloc 500)

26 cas (conception § 3.18), famille « 7 (the rest) » du rapport ; `form/spacing`, `placeholder/child` et
`signature/sized` sont comptés avec leur étape (4, 5 et 6). Les widgets de paquets sont testés pour leur **boîte
extérieure** : seuls quand le paquet se dessine sous `flutter test`, sinon (vues de plate-forme, FFI, réseau, shaders,
PDF : pdfx lève `PlatformNotSupportedException` sous Linux) par les tests unitaires de `src/layout/reserved.rs`. Les
composants des cas (`T6 Plain`, `T6 Slotted`, ids 599 000 et 599 100) sont ajoutés au projet du banc ; les emplacements
d'une instance (`PlaceholderWidget` enfants d'un `ComponentRef`) n'ont pas de clé et sortent de la liste des nœuds.

| Groupe | Cas |
|---|---|
| `progress_bar` | circular (diamètre 120), circular_small (60, sans texte), linear (hauteur 12) |
| `timer` | default (son texte, Headline Small) |
| `signature` | sized (160 × 80) |
| `barcode` | qr (120 × 120) |
| `chart` | line (200 × 120) |
| `calendar` | fixed_weeks (février 2020, six semaines, lignes de 30) |
| `place_picker` | default (le bouton de ses options) |
| `embed` | ad_banner, chat_page (hauteur 100), mux_aspect (sans hauteur : `AspectRatio` 16/9) |
| `chat` | preview (ChatPreview, deux lignes) |
| `form` | spacing (Spacing 10) |
| `conditional_builder` | if (la première branche) |
| `flippable_card` | front (la face avant ; la face arrière, tournée de champ par sa perspective, a une `getRect` nulle) |
| `sticky_header` | in_scroll (dans une Column défilante) |
| `expandable` | collapsed, expanded (Initially Expanded) |
| `swipeable_stack` | one_card |
| `markdown`, `html` | expanded (Flex 1 dans une Column étirée) |
| `component` | instance, slot (un emplacement rempli) |
| `custom_widget` | missing (un widget absent du projet) |
| `placeholder` | child |
| `lottie` | sized (100 × 100) |
| `language_selector` | default |
| `data_table` | rows (DataTable de Material) |

Chiffres (17/11/2026, Linux), interrupteur coupé (`Placed` de l'ancien canevas) → allumé (`FULLAPP_EXACT_CANVAS=1`,
dump). Les images de référence de ces cas sont faites sous Linux : elles seront refaites sur le Mac à la fusion (seule
référence des pixels), les colonnes d'image changeront donc ; leurs boîtes valent pour les deux (les écarts de texte
entre Linux et macOS sont de l'ordre du millième de dp).

| Widget | Cas | Boîtes (coupé → allumé) | Pixels | Contenu | Mise en page |
|---|---:|---:|---:|---:|---:|
| progress_bar | 3 | 100.0 (6/6) → **100.0 (6/6)** | 99.7 | 94.1 | 98.9 |
| timer | 1 | 0.0 (0/2) → **100.0 (2/2)** | 100.0 | 100.0 | 100.0 |
| signature (sized) | 1 | 0.0 (0/2) → **100.0 (2/2)** | 100.0 | 100.0 | 100.0 |
| barcode | 1 | 100.0 (2/2) → **100.0 (2/2)** | 84.5 | 44.4 | 56.9 |
| chart | 1 | 100.0 (2/2) → **100.0 (2/2)** | 99.6 | 99.4 | 98.4 |
| calendar | 1 | 0.0 (0/2) → **100.0 (2/2)** | 93.6 | 5.8 | 19.3 |
| place_picker | 1 | 100.0 (2/2) → **100.0 (2/2)** | 97.5 | 87.9 | 97.3 |
| embed | 3 | 100.0 (6/6) → **100.0 (6/6)** | 56.7 | 20.6 | 32.8 |
| chat | 1 | 100.0 (2/2) → **100.0 (2/2)** | 91.7 | 81.5 | 88.0 |
| form (spacing) | 1 | 25.0 (1/4) → **100.0 (4/4)** | 100.0 | 100.0 | 100.0 |
| conditional_builder | 1 | 33.3 (1/3) → **100.0 (3/3)** | 100.0 | 100.0 | 100.0 |
| flippable_card | 1 | 100.0 (3/3) → **100.0 (3/3)** | 100.0 | 100.0 | 100.0 |
| sticky_header | 1 | 40.0 (2/5) → **100.0 (5/5)** | 100.0 | 100.0 | 100.0 |
| expandable | 2 | 28.6 (2/7) → **100.0 (7/7)** | 99.9 | 95.2 | 98.5 |
| swipeable_stack | 1 | 100.0 (3/3) → **100.0 (3/3)** | 100.0 | 100.0 | 100.0 |
| markdown | 1 | 100.0 (2/2) → **100.0 (2/2)** | 77.2 | 4.8 | 7.4 |
| html | 1 | 100.0 (2/2) → **100.0 (2/2)** | 90.4 | 3.2 | 7.5 |
| component | 2 | 80.0 (4/5) → **100.0 (5/5)** | 100.0 | 100.0 | 100.0 |
| custom_widget | 1 | 0.0 (0/2) → **100.0 (2/2)** | 100.0 | 100.0 | 100.0 |
| placeholder | 1 | 33.3 (1/3) → **100.0 (3/3)** | 100.0 | 100.0 | 100.0 |
| lottie | 1 | 100.0 (2/2) → **100.0 (2/2)** | 59.0 | 0.0 | 0.0 |
| language_selector | 1 | 100.0 (2/2) → **100.0 (2/2)** | 99.3 | 96.4 | 93.9 |
| data_table | 1 | 50.0 (1/2) → **100.0 (2/2)** | 84.6 | 80.0 | 9.6 |
| **famille 7** (sans form, placeholder, signature) | 26 | 71.0 (44/62) → **100.0 (62/62)** | 90.2 | 70.7 | 71.9 |
| **les 29 cas** | 29 | 64.8 (46/71) → **100.0 (71/71)** | | | |

Tous les cas (256) avec l'interrupteur : boîtes **100 % (857/857)**. Les pixels bas sont ceux du contenu réservé,
dessiné comme avant par l'ancien canevas dans la boîte exacte : le texte de Markdown et HTML (non analysé), les
remplaçants `FFEmbed`, le calendrier, la table et le code-barres ; `lottie/sized` (l'animation réseau ne se charge pas
sous `flutter test`, Flutter ne dessine rien, le canevas son repère).

## Étape 7, suite · le contenu réservé (`reserved_cases()` bloc 700, `markdown_cases()` bloc 800, `table_cases()` bloc 900)

Le contenu des widgets de paquets est désormais dessiné par le nouveau moteur (conception § 3.18, « Contenu réservé ») :
plus rien n'est dessiné par l'ancien canevas. Le banc change sur trois points, sans toucher aux références existantes :

- **Polices de `flutter test`** : une famille que le test ne charge pas (Roboto, la police par défaut de Material ; une
  police de plate-forme) est dessinée par le canevas avec `FlutterTest`, la police de test du moteur (`FlutterTest.ttf`,
  extraite de `runtime/test_font_data.cc`), comme `flutter test` la dessine (`layout::text::app::set_test_fonts`) ; les
  textes Material se comparent donc à la même mise en page des deux côtés.
- **Réseau factice** : `canvas_test.dart` installe des `HttpOverrides` ; `https://t6.fullapp.test/<fichier>` sert
  `image/<fichier>`, toute autre adresse répond 404 ; le canevas fait de même pendant le banc (`media::set_test_network`),
  sans rien télécharger. `image/t6_lottie.json` est un petit fichier Lottie (rectangle arrondi plein, cercle tracé).
- `T6_ONLY=<widget>,…` ne compare que ces widgets ; `script/t6_nouveaux_cas.sh '<widget>/<cas>' …` fait les références
  des seuls nouveaux cas (une expression `--name`).

Nouveaux cas (42, PNG faits sous Linux, à refaire sur le Mac ; leurs boîtes valent pour les deux) :

| Bloc | Cas |
|---|---|
| 700 | chat/preview_wraps ; barcode/code128_text, ean13_text, data_matrix, pdf417, aztec ; swipeable_stack/three_cards ; flippable_card/both_faces ; chart/bar, pie, line_grid, titles, legend, labels ; media/network_image ; lottie/network_file ; audio/default |
| 800 | markdown/headings, inline, lists, blocks, plain ; html/headings, inline, lists, blocks |
| 900 | calendar/monday, no_navigation, outside_hidden, week_view, two_months, week_numbers, booked_styles, header_hidden ; data_table/widths, one_column ; paginated_data_table/default, selectable, pages, dividers, min_width, not_paginated |

`lottie/sized` (adresse lottie.host) : sa référence est à refaire sur le Mac, le réseau factice répondant 404 (message de
l'`ErrorWidget`) au lieu d'une erreur réseau ; le canevas dessine déjà ce message.

Chiffres (Linux, interrupteur allumé), avant = 4e7ad17 avec le même banc, après = cette branche. Pixels, contenu, mise en
page :

| Cas | Pixels | Contenu | Mise en page |
|---|---:|---:|---:|
| barcode/qr | 84.5 → **99.7** | 44.4 → 98.4 | 56.9 → 94.3 |
| calendar/fixed_weeks | 93.4 → **97.8** | 7.0 → 42.3 | 20.3 → 62.3 |
| chart/line | 99.6 → **100.0** | 99.4 → 100.0 | 98.4 → 100.0 |
| chat/preview | 91.5 → **99.2** | 81.2 → 98.2 | 87.1 → 95.9 |
| data_table/rows | 84.1 → **98.7** | 79.2 → 90.7 | 10.7 → 83.2 |
| embed/ad_banner | 69.0 → 73.1 | 0.9 → 13.9 | 1.9 → 100.0 |
| embed/chat_page | 38.2 → **99.0** | 5.2 → 97.4 | 3.2 → 96.0 |
| embed/mux_aspect | 63.0 → **99.3** | 56.2 → 99.2 | 88.0 → 95.1 |
| html/expanded | 90.2 → **99.3** | 3.1 → 92.6 | 6.8 → 80.3 |
| language_selector/default | 99.2 → **99.9** | 96.3 → 99.4 | 93.9 → 99.8 |
| lottie/sized | 59.0 → **99.2** | 0.0 → 98.0 | 0.0 → 80.4 |
| markdown/expanded | 76.7 → **98.6** | 4.8 → 93.9 | 8.5 → 92.8 |
| place_picker/default | 97.5 → **99.1** | 87.9 → 95.5 | 97.8 → 93.3 |
| progress_bar/circular | 99.1 → **99.4** | 87.7 → 91.6 | 98.2 → 99.5 |
| progress_bar/circular_small | 99.9 → **100.0** | 95.7 → 100.0 | 98.4 → 100.0 |
| progress_bar/linear | 100.0 → **100.0** | 99.4 → 100.0 | 100.0 → 100.0 |
| les autres (composants, conditional_builder, flippable_card, sticky_header, swipeable_stack, expandable, timer, custom_widget) | inchangés (99.4 à 100) | | |
| **famille 7, les 26 cas d’avant** | 90.1 → **98.5** (99.5 sans ad_banner) | 67.8 → 89.5 | 71.2 → 94.4 |

Tous les cas de la famille 7 (68, nouveaux compris) : boîtes 100 % (169/169), pixels 99.1 ; chaque cas ≥ 97.8 en
pixels sauf `embed/ad_banner` (73.1). Celui-ci, refait sur le Mac après le chantier C (export `FlutterFlowAdBanner`), est
la boîte vide que l'app dessine quand `Platform.isAndroid` et `Platform.isIOS` sont faux : sous `flutter test`, `Platform`
est l'OS hôte (`debugDefaultTargetPlatformOverride` ne le change pas) ; le canevas émule un téléphone, où l'app montre la
boîte noire de chargement avant l'annonce : il dessine celle-ci. `embed/chat_page` compare l'`FFChat` du chantier C. Tous les cas (298) : boîtes **100 % (964/964)**. Effet des polices de test hors de la
famille : credit_card_form/default 95.9 → 99.5 (son label Roboto). Les contenus bas qui restent (calendar, expandable,
timer) viennent du texte Inter des références refaites sur le Mac (rendu macOS), pas de la mise en page.

Hors banc, faute de pouvoir les dessiner sous `flutter test` comme dans l'app (raisons dans la conception § 3.18) :
VideoPlayer et vidéo d'un Media Display, YouTube, WebView, Google Map, PdfViewer, Rive, shaders ; leurs boîtes restent en
tests unitaires de `src/layout/reserved.rs`.
## Étape 8 (bascule)

L'interrupteur « Exact Layout (beta) » et `FULLAPP_EXACT_CANVAS` n'existent plus : le moteur exact est le canevas
(éditeur, aperçu, captures, `--layout-dump`, ce banc). Chiffres (17/11/2026, Linux, `golden/canvas/run.sh --compare`) :
**boîtes 100 % (857/857) sur 256 cas**, pixels 98,7, contenu 91,1, mise en page 92,4 — identiques à ceux de l'étape 7
avec l'interrupteur allumé (aucune référence changée).

Après la fusion avec le contenu réservé (« Étape 7, suite ») : plus aucun dessin de l'ancien canevas ; **boîtes 100 %
(964/964) sur 298 cas** (Linux, `--compare`), pixels 99,5, contenu 93,5, mise en page 94,7 ; famille 7 : 68 cas, 169/169,
pixels 99,2. Aucune référence changée ; les PNG des 42 nouveaux cas (blocs 700, 800, 900) restent à refaire sur le Mac.

## Image qui ne charge pas (`image_error_cases()`, bloc 1200)

Une image réseau en erreur est, dans l'app en debug (l'aperçu, ce banc), le `_debugBuildErrorWidget` d'`Image` :
`Stack(center)` de `Positioned.fill(Placeholder(color: 0xCF8D021F))` et `Padding(4) › FittedBox › Text('$error')`
(`HTTP request failed, statusCode: 404, <url>`), qui n'a pas la taille de l'image ; avec un `errorBuilder` (Show Error
Image on Failure d'une Image), l'icône `broken_image_outlined` centrée. Le réseau factice répond 404 aux fichiers qu'il
ne sert pas. `canvas_test.dart` laisse passer cette erreur (`NetworkImageLoadException`, que l'app écrit dans la
console sans s'arrêter) et elle seule. Cas : `image/network_404`, `image/network_404_icon`, `static_map/not_served`
(l'adresse Mapbox, non servie), `media/network_404`. Boîtes 100 % ; PNG faits sous Linux, à refaire sur le Mac.
