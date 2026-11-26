---
date: 2026-11-26
type: amelioration
cible: src/test_live.rs, scripts (compilation des modèles)
statut: ouvert
---

## Observation

`flutter analyze` d’un modèle exporté signalait « The function 'TargetFocus' isn't defined » : le paquet
`tutorial_coach_mark-1.2.11` du cache pub de mabzawork (`~/.pub-cache/hosted/pub.dev`) n’avait pas son dossier
`lib/src/target/`. `pub get --offline` l’acceptait ; l’erreur ressemblait à une erreur de l’export.

## Contexte

Compilation de l’échantillon de modèles (TrendVibe, walkthroughs). Le paquet a été retéléchargé (dossier déplacé puis
`flutter pub get`).

## Action proposée

Quand Test Live ou un script de compilation voit « isn't defined » / « Undefined name » sur un symbole d’un paquet
pub importé, vérifier l’intégrité du paquet (`dart pub cache repair` ou suppression du dossier du paquet) avant de
chercher dans l’export.

## Critère de vérification

Un paquet incomplet du cache est signalé comme tel par Test Live (message du journal), pas comme une erreur de code.
