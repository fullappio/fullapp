---
date: 2026-11-28
type: concept
cible: module/build/src/render/layout/forms.rs, widget/ui/choice_chips.rs, widget/ui/tab_bar.rs ; golden/page
statut: integre
---

## Observation

Le canevas exact (le seul canevas, `Mode::Exact`, aussi celui du banc des pages) imite depuis 1cb61618 et cf52e714 le
canevas web de FlutterFlow : TextField lu du code avec `density_dy: -8.0`, ChoiceChips à marge 4/2 sans cible tactile
de 48, TabBar en Material 2 (`theme.material3` éteint). L'app exportée, sur un téléphone, a la densité standard et
Material 3 (l'export n'écrit ni `useMaterial3: false` ni `visualDensity`). Le banc des pages, qui compare le canevas à
l'app, perd 87 boîtes sur 2 909 dans ai_small, tasks, rendez_vous, online_actions, travel_app et sample.

## Contexte

Remise à 100 % du banc des pages avant la fusion de la refonte (28/11). Trois lignes rendaient le banc à 100 % sur ces
projets — `density_dy: if cx.preview() { 0.0 } else { -8.0 }` est faux car `preview()` vaut `Mode::Exact` : il casse
`the_canvas_lays_fields_and_tiles_out_in_material_2`. Retirées, `main` restant la référence du rendu.

## Action proposée

Choisir une seule vérité : (a) le canevas montre l'app sur le téléphone choisi (densité de la plate-forme, Material 3,
cible tactile de 48 sur iOS/Android) et le test et les états de parité « Widgets » concernés sont refaits ; ou (b)
l'export suit FlutterFlow (`useMaterial3: false` quand Material 3 est éteint, densité de FlutterFlow), l'app et le
canevas restent d'accord et le banc repasse sans toucher au canevas ; ou (c) le banc dessine l'app avec la densité du
canevas.

## Critère de vérification

`golden/page/run.sh --compare` aux chiffres de `baseline.tsv` pour ces six projets, et
`the_canvas_lays_fields_and_tiles_out_in_material_2` vert.

## Intégration (28/11, branche t3/canvas-material3-standard-density) — décision (a)

Le canevas (éditeur et aperçu) montre l'app exportée sur le téléphone : Material 3 et densité standard, l'export
inchangé. `forms::canvas_m2` retiré (marges Material 2 des champs, lignes à la hauteur de la police, marge verticale 4
des tuiles), TextField sans `density_dy: -8`, ChoiceChip en Material 3 (marge 8, cible tactile de 48 sur iOS et
Android), TabBar toujours en Material 3 (indicateur arrondi, trait `outlineVariant`, 46 + épaisseur de l'indicateur),
quel que soit le réglage Material 3 du thème (que l'export n'écrit pas). Le test devient
`the_canvas_lays_fields_and_tiles_out_in_material_3` (53, 66, 46 dans l'éditeur comme dans l'aperçu, les hauteurs de
Flutter). Banc des pages : 100 % sur les dix projets hors vocostar ; `baseline.tsv` inchangé.

Reste ouvert : l'interrupteur Material 3 de Thème (`theme.material3`) n'agit plus ni sur le canevas ni sur l'export ;
le garder (FlutterFlow l'a) ou lui faire écrire `useMaterial3` à l'export est une autre décision.
