---
date: 2026-11-27
type: fonctionnalite
cible: src/widgets/drop_down.rs, src/ff_import.rs (passed_variable, Image), src/ff_import_actions.rs (LIST_MAP), src/widgets/image.rs
statut: integre
---

## Observation

Branche `export-remaining` : la colonne « d export » passe de 174 lignes ✗ à 4
(`docs/mesures/export-conformite-20261127.md`). Restent :

- `DropDown.fixPosition` (257 occurrences) : le `DropdownButtonFormField` de l'export standard ouvre toujours son menu
  sur le bouton ; Fix Position (menu sous le bouton, `isOverButton: false`) demande `dropdown_button2` comme
  FlutterFlow, ou `DropdownMenu`. Ce choix change le code de tous les dropdowns (références golden) : à décider.
- `CircleImage.cached` / chemin d'image lié à un champ de structure de l'App State (`users → avatar`) : l'import ne lie
  pas une variable avec opérations dans `bind_parameter` ; l'image n'est ni liée ni mise en cache.
- `LIST_MAP` : listes d'enum filtrées par une fonction dans un argument d'action personnalisée, non écrites.
- `StaggeredView.emptyListWidget.center` : mesuré sur une ListView non générée ; à remesurer sur un StaggeredView.
- `ON_FOCUS_CHANGE` n'est pas lu à l'import (colonne a).

Changement de comportement à surveiller : les images réseau d'un modèle cloné sont exportées avec leur adresse
d'origine (`spec.network_url`), comme FlutterFlow, et non plus avec le fichier du cache. Le Test Live web montre cassées
les adresses mortes et les hôtes sans CORS.

## Contexte

Mission « export Dart conforme à FlutterFlow, sans reste » du 27/11 (`--conformity --no-ui`, échantillon de 30 modèles).
La porte T5 (`golden/export.sh`) montre des écarts déjà présents sur main avant la branche ; sa référence est à refaire
sur le Mac.

## Action proposée

Décider du widget de l'export pour Fix Position ; lier les chemins d'image à opérations ; écrire les filtres de listes
d'enum ; pour le Test Live, envisager une option qui garde le cache embarqué.

## Critère de vérification

`fullapp --conformity marketplace-local --no-ui` : colonne « d export » sans ligne ✗.

## Résultat (27/11, branche `export-dropdown-forms`)

Intégré : DropDown exporté comme FlutterFlow sur `dropdown_button2` (Fix Position ✓ dans les cinq colonnes), chemin
d'image lié à l'import (`cached` ✓), listes d'enum filtrées écrites et typées, `emptyListWidget.center` remesuré sur un
StaggeredView (✓). Voir `docs/mesures/export-dropdown-formulaires-20261127.md`. `ON_FOCUS_CHANGE` (colonne a) n'est pas
traité ici.
