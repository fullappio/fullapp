---
date: 2026-11-28
type: amelioration
cible: AGENTS.md (comparaison au pixel avec la base)
statut: ouvert
---

**Observation** — « compiler la base dans le même dossier `target` » : la compilation d'un worktree de la base avec
`CARGO_TARGET_DIR` partagé a écrasé les artefacts des crates du workspace de la branche (même empreinte, chemins relatifs
identiques) ; la compilation suivante de la branche a échoué sur une macro de la base. Il a fallu toucher toutes les
sources pour tout recompiler. Le binaire du dépôt principal, lui, diffère de ±1/255 sur les bords de glyphes.

**Contexte** — vague 4c, zone 3 de Build : captures sombre/anglais « identiques au pixel à la base » sous
`fullapp --audit-browser`.

**Action proposée** — documenter dans AGENTS.md la façon d'obtenir le binaire de base pour une porte au pixel (dossier
`target` séparé, ou compilation de la base avant la branche puis `touch` des sources), et la tolérance acceptée (écart
max 1/255 hors photos d'exemple, qui varient d'un binaire à l'autre).

**Critère de vérification** — la prochaine comparaison au pixel avec la base ne casse pas la compilation de la branche
et dit d'avance quels écarts sont du bruit.
