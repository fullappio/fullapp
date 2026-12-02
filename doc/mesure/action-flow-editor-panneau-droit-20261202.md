# Action Flow Editor — panneau droit aligné sur FlutterFlow 7.2.45 (2 décembre 2026)

La capture de référence du 20/11 était en FlutterFlow **7.2.44** ; la version installée sur le Mac (MabzaMini) est
passée en **7.2.45**. Le 2/12, le panneau droit a été capturé dans le vrai Studio (projet VocoStar, page
`UserRecordText`, bouton `Button`, flux `On Tap`) : 15 PNG + OCR dans
[`evidence/parite/actions/flutterflow/action-flow-editor/`](../../evidence/parite/actions/flutterflow/action-flow-editor).

## Ce que les captures montrent

- Panneau de 338 pt, contenu de 313 pt ; libellés à 11–12 pt du bord, champs à 20 pt (retrait de 8–9 pt par rapport
  aux libellés), champs de 32 pt de haut, cartes de 47 pt d'en-tête avec un champ interne de 287 × 32.
- Un **select d'action** en haut (`Custom Action userCreditsCheck`, `Action Block initUp`, `Navigate To UserUpload`,
  `Play Sound`, `Alert Dialog`), puis les réglages.
- Les valeurs sont des **cartes repliables** avec `Type: …`, un libellé `Value` et une **chip** (icône de type +
  valeur + crayon), pas des champs pleine largeur. `Custom Action` a `Set Action Arguments`, `Action Output Variable
  Name`, `Non-Blocking` ; `Action Block` a `Type`, `Project Name`, `Action Block Name` + `View`, `Update Page After`,
  `Non-Blocking` ; `Navigate To` a `Select Page`, `Allow Back Navigation`, `Transition Type` (menu étroit),
  `Parameters` en lignes à chevron, `+ Define` ; `Play Sound` a `Name`, `Audio Type`, la carte `Network Path`,
  le slider `Volume` + saisie, `Await Playback` ; `Informational Dialog` a `Alert Dialog Type`, les cartes
  `Title`/`Message`/`Dismiss Text`, `Non-Blocking`.
- Le récapitulatif de condition ouvre une **fenêtre `Set Variable`** (Type: Boolean, Variable / Multiple Conditions,
  Apply Opposite Statement, AND/OR, First Condition / OR, chips, `+ Add Condition`, toggles Default/UI Builder,
  Cancel/Confirm) ; chaque condition ouvre une seconde fenêtre (`First Value`, opérateur, `Second Value`).
  Le menu d'actions est un **menu déroulant sous le select** ; `Disable Action` est dans le menu contextuel de la
  carte, pas dans le panneau.

## Implémenté dans FullApp

- `module/build/src/action/ff_panel.rs` : formulaire du panneau droit pour `custom_action`, `action_block`,
  `navigate_to`, `play_sound` et `informational_dialog`, avec le select d'action, les libellés, les champs alignés
  sur les libellés (313 pt), les cartes repliables à en-tête de 47 pt et fond `#121415`, les chips de valeur orange,
  l'output, `Non-Blocking`, `Update Page After`, le rail de volume de 197 pt et les lignes de paramètres de page.
  Le select d'action ouvre désormais le menu en **overlay de 313 pt, 5 pt sous le champ** : recherche, lignes de
  catégorie de 32 pt avec icône et chevron, dépliage en place et sous-groupes (`09`/`09b`). L'insertion par le `+`
  du canevas garde le panneau complet.
- Fenêtre de condition `Set Variable` et fenêtre imbriquée, ancrées à gauche du panneau droit, avec les libellés de
  la capture ; le récapitulatif du panneau droit ouvre la fenêtre.
- `module/build/core` : `non_blocking` pour `action_block` et `informational_dialog`, `update_page_after` pour
  `action_block`, l'import FlutterFlow (`nonBlocking`, `shouldSetState`) et l'export Dart (sans `await` et
  rafraîchissement conditionnel).
- Les anciens toggles `Disable Action` du panneau ont été retirés ; il reste dans le menu de la carte.

## Preuves comparatives

Panneau droit, FlutterFlow à gauche, FullApp à droite (même largeur 338 px, hauteur 700 px) :

- [`right-custom.png`](../../evidence/parite/actions/pairs/right-custom.png)
- [`right-action-block.png`](../../evidence/parite/actions/pairs/right-action-block.png)
- [`right-navigate.png`](../../evidence/parite/actions/pairs/right-navigate.png)
- [`right-play.png`](../../evidence/parite/actions/pairs/right-play.png)
- [`right-dialog.png`](../../evidence/parite/actions/pairs/right-dialog.png)
- [`action-picker.png`](../../evidence/parite/actions/pairs/action-picker.png)
- [`action-picker-open.png`](../../evidence/parite/actions/pairs/action-picker-open.png)
- [`condition-main.png`](../../evidence/parite/actions/pairs/condition-main.png)
- [`condition-nested.png`](../../evidence/parite/actions/pairs/condition-nested.png)

Captures FullApp complètes : [`evidence/parite/actions/fullapp/apres/`](../../evidence/parite/actions/fullapp/apres).

## Écarts encore ouverts (mesurés, non inventés)

- `Apply Opposite Statement` et `UI Builder Display Value` ne sont pas modélisés dans `Condition` ; les fenêtres
  FullApp ne les affichent pas encore.
- Le menu d'actions suit les lignes de `09`/`09b` ; il garde deux catégories propres à FullApp (`Supabase Edge
  Function`, `Accessibility`) en plus des treize de la capture, et le défilement apparaît quand elles dépassent.
  L'insertion par le `+` du canevas garde le panneau complet avec `Back`.
- Le menu contextuel de la carte (Copy/Cut/Copy Action Chain/Delete Action Chain…) reste le menu actuel
  (Duplicate/Move/Disable/Delete) ; `Disable Action` y figure déjà.
- `Audio Type` est un réglage d'interface (`audio_type`) ; l'export utilise toujours `audio` et ne change pas de
  source selon Network/Asset.
- La bordure rouge de la chip `bearer` dans FlutterFlow (type de variable) n'est pas reproduite : FullApp la laisse
  neutre tant que la valeur est présente.
- Le message multiligne est dessiné dans une chip de 32 pt comme FlutterFlow (deux lignes visibles, le reste est
  masqué) ; l'édition se fait dans le menu de la chip.
- `+ Define` des paramètres de page est un bouton de la capture ; FullApp l'affiche mais ne crée pas encore de
  paramètre de page depuis ce bouton (les paramètres se définissent dans la page).