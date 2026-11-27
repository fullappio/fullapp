---
date: 2026-11-27
type: fonctionnalite
cible: src/widgets/page_view.rs, src/widgets/text_field.rs, src/widgets/chart.rs, src/widgets/image.rs, src/conformity.rs
statut: ouvert
---

## Observation

`--conformity --only` sur quatre petits modèles (BXjI90NDvjVEGqyBRS1g, mcZqYMLon5kuf3v56ALt, Q5HICbTYpkySLfwbM1lp,
WTia2vocFBedGeNC49J4), avec le canevas et l'aperçu, montre des lignes ✗ dans la colonne « d export » que l'échantillon
sans interface du 27/11 ne voyait pas : options de l'indicateur d'un PageView dans un composant (couleurs, tailles,
espacement), `TextField.inputDecoration.borderRadius.allValue`, `focusBorderColorValue`, `showClearButton`,
`trailingIconValue`, options des courbes d'un Chart (`curvedValue`, `fillBelowLineValue`, `showDotsValue`),
`Image/CircleImage.image.cacheFadeDuration`, `StaggeredView.visibility.visibleValue`, et `LIST_MAP`/`ENUMS` mesurés en
retirant toute la source.

## Contexte

Mission « derniers restes de l'export » (DropDown, validations de formulaire) : ces lignes sont hors de son périmètre.
Les colonnes b et c de ces modèles ont aussi de nombreuses lignes ✗.

## Action proposée

Mesurer chaque ligne une par une (une perturbation peut toucher une occurrence que FlutterFlow n'écrit pas) puis
corriger l'export ; vérifier que la mesure « Remove » d'une source au fond d'une expression a un sens.

## Critère de vérification

`fullapp --conformity marketplace-local --only <ces 4 modèles>` : colonne « d export » sans ligne ✗.
