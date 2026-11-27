---
date: 2026-11-27
type: fonctionnalite
cible: src/widgets/page_view.rs, src/widgets/text_field.rs, src/widgets/chart.rs, src/widgets/image.rs, src/conformity.rs
statut: integre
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

## Résultat (27/11, branche `export-conformity-last`)

Mesurées une par une (`FULLAPP_CONFORMITY_DUMP=<dossier>` écrit la valeur avant/après de chaque ligne ✗ à l'export),
les lignes de cette entrée sont des réglages que FlutterFlow n'écrit pas non plus là où ils étaient mesurés ; l'export
les écrit déjà là où FlutterFlow les écrit (✓ dans l'inventaire complet du 27/11). La mesure les classe maintenant « · »
avec leur motif (`conformity::not_written_here`) :

- indicateur du PageView du composant `pagamento` : `hasIndicator` est faux, aucun point n'est écrit ;
- bordure du TextField de mcZq… : `inputBorderType: none` (InputBorder.none, sans couleur, épaisseur ni coins) ;
- icône de fin et bouton d'effacement du TextField `password` : champ mot de passe, son suffixe est l'œil ;
- courbes du Chart de WTia… : `chartType: BAR`, les options de ligne ne sont pas écrites ;
- `cacheFadeDuration` : image d'asset ou `cached: false`, pas de CachedNetworkImage ;
- `StaggeredView.visibility.visibleValue` : la perturbation renommait la variable d'état (`escolhaTrue ✱`, inconnue) ;
  elle change maintenant une valeur, pas un nom (`REFERENCES`), et le premier élément d'une liste qui en a une ;
- `LIST_MAP` de Q5HI… : l'occurrence mesurée est dans une action désactivée (`disableAction`), que FlutterFlow n'écrit
  pas ; la mesure le dit.

Vrai manque corrigé en route : une instance de widget personnalisé ancienne (nœud `Container` avec `customWidgetName`,
66 instances dans 31 modèles, dont Datepicker2 de WTia…) était importée comme un Container vide ; elle est importée en
widget personnalisé (arguments et callback compris). Autres restes trouvés : `2026-11-27-export-restes-bordure-titre-etat.md`.
