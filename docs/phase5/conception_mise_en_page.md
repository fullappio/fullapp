# Phase 5 · Moteur de mise en page exact · conception · 17 novembre 2026

Objet : porter le protocole de mise en page de Flutter (contraintes descendantes, tailles montantes, placement par le
parent) dans le canevas Rust, branché sur le registre `src/widgets/`, pour que le canevas place les widgets intégrés
exactement comme Flutter, à froid. Aucune ligne de l'application n'est changée par ce document.

Références : Flutter **3.38.9** du SDK local (`/Users/appmonster/development/flutter`, framework `67323de285`,
Dart 3.10.8). Chemins Flutter relatifs à `packages/flutter/lib/src/`. Lignes de FlowCraft relevées le 17/11 dans
`app/src/` (d'autres agents modifient `render.rs` en ce moment : les numéros peuvent glisser de quelques lignes).

## 0 · En bref

- Aujourd'hui le canevas **mesure de bas en haut** avec une seule borne (`Renderer::size(n, max_w, max_h)`), puis
  **corrige après coup** (étirement, Expanded, « fill ») sans refaire la mise en page de l'enfant, et ré-mesure à
  chaque niveau pendant le dessin. Une vingtaine d'heuristiques imitent les captures du builder FlutterFlow.
- Cible : un **arbre de boîtes primitives** (portage des `RenderObject` de Flutter : ConstrainedBox, Padding, Align,
  Flex, Stack, Wrap, Paragraph…) construit à partir de chaque `Node` par une fonction `build` du registre, qui suit
  la composition écrite par `code()` (le Dart exporté est la source de vérité). Une passe de mise en page, en pixels
  logiques (dp), en `f64`, puis une **liste de dessin** en dp que le canevas egui met à l'échelle du zoom.
- Le texte passe par une interface (`TextEngine`) : egui maintenant, SkParagraph ensuite si l'essai de l'autre agent
  le justifie. La logique de `TextPainter` (largeur `parent`, alignement, ellipsis, maxLines) est portée une fois,
  hors moteur.
- Cohabitation : un widget sans `build` est une feuille « Legacy » mesurée et dessinée par l'ancien code ; un widget
  migré dans un parent ancien est appelé par le nouveau moteur. Interrupteur `exact_canvas` jusqu'à la bascule.
- Chaque étape est gardée par T6 en deux temps : **boîtes** (rectangles par widget, tolérance 0,5 dp) puis **pixels**.
- Estimation : ≈ 12 semaines-personne, 8 à 10 semaines de calendrier avec agents en parallèle ; les familles 1, 2 et
  le défilement (l'essentiel des pages) à 100 % T6-boîtes en ≈ 6 semaines. Risque n° 1 : les métriques du texte.

---

## 1 · Le canevas aujourd'hui

### 1.1 Chaîne d'appel

1. `canvas::editor` (canvas.rs:530) calcule l'appareil et l'échelle `s` (zoom), puis appelle
   `screen::draw_screen` (screen.rs:234) avec `ScreenArgs { viewport: dsize, s, scroll: app.canvas_scroll, … }`.
   Pour un composant : `Renderer::size(&root, dsize.x, f32::INFINITY)` (canvas.rs:549-552) donne la taille du cadre.
2. `draw_screen` dessine le fond, la barre d'état, l'AppBar, la barre de navigation (un composant de barre est mesuré
   par `r.size(&component.root, screen.width(), 240·s)`, screen.rs:394), puis le corps :
   `r.size(a.root, body.width(), body.height())` et `r.draw(a.root, Rect(body.min − scroll, size))`
   (screen.rs:440-452). `out.content_h = size.y` sert au défilement du cadre à la molette (canvas.rs:596-600).
3. `Renderer` (render.rs:97) porte `s`, `viewport` (taille logique de l'appareil, pour les %), `preview`, le
   `Runtime` (valeurs d'état, défilements), et remplit `out: Vec<Placed>` (id, kind, rect, depth, accepts,
   in_component, scroll_extent : render.rs:85) que la sélection, le glisser-déposer, les poignées de
   redimensionnement et le défilement utilisent.

### 1.2 La mesure : `size` puis `content_size`

`Renderer::size(n, max_w, max_h)` (render.rs:571-645) :
- résout les nœuds générés (`builder_copies`, `expand_dynamic`), les liaisons, la visibilité ;
- retire la marge « extérieure » (`outer_pad`, render.rs:519 ; liste `padding_outside`, render.rs:176) ;
- largeur fixe `(p.width·s).min(max_w)` (render.rs:603), Fill = `max_w` si fini (render.rs:604), % de l'écran ;
- hauteur : idem, plus `column_max` (render.rs:631) : une Column Auto non défilante prend toute la hauteur finie ;
- `passes_room` (render.rs:637) : Row, Stack et Container « donnent leur place » en hauteur à leurs enfants ;
- appelle `content_size(n, inner_w, inner_h)` (render.rs:647) — un `match` par `Kind`, complété par
  `extra::content_size` (extra.rs:855) pour les familles 5 à 7 — puis borne le résultat à `max_w` / `max_h`
  (render.rs:641-643) et rajoute la marge extérieure.

`content_size` est un mélange de vraies mises en page (Column, Row, Stack, Wrap, Grid) et de tailles relevées sur
des captures du builder FlutterFlow (TextField 300×50, ListTile 320×52/64, Checkbox 32/40, Switch 52×48,
CountController 140×46, Chart 220 de haut, `wf = 300` quand la largeur est infinie, extra.rs:858…).

Column / Row : `column_sizes` (render.rs:906) et `row_sizes` (render.rs:957) font deux passes (enfants sans flex,
puis partage de la place libre entre Expanded / Flexible) ; `draw_column` (render.rs:1934) et `draw_row`
(render.rs:2045) recalculent tout, placent avec `main_offsets` (render.rs:1921), gèrent le défilement (offset tiré
du `Runtime`, clip, `scroll_extent`) et la bande de débordement (`overflow_band`, port de
`DebugOverflowIndicatorMixin`).

### 1.3 Le dessin

`Renderer::draw` (render.rs:1020) → `draw_inner` (render.rs:1088) : pousse le `Placed`, dessine la décoration
commune (Container / Card : ombre egui, fond, dégradé, bordure, render.rs:1112-1130), puis un `match` par `Kind`
qui, pour les conteneurs, **re-mesure** chaque enfant (`self.size(c, …)`, render.rs:1549, 1596…) et le dessine dans
le rectangle obtenu. Le texte est un `Galley` egui mis en page à la taille `police × s` (render.rs:1134-1155).

### 1.4 Écarts avec Flutter

| # | Sujet | Canevas actuel | Flutter | Effet visible |
|---|---|---|---|---|
| 1 | Contraintes | Une borne max par axe (`size(n, max_w, max_h)`, render.rs:571) ; aucune borne min | `BoxConstraints` min/max sur les deux axes (rendering/box.dart) ; une contrainte serrée impose la taille | Les cas « serrés » sont rattrapés au cas par cas (lignes 3 à 5) |
| 2 | Retouches après mesure | Étirement : `sz.x = w` (render.rs:927-929, 2055) ; Expanded : `sz.y = ch` (render.rs:942) ; `fill_child` (render.rs:1550-1553) | L'enfant est **mis en page** avec la contrainte serrée (flex.dart `_constraintsForFlexChild`, `_constraintsForNonFlexChild`) | Ce qui est dedans (texte centré, Column enfant, Align) est calculé pour une autre taille que celle dessinée |
| 3 | Mesures répétées | `size` en mesure, à nouveau dans `draw_*`, `column_sizes` deux fois dans `draw_column` (render.rs:1938-1945) | Une mise en page par image, résultats gardés | Coût exponentiel en profondeur ; deux heuristiques qui divergent entre mesure et dessin |
| 4 | Taille fixe | `min(max_w)` pour **tout** widget ayant `width_mode` (render.rs:603) | Seul le code qui écrit `width:` contraint (Container, Image, SizedBox de Button…) ; `ConstrainedBox.enforce` borne entre min **et** max du parent | Une largeur stockée mais non exportée (Column, Text…) est dessinée ; un parent serré ne gagne pas |
| 5 | Fill | `max_w` si fini, sinon contenu (render.rs:604) | `double.infinity` → `tighten(width: ∞)` = `maxWidth` ; si non borné : taille infinie, erreur | Fill dans un Row ou une liste horizontale : silencieux ici, erreur dans l'app |
| 6 | Column `mainAxisSize.max` | `column_max` seulement si Auto, borné, non défilant (render.rs:631) ; largeur = plus large enfant (render.rs:783) | `idealMainSize = maxMainSize` si borné ; taille finale `constraints.constrain(…)` : la **min** du parent compte en largeur aussi (flex.dart `_computeSizes`) | Column dans un parent serré en largeur : pleine largeur dans Flutter, étroite ici |
| 7 | Place transmise | `passes_room` pour Row / Stack / Container (render.rs:637) | Tout parent transmet ses contraintes ; c'est l'enfant qui décide | Heuristique qui rate les autres parents (Card, Padding, AspectRatio…) |
| 8 | Container avec enfant | Taille de l'enfant + padding (render.rs:766-772) | Le Container exporté écrit **toujours** `alignment:` quand il a un enfant (widgets/container.rs:450) → `Align` sans facteurs → **prend toute la place bornée** (shifted_box.dart `RenderPositionedBox.performLayout`) | Un Container sans largeur dans une Column s'étend sur toute la largeur dans l'app, pas ici |
| 9 | Container vide | `Vec2::ZERO` (render.rs:770) | `LimitedBox(0,0, ConstrainedBox(expand))` : 0 si non borné, **toute la place** si borné (widgets/container.dart `build`) | Container vide dans un Stack dimensionné ou un Expanded : rempli dans l'app |
| 10 | Bordure du Container | Dessinée « à l'intérieur », l'enfant ne bouge pas (render.rs:1127) | `decoration.padding` = largeur de la bordure, ajoutée au padding (`_paddingIncludingDecoration`) | Enfant décalé de la largeur de bordure dans l'app |
| 11 | `constraints:` du Container | Ignoré (minWidth… jamais lus par render.rs) | `ConstrainedBox` extérieur (container.dart), `tighten` avec width/height | Min/Max Width/Height du panneau sans effet sur le canevas |
| 12 | Enfants d'un Row | Chacun reçoit la place **restante** (`avail = w − used − gaps`, render.rs:975) | Enfant sans flex : `BoxConstraints(maxHeight: …)`, **largeur non bornée** (flex.dart:881) | Un long Text dans un Row se replie ici, déborde (bande jaune et noire) dans l'app |
| 13 | Espacement | `spacing` ajouté entre enfants, `main_offsets` sur n enfants (render.rs:1921, 2073) | Le code écrit `].divide(SizedBox(height: s))` (widgets/flex.rs:304, `ListDivideExt.divide`, codegen.rs:1983) : les SizedBox sont **des enfants** ; `.addToStart/End` aussi | spaceBetween / Around / Evenly répartissent la place sur 2n−1 (+2) enfants dans l'app, sur n ici |
| 14 | Flex non borné | Les flex sont ignorés si la hauteur est infinie (render.rs:921) | Erreur « RenderFlex children have non-zero flex but incoming height constraints are unbounded » (flex.dart `_debugCheckConstraints`) sauf `min` + Flexible | L'app casse, le canevas ne dit rien |
| 15 | Align (`align_self`) | Positionne l'enfant dans la place de son parent, cas spéciaux pour Expanded (render.rs:1970, 1977, 2066) ; la taille mesurée reste celle de l'enfant | `Align` prend toute la place bornée (shrinkWrap seulement si non borné ou facteur) | Column contenant un enfant aligné : pleine largeur dans l'app, étroite ici |
| 16 | Stack | Taille = plus grand enfant (render.rs:791-797) | Idem pour des contraintes `loosen()`, mais un enfant Align / Container avec enfant / Container vide remplit → la Stack prend toute la place ; sans contrainte bornée : erreur (stack.dart `_computeSize`) | Stack avec un enfant aligné : pleine taille dans l'app |
| 17 | Padding extérieur | Liste `padding_outside` (render.rs:176) ; les autres (Stack, Row, Column, Text…) ont leur padding **dans** leur taille fixe | `Gen::node_inner` met `Padding(…)` **autour** de tout sauf Container, Card, Button (codegen.rs:594) | Stack de 200 de large avec 16 de marge : 232 dans l'app, 200 ici (Stack exporte `Container(width:)`, widgets/stack.rs:53) |
| 18 | Wrap | Même espacement sur les deux axes, ni `runSpacing`, ni alignements, ni direction (render.rs:807-810, `flow_size` render.rs:2186) | `RenderWrap._computeRuns` / `_positionChildren` (wrap.dart:734, 790), tolérance `precisionErrorTolerance` ; largeur = `constraints.constrain(…)` | Lignes et positions différentes dès que Run Spacing ou un alignement est réglé |
| 19 | Texte | Largeur = ligne la plus longue ; tolérance +1,5 px pour ne pas replier (render.rs:662, 1141) | `TextWidthBasis.parent` : largeur = `clamp(maxIntrinsicWidth, min, max)` → un texte replié prend **toute** la largeur max (painting/text_painter.dart `_contentWidthFor`) ; `textAlign` décale dans cette largeur | Alignement center/end d'un texte sur plusieurs lignes ; largeur d'un parent qui épouse le texte |
| 20 | Zoom dans la mesure | Toutes les longueurs multipliées par `s` pendant la mesure (render.rs:603, 670…) ; texte mis en page à `taille × s` | Mise en page en pixels logiques, le zoom est une transformation | Les retours à la ligne peuvent changer avec le zoom |
| 21 | AspectRatio | `wf / aspect`, `wf = 300` si non borné (extra.rs:858, 892) | `_applyAspectRatio` (proxy_box.dart) : serré → `smallest` ; sinon largeur max, puis bornes max/min dans l'ordre | AspectRatio dans un parent borné en hauteur |
| 22 | Card | Marge 4 en dur (render.rs:760, 1100) ; vide = 100×100 (builder) | Marge M3 `EdgeInsets.all(4)` (material/card.dart:257) ; vide = `Material` sans enfant = `smallest` | Juste pour la marge ; le 100×100 est une aide du builder (§ 3.8) |
| 23 | Button | Texte + icône + padding (render.rs:664) | `FFButtonWidget` → `SizedBox(width?, height)` → `ElevatedButton` : `minimumSize` 64×40 (M3), `_InputPadding` 48×48 sur mobile, `Align(widthFactor: 1, heightFactor: 1)` (material/button_style_button.dart:473-600) | Bouton court plus étroit ici ; bouton plus bas que 48 entouré d'une zone tactile dans l'app |
| 24 | Widgets « à taille relevée » | Constantes des captures (render.rs:720-760, extra.rs:858-955) | Chaque widget a sa composition (InputDecorator, `_RenderListTile`, Checkbox 18 + padding…) | Tailles justes dans le cas capturé, fausses ailleurs |
| 25 | Défilement | `bounded` heuristique dans `draw_column` (render.rs:1938) ; défilement du cadre entier (`canvas_scroll`) | `SingleChildScrollView` : enfant à hauteur non bornée (widgets/single_child_scroll_view.dart `_getInnerConstraints`) ; ListView `shrinkWrap: true` (widgets/list_view.rs:520) : `RenderShrinkWrappingViewport` = `constrainHeight(contenu)` (rendering/viewport.dart:1937) | Proche, mais Expanded dans un défilant et ListView sans hauteur ne se comportent pas pareil |
| 26 | Divider dans un Row | Largeur = place restante (render.rs:700) | `SizedBox(height: 16, child: Center(Container(height: t)))` : largeur 0 si non bornée | Divider invisible dans un Row de l'app |
| 27 | Image | Taille naturelle, ratio maison (render.rs:677-697) | `RenderImage._sizeForConstraints` (rendering/image.dart) : `tightFor(width, height).enforce(c)`, puis `constrainSizeAndAttemptToPreserveAspectRatio` ; 0×0 avant chargement sans width/height | Images sans taille : écart avec l'app et selon le chargement |

Ces écarts ne sont pas des erreurs de soin : le canevas a été calé sur des captures. Le builder FlutterFlow est
lui-même une app Flutter (web) ; ses captures sont donc des mises en page Flutter, et un moteur exact les retrouve
toutes, sauf les **aides du builder** (indices des widgets vides, copies d'une liste générée, Badge 70×26), qui
restent des substitutions de l'éditeur (§ 3.8).

---

## 2 · Les règles de Flutter à porter

### 2.1 `BoxConstraints` (rendering/box.dart)

- Quatre bornes `minWidth ≤ maxWidth`, `minHeight ≤ maxHeight`, max pouvant valoir ∞ ; serré = min == max.
- Constructeurs : `tight(size)`, `loose(size)` (min 0), `tightFor(width?, height?)` (∞ pour les axes absents),
  `tightForFinite`, `expand(width?, height?)`.
- Opérations : `deflate(edges)` (retire le padding, min ≥ 0), `loosen()` (min à 0), `enforce(outer)` (chaque borne
  **clampée** dans `[outer.min, outer.max]` : box.dart:222), `tighten(width?, height?)` (clamp dans les bornes),
  `flipped`, `widthConstraints()` / `heightConstraints()`, `constrain(size)` / `constrainWidth` / `constrainHeight`,
  `constrainDimensions`, `constrainSizeAndAttemptToPreserveAspectRatio` (images), `biggest`, `smallest`.
- Protocole : `parent.performLayout` appelle `child.layout(c)` ; l'enfant fixe `size` (qui satisfait `c`) ; le parent
  écrit `parentData.offset`. Variantes « sèches » : `computeDryLayout` (même calcul, sans effet), intrinsèques
  `computeMin/MaxIntrinsicWidth/Height(extent)`, ligne de base `computeDistanceToActualBaseline` /
  `computeDryBaseline`. `ChildLayoutHelper.layoutChild` / `dryLayoutChild` permettent d'écrire un seul algorithme pour
  les deux (Flex, Stack, Wrap le font) : on fera de même.

### 2.2 `RenderFlex` (rendering/flex.dart) — Row, Column, Flex

`_computeSizes` (flex.dart:1106) puis `performLayout` (flex.dart:1241) :
1. `maxMainSize` = max de l'axe principal ; `canFlex = maxMainSize.isFinite`.
2. Contrainte des enfants sans flex (`_constraintsForNonFlexChild`, flex.dart:881) : axe croisé `maxCross` du parent
   (serré à `maxCross` si `stretch`), **axe principal non borné**, min 0.
3. Première passe : enfants sans flex (ou tous si `!canFlex`) mis en page ; `accumulatedSize` = somme sur l'axe
   principal (en partant de `spacing × (n−1)`), max sur l'axe croisé ; total des flex.
4. `spacePerFlex = max(0, maxMainSize − accumulé) / totalFlex` (un seul calcul, pas de « reste au dernier »).
   Deuxième passe : enfant flex → `_constraintsForFlexChild` (flex.dart:901) : max = `spacePerFlex × flex`, min =
   max si `FlexFit.tight` (Expanded) sinon 0 (Flexible) ; axe croisé comme 2.
5. `idealMainSize` = `maxMainSize` si `mainAxisSize.max` et borné, sinon l'accumulé ; taille =
   `constraints.constrain(ideal, maxCrossDesEnfants)` (`_AxisSize.applyConstraints`) : les min du parent gagnent sur
   les deux axes.
6. `mainAxisFreeSpace = taille − accumulé` ; `_overflow = max(0, −free)` (bande de débordement + clip en peinture).
7. Placement : `MainAxisAlignment._distributeSpace(free, n, flipped, spacing)` (flex.dart:228) — start, end, center,
   spaceBetween (n<2 → start), spaceAround (n=0 → start), spaceEvenly ; axe croisé
   `_getChildCrossAxisOffset` (flex.dart:351) : start 0, center free/2, end free, stretch 0.
8. Cas subtils : flex avec axe principal non borné → erreur si `mainAxisSize.max` **ou** `FlexFit.tight` (sinon
   Flexible est traité comme un enfant ordinaire) ; `stretch` avec axe croisé non borné → `tightFor(∞)` → erreur ;
   `verticalDirection` / `textDirection` inversent l'ordre (non utilisés par l'export, LTR et `down`) ;
   `CrossAxisAlignment.baseline` (ascent + descent ajoutés à l'axe croisé) : l'export ne le propose pas, à garder
   pour plus tard. **Spacer** = `Expanded(flex, child: SizedBox.shrink())` (widgets/spacer.dart).
   L'espacement de FlowCraft n'est pas `Flex.spacing` mais des SizedBox insérés (`divide`, `addToStart`,
   `addToEnd`) : l'abaissement doit créer ces enfants.

### 2.3 `RenderStack` (rendering/stack.dart)

- `_computeSize` (stack.dart:623) : sans enfant → `biggest` si fini, sinon `smallest`. Enfants non positionnés mis en
  page avec `loosen()` (StackFit.loose, celui de l'export), `expand` → `tight(biggest)`, `passthrough` → tel quel.
  Taille = max(min du parent, enfants) ; s'il n'y a que des enfants positionnés : `biggest` (doit être fini).
- `performLayout` (stack.dart:676) : non positionné → `alignment.alongOffset(size − child.size)` ; positionné →
  `layoutPositionedChild` (stack.dart:540, `positionedChildConstraints`). L'export n'écrit `Positioned` que dans des
  aides internes (poignée de liste réordonnable, carrousel) : à porter, mais pas prioritaire.
- Débordement → clip `hardEdge` (paint seulement).

### 2.4 Boîtes simples (rendering/shifted_box.dart, proxy_box.dart)

- **RenderPadding** (shifted_box.dart:235) : enfant avec `deflate(padding)`, offset (gauche, haut), taille =
  `constrain(padding + enfant)` ; sans enfant : `constrain(padding)`.
- **RenderPositionedBox** = Align / Center (shifted_box.dart:459) : `shrinkWrapWidth = widthFactor != null ||
  maxWidth == ∞` ; enfant avec `loosen()` ; taille = `constrain(shrinkWrap ? enfant × (facteur ?? 1) : ∞)` ;
  sans enfant : 0 ou ∞ contraint. Center = Align(center).
- **RenderConstrainedBox** (proxy_box.dart:211) : enfant avec `additional.enforce(c)` ; sans enfant :
  `additional.enforce(c).constrain(Size.zero)`. SizedBox = `tightFor(width, height)`, `SizedBox.shrink` = 0×0,
  `SizedBox.expand` = ∞×∞.
- **RenderLimitedBox** (proxy_box.dart:341) : remplace un max **non borné** par sa limite, sinon transparent.
- **RenderAspectRatio** (proxy_box.dart:447, `_applyAspectRatio`) : serré → `smallest` ; largeur = maxWidth si finie
  sinon hauteur × ratio ; puis max largeur, max hauteur, min largeur, min hauteur, dans cet ordre ; les deux axes non
  bornés → erreur.
- **RenderIntrinsicWidth / Height** (proxy_box.dart:621, 780) : resserre l'axe à l'intrinsèque max de l'enfant
  (`stepWidth` absent) ; c'est ce qu'écrivent `intrinsicWidth` (Column) et `intrinsicHeight` (Row)
  (widgets/flex.rs:323-326). Ils exigent les intrinsèques de tous les descendants.
- **Proxys sans effet de mise en page** : Opacity, AnimatedOpacity, Transform (la taille reste celle de l'enfant, la
  transformation est en peinture), ClipRect/RRect/Path, DecoratedBox, ColoredBox, PhysicalModel/Shape (Material),
  BackdropFilter (Blur), ShaderMask, MouseRegion, Semantics, KeyedSubtree, Focus, InkWell, GestureDetector,
  IgnorePointer… : enfant avec les mêmes contraintes, taille de l'enfant, `smallest` sans enfant. **BoxShadow et
  l'élévation n'influent jamais sur la taille.**
- **Visibility(visible: false)** → `SizedBox.shrink` (sans `maintainSize`).

### 2.5 Container (widgets/container.dart)

Constructeur : si `width` ou `height` → `constraints = constraints?.tighten(width, height) ?? tightFor(width, height)`.
`build` (de l'intérieur vers l'extérieur) :
1. pas d'enfant et contraintes non serrées → `LimitedBox(0, 0, ConstrainedBox(expand))` ; sinon si `alignment` →
   `Align(alignment, child)` ;
2. `Padding(padding + decoration.padding)` — `BoxDecoration.padding` = `border.dimensions` (largeur des côtés,
   `strokeAlign` inside) ; une bordure de 2 décale l'enfant de 2 ;
3. `ColoredBox(color)` ; `ClipPath` si `clipBehavior` ; `DecoratedBox(decoration)` ; `DecoratedBox(foreground)` ;
4. `ConstrainedBox(constraints)` ; `Padding(margin)` ; `Transform`.
AnimatedContainer : même composition à l'état final (le canevas montre l'état de repos).

### 2.6 RenderWrap (rendering/wrap.dart)

Enfants avec `BoxConstraints(maxWidth: c.maxWidth)` (axe horizontal) ; une nouvelle ligne quand
`run + enfant + spacing − limite > precisionErrorTolerance` (`_RunMetrics.tryAddingNewChild`, wrap.dart:178) ;
taille = `constrain(somme des lignes + runSpacing·(lignes−1))` ; placement : `runAlignment._distributeSpace` sur la
place libre croisée, `alignment` dans chaque ligne, `crossAxisAlignment` dans la hauteur de ligne ; sans enfant :
`smallest`.

### 2.7 Défilement

- **SingleChildScrollView** (widgets/single_child_scroll_view.dart:455, 497) : enfant avec `widthConstraints()`
  (vertical) → hauteur non bornée ; taille = `constrain(enfant)` ; offset borné à `[0, max(0, enfant − taille)]`.
- **ListView** exporté en `shrinkWrap: true` (widgets/list_view.rs:520) : `RenderShrinkWrappingViewport.performLayout`
  (rendering/viewport.dart:1937) : axe croisé = `maxWidth` (doit être borné), axe principal =
  `constrainHeight(étendue des slivers)`. Les éléments d'une `SliverList` reçoivent une contrainte **serrée sur l'axe
  croisé**, non bornée sur l'axe principal (`SliverConstraints.asBoxConstraints`) ; `SliverPadding` pour `padding`.
  Sans `shrinkWrap` : `RenderViewport` = `biggest` (axe principal borné obligatoire).
- **Padding implicite** : `BoxScrollView` sans `padding` applique `MediaQuery.padding` de son axe (puis le retire
  pour les enfants). Dans une page avec SafeArea, il vaut 0 ; sans SafeArea (`body: Container(child:`,
  codegen.rs:1423), un ListView en haut de page reçoit l'encoche en padding.
- **GridView** (`SliverGridDelegateWithFixedCrossAxisCount`) : largeur de case = (largeur − spacing·(n−1)) / n,
  hauteur = largeur / `childAspectRatio`, enfants **serrés** dans la case.
- **PageView** / **TabBarView** : `RenderViewport` + `SliverFillViewport` : chaque page serrée à la taille du viewport.

### 2.8 Texte (rendering/paragraph.dart, painting/text_painter.dart)

- `RenderParagraph.performLayout` (paragraph.dart:905) : `_textPainter.layout(minWidth: c.minWidth, maxWidth:
  softWrap || ellipsis ? c.maxWidth : ∞)` ; taille = `constrain(textSize)` ; débordement → clip (clip, ellipsis) ou
  dégradé (fade).
- `TextPainter.layout` (text_painter.dart:1221) : `ui.Paragraph.layout(width)` ; si la largeur est infinie et
  l'alignement n'est pas « start », nouvelle mise en page à `maxIntrinsicLineExtent` ; largeur de contenu
  `_contentWidthFor` (text_painter.dart:414) : `parent` (défaut) = `clamp(maxIntrinsicLineExtent, min, max)`,
  `longestLine` = `clamp(longestLine, min, max)` ; l'offset de chaque ligne vient de `textAlign` dans cette largeur.
- Hauteur de ligne : métriques de la police (ascent + descent), ou `height × fontSize` réparti selon
  `TextHeightBehavior` ; `textScaler` (MediaQuery) multiplie la taille ; `maxLines` + `ellipsis` ; intrinsèques
  min (mot le plus long) et max (une seule ligne) ; lignes de base alphabétique / idéographique.
- AutoSizeText (paquet auto_size_text) : recherche de la plus grande taille qui tient, à porter comme une boucle sur
  le moteur de texte. GradientText : un ShaderMask sur un Text (taille du Text).

### 2.9 Material et aides de l'export

- **Scaffold** (material/scaffold.dart:1027-1112) : le corps reçoit `BoxConstraints(maxWidth: W, maxHeight:
  H_corps)` — **min 0 sur les deux axes** (`_BodyBoxConstraints`), sous l'AppBar, au-dessus de la barre du bas.
  Puis `SafeArea` (padding = `MediaQuery.padding`) ou `Container(child:)` (codegen.rs:1419-1424).
- **Card** (material/card.dart:233, 257) : `Padding(margin = 4 en M3)` → `Material` (forme, élévation, clip) →
  `Semantics` → enfant ; l'export met le padding de la Card **dans** la Card (`Gen::padded_child_block`).
- **FFButtonWidget** (codegen.rs:2465-2495) : `SizedBox(width: options.width, height: options.height)` →
  `ElevatedButton` / `.icon` ; `ButtonStyleButton.build` (button_style_button.dart:473-600) : contraintes
  `visualDensity.effectiveConstraints(min 64×40 M3, max ∞)`, `ConstrainedBox` → `Material` → `InkWell` →
  `Padding(padding + densité)` → `Align(center, widthFactor 1, heightFactor 1)` → libellé (Row de l'icône, écart 8,
  texte) ; puis `_InputPadding(48×48)` si `materialTapTargetSize.padded`.
- **FlutterFlowIconButton** (codegen.rs:2520-2546) : `Material(forme, clip)` → `InkWell` →
  `SizedBox(buttonSize, buttonSize)` → `Center(icon)`.
- **Icon** (widgets/icon.dart) : `SizedBox(size, size, Center(RichText(glyphe)))` — boîte serrée à la taille.
- **Divider** : `SizedBox(height: height ?? 16, Center(Container(height: thickness, margin: indent/endIndent)))` ;
  VerticalDivider en miroir (`width ?? 16`).
- **ListTile** (material/list_tile.dart, `_RenderListTile.performLayout`) : hauteurs 56/72/88 (dense 48/64/76) +
  densité, `contentPadding` (M3 : début 16, fin 24), `minLeadingWidth` (M3 24), écart 16, `minVerticalPadding` (M3 8), valeurs de `_LisTileDefaultsM3` (list_tile.dart:1755),
  alignement du titre. À porter tel quel (c'est un rendu sur mesure à plusieurs enfants).
- **Plateforme** : `ThemeData()` par défaut (codegen.rs:1798) = Material 3 ; `visualDensity` et
  `materialTapTargetSize` dépendent de la plateforme cible : standard / padded sur Android et iOS, compact /
  shrinkWrap sur ordinateur. `flutter test` (T6) se fait sur Android par défaut. Le canevas d'un téléphone doit donc
  émuler la plateforme mobile, pas celle de l'éditeur (macOS).
- **Aides de l'export** : FFFocusIndicator (src/flutter_flow_focusable_action_detector.dart) n'a qu'une
  `foregroundDecoration` : aucun effet de taille. Les autres aides (`FlutterFlowDropDown`, puces, compteur, carte
  bancaire…) sont écrites par `codegen.rs` : leur composition est lisible et se porte comme celle d'un widget du
  framework.

### 2.10 Erreurs de contraintes

Flutter lève une erreur en debug (et dessine n'importe quoi en release) pour : flex dans un axe non borné (2.2),
`stretch` non borné, Stack sans enfant non positionné non bornée, AspectRatio non borné sur les deux axes, Viewport
(ListView sans shrinkWrap, PageView) non borné sur son axe, champ de texte (InputDecorator) de largeur non bornée,
taille infinie (Fill dans un axe non borné). Le moteur doit **reconnaître** ces cas (message de Flutter), choisir
une taille de repli déterministe et les signaler (§ 3.8).

---

## 3 · Conception

### 3.1 Principes

1. **Abaisser puis mettre en page.** Chaque `Node` devient un petit arbre de boîtes primitives, comme Flutter
   transforme un widget en `RenderObject`s. La mise en page ne connaît que ≈ 25 primitives, chacune portée une fois
   depuis Flutter et testée avec les tests de Flutter ; les 91 widgets ne sont que des **compositions**.
2. **La composition suit le Dart exporté.** La fonction `build` d'un widget se lit à côté de son `code()` et produit
   les mêmes appels dans le même ordre (`Container` → ConstrainedBox › DecoratedBox › Padding › Align, etc.). Un test
   de structure vérifie la correspondance (§ 3.10). On n'interprète pas l'arbre `dart::Call` : ses enfants sont du
   texte (`Child::Lines`) et ses arguments des expressions Dart (`FlutterFlowTheme.of(context)…`).
3. **Une passe, en dp, en `f64`.** Pas de `s` dans la mise en page ; le zoom n'existe qu'au dessin. `f64` comme
   Flutter (`double`), pour retrouver ses arrondis et ses tolérances (`precisionErrorTolerance`).
4. **Le dessin lit le résultat, ne mesure jamais.** La mise en page produit des rectangles et une liste de dessin ;
   les `Placed` (sélection, dépôt, poignées, défilement) en sont tirés.

### 3.2 Modules

```
src/layout/
  mod.rs          entrée : layout_page / layout_component / layout_node ; BuildCx ; Mode (Exact | Builder)
  geom.rs         Size, Offset, Rect, Edges, Alignment (résolue en LTR), Constraints (§ 2.1), Axis
  tree.rs         BoxTree (arène), BoxId, RBox { prim, children, parent_data, origin, paint, size, offset }
  prim/
    mod.rs        layout(tree, id, c, dry) ; intrinsics (mémo) ; baseline
    basic.rs      ConstrainedBox, LimitedBox, Padding, Align, AspectRatio, Intrinsic{Width,Height}, Proxy, Offstage
    flex.rs       port de RenderFlex (§ 2.2)
    stack.rs      port de RenderStack (§ 2.3)
    wrap.rs       port de RenderWrap (§ 2.6)
    scroll.rs     SingleChildViewport, ShrinkWrapList, FillViewport (PageView), Grid (§ 2.7)
    paragraph.rs  RenderParagraph + TextPainter (§ 2.8), sur l'interface de texte
    image.rs      RenderImage._sizeForConstraints + BoxFit
    material.rs   ListTile, InputPadding, InputDecorator (forms), Material/InkWell (proxys)
    legacy.rs     pont vers l'ancien Renderer (§ 3.9)
  text/
    mod.rs        trait TextEngine / ShapedText / TextLines, ParagraphSpec (§ 3.6)
    egui.rs       implémentation egui (maintenant)
    skia.rs       implémentation SkParagraph (plus tard, derrière une feature)
  wrap.rs         les enveloppes communes de Gen::node_inner (§ 3.5), dans le même ordre
  editor.rs       substitutions de l'éditeur (indices, copies, Badge…), erreurs de contraintes
  paint.rs        DisplayList (ops en dp) ; backend egui (échelle, origine, clips, opacité) ; Placed
  dump.rs         export des rectangles pour T6 (JSON)
src/widgets/<w>.rs   pub fn build(b: &mut BuildCx, n: &Node) -> BoxId   (à côté de code())
                     pub fn paint(...)                                  (dessins propres : Switch, Slider…)
```

`WidgetSpec` gagne un champ `pub build: Option<layout::BuildFn>` (`None` tant que le widget n'est pas migré ; les 91
statics reçoivent `build: None` d'un coup, puis chaque migration le remplit). Cela complète l'interface prévue en
phase 3 (`layout()` / `paint()`) : `build` remplace `layout()` (la mise en page elle-même est générique).

### 3.3 Types (esquisse)

```rust
// geom.rs
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Constraints { pub min_w: f64, pub max_w: f64, pub min_h: f64, pub max_h: f64 }
impl Constraints {
    pub fn tight(s: Size) -> Self;  pub fn loose(s: Size) -> Self;
    pub fn tight_for(w: Option<f64>, h: Option<f64>) -> Self;  pub fn expand() -> Self;
    pub fn deflate(self, e: Edges) -> Self;  pub fn loosen(self) -> Self;
    pub fn enforce(self, outer: Constraints) -> Self;            // box.dart:222
    pub fn tighten(self, w: Option<f64>, h: Option<f64>) -> Self;
    pub fn constrain(self, s: Size) -> Size;  pub fn biggest(self) -> Size;  pub fn smallest(self) -> Size;
    pub fn flipped(self) -> Self;  pub fn width_constraints(self) -> Self;  pub fn is_tight(self) -> bool;
}

// tree.rs
pub struct RBox {
    pub prim: Prim,
    pub children: Vec<BoxId>,
    pub parent_data: ParentData,      // Flex { flex: u32, fit: Tight | Loose } (Expanded / Flexible), Stack positioned…
    pub origin: Origin,               // { node: Option<u64>, role: Role (Outer | Own | Wrapper), flutter: &'static str }
    pub paint: Paint,                 // None | Decoration | Paragraph | Glyph | Image | Custom(fn) | Hint…
    pub size: Size, pub offset: Offset,   // résultats
    pub overflow: Option<Overflow>,       // Flex, Stack, Paragraph : pour la bande et les clips
}
pub enum Prim {
    ConstrainedBox(Constraints), LimitedBox(f64, f64), Padding(Edges),
    Align { alignment: Alignment, width_factor: Option<f64>, height_factor: Option<f64> },
    Flex(FlexSpec), Stack { alignment: Alignment, fit: StackFit }, Wrap(WrapSpec),
    AspectRatio(f64), IntrinsicWidth, IntrinsicHeight, Proxy, Offstage,
    Paragraph(ParagraphId), Image(ImageSpec), Leaf(LeafRule),
    ScrollView { axis: Axis, offset: f64 }, ShrinkWrapList(ListSpec), FillViewport { axis: Axis, page: usize }, Grid(GridSpec),
    ListTile(ListTileSpec), InputPadding(Size), InputDecorator(DecoratorSpec),
    Legacy(LegacyRef),
}

// prim/mod.rs : un seul algorithme pour la mise en page réelle et sèche, comme ChildLayoutHelper
pub fn layout(t: &mut BoxTree, id: BoxId, c: Constraints, dry: bool) -> Size;
pub fn intrinsic(t: &mut BoxTree, id: BoxId, dim: Intrinsic, extent: f64) -> f64;   // mémoïsé par (id, dim, extent)
pub fn baseline(t: &mut BoxTree, id: BoxId, c: Constraints) -> Option<f64>;

// mod.rs
pub type BuildFn = fn(&mut BuildCx, &Node) -> BoxId;
pub struct BuildCx<'a> {
    pub project: &'a Project, pub rt: &'a Runtime,        // valeurs d'état et de défilement (comme aujourd'hui)
    pub media: Media,                                     // taille de l'appareil (les %), padding, textScaler
    pub platform: Platform,                               // densité, cible tactile (téléphone : mobile)
    pub mode: Mode,                                       // Exact (T6, aperçu) ou Builder (éditeur)
    pub text: &'a dyn TextEngine,
    pub tree: BoxTree, pub errors: Vec<LayoutError>,
}
```

### 3.4 Primitives et leur source Flutter

| Primitive | Source Flutter | Remarques |
|---|---|---|
| ConstrainedBox / SizedBox | proxy_box.dart `RenderConstrainedBox` | `enforce` |
| LimitedBox | proxy_box.dart `RenderLimitedBox` | Container vide |
| Padding | shifted_box.dart `RenderPadding` | |
| Align / Center | shifted_box.dart `RenderPositionedBox` | facteurs nuls = s'étend si borné |
| Flex | flex.dart `RenderFlex._computeSizes`, `performLayout` | + intrinsèques (`_getIntrinsicSize`) |
| Stack | stack.dart `RenderStack._computeSize`, `performLayout` | positionné : `layoutPositionedChild` |
| Wrap | wrap.dart `RenderWrap._computeRuns`, `_positionChildren` | |
| AspectRatio | proxy_box.dart `_applyAspectRatio` | |
| IntrinsicWidth / Height | proxy_box.dart `RenderIntrinsicWidth/Height` | exige les intrinsèques |
| Proxy | proxy_box.dart (Opacity, Transform, Clip*, DecoratedBox, PhysicalShape, BackdropFilter…) | taille de l'enfant ; effet en peinture |
| Offstage / Visibility | proxy_box.dart `RenderOffstage`, widgets/visibility.dart | |
| Paragraph | paragraph.dart + text_painter.dart | sur `TextEngine` |
| Image | image.dart `RenderImage._sizeForConstraints` | taille naturelle tirée du cache média |
| ScrollView | widgets/single_child_scroll_view.dart `_RenderSingleChildViewport` | offset tiré du Runtime |
| ShrinkWrapList | viewport.dart `RenderShrinkWrappingViewport` + sliver_list.dart | éléments serrés sur l'axe croisé ; padding ; séparateurs |
| FillViewport | viewport.dart `RenderViewport` + sliver_fill.dart | PageView, TabBarView, Carousel |
| Grid | sliver_grid.dart `SliverGridDelegateWithFixedCrossAxisCount` | |
| ListTile | material/list_tile.dart `_RenderListTile` | |
| InputPadding | material/button_style_button.dart `_RenderInputPadding` | 48×48 sur mobile |
| InputDecorator | material/input_decorator.dart `_RenderDecoration` | TextField, DropDown ; le plus gros portage |
| Leaf | — | taille fixe / `smallest` / `biggest` : CircularProgressIndicator (36), Switch, Radio, Checkbox… |
| Legacy | — | pont vers l'ancien moteur (§ 3.9) |

### 3.5 Abaissement

**Enveloppes communes** (`layout/wrap.rs`, miroir de `Gen::node_inner`, codegen.rs:480-623, même ordre de
l'extérieur vers l'intérieur) :
1. requête backend, `FFAnimatedWidget`, opacité (`Opacity`), `KeyedSubtree`, `Semantics` → **Proxy** (peinture
   seulement ; l'animation au repos est sans effet, en aperçu elle transforme la peinture) ;
2. visibilité : en `Exact`, cachée → `SizedBox.shrink` ; en `Builder`, montrée grisée comme aujourd'hui ;
3. `Expanded` / `Flexible(flex)` → **données de parent** du nœud suivant (pas de boîte) ;
4. taille liée à une variable (sauf `own_bound_size`) → `SizedBox(width?, height?)` ;
5. `ExcludeFocus`, `FocusTraversal*`, `InkWell` / `FFFocusIndicator` → Proxy ;
6. `align_self` → `Align(alignment)` ;
7. padding (sauf Container, Card, Button) → `Padding` ; padding extérieur du Button → `Padding` ;
8. Enforce Width and Height d'un CustomWidget → `SizedBox` ;
9. le widget : `spec.build`, ou `Legacy`.

Le `Placed` d'un nœud prend la boîte **juste sous l'Align** (le Padding et le widget), ce qui garde la sémantique
actuelle des rectangles de sélection (marge extérieure comprise, sans la place gagnée par l'Align).

**Correspondance par widget** (la colonne « composition » se lit dans `code()` ; la liste complète se remplit widget
par widget pendant la migration) :

| Widget | `code()` | Composition abaissée |
|---|---|---|
| Container | widgets/container.rs:437 | [SafeArea → Padding(insets)] › ConstrainedBox(tighten(width,height) de `constraints`) › DecoratedBox(+ombre, image) › [ClipPath] › Padding(padding + bordure) › Align(alignment) › enfant ; sans enfant : LimitedBox(0,0) › ConstrainedBox(expand) |
| Row / Column / Flex | widgets/flex.rs:280-340 | [ScrollView] › [IntrinsicHeight/Width] › Flex(mainAxisSize, alignements) avec enfants = [SizedBox début] + enfants intercalés de `SizedBox(spacing)` + [SizedBox fin] |
| Stack | widgets/stack.rs:48 | [ConstrainedBox(tightFor width/height) pour le `Container(width, height)`] › Stack(alignment, loose) |
| Wrap | widgets/wrap.rs:80 | Wrap(spacing, runSpacing, direction, alignements) |
| Spacer | widgets/spacer.rs:43 | ParentData Expanded(flex) › SizedBox.shrink |
| Divider / VerticalDivider | widgets/divider.rs:103 | [SizedBox(width: lineWidth)] › SizedBox(height ?? 16) › Center › ConstrainedBox(height: thickness) + marges indent |
| Text | widgets/text.rs:273 | [SelectionArea → Proxy] › [AnimatedDefaultTextStyle → Proxy] › Paragraph (Text / AutoSizeText / GradientText) |
| RichText | widgets/rich_text.rs:408 | Paragraph à plusieurs spans (+ WidgetSpan en espaces réservés) |
| Icon | widgets/icon.rs:52 | SizedBox(size, size) › Center › Glyph |
| IconButton | widgets/icon_button.rs:111 + codegen.rs:2520 | Material(Proxy, forme) › InkWell › SizedBox(buttonSize) › Center › Icon |
| ToggleIcon | widgets/toggle_icon.rs:111 | composition de son IconButton Flutter (à lire dans le code exporté) |
| Button | widgets/button.rs:295 + codegen.rs:2465 | SizedBox(width?, height) › InputPadding(48) › ConstrainedBox(min 64×40 + densité) › Material › Padding(padding) › Align(1,1) › Row(icône, 8, Paragraph) |
| Card | widgets/card.rs:43 | Padding(4) › Material(Proxy : forme, élévation, clip) › [Padding(padding)] › enfant |
| Image / CircleImage | widgets/image.rs:387 | [ClipRRect] › Image(width?, height?, fit, alignment) |
| AspectRatio | widgets/aspect_ratio.rs:59 | AspectRatio(ratio) › enfant |
| Blur, Transform, MouseRegion, Draggable, DragTarget, Form, Tooltip | leurs `code()` | Proxy (+ Clip pour Blur) |
| ListView | widgets/list_view.rs:480-520 | ShrinkWrapList(axe, padding, séparateurs) ; réordonnable : + poignées (Stack + Positioned.fill) |
| GridView | widgets/grid_view.rs:160 | Grid(count, spacing, ratio) dans une ShrinkWrapList |
| PageView / Carousel / TabBar | leurs `code()` | FillViewport ; TabBar : Column(barre, Expanded(TabBarView)) |
| ListTile, CheckboxListTile, SwitchListTile | widgets/list_tile.rs:297 | Material › ListTile(leading, title, subtitle, trailing) |
| Checkbox / Switch / Radio | leurs `code()` | Leaf aux tailles M3 (Checkbox 18 + padding `kMinInteractiveDimension`…), dessin propre |
| TextField / DropDown | leurs `code()` + aides | InputDecorator(+ Paragraph) ; famille 3 en dernier |
| Paquets tiers (cartes, vidéo, web, PDF, graphiques, Lottie, Rive, calendrier…) | leurs `code()` | boîte extérieure exacte (SizedBox / AspectRatio / contraintes du paquet), contenu = emplacement réservé dessiné |

### 3.6 Texte : une interface remplaçable

La règle de Flutter (TextPainter) vit dans `prim/paragraph.rs`, indépendante du moteur ; le moteur ne fait que ce
que fait `ui.Paragraph` :

```rust
pub struct ParagraphSpec {            // ui.ParagraphStyle + spans (TextStyle) + espaces réservés (WidgetSpan)
    pub spans: Vec<Span>,             // texte, famille + secours, taille, graisse, italique, letter/wordSpacing,
                                      // height, décorations, couleur ou dégradé, ombres
    pub align: TextAlign, pub max_lines: Option<u32>, pub ellipsis: Option<String>,
    pub text_scale: f64, pub strut: Option<Strut>, pub height_behavior: TextHeightBehavior,
    pub placeholders: Vec<Placeholder>,
}
pub trait TextEngine {
    fn shape(&self, spec: &ParagraphSpec) -> Arc<dyn ShapedText>;     // mis en cache par empreinte de spec
}
pub trait ShapedText {
    fn layout(&self, width: f64) -> Arc<dyn TextLines>;              // ui.Paragraph.layout(width), cache par largeur
    fn min_intrinsic_width(&self) -> f64;  fn max_intrinsic_width(&self) -> f64;
}
pub trait TextLines {
    fn height(&self) -> f64;  fn longest_line(&self) -> f64;  fn max_intrinsic_line_extent(&self) -> f64;
    fn alphabetic_baseline(&self) -> f64;  fn ideographic_baseline(&self) -> f64;
    fn did_exceed_max_lines(&self) -> bool;  fn lines(&self) -> &[LineMetrics];
    fn placeholder_boxes(&self) -> &[Rect];
    fn paint(&self, out: &mut DisplayList, origin: Offset);         // glyphes en dp ; le backend met à l'échelle
}
```

- **egui maintenant** (`text/egui.rs`) : `LayoutJob` à la taille logique (pas `× s`), une section par span ; au
  dessin, la mise en page est rejouée à `taille × s` avec les **mêmes coupures de ligne** (retours forcés) pour que le
  zoom ne change jamais les lignes. Limites connues : pas de mise en forme HarfBuzz (crénage, ligatures), hauteur de
  ligne d'egui différente des métriques ascent/descent de SkParagraph : à mesurer en T6 sur des textes seuls.
- **SkParagraph plus tard** (`text/skia.rs`, `skia-safe`, feature `skparagraph`) : implémentation directe des mêmes
  traits ; la décision appartient à l'essai de l'autre agent. Les deux ont besoin des **mêmes fichiers de police**
  que l'export (thème, Google Fonts téléchargées, `MaterialIcons-Regular.otf` du SDK pour les icônes).
- Le style du thème (`FlutterFlowTheme.of(context).bodyMedium.override(…)`) est résolu en `Span` dans `build`, avec
  `theme.rs` ; `text_scale` vient des réglages du canevas (`MediaQuery.textScaler`).

### 3.7 Dessin

- `paint.rs` parcourt l'arbre mis en page et produit une **liste de dessin** en dp :
  `RRect`, `Border` (côtés, style), `Shadow` (BoxShadow : flou, décalage, étalement — sans effet de taille),
  `Gradient`, `Text(lines, origine)`, `Glyph`, `Image(src, rect, fit, alignment, rayon)`, `Clip(push/pop)`,
  `Opacity(push/pop)`, `Transform(push/pop)`, `Custom(node, rect, fn)`, `OverflowBand`, `Hint`.
- Backend egui : `origine écran + s × p`, clips et opacité du `Painter` (comme aujourd'hui). La liste de dessin rend
  aussi possible un backend Skia vers une texture (choix « egui ou Skia » du plan, à mesurer plus tard) et des tests
  sans fenêtre (comme `render_check.rs`).
- Les dessins propres (Switch, Checkbox, Slider, ProgressBar, RatingBar, PinCode…) sont **déplacés** de
  `render.rs` / `extra.rs` vers `widgets/<w>.rs::paint`, inchangés, mais reçoivent leur rectangle du moteur.
- `Placed` : un par nœud (boîte définie en § 3.5), `scroll_extent` tiré des boîtes ScrollView / ShrinkWrapList ;
  `in_component`, `depth`, `accepts` comme aujourd'hui. La bande de débordement est déclenchée par
  `RBox.overflow` (Flex), non plus par une comparaison refaite au dessin.

### 3.8 Le canevas de l'éditeur

- **Contraintes de départ** : page = celles du Scaffold, `BoxConstraints(0..W, 0..H_corps)` où W × H_corps sort de
  `screen.rs` (sous l'AppBar, au-dessus de la barre de navigation) ; puis la SafeArea de la page (padding =
  `screen::safe_insets` de l'appareil) ou le `Container` sans SafeArea. Composant édité seul : `(0..W, 0..∞)` comme
  aujourd'hui (canvas.rs:551) ; barre de navigation en composant : `(0..W, 0..240)` à vérifier contre le code exporté.
- **MediaQuery** : `size` = taille logique de l'appareil (les « % » de `Gen::dimension`), `padding` = encoches (retiré
  sous une SafeArea), `textScaler` = échelle du canevas. **Plateforme** : un téléphone émule Android/iOS (densité
  standard, cible tactile 48) ; à confirmer contre les goldens T6 (Android par défaut).
- **Défilement** : chaque ScrollView / liste garde son offset dans le `Runtime` (comme `scroll_fraction` / `scroll`
  aujourd'hui) ; la molette va à la vue défilante sous le pointeur (le `Placed` avec `scroll_extent > 0` le plus
  profond). Un corps de page est borné par l'écran : `canvas_scroll` ne sert plus qu'au cadre d'un composant plus haut
  que la fenêtre. Ce qui ne tient pas dans un parent non défilant déborde (bande jaune et noire), comme dans l'app.
- **Substitutions du builder** (`Mode::Builder` seulement, `layout/editor.rs`) : un widget vide reçoit une feuille
  `Hint` de la taille de `hint_size` (render.rs:2086) ; Card / Wrap vides 100×100 ; Badge 70×26 ; copies d'une liste
  générée (`builder_copies`) ; branche affichée d'un ConditionalBuilder. Elles ne changent que des widgets vides ou
  générés ; `Mode::Exact` (aperçu, T6) les ignore toutes.
- **Erreurs de contraintes** (§ 2.10) : `LayoutError { node, message de Flutter }`, taille de repli = `smallest` de la
  contrainte sur l'axe infini ; boîte hachurée rouge dans l'éditeur ; message ajouté à `diagnostics.rs` comme
  avertissement (« Column: Expanded child in an unbounded height (inside a scrollable) »), ce qui est un gain net :
  l'éditeur prévient avant l'export.
- **Performance** : une passe par image ; mémo des intrinsèques par (boîte, dimension, étendue) ; texte en cache par
  (empreinte, largeur) ; arbre reconstruit seulement quand le projet, le Runtime ou l'appareil change (empreinte), sinon
  seul le dessin est rejoué.

### 3.9 Cohabitation avec l'ancien moteur

- **Nouveau → ancien** : un widget sans `build` devient `Prim::Legacy(node)` : mise en page =
  `c.constrain(Renderer::size(node, c.max_w·s, c.max_h·s) / s)` (l'ancien ne connaît que les max), dessin =
  `Renderer::draw(node, rect)`. Ses enfants restent dans l'ancien moteur.
- **Ancien → nouveau** : dans `Renderer::size` / `draw`, un nœud dont le kind a un `build` et que l'interrupteur
  autorise passe par `layout::layout_node(node, Constraints::loose(max_w/s, max_h/s))`. Les fixtures T6 testant un
  widget dans des parents migrés, les deux sens n'ont pas besoin d'être exacts, seulement sans plantage.
- **Interrupteur** `exact_canvas` (réglage du canevas, plus `FLOWCRAFT_EXACT_CANVAS=1` pour les tests), coupé par
  défaut jusqu'à ce que les familles 1, 2 et le défilement soient à 100 % en T6-boîtes ; puis allumé par défaut,
  l'ancien chemin restant le secours d'un widget non migré.

### 3.10 Tests et portes

- **Unitaires des primitives** : portage en Rust des cas de `packages/flutter/test/rendering/`
  (`box_constraints_test`, `flex_test` (37 cas), `flex_overflow_test`, `stack_test`, `wrap_test`,
  `aspect_ratio_test`, `limited_box_test`, `intrinsic_width_test`, `proxy_box_test`, `paragraph_intrinsics_test`) :
  mêmes entrées, mêmes tailles et positions attendues. Rapide et sans Flutter.
- **Structure** (« T6a ») : pour chaque widget des projets de test, la suite des noms Flutter des boîtes abaissées
  (`origin.flutter`) est comparée à la suite des constructeurs lus dans son Dart exporté (`codegen::widget_code`),
  après une liste d'équivalences (InkWell, Semantics… = Proxy). Détecte un `build` qui oublie une enveloppe du code.
- **T6 (banc de l'autre agent)** : `layout/dump.rs` écrit pour une page ou une fixture `[{ id, kind, role, rect }]` en
  dp (`--layout-dump <projet> <page> --device <nom>` en ligne de commande). Côté Flutter, les fixtures posent une
  clé de test par widget (l'export l'écrit déjà : `KeyedSubtree(key: ValueKey(…))`, codegen.rs:512, au-dessus
  d'Expanded) et `tester.getRect(find.byKey(…))` donne la boîte extérieure du nœud. Deux scores par widget :
  **boîtes** (toutes à ±0,5 dp) puis **pixels** (le score d'image du banc). Les fixtures sans texte (SizedBox colorés)
  isolent la mise en page ; celles avec texte isolent le moteur de texte.
- **Portes existantes** : T1 (dont les tests de `canvas.rs` qui lisent des positions de texte : à réécrire là où le
  canevas change exprès, avec la raison écrite), T4 et T5 non concernés (panneaux et export inchangés).

### 3.11 Ordre de migration

Chaque étape finit avec l'interrupteur coupé par défaut et l'application utilisable ; une famille n'est marquée
faite que lorsque **ses fixtures T6 sont à 100 % en boîtes** et que le score pixels est relevé.

0. **Prérequis** : banc T6 (autre agent) avec un premier passage sur le canevas actuel (chiffres de départ) et le
   format de dump ci-dessus convenu.
1. **Noyau** : `geom`, `tree`, toutes les primitives de mise en page sans texte ni défilement (Constrained, Limited,
   Padding, Align, Flex, Stack, Wrap, AspectRatio, Intrinsic*, Proxy, Offstage) + intrinsèques ; tests portés de
   Flutter. Rien de branché.
2. **Texte** : interface, portage de TextPainter / RenderParagraph, implémentation egui à taille logique ; fixtures T6
   de textes seuls (une ligne, repli, alignements, maxLines, ellipsis, échelle). Point de décision avec l'essai
   SkParagraph (garder egui, ou basculer avant l'étape 3).
3. **Enveloppes communes + famille 1 + Text** : `layout/wrap.rs`, Container, Row, Column, Flex, Stack, Wrap, Spacer,
   Divider, VerticalDivider, Text ; liste de dessin, backend egui, `Placed`, contraintes de page (Scaffold, SafeArea,
   MediaQuery), substitutions du builder, pont Legacy, interrupteur, erreurs de contraintes. Porte : T6-boîtes 100 %
   sur les fixtures sans texte, puis avec texte à la tolérance du moteur choisi.
4. **Famille 2** : Icon, IconButton, ToggleIcon, Badge, Image, CircleImage, Button (densité, InputPadding), Card,
   RichText ; AspectRatio, Blur, Transform, Tooltip (proxys).
5. **Défilement** : SingleChildScrollView (Row / Column défilants), ListView (séparateurs, padding, horizontal,
   réordonnable), GridView, StaggeredView, PageView, Carousel, TabBar ; offsets par vue et molette.
6. **Formulaires et tuiles** : ListTile et ses variantes, Checkbox, Switch, Radio, Slider, RatingBar, CountController,
   ChoiceChips, CheckboxGroup, puis InputDecorator (TextField, DropDown, PinCode, CreditCardForm).
7. **Le reste** (familles 5 à 7) : boîtes extérieures exactes et emplacements réservés (cartes, médias, web, PDF,
   graphiques, animations, calendrier, chat, shaders, composants, widgets personnalisés).
8. **Bascule et nettoyage** : interrupteur allumé par défaut ; suppression de `Renderer::size`, `content_size`,
   `column_sizes`, `row_sizes`, `draw_column`, `draw_row`, `flow_size` / `flow_rects`, `padding_outside`,
   `extra::content_size` ; les dessins propres vivent dans `widgets/`.

### 3.12 Étape 1 réalisée (noyau) : ce qui diffère de cette conception

Le noyau est dans `src/layout/` (non branché, `#[allow(dead_code)]` sur le module jusqu'à l'étape 3) :
`geom.rs`, `tree.rs`, `prim/{mod,basic,flex,stack,wrap,scroll,paragraph}.rs`, `text/{mod,fixed}.rs`, `compose.rs`,
`tests/`. 123 tests unitaires, dont ≈ 90 portés de `packages/flutter/test/rendering/` avec les mêmes nombres
(box_constraints, flex, stack, size, wrap, aspect_ratio, limited_box, intrinsic_width, positioned_box, offstage,
box « Flex and padding », paragraph_intrinsics) et 33 cas propres (règles de TextPainter, cas subtils du § 1.4 et du
§ 2). Non portés : les tests de peinture, calques, sémantique, test de touche et `toString` détaillés, la moitié
`RenderListBody` de paragraph_intrinsics, `RenderBaseline` (hors liste) ; les deux tests de flex_test sur un
`textDirection` absent ou un `spacing` négatif n'ont pas d'objet (types Rust).

Écarts avec les § 3.2 à 3.6, et pourquoi :

- **`compose.rs` (nouveau)** : les compositions des widgets du framework lui-même (Container d'après
  `container.dart` `build`, SizedBox, Center, Align, Padding, Expanded, Flexible, Spacer, Positioned, DecoratedBox,
  Opacity…). Les `build` du registre (étape 3) et les tests les appellent comme le Dart exporté appelle ces widgets ;
  sans ce module, chaque `build` réécrirait la composition de Container. Chaque boîte garde le nom du widget dans
  `origin.flutter` (pour T6a).
- **`Prim`** : `Paragraph(Rc<ParagraphBox>)` au lieu de `Paragraph(ParagraphId)` : la boîte porte le texte déjà mis
  en forme (`Arc<dyn ShapedText>`, construit au `build`) et les propriétés propres à `RenderParagraph` (`softWrap`,
  `overflow`, `textWidthBasis`) ; il n'y a donc pas de table de paragraphes à tenir à jour. Ajouts :
  `OverflowBox(OverflowSpec)` (`RenderConstrainedOverflowBox`, racine de nombreux tests de Flutter et widget
  OverflowBox), `Custom(Rc<dyn CustomBox>)` (feuille à règle propre : boîtes de test de Flutter, plus tard le pont
  Legacy ou d'autres rendus sur mesure), les pas de `IntrinsicWidth` (tests), `Offstage(bool)`. `Leaf(LeafRule)` =
  `Fixed(Size)` / `Smallest` / `Biggest`. Restent pour leurs étapes : `Image`, `ShrinkWrapList`, `FillViewport`,
  `Grid`, `ListTile`, `InputPadding`, `InputDecorator`, `Legacy`.
- **`RBox`** : en plus du § 3.3, `parent` (pour `localToGlobal`), `constraints` (dernière mise en page réelle),
  `scroll_extent` (`maxScrollExtent` d'un ScrollView) et `text` (`TextLayout` : lignes + `paintOffset` du dernier
  `layout`, ce que le dessin lira). `Paint` est une énumération concrète (Decoration, Color, Opacity, Transform, Clip,
  Material, Hint) ; `Overflow` distingue la bande de Flex, le clip visuel (Stack, Wrap, ScrollView) et le texte coupé
  ou fondu.
- **Protocole** : `layout(t, id, c, dry)` comme prévu, plus `dry_layout`, `intrinsic`, `dry_baseline`,
  `actual_baseline`, `distance_to_baseline`, toutes sur `&mut BoxTree` ; les mémos (intrinsèques, mises en page et
  lignes de base sèches) sont vidés à toute modification de l'arbre (`node_mut`, comme `markNeedsLayout`), pas boîte
  par boîte. Les lignes de base sont portées pour toutes les primitives (y compris `CrossAxisAlignment.baseline`,
  que l'export n'écrit pas) ; comme dans Flutter, `Align` n'a pas de ligne de base sèche (`null`).
- **Directions** : `Alignment` est déjà résolu (LTR) ; Flex et Wrap gèrent aussi `TextDirection.rtl` et
  `VerticalDirection.up` parce que les tests de Flutter s'en servent (« Flex RTL »), l'export ne les écrit pas.
- **Erreurs de contraintes** : enregistrées par la seule mise en page réelle (`BoxTree::errors`, une fois par boîte
  et message), avec le message de Flutter. Repli : pour Flex, le comportement de Flutter en mode release (les
  enfants flexibles sont mis en page comme les autres, la Column épouse son contenu) — la mise en page sèche suit la
  même règle au lieu du `Size.zero` du mode debug, pour que sèche et réelle concordent ; pour toute taille infinie
  (Stack sans enfant non positionné, AspectRatio non borné, `stretch` non borné, Fill…), le repli générique de
  `prim::layout` : la plus petite taille permise sur l'axe infini, avec le message « was given an infinite size ».
- **Texte** : les traits `TextEngine` / `ShapedText` / `TextLines` sont ceux du § 3.6, avec `TextLines::width()`
  (la largeur d'entrée, nécessaire au `paintOffset` de TextPainter) ; `TextLines::paint(&mut DisplayList, …)` est
  remplacé par `as_any()` (le « paint handle » : le dessin de l'étape 3 retrouve l'objet du moteur par
  `downcast_ref`), la liste de dessin n'existant pas encore. `Span`, `Strut`, `TextHeightBehavior`, `Placeholder`,
  `LineMetrics` reprennent les champs de `dart:ui`. Le moteur de test `text/fixed.rs` a les métriques de la police
  de test de Flutter (carré de la taille de police, ascent 0,8 em), ce qui permet de porter les tests qui en
  dépendent ; `text/egui.rs` n'est pas fait (décision 3 : skia-safe, écrit par un autre agent contre ces traits).
  Les `WidgetSpan` (enfants en ligne) attendent RichText (étape 4) ; leurs `placeholders` sont déjà dans la spec.
- **Wrap** : la mise en page sèche suit l'algorithme séparé de Flutter (`_computeDryLayout`, sans tolérance), et la
  ligne de base sèche reproduit l'argument inversé de `computeDryBaseline` (wrap.dart:640).
- **ScrollView** : `_RenderSingleChildViewport` (axes vers le bas et la droite) ; l'offset est borné et devient le
  décalage de l'enfant.

### 3.13 Étape 3 réalisée (canevas, famille 1, Text) : ce qui diffère de cette conception

Branché derrière l'interrupteur, coupé par défaut : Canvas Settings › **Exact Layout (beta)** (`CanvasSettings.
exact_layout` → `Runtime.exact_canvas`) ou `FLOWCRAFT_EXACT_CANVAS=1`. Migrés (`WidgetSpec.build`, à côté de
`code()`) : Container, Row, Column, Flex, Stack, Wrap, Spacer, Divider, VerticalDivider, Text ; les 81 autres passent
par le pont. T6 (95 cas, boîtes à ±0,5 dp) : **100 % (371/371)**, famille 1 sans texte 348/348, avec texte 23/23 ;
interrupteur coupé 79,9 % et 17,4 %.

Modules (les noms du § 3.2 sauf mention) : `build.rs` (BuildCx, Mode, Platform, Media, NodeBoxes), `wrap.rs`,
`editor.rs`, `legacy.rs`, `canvas.rs` (nouveau : l'interrupteur, `draw_root` pour un corps de page ou un composant,
le pont ancien → nouveau), `paint.rs`, `dump.rs`, `style.rs` (nouveau : le style de texte de l'app),
`text/app.rs` (SkParagraph de `src/text_engine` avec les polices de google_fonts, et le dessin de ses lignes).

Écarts, et pourquoi :

- **Pas de `prim/legacy.rs` ni de `Prim::Legacy`** : le widget non migré est un `Prim::Custom(LegacyBox)` (le § 3.12 a
  ajouté `Custom` pour cela). Il ne peut pas tenir le `Renderer` (durée de vie) : celui de l'image en cours lui est
  prêté le temps d'une mise en page par une pile `thread_local` (`legacy::with_measurer`), imbricable (un widget migré
  dans un ancien dans un migré). Sans mesureur (diagnostics) la feuille est vide. Les mesures sont gardées par
  contraintes dans la boîte (l'ancien `size` est coûteux). Un widget non migré garde **toutes** ses enveloppes dans
  l'ancien moteur (padding, opacité, visibilité, animation) : seuls `Expanded` / `Flexible` (données du parent) et
  `align_self` (Align) sont posés par le nouveau. Ses `Placed` sont ceux de `Renderer::draw`.
- **Pont ancien → nouveau** : `Renderer::size` / `draw` d'un kind migré, interrupteur allumé, passent par
  `canvas::bridge_size` (contraintes `loose(max / s)`) et `bridge_draw` (contraintes **serrées** à la taille du
  rectangle donné : l'ancien parent a décidé de la taille, un étirement compris).
- **Enveloppes (§ 3.5)** : requête backend, FFAnimatedWidget, KeyedSubtree, Semantics, ExcludeFocus et
  FocusTraversal n'ont pas de boîte (sans effet de mise en page) ; l'opacité est une boîte `Opacity` ; le tap
  (`InkWell` / `FFFocusIndicator`) un proxy. Les données de flex vont sur la boîte la plus haute du nœud. Les
  animations de chargement de page ne sont pas encore jouées dans l'aperçu exact (la boîte est à l'état de repos).
- **Rôles des boîtes** : chaque boîte d'une composition sans nœud propre reçoit celui de son ancêtre (`fill_origins`,
  rôle `Wrapper`), pour qu'une erreur de contrainte nomme son widget. Le dump n'écrit que `outer` (la boîte sous le
  `KeyedSubtree` de l'export : la plus haute du nœud, Opacity comprise, même rectangle) et `own` ; `rect` est
  `[x, y, w, h]` comme les références de `golden/canvas/`.
- **Texte (§ 3.6)** : plus d'implémentation egui. Le style vient de `style.rs` : getter du thème +
  `.override(…)` du Text, fondus dans le `bodyMedium` de Material 3 hérité (`letterSpacing 0.25`, `height 1.43`,
  `leadingDistribution.even`, décision 5) ; couleur `primaryText` par défaut comme le thème exporté (le canevas
  ancien prenait Secondary Text pour les Label). La famille est celle du thème (`Inter`) ; `text/app.rs` fait ce que
  fait `GoogleFonts.inter(fontWeight:)` (variante la plus proche, `Inter_600` + secours `Inter`). Une famille hors
  de la table de google_fonts garde son nom (police de la plateforme). AutoSizeText est mis en page comme Text (sans
  recherche de taille) ; GradientText de sa première couleur. Le dessin : `SkiaLines::raster(s × pixels par point)`
  en texture egui, en cache par (contexte, paragraphe, échelle), oubliée après 120 images sans usage. Une police
  Google pas encore en cache est téléchargée (bloquant) à son premier usage.
- **Dessin (§ 3.7)** : la liste de dessin n'a ni `Glyph` ni `Image` (famille 2) ; `Transform` n'est pas joué ; les
  clips arrondis sont des clips rectangulaires (egui) ; l'ombre est l'ombre d'egui (flou en largeur, pas en sigma).
  `Legacy`, `Hint`, `EmptyRoot` (« Drag Widgets Into Column » d'une racine vide), `Dim` (widget caché grisé dans
  l'éditeur) et `ErrorHatch` sont des opérations de la liste, que le dessin egui confie au `Renderer`.
- **Débordement** : la bande de `RBox.overflow` est **toujours** dessinée dans le canevas exact (décision 4), que
  Show Overflows soit coché ou non ; une page n'a plus de défilement de cadre (`content_h` = hauteur du corps), un
  composant seul si. Les défilements internes (Row / Column défilantes) prennent `RtVal.scroll` ; `scroll_fraction`
  (Scroll To) n'est pas encore lu et la molette ne va pas encore à la vue défilante sous le pointeur.
- **Contraintes de page (§ 3.8)** : le rectangle du corps que calcule `screen.rs` (sous la barre d'état et l'AppBar,
  au-dessus de la barre de navigation, zone sûre déjà retirée) reçoit `loose` ; la SafeArea de page n'est donc pas une
  boîte, `Media.padding` ne garde que le haut non consommé (page sans SafeArea ni AppBar). Composant seul :
  `(0..W, 0..∞)`, sa taille aussi pour le cadre (`canvas::component_size`). Plateforme : `Platform::of_device`
  (iPhone → iOS), lue par aucune règle de la famille 1.
- **Mode** : Exact dans l'aperçu et le dump, Builder dans l'éditeur ; T6 dessine en Builder (`preview: false`), sans
  effet sur ses cas (aucun widget vide ni généré).
- **Erreurs de contraintes** : hachurées en rouge sur la boîte de sélection du nœud ; `diagnostics.rs` les ajoute en
  avertissements « Layout: … » (première phrase du message de Flutter) quand l'interrupteur est allumé quelque part
  (`canvas::enabled_anywhere`), via `layout::diagnose` : chaque page sur le premier téléphone du menu, en mode Exact,
  avec le moteur de texte de test et les widgets non migrés vides (pas de fenêtre ni de police nécessaires).
- **Tests** : `canvas.rs` › `exact_canvas`, un test par changement visible avec sa raison (texte d'une Row qui
  déborde, Divider invisible dans une Row, Container avec enfant pleine largeur, Expanded partagés par flex, page qui
  déborde au lieu de défiler, widget caché sans place dans l'app, indice des widgets vides dans l'éditeur seulement,
  pont dans les deux sens, erreur de contrainte, dump). Les tests existants de `canvas.rs` ne changent pas :
  l'interrupteur est coupé par défaut.

### 3.14 Étape 3, restes (moteur commun : dessin, texte, polices) : ce qui diffère de cette conception

- **Calques (§ 3.7)** : la liste de dessin a `TransformPush/Pop` (matrice dans les dp de la racine, déjà autour de son
  pivot), `ClipRRect` (coins arrondis ou ovale, anticrénelé ; `ClipPush` reste le clip rectangulaire franc),
  `OpacityPush/Pop` et `ShaderMaskPush/Pop`. Ce qu'egui ne sait pas dessiner (transformation, clip arrondi, opacité
  de groupe, masque) est un **calque Skia** (`layout/paint_skia.rs`) : les opérations du calque sont dessinées par
  Skia comme le moteur de Flutter (`saveLayer` avec l'alpha `round(o × 255)`, `clipRRect` anticrénelé, ombres floutées
  en sigma, texte par `Paragraph.paint`) dans une texture posée sur les pixels de l'écran, gardée par empreinte des
  opérations (+ zoom, position sous le pixel) et oubliée après 120 images. Un calque qui contient un widget de l'ancien
  moteur (ou une aide de l'éditeur) est **capturé** : ses formes egui sont tessellées puis découpées au polygone du
  clip et transformées sommet par sommet ; son opacité reste celle d'egui, forme par forme. C'est un premier pas du
  « backend Skia » du § 3.7, limité aux calques : le reste est dessiné par egui comme avant (scores T6 inchangés).
- **Transform** : `tree::Transform` a gagné `alignment` (résolu au dessin contre la taille de la boîte, comme
  `RenderTransform._effectiveTransform`) et les constructeurs `rotate` (quarts de tour exacts de `_computeRotation`),
  `scale`, `translate`. Le dump T6 suit `tester.getRect` : `Rect.fromPoints` des **deux** coins transformés (pas la
  boîte englobante) ; les `Placed` prennent la boîte englobante des quatre coins. Le widget Transform lui-même
  appartient à l'étape 4 (`compose::transform` suffit à son `build`).
- **Animations (§ 3.5)** : `layout/anim.rs`, des proxys Opacity / Transform au-dessus de la boîte extérieure du nœud
  (le `KeyedSubtree` est sous `FFAnimatedWidget`), seulement en mode Exact. « Au repos » ne veut pas dire « sans
  effet » mais **l'état de l'app une fois ses animations finies** (`pumpAndSettle` de T6, le dump) : un effet de
  chargement de page à sa fin (à son début après un aller-retour non bouclé), ce qui est sans effet pour les
  animations usuelles qui finissent sur le widget dessiné. Horloge de l'aperçu en marche (`time > 0`) : l'effet où
  l'horloge le met, comme l'aperçu de l'ancien moteur. En mode Builder : rien. Flip et Tilt sans la profondeur de la
  perspective ; Blur, Saturate, Shimmer et Tint pas encore dessinés. T6 dessine désormais ses images en mode Exact
  (`preview: true`), comme ses boîtes (sans effet sur les cas des étapes 3).
- **AutoSizeText** : `ParagraphBox::auto_size`, port de `_calculateFontSize` / `_checkTextFits` d'auto_size_text
  3.0.0 (minFontSize 12 par défaut, pas 1, maxFontSize infini, `wrapWords`) ; la boîte est le `LayoutBuilder` (pas de
  mise en page sèche : `Size.zero` ; intrinsèques 0, comme en release). Les contraintes n'arrivant qu'à la mise en
  page, le texte est mis en forme au `build` pour chaque taille candidate (le moteur les garde en cache).
- **GradientText** : pas une peinture de premier plan de SkParagraph comme envisagé, mais ce que fait le paquet
  simple_gradient_text 1.4.0 : `ShaderMask(modulate) › Text(blanc, textScaler 1)`, la boîte proxy portant
  `Paint::ShaderMask(ShaderGradient)` (dégradé linéaire aux alignements du paquet — ses `ttb` et `btt` sont inversés
  — ou radial de rayon × le plus petit côté). Le dégradé couvre la boîte du Text, que le paragraphe ne connaît pas au
  moment de sa mise en forme. `Span::gradient` reste (première couleur) pour qui l'utilise.
- **RichText** : `ParagraphSpec::root` (style du `TextSpan` racine, source du `ParagraphStyle` et de l'héritage des
  spans sans famille) ; `None` = le premier span, comme avant. Le `build` de RichText (étape 4) le remplit.
- **Polices** : la table couvre toutes les familles de google_fonts 6.3.3 (1 709 familles, 6 472 fichiers) dans
  `src/text_engine/google_fonts.bin` (300 Ko, généré par `golden/text/google_fonts_table.py`, lu une fois). Un fichier
  absent du disque est téléchargé **en arrière-plan** : le span garde sa famille simple (la police de secours de la
  plateforme le dessine) ; à l'arrivée `fonts::generation` change, le moteur du canevas résout de nouveau ses familles
  (ce qui enregistre la police et vide les paragraphes en cache) et egui reçoit une demande d'image. Les tests et le
  dump restent bloquants (`fonts::set_blocking`).

### 3.15 Étape 4 réalisée (famille 2) : ce qui diffère de cette conception

Migrés (`WidgetSpec.build`, à côté de `code()`) : Icon, IconButton, ToggleIcon, Badge, Image, CircleImage, Button,
Card, RichText, AspectRatio, Blur, Transform, Tooltip, et quatre enveloppes simples de la même ligne du § 3.5 :
MouseRegion, Draggable, DragTarget, Form. T6 (57 cas `family2_cases`, bloc 200, interrupteur allumé) : **boîtes
100 % (149/149)**, pixels 99,4, contenu 92,2, mise en page 91,4 (interrupteur coupé : 65,1 % des boîtes, pixels
95,8, contenu 70,5, mise en page 71,9). Les 95 cas des étapes précédentes restent à 100 %.

Compositions (lues dans le Dart exporté, codegen.rs pour les aides FlutterFlow, le SDK 3.38.9 et les paquets) :

- **Button** : `SizedBox(width?, height)` › `_InputPadding(48 × 48)` › `ConstrainedBox(min 64 × 40 + densité)` ›
  `Material` › `InkWell` › `Padding(padding + densité)` › `Align(center, 1, 1)` › `Text`, ou avec icône
  `Row(min, spacing: 8, [Padding(iconPadding) › Icon, Flexible(Text)])` (`_ElevatedButtonWithIconChild`, l'ordre
  inverse avec Icon Alignment end). Le texte du bouton hérite de `labelLarge` (`letterSpacing 0.1, height 1.43`) que
  `ButtonStyleButton` donne à son `Material`, pas de `bodyMedium` : `style::span_in(…, Inherited)` généralise
  l'héritage de l'étape 3 (`BODY_MEDIUM`, `LABEL_LARGE`, `NOTHING`). Le padding extérieur du Button
  (`outer_padding`) est maintenant une enveloppe de `layout/wrap.rs`, comme dans `Gen::node_inner`.
- **ToggleIcon** = l'`IconButton` de Material 3 (`_IconButtonM3`) : `_InputPadding(48)` › `ConstrainedBox(min 40 ×
  40)` › `Material` › `Padding(8)` › `Align(1, 1)` › Icon. **IconButton** = FlutterFlowIconButton : `Material(forme,
  bord « borderWidth ?? 1 »)` › `InkWell` › `SizedBox(buttonSize)` › `Center` › Icon. **Icon** : `SizedBox(size)` ›
  `Center` › glyphe (feuille carrée de la taille, `height: 1.0`).
- **Plateforme** : `Platform::density_adjustment` (standard, 0 sur Android et iOS), `tap_target` (48 + densité),
  `button_constraints` ; le canevas n'émule jamais un ordinateur, d'où l'absence de `compact` / `shrinkWrap`.
- **Badge** (badges 2.0.2, `BadgeState.build`) : seul, `[ScaleTransition] › AnimatedOpacity(showBadge) ›
  Material(CircleBorder) › Padding › Text` ; avec enfant, `Stack(loose, center, clip none)` et le badge
  `PositionedDirectional(top -8, end -10)` (topStart : `top -5, start -10`). Le 70 × 26 « Add Here » de l'ancien
  canevas n'est pas repris : un Badge sans enfant est dessiné comme dans l'app, aussi dans l'éditeur.
- **Card** : `Padding(4)` (marge M3) › `Material` › `[Padding]` › enfant ; vide : `smallest` dans l'app, le blanc
  100 × 100 du builder en `Mode::Builder` seulement (une feuille fixe à la place de l'enfant).
- **Image** : `RenderImage._sizeForConstraints` dans une `CustomBox` (`ImageBox`, pas de nouvelle primitive) :
  `tightFor(width, height).enforce(c)` puis `constrainSizeAndAttemptToPreserveAspectRatio(taille naturelle)`, la
  taille naturelle venant de `media::load` (pixels à l'échelle 1, comme `Image.asset` sans variantes). Avant le
  chargement : `smallest` dans l'app (comme Flutter), 200 × 140 dans l'éditeur (le repère de l'ancien canevas) ;
  une image d'une variable prend sa valeur « UI Builder » dans l'éditeur. CachedNetworkImage / OctoImage sont
  traités comme une `RenderImage` (leur repère de chargement n'est pas reproduit). **CircleImage** :
  `Container(d, d, cercle, clip)` › image `∞ × ∞`.
- **RichText** : un `RichText` ne fusionne pas le `DefaultTextStyle` : ni hauteur ni espacement de Material 3 ;
  chaque span a la famille, la taille, la graisse (gras = w700) et la couleur de son style, et hérite de
  l'espacement et de l'interligne du RichText (pile de styles du moteur). Écart : un span à bordure de focus est un
  `WidgetSpan(FFFocusIndicator(Text))` dans l'export ; il est mis en page comme son texte (le paragraphe ne sait pas
  encore placer des enfants dans ses espaces réservés).
- **Transform** : proxy de mise en page ; `tree::Transform` gagne `alignment` (le point d'origine dépend de la
  taille de la boîte : `RenderTransform._effectiveTransform`) et `Transform::apply`. `BoxTree::global_rect` remplace
  `global_offset` pour le dump et les `Placed` : les deux coins d'une boîte passent par les transformations de ses
  ancêtres, puis `Rect.fromPoints`, exactement ce que mesure `tester.getRect` (un enfant tourné ne donne pas sa boîte
  englobante). Le dessin de la transformation reste à faire (reste de l'étape 3).
- **Blur** : éteint, l'enfant seul (le nœud n'a pas de boîte propre, ses boîtes sont celles de l'enfant) ;
  `ImageFiltered` ; ou `ClipRRect` › `BackdropFilter` › `Container(color)`. Le flou n'est pas dessiné.
- **Tooltip** (aligned_tooltip 0.0.1), MouseRegion, Draggable (son premier enfant au repos), DragTarget (l'enfant ou
  le `Container(height, bord)` de repli) : proxys. **Form** : `Column(min, stretch)` avec `SizedBox(spacing)`.
- **Primitives** : `Prim::InputPadding(Size)` (`_RenderInputPadding`, avec intrinsèques et lignes de base) ;
  `compose::material` (forme, élévation, bord au premier plan, clip) et `compose::input_padding`. Dessin :
  `Special::Glyph` / `Op::Glyph` (glyphe de l'icône, police de l'éditeur) et `Special::Image` / `Op::Image`
  (`media::paint_on_canvas`, coins arrondis de son ClipRRect, cercle).
- **Banc T6** : les images des cas sont dans `golden/canvas/images/` (120 × 80 et 60 × 90, chemins relatifs à la
  caisse) ; l'export du banc copie `media::export_files` dans `golden/canvas/assets/` (ignoré) et garde l'`assets:`
  du pubspec généré ; le test Flutter attend le décodage des images (`precacheImage` dans `runAsync`, seulement si
  le cas en a) et charge `MaterialIcons-Regular.otf` (sinon flutter_test dessine des carrés). Les spans d'un
  RichText n'ont pas de clé (ce ne sont pas des widgets) : ils sortent de la liste des nœuds du cas. Les 95
  références existantes reviennent identiques.

### 3.16 Étape 5 réalisée (défilement) : ce qui diffère de cette conception

Migrés (`WidgetSpec.build`) : ListView, GridView, StaggeredView, PageView, Carousel, TabBar et PlaceholderWidget (la
case d'une page : son enfant tel quel, ou `Container()`) ; Row / Column défilantes lisent maintenant l'offset du
Runtime. T6 : 28 cas dans `scroll_cases()` (bloc 300), voir golden/canvas/README.md « Étape 5 ».

- **Une seule primitive au lieu de ShrinkWrapList / Grid / FillViewport** : `Prim::Viewport(ViewportSpec)`
  (`prim/viewport.rs`) = un viewport (`RenderShrinkWrappingViewport` si `shrink_wrap`, sinon `RenderViewport`, qui
  prend `biggest`) autour d'un seul sliver dans son `SliverPadding`, comme `BoxScrollView.buildSlivers` l'écrit ; le
  sliver est `SliverLayout::List | Grid | Masonry | Fill`. Tous les enfants sont mis en page (Flutter ne met en page
  que ceux du viewport et de sa marge de cache : ceux qu'il construit ont les mêmes boîtes ; l'étendue estimée d'une
  longue liste non entièrement construite peut différer, sans effet sur les boîtes). Pas de `reverse` ni de
  `cacheExtent`. Intrinsèques : 0 (Flutter les refuse en debug). Erreurs : « Vertical viewport was given unbounded
  height. » (sans `shrinkWrap` dans un axe non borné, ex. StaggeredView dans une Column défilante) et « … unbounded
  width. » (axe croisé), repli = la plus petite taille permise.
- **Offset** : `ScrollOffset::Pixels | Fraction | Page`, résolu à la mise en page contre `maxScrollExtent` (une
  fraction de Scroll To ne peut se calculer qu'après) ; `ScrollView` le prend aussi. `BuildCx::scroll_offset` lit le
  Runtime : `scroll_fraction` d'abord, puis `scroll` (dp) ; sans valeur, l'offset de départ de l'app : 0, la fin pour
  un ListView « Start at End » (l'export y saute après la première image), la page initiale d'un PageView, d'un
  TabBarView ou d'un Carousel (l'Active Page / Active Tab de l'éditeur en mode Builder, la page courante `RtVal.sel`
  dans l'aperçu). `BuildCx::scrollable(node, box)` enregistre la vue que la molette déplace.
- **Molette et rectangles** : `Placed` gagne `scroll_horizontal` ; le `Placed` d'un nœud est coupé aux vues
  défilantes qui l'entourent (`paint::scroll_clip`), comme ceux que l'ancien moteur pose pour un widget non migré
  (coupés à l'agrafe du peintre). Dans l'aperçu, la molette va déjà au `Placed` défilant le plus profond sous le
  pointeur ; elle prend maintenant le défilement latéral pour une vue horizontale. Dans l'éditeur, interrupteur
  allumé, la molette déplace la vue défilante sous le pointeur (offsets gardés dans `FlowApp.canvas_view_scroll`, remis
  dans le Runtime de l'éditeur à chaque image) et le cadre seulement hors d'elle. PageView, TabBarView et Carousel
  ne prennent pas la molette (on change de page par geste ou action, comme avant).
- **Copies du builder** : inchangées (`editor::generated`, mode Builder seulement) ; les listes générées en lisent
  les copies, l'aperçu et T6 non.
- **ListView** : les séparateurs sont des enfants du sliver (`.divide(SizedBox(…))`, le composant séparateur dans
  son `SizedBox`), le padding celui de `padding_code`. Réordonnable (liste générée) : sur Android et iOS, les
  poignées par défaut sont l'élément entier, rien n'est dessiné (l'ancien canevas dessinait l'icône de bureau) ;
  poignée Custom = `Stack(item, Positioned.fill(Align(centerEnd, composant)))`. Les composants écrits sans nœud
  (séparateur, poignée) passent par le pont, sans `Placed` du nouveau moteur. L'Empty List Widget n'est pas abaissé.
- **PageView** : `Container(width, height)` › `Stack` › [`Padding(margin)`] › viewport `Fill`, puis l'indicateur
  `Align` › `Padding` › un `SizedBox` de la taille que calcule smooth_page_indicator 1.1.0 (`SlideEffect` ou
  `ExpandingDotsEffect`) dont les points sont des boîtes décorées d'une `Stack`.
- **TabBar** : composé comme `_TabBarState.build` de Material 3 (onglet = `Center(heightFactor: 1)` ›
  `Padding(labelPadding)` › `SizedBox(46 | 72)` › `Center(widthFactor: 1)` › texte, `Padding(bottom:
  indicatorWeight)`, `Expanded` sauf défilante), le texte des onglets au style du TabBar sans l'héritage
  `bodyMedium` (le `DefaultTextStyle` de `_TabStyle` remplace celui du Material), l'indicateur (épaisseur
  max(poids, 3), largeur du libellé) et le séparateur de 1 dp (`outlineVariant` du thème clair exporté) comme boîtes
  décorées. Les onglets n'ont pas de `KeyedSubtree` dans l'export : T6 ne les mesure pas, mais ils restent
  sélectionnables (`NodeBoxes` posés par le TabBar). Les styles bouton (FlutterFlowButtonTabBar) sont mis en page
  comme l'indicateur (à vérifier contre ce widget généré).
- **Carousel** (carousel_slider 5) : `Container` › `AspectRatio(16 / 9)` › viewport `Fill(viewportFraction)`, chaque
  élément dans `[Center]` › `Transform.scale` › `Container(height: hauteur × MediaQuery.width × 9 / 16)`, la page
  10000 + initiale en défilement infini (les éléments d'avant la page montrée la précèdent). L'agrandissement du
  centre (`enlargeCenterPage`) est une transformation : ni dessinée ni dans les boîtes (l'étape 3 restante) ; T6 ne
  teste que des carrousels sans agrandissement.
- **Banc T6** : `canvas_test.dart` cherche les clés aussi hors scène (`skipOffstage: false` : un élément sorti du
  viewport mais construit dans la marge de cache, ex. « Start at End ») ; la liste des nœuds d'un cas (`t6_cases.dart`)
  ne garde que ceux dont l'export écrit la clé (pas les onglets) et que Flutter construit (pas les pages non montrées
  d'un PageView, d'un TabBar, ni les éléments d'un Carousel hors de la vue). Les 95 références existantes reviennent
  à l'identique.

### 3.17 Étape 6 réalisée (formulaires et tuiles) : ce qui diffère de cette conception

Migrés (`WidgetSpec.build`, à côté de `code()`) : ListTile, SlidableListTile, CheckboxListTile, SwitchListTile,
Checkbox, Switch, RadioButton, Slider, RatingBar, CountController, ChoiceChips, CheckboxGroup, TextField, DropDown,
PinCode, CreditCardForm et **Signature** (l'autre widget de formulaire du registre, famille 3). Pas d'ExpandableListTile
dans le registre (Expandable est de l'étape 5 / 7).

- **Le Dart exporté relu** (`layout/forms.rs` › `Dart`) : chaque `build` appelle le `code()` du widget, l'écrit sur une
  ligne (`dart::Call::flat`) et en relit les arguments (`Dart::parse`, `dart_edges`, `dart_radius`, `dart_len`,
  `dart_box_decoration`, `dart_strings`, et `style::dart_span` pour `FlutterFlowTheme.of(context).x.override(…)`) : la
  composition et les valeurs (styles de texte, paddings, bordures, tailles) sont celles que l'export écrit, sans
  refaire la logique des props. Un argument venu d'une variable garde la valeur du style.
- **Primitives** : pas de `prim/material.rs` (l'étape 4 y met `InputPadding`) mais `prim/forms.rs` : `ListTile`
  (`_RenderListTile._computeSizes`), `InputDecorator` (`_RenderDecoration._layout` + positions de `performLayout` :
  conteneur, label en ligne, entrée et indice sur la ligne de base, icônes préfixe / suffixe ; pas encore d'icône
  extérieure, de préfixe / suffixe texte, d'aide, d'erreur ni de compteur : l'export n'en écrit pas sur ces champs)
  et `Chip` (`_RenderChip._computeSizes`, sans avatar ni icône de suppression). Leur ligne de base sèche est `None`.
- **Héritage des styles (décision 5)** : `style.rs` gagne `M3Style` (bodyLarge, bodyMedium, labelLarge, titleMedium) :
  le titre d'une tuile hérite de `bodyLarge` (hauteur 1,5, espacement 0,5), le sous-titre de `bodyMedium`, le label
  d'une puce de `labelLarge`, le texte d'un champ de `bodyLarge` ⊕ son style ; le label en ligne d'un champ a une
  hauteur 1 (`_getInlineLabelStyle`), son indice la couleur `onSurfaceVariant` ; le texte d'un DropDown n'hérite de
  rien (`DefaultTextStyle(style:)` le remplace). Sans `labelStyle` (CreditCardForm), le label est en Roboto 16, que
  `flutter test` dessine avec sa police de test (carrés) : le score pixels de ce cas le reflète.
- **Plateforme** : `materialTapTargetSize` padded et densité standard sur iOS comme sur Android (téléphone) : Checkbox
  et Radio 48 (40 shrinkWrap, −8 en compact), Switch 60 × 48 (60 × 40), IconButton 48. Le Switch adaptatif d'un
  iPhone garde 60 × 48 (sans les marges de la variante Cupertino) ; aucun cas T6 iOS.
- **Paquets tiers** : RatingBar (`itemCount × (itemSize + itemPadding)`), PinCode (`Container(height: fieldHeight)` de
  la largeur offerte), Signature (`Center › LimitedBox › ConstrainedBox` du paquet) : boîte extérieure exacte, dessin
  d'avant. Slider : `_RenderSlider.computeDryLayout` (largeur et hauteur bornées, sinon 192 × 48).
- **Dessins propres (§ 3.7)** : `Special::Paint(node, partie)` sur la boîte, `paint::Op::Widget`, puis
  `widgets::paint_part` → `widgets/<w>.rs::paint(renderer, node, partie, rect)`. Déplacés de `render.rs` / `extra.rs`
  sans changement et appelés par l'ancien moteur aussi : Checkbox, Switch, Slider, RatingBar, PinCode, Signature. Par
  morceaux (la boîte de chaque contrôle, le texte en SkParagraph par le moteur) : icônes de tuile, contrôle d'une
  tuile, radios, cases d'un CheckboxGroup, icônes d'un CountController, flèche d'un DropDown. Le label flottant d'un
  champ rempli n'est pas encore dessiné (il garde sa place) ; l'ouverture d'une SlidableListTile non plus.
- **Banc** : `forms_cases()` (bloc 400), famille « forms » dans le rapport. Deux cas ajustés pour que Flutter les
  dessine : la SlidableListTile sans action (ses actions ne sont pas mises en page volet fermé, `find.byKey` échoue),
  le CountController à 160 de large (le défaut de 120 déborde dans l'app : 12 + 48 + compte + 48 + 12). **PinCode sans
  cas T6** : le code exporté plante dans Flutter au démontage de la page (« A FocusNode was used after being disposed » :
  la page et `pin_code_fields` disposent tous deux `_ffFocus[id]`), bogue de l'export signalé, non corrigé ici (l'export
  ne change pas pour le canevas).

### 3.18 Étape 7 réalisée (le reste des widgets) : ce qui diffère de cette conception

Migrés (`WidgetSpec.build`, 37 kinds) : ProgressBar, Timer, Markdown, HtmlView, Barcode, LottieAnimation,
RiveAnimation, VideoPlayer, MediaDisplay, YoutubePlayer, WebView, PdfViewer, GoogleMap, StaticMap, PlacePicker,
LanguageSelector, Calendar, Chart, MuxBroadcast, AdBanner, ChatPage, GenUIChat, ChatPreview, AudioPlayer,
ShaderWrapper, ShaderFill, ConditionalBuilder, FlippableCard, StickyHeader, Expandable, SwipeableStack,
PaginatedDataTable, DataTableHeader, DataTable, ComponentRef, ChildSlot, CustomWidget. Avec les étapes 3 à 6, **88 des
91 widgets du registre** ont leur `build`. Les trois restants n'existent que dans leur parent, qui les construit : les
spans d'un RichText (`RichTextSpan`, des `TextSpan` du paragraphe, pas des widgets), les onglets d'un TabBar (`Tab`)
et les actions d'une SlidableListTile (`SlidableActionWidget`, non mises en page volet fermé). Aucun widget ne passe
donc plus par `LegacyBox` comme nœud de page (test `reserved::every_widget_has_its_lowering`) ; `Special::Legacy`
et le pont restaient pour les composants écrits sans nœud (séparateur, poignée d'une liste, étape 5) et pour les
enfants qu'un contenu réservé dessinait : tous retirés depuis (« Contenu réservé » plus bas, § 3.19). T6 : 26 cas dans `rest_cases()` (bloc 500), famille
« 7 (the rest) » du rapport, voir golden/canvas/README.md « Étape 7 ».

- **Emplacement réservé** (`layout/reserved.rs`), *remplacé depuis* (voir « Contenu réservé » plus bas) : au départ,
  `Special::Reserved(node, profondeur)` sur la boîte du contenu et `paint::Op::Reserved`, dessinée par
  `Renderer::draw_reserved` (l'ancien dessin dans le rectangle du nouveau moteur). Tout cela est retiré : plus aucun
  contenu n'est dessiné ni mesuré par l'ancien canevas (`canvas::unrouted`, `reserved::{content, leaf, sized, measured,
  rule}` supprimés).
- **Règles de taille des paquets**, lues dans les sources du cache pub (version de `codegen::PACKAGES`) : vues de
  plate-forme (WebView, `height ?? 500` ; GoogleMap), PdfViewPinch chargé, chewie, fl_chart, Rive → la place donnée
  (`Biggest` dans le `SizedBox` / `Container` de l'aide FlutterFlow ; une place non bornée est une erreur de
  contrainte, comme l'app) ; `RenderBarcode` (la place, 2:1 sur un axe non borné, 200 × 100 sans borne) ;
  `RenderLottie` (`tightFor(w, h).enforce`, puis la composition, que le canevas ne lit pas, prise à 200 × 200 comme
  l'ancien canevas) ; MediaDisplay et StaticMap (`RenderImage` : l'`ImageBox` de l'étape 4, taille du cache média
  quand un côté est libre) ; YoutubePlayer (`AspectRatio` 16/9 en place portrait, le rapport de l'écran en paysage :
  `apply_aspect_ratio` du noyau) ; percent_indicator (carré 2r dans une `Column(min)`, ligne en `Expanded`) ;
  material_palette (`CustomPaint(size)`, sinon la place du `LayoutBuilder`, 200 sur un axe non borné). « Exact » =
  l'app une fois chargée (vidéo, shader, Lottie, PDF), pas l'état d'erreur de `flutter test`.
- **Compositions natives** (enfants placés par le nouveau moteur) : ConditionalBuilder (la branche choisie : dans
  l'app la première condition vraie de l'état de l'app, sinon ELSE ; dans l'éditeur la branche « Show in UI Builder »,
  une branche vide étant une ligne réservée de 40), FlippableCard (`Stack(passthrough, center)` des deux faces, la face
  tournée non peinte : sa `Transform` de perspective n'est pas jouée), Expandable (`Column(stretch)` de la ligne
  d'en-tête — `Expanded(Text(titleMedium))` et `Padding(8) › icône` — et du `Stack` d'`AnimatedCrossFade` : l'enfant
  caché reste dans l'arbre, positionné et invisible), SwipeableStack (les cartes montrées seulement, dans
  `Positioned.fill › Padding` ; le décalage et l'échelle des cartes de derrière sont des `Transform` de peinture, non
  jouées : T6 ne teste qu'une carte), StickyHeader (`Prim::StickyHeader`, `RenderStickyHeader` au repos dans
  `prim/sticky.rs` : contenu puis en-tête en contraintes relâchées, la boîte aussi large que le contenu, aussi haute
  que les deux, ou que le contenu avec Overlap Headers ; sans `Scrollable` au-dessus l'app lève une erreur que le
  canevas ne montre pas), Timer (le `Text` de `_text()`, Headline Small par défaut, dans un `GestureDetector`),
  ShaderWrapper (proxy autour de son enfant), DataTableHeader (son enfant).
- **Texte non analysé** (Markdown, HtmlView, DataTable, CustomWidget), *remplacé depuis* : au départ
  `reserved::measured`, la mesure de l'ancien moteur ; Markdown, HtmlView et DataTable sont désormais composés par le
  nouveau moteur (« Contenu réservé »), le CustomWidget est la boîte de ses dimensions. Calendar et AudioPlayer :
  hauteur calculée (lignes de texte par le moteur de texte, mois affichés et semaines du mois, `IconButton` de 48 /
  56), largeur = la place. ChatPreview : la tuile de deux lignes de Material 3 (72). Le texte d'un `FFEmbed` (AdBanner,
  MuxBroadcast, ChatPage, GenUIChat) en place non bornée n'est pas mesuré (0).
- **Composants** : `ComponentRef` construit l'arbre du composant dans le même `BoxTree` avec un `BuildCx` prêté une
  copie du runtime où les paramètres ont la valeur de l'instance (comme `Renderer::with_component`) ;
  `BuildCx.components` (pile de `ComponentScope`) donne aux `ChildSlot` les emplacements remplis de l'instance (un
  `ChildSlot` vide : rien dans l'app, sa taille d'aperçu réservée dans l'éditeur). Composant supprimé ou récursif :
  `SizedBox.shrink` (dans l'éditeur, l'ancienne boîte « Missing component », 120 × 40). Le contenu d'un widget de paquet dans
  un composant est construit et peint avec le nœud résolu dans le runtime de l'instance (test
  `component_ref::painted_content_reads_the_instance_runtime`).
- **Banc** : les cas des paquets qui ne se dessinent pas sous `flutter test` gardent leurs boîtes en tests unitaires
  de `layout/reserved.rs` ; une partie est désormais au banc (voir « Contenu réservé », banc). Les cas de l'agent
  précédent qui doublaient ceux des étapes 4 à 6 (MouseRegion, Draggable, DragTarget, Signature) ont été retirés.

#### Contenu réservé (suite de l'étape 7) : le contenu dessiné par le nouveau moteur

Plus rien du contenu des widgets de paquets n'est dessiné par l'ancien canevas. Trois moyens :

- **Composition** (boîtes, paragraphes SkParagraph) quand le paquet ou le helper généré est fait de widgets :
  FFEmbed (Mux : `Container › Center › Column › Text`), AdBanner (`FlutterFlowAdBanner` du chantier C sur le téléphone
  émulé, avant l'annonce : `SizedBox › Container(noir, centre) › Padding(8) › Text(10, blanc)` du texte de chargement ;
  dans l'éditeur, la bande grise « AdMob Banner » de l'original), ChatPage et GenUIChat (`FFChat` : en-tête de l'IA,
  deux messages d'exemple dans la liste, bulles de largeur maximale `maxWidth × 0,62 + 24` — primitive
  `Prim::ConstrainedBy`, contraintes fonction de la place reçue —, champ « collapsed » à points de suspension, bouton
  d'envoi), Divider et VerticalDivider stylés (styled_divider : trait de `DottedDecoration` en tirets, par `sketch`),
  ChatPreview (ListTile de
  Material 3 : CircleAvatar, titre, sous-titre, heure — tapée ou de sa variable — en `labelSmall`), PlacePicker (le `FFButtonWidget` construit comme
  un Button ; un Button sans couleur de texte prend celle du style du thème), LanguageSelector (`Container ›
  DropdownButton(isExpanded)` de Material : élément choisi = langue de l'aperçu, drapeau emoji, `arrow_drop_down`),
  AudioPlayer (`FFAudioPlayer` : Material, titre, `IconButton(iconSize: 40)`, Slider à 0, « 00:00 / 00:00 »), Chart
  (légende, titres d'axes de `SideTitlesWidget` : nom de l'axe dans sa bande, `RotatedBox(3)` à gauche — nouvelle
  primitive `Prim::RotatedBox` —, libellés `formattedValue` à chaque intervalle), Markdown, HtmlView, Calendar,
  DataTable et PaginatedDataTable (paragraphes ci-dessous).
- **Tracés** (`layout/sketch.rs`) : `ui.Path` / `ui.Paint` en dp (`Op::Path`, toujours dessinés par Skia : anticrénelage,
  extrémités, jonctions, arcs et tirets de Flutter), portés par `Special::Sketch`, une fonction du rectangle de la boîte
  au moment du dessin. ProgressBar (`_CirclePainter`, `_LinearPainter` de percent_indicator 4.2.2, arc de
  `startAngle - 90°`, barre coupée à son fond arrondi), Barcode (barcode 2.2.9 et qr 3.0.3 portés ligne à ligne dans
  `widgets/barcode_codes.rs` — QR, Data Matrix, PDF417, Aztec, Code 128/39/93, EAN-13/8, UPC-A, ITF, Reed-Solomon —,
  vérifiés contre le paquet Dart ; `RenderBarcode.paint` : un `drawRect` par barre, textes d'un code 1D, `RenderErrorBox`
  de debug pour une donnée invalide), Chart (fl_chart 1.0.0 : fond, grille en tirets [8, 4] à `getEfficientInterval`,
  aire sous la ligne, ligne cubique de `curveSmoothness` 0,35 ou droite, en tirets [6, 4], points de rayon 4, barres
  `spaceEvenly` arrondies, sections d'un camembert espacées de 2 autour du centre libre et leurs titres), et l'erreur
  d'un Lottie qui ne charge pas (`SizedBox › ErrorWidget` de debug de `LottieBuilder`).
- **Peinture du widget** (`widgets/platform_paint.rs`, `Special::Paint`) pour ce que seule l'app a : vidéo (premier
  image et contrôles de Chewie relevés sur FlutterFlow), YouTube et WebView (pages web : pas de moteur de navigateur
  dans l'éditeur), PDF (pas de moteur PDF), Google Map (tuiles d'un service en ligne), cadres d'un fichier Lottie
  (`crate::lottie`), shader (`crate::shader_canvas`), vidéo d'un Media Display ; et les aperçus de l'éditeur (slot
  Child Widget vide, composant manquant, branche vide d'un Conditional Builder, widget personnalisé). Le nœud peint est
  celui que reçoit `build` (valeurs liées résolues dans le runtime de sa portée). Rive : rien n'est dessiné (le canevas
  n'a pas de runtime Rive). Media Display (image) et Static Map : `RenderImage` du moteur (`Special::Image`), la Static
  Map chargeant l'URL Mapbox que l'export écrit.

Transformations au repos : les cartes de derrière d'une SwipeableStack (`Transform.translate(backCardOffset × k) ›
Transform.scale(nextCardScale ^ k)`) ; la face qui tourne le dos d'une FlippableCard, `rotateY(pi / 2)` sous la
perspective `setEntry(3, 2, 0.001)` : `Transform` porte la rangée de perspective `[g, h]`, utilisée pour les boîtes que
mesure `getRect` (`BoxTree::global_rect` projette les deux coins), la peinture gardant la partie affine (la face est de
largeur nulle). Une StickyHeader sans `Scrollable` au-dessus est l'erreur de l'app (`Scrollable.of() was called with a
context that does not contain a Scrollable widget.`), hachurée et dans les diagnostics (`prim/sticky.rs`).

Aperçu : un tap sur un Calendar ou sur les boutons de page d'un PaginatedDataTable agit sur les cellules et boutons du
nouveau moteur (`BuildCx::hits` → `RootOut::hits` → `ScreenOut::hits`), plus sur l'ancienne géométrie. Les états de
l'aperçu que l'ancien dessin lisait sont lus par les `build` (fusion avec l'étape 8) : la ligne de saisie d'un
ChatPage / GenUIChat est la place de son champ (`BuildCx::part`), l'indice s'efface pendant la saisie et le message
envoyé devient la dernière bulle (`messages.add` de l'`FFChat`) ; le PlacePicker touché montre le nom choisi ; le
bouton de l'AudioPlayer en lecture est `pause_circle_filled` ; le LanguageSelector montre la langue choisie dans son
menu, qui liste les langues de l'app (`localization::codes`, plus les `options` stockées et jamais exportées) ;
l'heure d'une variable DateTime d'un ChatPreview est celle de `ffChatTime` (`chat::time_label`).

*Calendrier et tableaux* (agent du 17/11). Calendar porte le helper `FFCalendar` généré : un `Column(min)` des mois
montrés, chaque mois avec son en-tête (`Row` de deux `IconButton` de Material 3 autour du titre, sur le premier mois),
les jours de la semaine, puis une `Row` par semaine de `Container(height: rowHeight, margin: 2)` ; jours hors mois
masqués en `SizedBox`, semaine ISO dans un `SizedBox(28)`, décorations et styles du helper. DataTable est le
`DataTable` de Material 3 sur une primitive `Prim::Table` (`RenderTable`, `IntrinsicColumnWidth`) : en-tête 56
(titleSmall), lignes 48, marges 24 / 28, séparateurs `outlineVariant`. PaginatedDataTable est `FlutterFlowDataTable ›
PaginatedDataTable2` de data_table_2 2.5.10 (largeurs de `DataTable2` lues dans les contraintes d'une primitive
`Prim::LayoutBuilder`, en-tête figé, lignes, cases à cocher M3, pied de 56 : « Rows per page: », « 1–10 of N », boutons
à 54 %) ; en-têtes et cellules sont les widgets du projet construits dans leurs cellules (`BuildCx.text_inherit` :
`titleSmall` hérité). Écarts : la ligne « indicateur de progression » de data_table_2 n'est pas dessinée ; jour choisi
et « aujourd'hui » ne sont pas au banc (pas de sélection initiale, `DateTime.now()`).

*Markdown et HTML* (agent du 17/11). `layout/markdown.rs` : analyse pulldown-cmark (CommonMark, barré, liens
automatiques GFM) en éléments de package:markdown, `MarkdownBuilder` de flutter_markdown 0.7.3+1 (blocs en
`Column(min, start)` espacés de 8, texte en `Wrap` › `SelectableText.rich` ou `Text.rich`, puces en `Row(baseline)` de
28, citation, bloc de code, règle) avec `MarkdownStyleSheet.fromTheme(ThemeData())` de Material 3 ; `SelectableText` =
`Padding(droite 3)` › paragraphe avec le strut de son style. `layout/html.rs` : analyseur HTML tolérant, `CoreBuildTree`
et `Flattener` de flutter_widget_from_html_core 0.16 (blancs, spans), opérations dans leur ordre (CssBlock, padding des
listes, bordure de hr, marges en `HeightPlaceholder` qui fusionnent, `HtmlListItem` et marqueurs), `buildBodyWidget`.
Le moteur de texte gagne la répartition de l'interlignage du strut (`Strut.leading_distribution`) et la résolution de
sa famille.

Banc T6 : polices de `flutter test` (une famille que le test ne charge pas, Roboto…, est dessinée avec `FlutterTest`,
`golden/canvas/FlutterTest.ttf`, extraite de `runtime/test_font_data.cc` ; `layout::text::app::set_test_fonts`) ; réseau
factice (`HttpOverrides` dans `canvas_test.dart`, `media::set_test_network` côté canevas : `https://t6.flowcraft.test/<f>`
sert `golden/canvas/images/<f>`, toute autre adresse répond 404). Au banc grâce à lui : images réseau (Media Display),
Lottie réseau ; l'AudioPlayer se dessine sous `flutter test` sans plugin. Restent hors banc, faute de pouvoir les
dessiner sous `flutter test` comme dans l'app : VideoPlayer et vidéo d'un Media Display (une `VideoPlayerPlatform`
factice donnerait la boîte et les contrôles de Chewie mais pas l'image : `Texture` ne se rend pas dans une capture de
test, et le canevas dessine les contrôles relevés sur FlutterFlow, pas un portage des `MaterialControls` de chewie),
YouTube et WebView (vues de plate-forme d'un navigateur : une `WebViewPlatform` factice ne montrerait qu'une boîte
vide, la page n'existant ni dans le test ni dans l'éditeur), Google Map (vue de plate-forme, tuiles d'un service en
ligne avec clé), PdfViewer (pdfx rend les pages par la plate-forme, `PlatformNotSupportedException` sous Linux ; le
canevas n'a pas de moteur PDF), Rive (`rive_common` charge une bibliothèque native par FFI, absente de `flutter_tester` ;
le canevas n'a pas de runtime Rive), shaders (`FragmentProgram.fromAsset` exige des shaders compilés par impellerc
pour la cible du test ; le canevas les exécute par `shader_canvas`). Leurs boîtes restent vérifiées par les tests
unitaires de `layout/reserved.rs`.

### 3.19 Étape 8 réalisée (bascule et nettoyage) : ce qui diffère de cette conception

Le moteur exact est **le** canevas : éditeur (mode Builder), aperçu (mode Exact), captures (`--screenshot`), vignettes
(storyboard, modèles, aperçu d'un composant, thèmes), `--layout-dump` et T6. Supprimés : Canvas Settings › Exact Layout
(`CanvasSettings.exact_layout`), `Runtime.exact_canvas`, `FLOWCRAFT_EXACT_CANVAS`, `canvas::enabled` /
`enabled_anywhere` / `set_setting`. T6 lit toujours le dump : **boîtes 100 % (857/857) sur 256 cas**, références
inchangées. `src/` de la branche : −4 079 / +2 650 lignes ; `render.rs` 2 220 → 637, `extra.rs` 2 711 → 704.
**Fusion avec le contenu réservé** (§ 3.18) : T6 **boîtes 100 % (964/964) sur 298 cas** (les 42 nouveaux compris),
pixels 99,5 ; ancien dessin supprimé : −1 945 / +306 lignes dans `src/` (dont les 1 795 de `layout/legacy/`, 70
gardées dans `layout/hint.rs`), `render.rs` 637 → 595.

- **Ancien moteur retiré** (liste du § 3.11, point 8) : `Renderer::size` (l'ancien), `content_size`, `column_sizes`,
  `row_sizes`, `draw_column`, `draw_row`, `flow_size`, `flow_rects`, `padding_outside`, `extra::content_size`, et avec
  eux `Renderer::draw` (l'ancien), `draw_inner`, `animate`, `builder_copies`, `with_component`, `list_layout`, les
  dessins des widgets que le registre construit, `chip_rects` et `tab_bar_geometry` (la géométrie que l'aperçu
  devinait), le chemin de l'ancien canevas dans `screen::draw_screen`, `Placed.accepts`. **Le pont** : `routes`,
  `bridge_size`, `bridge_draw`, `Special::Legacy`, `Op::Legacy`, `NodeBoxes.legacy`. Les trois kinds sans `build`
  (spans, onglets, actions, construits par leur parent) donnent un `SizedBox.shrink` s'ils se trouvent seuls ; le
  séparateur et la poignée composants d'une liste sont construits par `component_ref::build` (plus par l'ancien
  moteur).
- **Plus rien de l'ancien canevas** (fusion avec le contenu réservé, § 3.18) : le contenu des widgets de paquets
  étant construit et dessiné par le nouveau moteur, l'ancien dessin que l'étape 8 avait gardé dans `src/layout/legacy/`
  (`paint.rs` : `draw_reserved` et les dessins des widgets réservés ; `measure.rs` : l'ancienne mesure de Markdown,
  HtmlView, DataTable et CustomWidget ; `LegacyBox`) est supprimé, avec `Op::Reserved`, `Special::Reserved`,
  `canvas::unrouted`, la boîte réservée comme partie de `Placed`, `legacy::paint::calendar_days_for` (l'aperçu prend
  les jours dans `ScreenOut::hits`) et les aides qui ne servaient qu'à lui (`Renderer::font`, `spec_text_look`,
  `is_visible` — la règle est `layout::wrap::shown` —, `icon_picker::text_family`, `divider::paint_line`). Reste
  `layout/hint.rs` : l'indice d'un widget vide (« Example ↓ Column »…, aide de l'éditeur, `HintBox`), mesuré par le
  `Renderer` de l'image (`with_measurer`, `Renderer::hint_size`) et dessiné par `Renderer::draw_hint`.
- **`Renderer`** n'est plus qu'un contexte de dessin (peintre, zoom, thème, dessins propres, indices, bande de
  débordement) ; `Renderer::size` / `draw` passent par le moteur exact (`canvas::measure` en contraintes lâches,
  `canvas::draw_in` serrées), Android, `MediaQuery` de la taille logique ; un composant édité seul et la barre de
  navigation composant prennent la plateforme de l'appareil.
- **Show Overflows** : la bande de débordement est dessinée dans l'éditeur seulement avec ce réglage (comme l'ancien
  canevas et FlutterFlow : « as they will appear in Test Mode »), toujours dans l'aperçu (l'app en mode test) et T6 ;
  le § 3.13 la dessinait toujours.
- **Diagnostics** toujours actifs (avertissements « Layout: » dans la barre d'état et la liste des problèmes), un par
  widget (sa première erreur), gardés tant que l'empreinte du projet (`gen_cache::project_fingerprint`) ne change pas,
  et calculés dans un contexte egui du fil qui ne charge aucune image (`media::set_offline`).
- **Dessin** : une opération feuille entièrement hors de ce que montre le peintre n'est pas dessinée ; un texte ou un
  calque plus grand que la texture maximale du GPU est tramé à l'échelle la plus grande qui tient (egui paniquait).
- **Aperçu interactif** : chaque `build` désigne les boîtes que l'aperçu touche (`BuildCx::part` → `Placed::parts`) :
  options d'un RadioButton et d'un CheckboxGroup, boutons d'un CountController, boîte d'un Slider (et sa piste,
  `slider::track`, la même qu'au dessin), cellules d'un RatingBar (`rating_bar::cells`, axe vertical compris), en-tête
  d'un Expandable, zone d'une Signature, ligne de saisie d'un TextField, puces d'un ChoiceChips, actions d'une
  SlidableListTile ouverte, place du champ d'un chat ; les jours d'un calendrier et les boutons de page d'une
  PaginatedDataTable sont des `hits` (§ 3.18). Les
  onglets d'un TabBar sont leurs propres boîtes. La boîte de texte vivante d'un TextField se pose sur la ligne de saisie
  et le canevas dessine le champ sans son texte (`Runtime.live_inputs`). **Erreur d'un champ** (Validate Form) :
  `_HelperError` de `_RenderDecoration` (écart 4 de Material 3, `bodySmall` en `colorScheme.error`, ou l'`errorStyle`
  exporté). **SlidableListTile** : nouvelle primitive `Prim::Slidable` (le `Stack` de flutter_slidable avec
  `ScrollMotion` : le contenu glisse de la partie ouverte du volet, le volet entre par la droite, découpé), le volet
  (`Row` de `SlidableAction`) n'étant construit qu'ouvert : aperçu (tap ou glissé) et Open Slidable de l'éditeur.
  **Scroll To Index** fait défiler la liste (plus la page, qui ne défile plus : `pv.scroll`, `scroll_fraction` et
  `scrollables` supprimés) à partir des boîtes entières des éléments (lignes du dump) ; Scroll To sur une cible qui
  n'est pas une vue défilante ne bouge rien, comme l'app. La poignée par défaut d'une liste réordonnable est l'élément
  entier (téléphone).
- **Polices** : depuis le § 3.14 rien ne bloque une image ; vérifié dans l'application (Xvfb) avec un cache de polices
  vide et un thème en Lobster / Pacifico : téléchargées en arrière-plan, appliquées avant la 118ᵉ image, même durée
  qu'avec le cache plein.
- **Tests** : `layout::paint::painted_texts` (tests seulement) rend les paragraphes peints (le texte du canevas est une
  texture) ; les `Placed` de la dernière image sont dans les données du contexte (`canvas_placed`). Nouveaux :
  `preview_gestures_hit_the_exact_boxes`, `preview_tabs_and_scroll_to_index_follow_the_exact_layout`,
  `a_palette_widget_dropped_on_the_canvas_is_inserted_at_the_pointer`, `hover_wheel_and_zoom_follow_the_exact_canvas`.
  T4 : seules la barre d'état (compteur d'avertissements), le canevas visible sous le panneau dans la fenêtre de
  9 000 px des cas (indices de colonnes vides) et les formes vides d'un calque capturé changent.
- **Bugs trouvés et corrigés** : `diagnose` créait un `egui::Context` à chaque appel (chaque image, par la barre
  d'état) : toutes les images distantes du projet étaient téléchargées de nouveau à chaque image et leurs textures
  jamais libérées (18 Go en tests), 10 à 300 ms par image ; textures de plus de 2 048 px (panique d'egui) ; le
  `ComponentRef` ne passait pas `anim_t0` ni les vues défilantes enregistrées (`scrolls`) au contexte de son arbre ;
  le curseur du Slider (10 dp au lieu des 24 de la piste dessinée) ; les étoiles d'un RatingBar (pas de taille + 4
  au toucher, de taille au dessin, axe vertical ignoré) ; les onglets touchés d'après l'ancienne géométrie ; le volet
  d'une SlidableListTile et la ligne d'erreur d'un champ non dessinés par le moteur exact ; Scroll To Index sans effet.
- **T4 après la fusion** (31 références, aucune ligne de panneau) : le canevas visible sous le panneau suit le contenu
  réservé du nouveau moteur. StickyHeader : « 1 Warning » dans la barre d'état (sans `Scrollable` au-dessus, l'erreur
  de l'app, § 3.18) ; PaginatedDataTable sans Table Height : les hachures de l'erreur de Flutter (l'export écrit
  `SizedBox(height: null)` et la `Column` de la page donne une hauteur non bornée au `Column` à `Expanded` de
  `PaginatedDataTable2`) ; StaticMap : plus le repère dessiné par l'ancien canevas (l'image Mapbox, non chargée au
  banc) ; Chart, ProgressBar, SwipeableStack, DataTableHeader : le nombre de formes vides des calques capturés.
  Ces écarts ne dépendent pas de la plate-forme : appliqués aussi aux références de macOS (à confirmer sur le Mac).
- **PaginatedDataTable sans hauteur** (après la fusion) : l'original l'ajoute en `Expanded` (round20/code/DataTable.dart,
  `Expanded(child: FlutterFlowDataTable<dynamic>(…))` ; panneau de l'original : Expansion sur Expanded) ; le modèle
  d'une nouvelle table a donc `flex` 1, comme GridView, Markdown, GoogleMap… Son `PaginatedDataTable2` reçoit la
  hauteur bornée de la page, plus d'erreur. Le modèle faisant partie du format des fichiers compacts, **format 4** :
  une table d'un fichier de format 2 ou 3 qui omettait son `flex` garde l'ancien défaut, 0
  (`data_table::upgrade_to_format_4`). Sans Expanded ni hauteur, c'est toujours l'erreur de l'app.
- **Image qui ne charge pas** (Image, CircleImage, Media Display, Static Map, image d'un drapeau) : dans l'aperçu et
  T6 (l'app en debug), `_debugBuildErrorWidget` d'`Image` (`reserved::image_error` : Placeholder rouge sombre,
  `FittedBox` › texte de `NetworkImageLoadException` avec le statut HTTP de la réponse, `media::error_text`) ou
  l'`errorBuilder` d'une Image (icône `broken_image_outlined`) ; nouvelle primitive `Prim::FittedBox`
  (`RenderFittedBox`, `BoxFit.contain` centré). Pendant le chargement, rien (comme l'app) ; dans l'éditeur, inchangé.
  T6 bloc 1200 (4 cas). Au banc des panneaux, le Static Map ne charge pas son image (pas de réseau) : rien, comme
  l'app pendant le chargement.
- **Bugs de la fusion trouvés et corrigés** : l'heure d'une variable DateTime d'un ChatPreview n'était plus formatée
  comme `ffChatTime` ; la ligne de saisie d'un chat dans l'aperçu se posait d'après la boîte réservée (supprimée),
  l'indice restait sous le texte tapé et le message envoyé n'apparaissait plus ; le PlacePicker touché ne montrait
  plus le lieu choisi, l'AudioPlayer en lecture plus son bouton pause ; le menu d'aperçu d'un LanguageSelector listait
  les `options` stockées (jamais exportées) et le choix n'était pas montré (§ 3.18, « Aperçu »).

---

## 4 · Estimation et risques

### 4.1 Effort (une personne aidée d'agents)

| Étape | Effort | Remarque |
|---|---|---|
| 1 Noyau + tests portés | 1,5 sem | algorithmes connus, tests de Flutter disponibles |
| 2 Texte (interface, TextPainter, egui) | 1 sem | hors SkParagraph (autre agent) |
| 3 Enveloppes, famille 1, Text, dessin, Placed, pont | 2 sem | l'étape qui fixe les interfaces |
| 4 Famille 2 | 1,5 sem | Button (ButtonStyleButton) est le plus long |
| 5 Défilement et listes | 1,5 sem | slivers simplifiés (shrinkWrap seulement) |
| 6 Formulaires et tuiles | 2,5 sem | InputDecorator ≈ 1 sem à lui seul |
| 7 Le reste | 1,5 sem | boîtes exactes, contenu réservé |
| 8 Bascule et nettoyage | 0,5 sem | |
| **Total** | **≈ 12 sem-personne** | 8 à 10 sem de calendrier (étapes 4 à 7 en parallèle par agents) ; plan initial 6 à 8 |

Les étapes 1 à 5 (≈ 7,5 sem-personne, ≈ 6 sem de calendrier) couvrent l'essentiel des pages réelles.

### 4.2 Risques

| Risque | Parade |
|---|---|
| **Métriques du texte** (egui ≠ SkParagraph : mise en forme, hauteur de ligne, coupures) : un mot de plus sur une ligne décale toute la page | Fixtures T6 « texte seul » dès l'étape 2 ; scores boîtes séparés avec et sans texte ; interface prête pour SkParagraph ; mêmes fichiers de police que l'export |
| Le canevas change d'aspect là où il imitait des captures (Container avec enfant pleine largeur, texte d'un Row qui déborde au lieu de se replier, Divider invisible dans un Row) | C'est le comportement de l'app : décision écrite à l'étape 3, liste des changements visibles, tests de `canvas.rs` mis à jour avec leur raison |
| Valeurs par défaut Material selon la plateforme (densité, cible tactile 48, Material 3) | `Platform` dans `BuildCx` ; goldens T6 faits sur la même plateforme que celle émulée ; décision téléphone = Android ou selon l'appareil |
| Erreurs de contraintes (flex non borné, ListView sans hauteur) : Flutter n'a pas de « bonne » taille | Repli déterministe + boîte hachurée + diagnostic ; jamais de panique |
| Coexistence trop longue des deux moteurs, pont Legacy approximatif (il ne connaît pas les min) | Interrupteur coupé tant qu'une famille n'est pas à 100 % ; ordre des familles par usage ; suppression à l'étape 8 |
| Intrinsèques coûteuses (IntrinsicHeight / Width imbriqués : quadratique) | Mémo par (boîte, dimension, étendue), comme `_LayoutCacheStorage` de Flutter |
| Images : taille 0 avant chargement, différente après | Taille naturelle tirée du cache `media.rs` ; T6 sur des images locales |
| Paquets tiers (fl_chart, table_calendar, pin_code_fields, google_maps…) jamais exacts à l'intérieur | Boîte extérieure exacte, contenu réservé clair (plan, phase 5) |
| `build` qui diverge de `code()` au fil des corrections de l'export | Test de structure T6a sur tous les projets de test, à chaque `cargo test` |
| Le zoom : rejouer la mise en page egui à `taille × s` avec les coupures imposées peut décaler des glyphes d'un pixel | Mesuré par le score pixels T6 à plusieurs zooms ; sinon dessin par mise à l'échelle d'une texture |

### 4.3 Décisions à prendre avant l'étape 3

1. « Exact » = l'app Flutter ; les aides du builder sont des substitutions de l'éditeur (proposé ici).
2. Plateforme émulée pour un téléphone (Android pour tous, ou iOS pour les iPhone).
3. Le moteur de texte de l'étape 3 (egui ou SkParagraph), selon les chiffres de l'étape 2 et de l'essai.
4. `canvas_scroll` limité au cadre d'un composant (la page déborde au lieu de défiler, comme l'app).
