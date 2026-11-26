---
date: 2026-11-25
type: concept
cible: src/commands.rs
statut: ouvert
---

## Observation

La suppression de la dernière page est refusée dans deux implémentations, `FlowApp::delete_page` et `Command::DeletePage`.

## Contexte

La revue d’architecture de FullApp a suivi cette opération depuis le panneau des pages et depuis MCP.

## Action proposée

Faire utiliser la commande existante au panneau. Garder dans l’éditeur le choix de la vue active, la sélection et le message affiché.

## Critère de vérification

Sur deux copies du même projet, supprimer la page initiale depuis chaque entrée donne le même projet. La tentative de supprimer la dernière page laisse le projet intact. Annuler depuis l’éditeur restaure la page.
