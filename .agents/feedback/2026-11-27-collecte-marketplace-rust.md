---
date: 2026-11-27
type: fonctionnalite
cible: scripts/marketplace (download.py, catalog.mjs, build.py, metadata.py), src/marketplace_import
statut: integre
---

## Observation

L’import des modèles est en Rust (`src/marketplace_import`) ; la collecte du catalogue reste en Node et Python :
`catalog.mjs` (fiches publiées et sources gratuites, Firestore REST de la marketplace), `download.py` (sources
`.pbtxt` et médias des fiches), `build.py` + `metadata.py` (galerie HTML `data.js`, `checksums.json`). FullApp ne
peut donc pas mettre elle-même la marketplace à jour.

## Contexte

Portage de l’import en Rust (branche `marketplace-rust-import`). Seul le chemin d’import était demandé ; la
collecte est restée telle quelle.

## Action proposée

Un `fullapp --marketplace-update <marketplace-local>` (et un bouton « Update catalog » de la page Templates) :

1. `runAggregationQuery` puis `runQuery` paginé (100 par page, `readTime` figé, tri `__name__`) sur
   `marketplace_items` (`status == PUBLISHED`), décodage des valeurs Firestore (`arrayValue`, `mapValue`,
   `integerValue`…) → `catalog.json` et `free-sources.json` écrits par fichier temporaire puis renommage, avec le
   contrôle du total (`expected`) ;
2. téléchargement reprenable et parallèle des sources (`templates/<id>.pbtxt`, `--refresh` pour les nouvelles
   versions) et des médias des fiches (`media/<sha256>.<ext>`, même code que `marketplace_import::assets`) ;
3. contrôle : chaque nouvelle source décodée par `proto::decode` sans champ inconnu nouveau (sinon le schéma appris
   ne la connaît pas : un champ ajouté par FlutterFlow depuis la collecte serait perdu) ; `checksums.json` en Rust ;
4. la galerie HTML (`data.js`) n’est plus nécessaire si la page Templates suffit.

Limite à garder en tête : `schema.json` est appris des 629 modèles (binaire + JSON Dart) ; un champ que FlutterFlow
ajoute plus tard est inconnu (laissé de côté, comme le faisait une ancienne version des classes Dart). Il faudrait
alors un dossier `decoded/` refait avec les classes Dart du SDK de FlutterFlow, puis `--marketplace-schema learn`.

## Critère de vérification

`fullapp --marketplace-update marketplace-local` refait un dossier identique à celui des scripts (mêmes fiches,
mêmes sources, mêmes médias), puis `--marketplace-bench marketplace-local` donne les mêmes chiffres.

## Intégration (27/11)

`src/marketplace_import/update.rs` : `fullapp --marketplace-update` et Templates › « Update marketplace ». Dossier neuf
refait identique à la collecte des scripts (sources, images, `checksums.json`, `decode-report.json` octet pour octet ;
seuls changent les fiches publiées depuis et les compteurs), bancs inchangés. Scripts et galerie HTML supprimés.
