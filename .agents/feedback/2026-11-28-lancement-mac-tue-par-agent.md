---
date: 2026-11-28
type: friction
cible: lancement de l'app pour un test sur le Mac
statut: fait
---

## Observation

FullApp « s'arrêtait tout seul » sur le Mac : les lancements `nohup ./target/debug/fullapp &` faits par un agent étaient
dans le groupe de processus de son shell et ont été tués à la fin de sa tâche. Aucun plantage (journal vide, aucun
rapport dans `~/Library/Logs/DiagnosticReports`).

## Décision

Lancer par `open ~/Applications/"FullApp Dev.app"` : un bundle minimal dont l'exécutable fait `cd` dans le dépôt puis
`exec ./target/debug/fullapp >> /tmp/fullapp-test.log 2>&1`. Processus de launchd, il survit à l'agent et ne revient
pas si on le ferme.
