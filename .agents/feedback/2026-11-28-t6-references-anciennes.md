---
date: 2026-11-28
type: fonctionnalite
cible: golden/canvas (porte T6), module/build/src/gate/canvas_t6.rs
statut: ouvert
---

## Observation

Les références de T6 (`golden/canvas/ref/`) ne sont plus celles de l'export actuel : le `pubspec.yaml` que
`canvas_t6_export` écrit aujourd'hui diffère de celui du dépôt (`flutter_web_plugins`, `dropdown_button2`,
`flutter_lints`, `generate: true`, autres noms d'images), et des cas montrent l'ancien export : ToggleIcon 48 × 48
(l'export écrit maintenant `tapTargetSize: shrinkWrap`, 40 × 40), CheckboxGroup de 107 de large (l'export l'étend
maintenant à toute la largeur), ChoiceChips avec une marge de libellé verticale et Option 1 choisie (plus écrites
par défaut), CreditCardForm de 108 de haut. `golden/canvas/run.sh --check` ne passe plus l'export : les images des cas
sont cherchées depuis le dossier courant (`export_files` hors de `with_project_file`), puis
`no page class in lib/pages/t6_container_size/t6_container_size.dart` (structure des pages exportées changée).

## Contexte

Passage du canevas en Material 3 à densité standard (28/11) : T6 `--compare` monte de 93,2 % à 93,8 % (955/1018),
mais ses écarts restants ne disent plus ce que fait l'app ; le banc des pages, dont les références viennent de l'app
actuelle, a servi de juge.

## Action proposée

Réparer `canvas_t6_export` (images des cas lues depuis la racine du dépôt comme dans `canvas_t6`, classe de page
cherchée dans la nouvelle structure de `lib/pages/`), refaire les références avec `golden/canvas/run.sh`, puis relire
les écarts restants (wrap, markdown, expandable, audio, calendar, embed).

## Critère de vérification

`golden/canvas/run.sh --check` repasse (Flutter redonne les références du dépôt) ; toggle_icon, checkbox_group,
choice_chips et credit_card_form à 100 % des boîtes.
