# Phase 5 · Essai du moteur de texte (17/11/2026)

Question : un canevas Rust peut-il mettre le texte en page exactement comme Flutter ?

## Ce que fait Flutter (3.38.9, moteur 587c18f873, Skia m143)

- La mise en page du texte est **SkParagraph sur tous les moteurs de rendu** (`txt/src/skia/paragraph_builder_skia.cc`) ;
  Skia ou Impeller ne changent que le dessin des glyphes. Même chose sur macOS, iOS, Android et le web.
- Réglages imposés par Flutter : pas de hinting, tabulations remplacées, « rounding hack » coupé
  (`paragraph_builder_skia.cc:136-138`). Avec les réglages par défaut de SkParagraph, 2 cas sur 45 diffèrent.
- `TextStyle.height` active la hauteur imposée ; `leadingDistribution: even` le demi-interligne ; la hauteur de chaque
  ligne est arrondie au pixel (`modules/skparagraph/src/Run.h:477`).
- Largeur : `TextPainter.width = clamp(maxIntrinsicWidth, minWidth, maxWidth)` ; un texte non aligné à gauche sans
  largeur bornée est remis en page à `maxIntrinsicWidth` (`packages/flutter/lib/src/painting/text_painter.dart`).
- Polices : celles chargées par FontLoader, puis les polices d'assets, puis la police de secours de la plateforme
  (CoreText sur Apple, FreeType sur Android). `flutter test` coupe la police de secours : il ne peut pas servir de
  référence pour les emoji, le chinois, le japonais, le coréen ou l'arabe.

## Résultats (45 cas avec Inter : tailles, graisses, espacements, interlignes, retours à la ligne, maxLines, alignements)

| moteur | mêmes retours à la ligne | largeur à 0,01 près | hauteur à 0,5 près | erreur max largeur / hauteur |
|---|---|---|---|---|
| skia-safe 0.91 (m143), réglages de Flutter | 45/45 | 45/45 | 45/45 | 0 / 0 (identique au bit près) |
| skia-safe 0.157 (m157) | 45/45 | 45/45 | 45/45 | 0 / 0 |
| skia-safe, réglages par défaut | 43/45 | 43/45 | 44/45 | 53,5 / 24 |
| egui 0.33 (le canevas actuel) | 38/45 | 2/45 | 38/45 | 27,2 / 3,5 |

Une vraie app macOS (police de secours active) donne les mêmes 45 résultats ; emoji et arabe identiques ; caractères
chinois, japonais et coréens encore à 1,34 px (police de secours choisie différemment, non résolu).

## Coûts de skia-safe 0.91 (fonction `textlayout`)

Archive précompilée de 13 Mo (avec les fonctions par défaut + `textlayout`), compilation ≈ 11 s, binaire +14 Mo,
mise en page à chaud ≈ 9 µs par paragraphe. Construction hors ligne possible (`SKIA_BINARIES_URL=file://…`).

## Recommandation

skia-safe avec `textlayout`, à la version Skia du Flutter visé, réglé comme `paragraph_builder_skia.cc`, avec les règles
de largeur de TextPainter. Dessin : d'abord chaque paragraphe dans une image Skia affichée comme texture egui (mise en
cache par texte et zoom) ; plus tard, si besoin, les glyphes dans un atlas à nous. Risques : il faut **les mêmes fichiers
de polices** que l'app (elle télécharge ses polices Google au lancement ; l'éditeur n'embarque qu'Inter), la police de
secours dépend de la plateforme, et l'échelle de texte du système n'est pas modélisée.

Le code de l'essai et ses données (hors dépôt) : le dossier `text_spike` du bloc-notes de la session du 17/11 ; `run.sh`
le reconstruit en une minute.
