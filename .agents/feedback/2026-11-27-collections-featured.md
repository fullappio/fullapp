---
date: 2026-11-27
type: fonctionnalite
cible: src/marketplace_import/catalog.rs (FEATURED), src/marketplace_import/update.rs
statut: ouvert
---

## Observation

La section « Featured » de la page Templates vient d’une liste fixe de 8 identifiants relevée à la main le 26/11
(`catalog::FEATURED`, autrefois `metadata.py`). La mise à jour ne peut pas la rafraîchir : sans compte, Firestore
répond 403 aux collections devinées (`marketplace_collections`, `marketplace_featured`, `featured_collections`,
`marketplace_sections`) ; seule `marketplace_items` est publique.

## Contexte

Portage de la collecte en Rust (branche `marketplace-sync-rust`).

## Action proposée

Trouver d’où la page publique https://marketplace.flutterflow.io/ tire ses collections (requête réseau de la page,
index de recherche Algolia/Typesense public ?) et, si c’est lisible sans compte, l’ajouter à `update` (fichier
`featured.json` lu par `catalog::listing`).

## Critère de vérification

Après `fullapp --marketplace-update`, « Featured » montre les mêmes fiches que la marketplace en ligne ce jour-là.
