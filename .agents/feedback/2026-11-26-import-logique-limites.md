---
date: 2026-11-26
type: fonctionnalite
cible: src/model.rs (AppBar, Page), src/ff_import.rs, src/ff_import_actions.rs, src/codegen/tree.rs
statut: integre
---

## Observation

Sur les 629 modèles gratuits de la marketplace locale (`fullapp --marketplace-bench`), 1 103 actions restent
ignorées : 1 019 sont sur des widgets que FullApp ne modélise pas (les IconButton `leading`/`actions` de l'AppBar,
≈ 500 actions dans ≈ 100 modèles ; le contenu du Drawer, ≈ 210 actions dans ≈ 45 modèles ; le FAB et quelques nœuds hors arbre),
33 sur le déclencheur « On Shortcut Press » (4 modèles), 50 sur des mises à jour d'élément de liste dont l'index est
l'élément d'une liste générée par une requête de backend (11 modèles), 1 sur un composant absent du modèle.

## Contexte

Import de la logique des modèles (branche `marketplace-import-logic`). L'AppBar n'a que `title_widget` ; le Drawer
n'est qu'un booléen ; `Trigger` n'a pas de variante portant des touches de clavier ; le générateur de liste n'existe
que pour les listes à « Generate Dynamic Children » (la branche pages crée aussi ceux des requêtes liste).

## Action proposée

1. `AppBar { leading: Option<Box<Node>>, actions: Vec<Node> }` et `Page::drawer_child / end_drawer_child:
   Option<Node>`, dessinés, sélectionnables (`find_node`), exportés (`AppBar(leading:, actions:)`, `Drawer(child:)`) ;
   l'import y range les nœuds (déjà lus par `Reader::node`) et `ff_import_actions::node_mut` y cherche.
2. `Trigger::OnShortcut(u8)` avec les touches dans `spec` (`CallbackShortcuts` + `Focus` à l'export).
3. Après fusion de la branche pages, relancer le banc : les 50 mises à jour d'éléments de liste doivent être lues.

## Critère de vérification

`fullapp --marketplace-bench <zips>` : 0 action « isn't in the imported tree », 0 « ON_SHORTCUT_PRESS », 0 « an
update of a list item that couldn't be read ».

## Suite

Fait sur la branche `marketplace-slots` : 0 action « isn't in the imported tree » due à un emplacement, 0
« ON_SHORTCUT_PRESS » (`Trigger::OnShortcut`, `src/shortcuts.rs`), 36 des 44 mises à jour d’élément de liste lues
(constantes intégrées TRUE/FALSE…, map identité, chemins JSON). Les 8 restantes : voir
`2026-11-26-callbacks-etat-composant.md`.
