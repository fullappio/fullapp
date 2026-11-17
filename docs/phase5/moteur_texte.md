# Phase 5 · Étape 2 : le moteur de texte (SkParagraph)

`src/text_engine/` met le texte en page comme Flutter 3.38.9 : SkParagraph de Skia m143 (skia-safe 0.91), réglé comme
le moteur de Flutter, derrière l'interface de la mise en page (`layout::text::{TextEngine, ShapedText, TextLines}`).
Les règles de TextPainter / RenderParagraph restent dans `layout/prim/paragraph.rs` ; les tests passent par elles.
Rien n'est encore branché sur le canevas (étape 3).

## Ce que fait le moteur

- `skia::SkiaTextEngine::new(EngineConfig { fallback, default_families })` : la collection de polices de
  `txt::FontCollection::CreateSktFontCollection` — gestionnaire par défaut de la plateforme (CoreText sur macOS) avec
  la famille par défaut `.AppleSystemUIFont` (`GetDefaultFontFamilies`), gestionnaire « dynamique » (FontLoader, où
  google_fonts enregistre ses fichiers), gestionnaire d'assets (polices du pubspec), police de secours activable.
- `register_font(famille, octets)` (FontLoader), `register_asset_font`, `load_google_font(store, famille, graisse,
  italique)` → `("Inter_600", ["Inter"])`, exactement ce que fait `GoogleFonts.inter(fontWeight: w600)` dans l'app.
- `shape(&ParagraphSpec)` construit le paragraphe comme `ParagraphBuilderSkia::TxtToSkia` : style de paragraphe tiré du
  style racine (le premier span), struts décodés comme `decodeStrut` (désactivés si tous les champs sont nuls), styles
  de texte comme `pushStyle` (familles `[fontFamily, ...fallback]`, hauteur imposée si `height ≠ 0`, demi-interligne
  non hérité, ombres en sigma `convertRadiusToSigma`), et les trois réglages imposés : **hinting coupé, tabulations
  remplacées, rounding hack coupé**. Cache par contenu du spec ; chaque paragraphe garde ses mises en page par largeur
  (float32, comme `ui.Paragraph.layout`).
- `TextLines` : taille, lignes, lignes de base, débordement de `maxLines`, boîtes des espaces réservés.
  `LineMetrics.height = round(ascent + descent)` comme `Paragraph::computeLineMetrics` (lib/ui/text/paragraph.cc),
  pas la hauteur de ligne de SkParagraph (elles diffèrent avec `TextHeightBehavior`).
- La poignée de dessin (`TextLines::as_any`) est un `skia::SkiaLines` : `raster(échelle)` dessine le paragraphe dans
  une image RGBA prémultipliée (mise en cache par échelle, marge autour des lignes pour les débordements de glyphes et
  les ombres, `origin` en pixels logiques) à transformer en texture egui ; `boxes_for_range` (`getBoxesForRange`) et
  `line_ranges_utf16` (`getLineNumberAt`) servent aux tests et plus tard à la sélection.

## Polices : celles de l'app

L'export écrit `GoogleFonts.<famille>(…)` avec google_fonts **6.3.3**. Dans l'app, ce paquet choisit la variante la
plus proche (`_closestMatch`), télécharge `https://fonts.gstatic.com/s/a/<sha256>.ttf`, vérifie longueur et SHA-256,
et l'enregistre sous `<Famille>_<variante>`. `fonts.rs` refait la même chose avec la même table :
`google_fonts.bin`, générée par `golden/text/google_fonts_table.py` depuis le paquet 6.3.3 : **toutes** les familles
de `GoogleFonts.asMap()` que l'export accepte (1 709 familles, 6 472 fichiers ; 300 Ko en binaire, les empreintes
SHA-256 en font l'essentiel ; autre version = relancer le script).

