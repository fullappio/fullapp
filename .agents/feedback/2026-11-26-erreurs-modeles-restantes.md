---
date: 2026-11-26
type: fonctionnalite
cible: src/ff_import_actions.rs, src/model.rs (Drawer), src/codegen (listes générées par une requête)
statut: ouvert
---

## Observation

Après la correction des erreurs des widgets, du thème, des pages et du code (branche `marketplace-widget-errors`,
rebasée sur les emplacements AppBar/Drawer), `fullapp --marketplace-bench` garde 2 erreurs hors comptes à brancher :
« Document reference in Update Document action is not properly set » ×2 (Image Manipulation) : la référence est
l’élément d’une GridView générée par une requête Firestore, que l’export ne génère pas encore.

Sur l'échantillon de 50 modèles compilés (`flutter analyze` + `flutter build web`), 44 passent ; 6 échouent encore :
GemLuxe `DjZQaTrJLlDGJkpFGTHu` (112 : blocs d'actions dont la valeur liée est prise pour un nom d'App State,
`safeSetState` hors d'un State), StoryBot AI `KgLuBT115irDXqu4sm2T` (40 : variables de blocs d'actions et TTS
non déclarées, `GoogleFonts`), Aumadi ShadCN `qXTzl2mTuEBvhZY6ngwU` (15 : callbacks requis passés `null` dans un
constructeur const), Treads.io `PNl6DAxgJx1703oO4RNx` (3 : sorties d'actions d'autres branches), SoftHouse
`WTia2vocFBedGeNC49J4` (7 : Push Notifications non branché, sortie d'action absente), ElectroStock
`KgPBP1JKG9tkTM9jFfdc` (Supabase non branché : l'export refuse la requête).

## Contexte

Banc complet des 629 modèles (`--marketplace-bench`, médias en cache), échantillon de 50 modèles exportés et
compilés (`--export`, `flutter analyze`, `flutter build web`).

## Action proposée

1. Blocs d'actions (GemLuxe, StoryBot) : valeur liée écrite comme nom de variable, sorties non déclarées.
2. Agent du canevas : générer les listes d’une requête (« gridViewXRecord ») dans l’export et les déclarer au lecteur
   d’expressions (`ff_import_actions::generated_lists`), ce qui lit aussi la référence de l’Update Document et les
   tailles conditionnelles.

## Critère de vérification

`fullapp --marketplace-bench` : 0 erreur hors comptes ; « values unread » des tailles de widgets ≤ 50.
