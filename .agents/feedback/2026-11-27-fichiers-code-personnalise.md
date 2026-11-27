---
date: 2026-11-27
type: fonctionnalite
cible: scripts/marketplace/native.py (et son portage Rust src/marketplace_import/), src/ff_import.rs
statut: integre
---

## Observation

59 modèles ont des fichiers de code personnalisé (`customCode.customCodeFiles.customCodeFiles[]` du décodé :
`intl_phone_field.dart`, `countrie.dart`, `groq_model_registry.dart`, `openrouter_service.dart`…) que leurs widgets et
actions importent (`import '../../../custom_code/intl_phone_field.dart';`). Les archives de `native.py` ne les
écrivent pas : `fullapp --marketplace-compile` garde des erreurs « Undefined name 'IconPosition' / 'IntlPhoneField' /
'GroqModelRegistry' / 'WsCloseCode' » dans ces modèles.

## Contexte

Contrôle de compilation des 629 modèles (branche `marketplace-conformity`). Consigne : ne rien ajouter aux scripts
Python (portés en Rust par un autre agent).

## Action proposée

1. Le portage Rust de l'archive écrit chaque fichier `custom-code-files/id-<key>.yaml` (`identifier.name` = le nom du
   fichier, `code`, `folderKey`), comme les autres définitions.
2. `ff_import` les lit en fichiers de code du projet (`lib/custom_code/<chemin du dossier>/<nom>`), le chemin du dossier
   d'après `folderKey`, et `sources::exported_source` garde leurs imports relatifs.

## Critère de vérification

`fullapp --marketplace-compile <zips> --only ARssuqUP9BjAgbNhUYpG,sGrcnSxFaMr7HC0HfQsI` : plus d'erreur sur
`IntlPhoneField`, `IconPosition`, `GroqModelRegistry`.

## Intégration (27/11, branche marketplace-import-final)

Le portage Rust écrit `custom-code-files/id-<clé>.yaml` et `folders.yaml` ; `ff_import` les lit en sources de la
catégorie `sources::CODE_FILES` (nom = chemin sous `lib/custom_code`, rangées dans leur dossier d'après `folderKey`),
l'export les écrit en `lib/custom_code/<nom>` avec leurs imports relatifs dits depuis `lib`
(`sources::rooted_imports`), et les fichiers générés qui nomment leurs classes les importent
(`sources::import_code_files`). `--marketplace-compile marketplace-local --only ARssuqUP9BjAgbNhUYpG,sGrcnSxFaMr7HC0HfQsI` :
plus d'erreur sur `IntlPhoneField`, `IconPosition`, `GroqModelRegistry` (échantillon de 10 modèles : 102 → 8 erreurs Dart).