**Téléchargées et mises en cache, pas embarquées** : les fichiers font des gigaoctets (dépôt et binaire). Ils arrivent au
premier usage, **en arrière-plan** pour le canevas (la police de secours dessine le texte en attendant, puis le texte
est remis en page à l'arrivée : `fonts::generation`), bloquants pour les tests et le dump, dans `~/Library/Caches/flowcraft-studio/google_fonts/<sha256>.ttf`, vérifiés comme google_fonts les
vérifie ; le cache est adressé par contenu, donc épinglé par construction. Inter 400/600/700 sont les
`assets/Inter-*.ttf` de l'éditeur, **identiques octet pour octet** à ceux de google_fonts 6.3.3 : toujours disponibles
hors ligne, et ce sont eux que la référence Flutter utilise. Caractères absents des polices : police de secours de la
plateforme (CoreText sur macOS, comme l'app sur iOS ; Android choisirait autrement).

## Construction hors ligne

skia-safe 0.91 avec ses fonctions par défaut + `textlayout` est une combinaison précompilée (`pdf-textlayout`) : le
script de construction télécharge une archive de 13 Mo depuis GitHub (ninja n'est pas installé, Skia ne peut pas être
compilé ici). L'archive est gardée dans
`~/Library/Caches/flowcraft-studio/skia/skia-binaries-fab0a5adad3361364d3e-aarch64-apple-darwin-pdf-textlayout.tar.gz`
(SHA-256 `ee94efb0262c7f66689586d85233911a0ded3698a7e4efe83f66d3102c0f3b77`). Sans réseau :

```sh
SKIA_BINARIES_URL='file:///Users/<moi>/Library/Caches/flowcraft-studio/skia/skia-binaries-{key}.tar.gz' cargo build
```

(`{key}` est remplacé par le script ; les crates viennent du cache de cargo comme d'habitude.) Pour remplir ce cache
sur une autre machine : une construction en ligne laisse l'archive dans
`target/<profil>/build/skia-bindings-*/out/.cache/` ; ou la télécharger depuis
`https://github.com/rust-skia/skia-binaries/releases/download/0.91.0/`.

## Référence et tests

`golden/text/flutter_ref` (`flutter test test/metrics_test.dart`, Flutter 3.38.9, police de secours coupée comme
dans `flutter test`) écrit `flutter.json` (les 48 cas de l'essai, inchangés) et `flutter_settings.json` (33 cas de
plus : tabulations, wordSpacing, échelle de texte, struts, plusieurs spans, décalage d'alignement, minWidth,
relayouts, appariement des graisses, TextHeightBehavior, largeurs fractionnaires). `src/text_engine/tests.rs` les
compare **à l'égalité exacte** (pas de tolérance) via `text_painter_layout` : **48/48 et 33/33 identiques**. Un test
par réglage de Flutter montre ce qu'il vaut (rounding hack : `frac_w75.6` change ; hinting et tabulations : sans effet
avec Inter et CoreText — CoreText donne à la tabulation l'espace d'Inter, qui n'a pas de U+0009 —, vérifiés sur le
style).

**Une référence par système.** Les glyphes sont mis à l'échelle par la plateforme (CoreText sur macOS, FreeType sous
Linux) : les nombres diffèrent d'environ 1e-4 px (« Hello World » : 75,58809 sur macOS, 75,58676 sous Linux), pour
Flutter comme pour le moteur. Sur macOS, la référence reste `flutter.json` / `flutter_settings.json` ; ailleurs, le
banc écrit `flutter.<os>.json` / `flutter_settings.<os>.json` (`flutter.linux.json`…) et les tests prennent ceux du
système où ils tournent. L'affirmation reste « identique à Flutter sur le même système » : sous Linux (Flutter 3.38.9,
même banc), **48/48 et 33/33 identiques** aussi. Sous Linux, la tabulation n'a pas de glyphe (FreeType suit la cmap
d'Inter) : y remplacer les tabulations change `tab_14_w300` et `tab_14_inf`, le test le vérifie ; le hinting reste
sans effet.

## Coûts

Mesurés dans l'app (macOS arm64, `CARGO_INCREMENTAL=0`) :

| | sans le moteur | moteur non appelé (état actuel) | moteur appelé (mise en page + image + police) |
|---|---|---|---|
| binaire debug | 54,8 Mo | 65,4 Mo (+10,6) | 70,7 Mo (+15,8) |
| binaire release | 43,4 Mo | 43,4 Mo (+0 : l'éditeur de liens l'élimine) | 59,8 Mo (+16,5) |

Construction : archive de 13 Mo téléchargée une fois ; avec l'archive en cache, skia-bindings + skia-safe coûtent
≈ 5 s (skia-safe 2,5 s, skia-bindings 0,8 s, script 1,7 s) d'une construction debug propre de ≈ 2 min 30. Polices :
aucun octet ajouté au dépôt ni au binaire (Inter y est déjà) ; la table fait 27 Ko de source. Mise en page à chaud
≈ 9 µs par paragraphe (mesure de l'essai).

## Points ouverts

- Style racine : `ParagraphSpec::root` (le `TextSpan` racine d'un RichText) donne le style de paragraphe ; sans lui,
  le premier span, comme pour `Text`.
- Pas de direction de texte dans le spec (LTR, comme l'export). `GradientText` est un `ShaderMask` au-dessus du texte
  blanc (conception § 3.14), pas un style du spec.
- Struts sans famille : dans `flutter test` la famille par défaut est la police de test ; dans l'app c'est la police
  système. Les cas de référence donnent donc une famille au strut.
