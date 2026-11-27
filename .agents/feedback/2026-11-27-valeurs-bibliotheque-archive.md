---
date: 2026-11-27
type: fonctionnalite
cible: scripts/marketplace/native.py (et son portage Rust), src/library_page.rs
statut: integre
---

## Observation

Les bibliothèques (FloggerLib, Audio Recorder…) déclarent leurs Library Values dans
`appSettings.librarySettings.libraryParameters` du décodé ; l'archive ne les porte pas. L'export déclare donc les
valeurs que le code personnalisé lit (`FFLibraryValues().appName` → `dynamic appName;`, `library_page::values_file`),
sans leur type ni leur valeur par défaut.

## Contexte

Contrôle de compilation des 629 modèles : « The function 'FFLibraryValues' isn't defined » dans 9 modèles.

## Action proposée

Écrire `librarySettings` dans l'archive (un fichier `library-values.yaml`) et le lire en valeurs de bibliothèque du
projet (nom, type, valeur par défaut), comme Publish as Library les garde.

## Critère de vérification

FloggerLib cloné : Réglages › Library Values liste `appName`, `printClassName`… avec leur type ; `lib/library_values.dart`
les déclare typés.

## Intégration (27/11, branche marketplace-import-final)

`library-values.yaml` (écrit par le portage Rust) est lu par `ff_import_data::library_values` : nom, type, valeur par
défaut (un enum par le nom de sa valeur), nullabilité, dans Réglages › Library Values ; `lib/library_values.dart` les
déclare typés. FloggerLib : `appName` (String), `printClassName`… (Boolean), `bufferSize` (Integer) ; compile sans erreur.
