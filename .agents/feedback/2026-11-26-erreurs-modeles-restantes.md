---
date: 2026-11-26
type: fonctionnalite
cible: src/ff_import_actions.rs, src/model.rs (Drawer), src/codegen (listes générées par une requête)
statut: ouvert
---

## Observation

Après la correction des erreurs des widgets, du thème, des pages et du code (branche `marketplace-widget-errors`),
`fullapp --marketplace-bench` garde 7 erreurs hors comptes à brancher, toutes conséquences de parties que FullApp ne
modélise pas encore :

1. « Conditional action must have a True or False action » ×4 (CineGen AI) : les deux branches sont des mises à jour
   d’un élément de liste à l’index d’un élément généré (« an update of a list item that couldn't be read », laissées
   de côté), la condition reste vide.
2. « Document reference in Update Document action is not properly set » ×2 (Image Manipulation) : la référence est
   l’élément d’une GridView générée par une requête Firestore, que l’export ne génère pas encore.
3. « Refresh Database Request action for unfavorited refers to a widget without a backend query » (E-Commerce Sample
   Application) : la requête est sur un Container du Drawer, contenu que le modèle ne range pas.

De plus, 721 tailles de widgets liées à une expression restent non lues (« the width of widget N: a widget's value
from FUNCTION_CALL couldn't be read ») : des valeurs conditionnelles sur l’élément d’une liste générée par une requête.
Avant ce travail, ces tailles étaient perdues sans être comptées.

## Contexte

Banc complet des 629 modèles (`--marketplace-bench`, médias en cache), échantillon de 50 modèles exportés et
compilés (`--export`, `flutter analyze`, `flutter build web`).

## Action proposée

1. Agent de la logique : lire les mises à jour d’éléments de liste générée (puis la Conditional n’est plus vide).
2. Agent du canevas : générer les listes d’une requête (« gridViewXRecord ») dans l’export et les déclarer au lecteur
   d’expressions (`ff_import_actions::generated_lists`), ce qui lit aussi la référence de l’Update Document et les
   tailles conditionnelles.
3. Ranger le contenu du Drawer (`Page::drawer_child`) : la requête du Container y existe alors.

## Critère de vérification

`fullapp --marketplace-bench` : 0 erreur hors comptes ; « values unread » des tailles de widgets ≤ 50.
