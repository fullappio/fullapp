---
date: 2026-11-27
type: fonctionnalite
cible: src/widgets/container.rs, src/ff_import_props.rs (Container, CheckboxListTile), src/ff_import_actions.rs (localStateUpdate ancien)
statut: ouvert
---

## Observation

`--conformity --only WTia2vocFBedGeNC49J4,mcZqYMLon5kuf3v56ALt --no-ui` (branche `export-conformity-last`) garde trois
lignes ✗ à l'export, et la lecture du code exporté de WTia… montre un autre manque :

- `Container.container.boxDecoration.borderColorValue` (44 occurrences ici ; 6 075 Containers de 166 modèles ont une
  couleur de bordure sans `borderWidthValue`) : FullApp n'écrit la bordure que si son épaisseur est > 0. Le code
  original de FlutterFlow écrit `border: Border.all(color: …)` sans `width` (`evidence/original-screens20261113/round19/code/ListView.dart`,
  lignes 61-63), soit une bordure de 1 px. Le canevas ne la dessine pas non plus.
- `CheckboxListTile.title.textValue` (WTia…, page `detalhes`) : le titre lié par un ancien `legacyOverrides`
  (tagPath 34.2.1) au champ `nomePacote` du document de la requête d'un ancêtre (`ListView_n09h4131`) est exporté
  `Text('[nomePacote]')`, sans le document.
- Actions `localStateUpdate` anciennes (`localStateField` sans clé, `increment`, `addToList`, `removeFromList` : On
  Toggle On/Off du même CheckboxListTile) exportées en `safeSetState(() {});` vides.

## Contexte

Mission « derniers réglages lus mais non exportés » (27/11) : hors de son périmètre (indicateur du PageView, TextField,
Chart, cacheFadeDuration).

## Action proposée

Bordure : écrire `Border.all(color: …)` (et la dessiner) quand la couleur est donnée sans épaisseur, comme FlutterFlow ;
changement visible de milliers de Containers (références golden, canevas) : à décider. Titre : lier le texte au champ du
document de l'ancêtre. État : lire l'ancien `localStateField` par son nom et ses opérations.

## Critère de vérification

`--conformity --only WTia2vocFBedGeNC49J4,mcZqYMLon5kuf3v56ALt --no-ui` : colonne « d export » sans ligne ✗ ; le code
de `detalhes` lit `nomePacote` du document et ajoute `valorServico` à `valorTotal`.
