---
date: 2026-11-28
type: amelioration
cible: AGENTS.md (captures de parité au pixel) ; module/build/core (feature test-support)
statut: ouvert
---

## Observation

Les captures `--screenshot` d'un binaire compilé par `cargo build --workspace --all-targets` diffèrent de la base dans les
images de l'app (vignettes picsum) : les cibles de test activent la feature `test-support` du cœur, `NEXT_ID` part alors
de 2³², et `default_photo()` tire d'autres graines. Rien n'avait changé dans le code dessiné.

## Contexte

Vague 4 (zone 2 de Build aux thèmes et aux langues) : comparaison au pixel de l'éditeur en sombre/anglais avec le
binaire du dépôt principal (compilé par `cargo build`).

## Action proposée

Dire dans AGENTS.md que les captures de parité se font avec un binaire de `cargo build --workspace` (sans
`--all-targets`), ou rendre la graine des photos d'exemple indépendante du compteur d'identifiants.

## Critère de vérification

Deux binaires du même commit, l'un après `--all-targets`, l'autre après `cargo build`, donnent des captures identiques
(ou la consigne est écrite et suivie).
