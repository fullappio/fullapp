---
date: 2026-11-28
type: concept
cible: module/build/src/render/layout/forms.rs, widget/ui/choice_chips.rs, widget/ui/tab_bar.rs ; golden/page
statut: ouvert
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
