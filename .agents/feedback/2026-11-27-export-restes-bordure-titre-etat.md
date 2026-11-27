---
date: 2026-11-27
type: fonctionnalite
cible: src/widgets/container.rs, src/ff_import_props.rs (Container, CheckboxListTile), src/ff_import_actions.rs (localStateUpdate ancien)
statut: integre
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

## Résolution (27/11, branche `export-border-checkbox`)

- Bordure : une couleur sans épaisseur est la bordure de 1 px de FlutterFlow, écrite `Border.all(color: …)` (côtés ou
  pointillés : `BorderSide(color: …)` sans `width`) et dessinée sur le canevas et dans l'aperçu
  (`widgets::container::drawn_border_width`), écrite aussi dans les YAML du projet. Le panneau garde l'épaisseur vide.
  Mesure : `38mo5…` BestOfferOrederDetail, cadre « Trusted breeder badge » de 1 px `(140,233,223)` contre
  `(129,231,220)` sur la capture officielle. Référence T5 : trois composants de VocoStar.
- Titre : `ff_import_query_lists::rewrite` suit aussi les emplacements (`header`, `collapsed`, `expanded`…) des nœuds
  de l'élément d'une liste ; un texte lu du document d'une requête de document (le widget ou un ancêtre) est lié à ce
  document (`StatusServico`), converti en texte.
- État : `localStateUpdate` ancien (`localStateField` + opération) lu comme une mise à jour ; 231 actions de 16 modèles.
- `--conformity --only WTia…,mcZq… --no-ui` : bordure et titre ✓ à l'export ; reste `GLOBAL_PROPERTIES` (Remove)
  sur Button_g38nr3lj, un artefact : `clickAtual = DateTime.now()` est exporté, et la valeur retirée retombe sur le
  défaut d'un DateTime, `now`.
