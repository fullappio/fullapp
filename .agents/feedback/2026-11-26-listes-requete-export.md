---
date: 2026-11-26
type: fonctionnalite
cible: src/ff_import_query_lists.rs, src/ff_import.rs (generatorVariable d'une requête de la liste elle-même)
statut: integre
---

## Observation

Avec le backend local (branche `marketplace-local-backend`), les modèles Firebase se connectaient et lisaient leurs
données, mais aucune liste dont la requête Firestore (ou Supabase) est posée sur la liste elle-même, sans
« generatorVariable », ne s'affichait : l'export écrivait l'unique enfant une fois, vide (Meal Planner
`NKc7J3P074sJZWolBNzv`, grille « This week's meals » : `MealCard(mealRef: null)` ; Threads `458zYG19Mc3X9Ux8s5UZ`,
fil d'accueil : « A document path must point to a valid document » ; Legacy `88oEwYGT97fLNjuC1zkF` : PageView des
« eras » figée sur sa page de maquette). Aucun des 629 modèles n'exportait une telle liste.

## Contexte

`ff_import.rs` posait seulement `spec["generator"]` (les copies du canevas) pour ces listes, pas
`inspector.dynamic` ; l'enfant lit le document par `FIRESTORE_REQUEST` (`nodeKeyRef` = la liste, sans
`itemAtCurrentIndex`), que les lecteurs prenaient pour la requête entière.

## Action proposée

Fait dans `ff_import_query_lists::rewrite`, avant la lecture de l'archive : la liste reçoit un `generatorVariable`
sur sa propre requête (nommé comme FlutterFlow : `gridViewMealsRecord`), les lectures de la requête dans son modèle
deviennent des `GENERATOR_VARIABLE` (champs du document → champs de l'élément ; un document passé à un paramètre
`…Ref` → sa `reference`) ; `Reader::node` lie ce générateur à `query<id>`. L'agent des listes (qui pose
`generator_query` pour le canevas sur `marketplace-slots`) garde la main sur le canevas ; à la fusion, vérifier que
les deux chemins ne se doublent pas.

## Critère de vérification

`fullapp --test-live NKc7J3P074sJZWolBNzv` puis connexion `demo@fullapp.dev / fullapp123` : la grille montre les
plats semés (« Grilled Chicken Salad »…) ; `dart analyze` du code exporté de Meal Planner, Threads et Legacy : 0 erreur.
