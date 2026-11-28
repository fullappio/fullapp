---
date: 2026-11-28
type: bogue
cible: golden/page (banc des pages), rendu du canevas
statut: ouvert
---

## Observation

`golden/page/run.sh --compare` donne 88,8 % des boîtes (2 657/2 992) ; la base `main` en a 100 % sur les pages de
`baseline.tsv`. 20 pages par appareil reculent. Le résultat est le même à `bd5259cd` : la vague 5 n'y est pour rien.

## Contexte

Validation finale de la refonte (vague 5) : le banc des pages ne tournait plus depuis le 27/11 au soir (portes réduites
pendant les lots).

## Causes vues (non corrigées)

- Libellé de TextField dessiné avec la police de repli `FlutterTest` au lieu d'Inter : hauteur 48 au lieu de 53
  (ai_small/yes, tasks, rendez_vous) et tout ce qui suit descend (travel_app, sample : ListView 9 à 25 dp plus haut).
- Nœuds absents du canevas : colonnes racines (online_actions, custom_sample), ComponentRef et ConditionalBuilder
  (vocostar index, onboard05, SettingsUser, UserLibrary, UserUpload, UserClone).
- vocostar UserRecord* : 20 dp de plus en hauteur (zone sûre ou barre de navigation).
- vocostar UserVocals : une ListView horizontale de 40 dp devenue 382 dp.
- Les identifiants des projets intégrés (sample, custom_sample) sont décalés d'environ 20 par rapport aux références :
  plus d'identifiants sont pris avant de construire le projet.

## Action proposée

Bissecter entre b8226b72 et bd5259cd (`golden/page/run.sh --compare`, `PAGES_ONLY=tasks,custom_sample`) pour trouver
le lot de chaque cause, corriger, puis revérifier contre `baseline.tsv` sans la réécrire.

## Critère de vérification

`golden/page/run.sh --compare` redonne les chiffres de `baseline.tsv` (100 % sur ces pages).
