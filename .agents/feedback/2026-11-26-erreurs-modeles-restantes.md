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

De plus, 691 tailles de widgets liées à une expression restent non lues (« the width of widget N: a widget's value
from FUNCTION_CALL couldn't be read ») : des valeurs conditionnelles sur l’élément d’une liste générée par une requête.
Avant ce travail, ces tailles étaient perdues sans être comptées.

Sur l'échantillon de 50 modèles compilés (`flutter analyze` + `flutter build web`), 44 passent ; 6 échouent encore :
GemLuxe `DjZQaTrJLlDGJkpFGTHu` (116 : blocs d'actions dont la valeur liée est prise pour un nom d'App State,
`safeSetState` hors d'un State), StoryBot AI `KgLuBT115irDXqu4sm2T` (36 : variables de blocs d'actions et TTS
non déclarées, `GoogleFonts`), Aumadi ShadCN `qXTzl2mTuEBvhZY6ngwU` (15 : callbacks requis passés `null` dans un
constructeur const), Treads.io `PNl6DAxgJx1703oO4RNx` (3 : sorties d'actions laissées de côté), SoftHouse
`WTia2vocFBedGeNC49J4` (4 : Push Notifications non branché, sortie d'action absente), ElectroStock
`KgPBP1JKG9tkTM9jFfdc` (Supabase non branché : l'export refuse la requête).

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
