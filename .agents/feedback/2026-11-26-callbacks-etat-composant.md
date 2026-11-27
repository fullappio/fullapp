---
date: 2026-11-26
type: fonctionnalite
cible: src/ff_import_actions.rs (callback_block), src/codegen/files.rs (action_blocks.dart), src/custom.rs (value_dart)
statut: integre
---

## Observation

Après la branche `marketplace-slots`, `fullapp --marketplace-bench` ignore encore 20 actions, aucune pour un emplacement
ou un raccourci : 8 « an update of a list item that couldn't be read » (le même composant CartComponent de 4 modèles :
DjZQaTrJLlDGJkpFGTHu, KJrEzG6lTpsSkB9CmwlF, mlIUZRuOS1sgpkcmiVL0, t5gBelopPDCqx3wE4vNK), 6 « a data struct's update », 3
« its form field », 2 « its animated widget », 1 « its component isn't in the archive ».

Les 8 mises à jour sont dans le callback d’une action personnalisée (argument Action, index = paramètre `index` du
callback) et changent l’état du composant (`cartQuantityList`, WIDGET_CLASS_STATE). L’import fait de chaque callback un
bloc d’actions de l’application (`callback_block`, `Owner::Block`), écrit dans `lib/actions/action_blocks.dart` : il n’a
pas accès à l’état du composant, la mise à jour ne peut pas y être dite.

## Contexte

Banc des actions sur les 629 modèles gratuits (branche `marketplace-slots`, le 26/11).

## Action proposée

Lire le callback avec le propriétaire de la chaîne (page ou composant) et l’écrire dans la classe State de ce
propriétaire : un bloc « de page » (`ActionBlock::page`) devenu une méthode `_<bloc>(context, …)` de la page ou du
composant, `{{block:<nom>}}` écrit `(…) async { await _<bloc>(context, …); }`. Les 6 « data struct's update » et les
3 « form field » (TextField d’un composant appelé par `nodeKeyPath`) sont à examiner à part.

## Critère de vérification

`fullapp --marketplace-bench marketplace-local/fullapp` : 0 « an update of a list item that couldn't be read » ; l’export
de DjZQaTrJLlDGJkpFGTHu passe `flutter analyze` sans nouvelle erreur.

## Suite

Fait sur la branche `marketplace-leftovers` (le 27/11) : le callback d’une action personnalisée (et les actions d’une
Start Periodic Action) est lu avec le propriétaire de sa chaîne, rangé dans un bloc de la page ou du composant
(`ActionBlock::page`, `ActionBlock::callback`) et écrit à l’endroit où il est donné, comme FlutterFlow écrit un callback
(`(index) async { … }` : il lit l’état et l’élément de la liste générée). Les blocs Page Level sont des méthodes de la
classe State. Les 6 « data struct's update », 3 « form field », 2 « animated widget » et 1 « component isn't in the
archive » sont lus (constantes par clé, `legacyNodeKeyRef`, plages de dates, actions désactivées gardées désactivées
comme FlutterFlow, listes générées différées au lecteur des actions). Banc : 20 actions ignorées → 0.
