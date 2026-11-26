---
date: 2026-11-26
type: fonctionnalite
cible: src/dashboard/local_marketplace
statut: integre
---

## Observation

L’utilisateur attend la page Templates de FlutterFlow dans FullApp et une fiche qui s’ouvre sur une nouvelle page.

## Contexte

La galerie HTML ouvrait les modèles dans un dialogue. Dans le tableau de bord natif, la liste simplifiée masquait les collections et les catégories visibles sur la capture de référence.

## Action proposée

Reprendre la composition du tableau de bord et utiliser une destination distincte pour la fiche, dans FullApp et dans la galerie HTML.

## Critère de vérification

Ouvrir un modèle depuis une recherche, consulter ses détails et revenir à la liste avec la même recherche. La fiche HTML possède sa propre URL, accessible directement et après actualisation.
