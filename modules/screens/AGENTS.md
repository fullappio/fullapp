# Instructions du dépôt

## Espace disque

- Après une séquence de compilations ou de tests, mesurer `target/` avec `du -sh target` et rapporter sa taille en fin de tâche.
- Le budget de `target/` en fin de tâche est de **2 Gio**. Au-delà, après la fin des compilations et tests, supprimer les caches et artefacts régénérables. Conserver `target/release/appscreen` (ou `appscreen.exe`) et les exécutables nécessaires aux sessions de test actives.
- Conserver les profils économes définis dans `Cargo.toml`. Activer temporairement les informations de débogage ou la compilation incrémentale seulement pour une investigation qui en a besoin, puis restaurer les réglages économes.
- Nettoyer les captures, exports et archives temporaires créés pendant la tâche ; conserver uniquement les preuves utiles et les livrables demandés. Déplacer des caches dans un autre dossier ne constitue pas un nettoyage.
- Préserver les sources, ressources, références de tests, données utilisateur, `Cargo.lock` et historique Git lors du nettoyage.

## Commits et pull requests

Les commits portent uniquement l'identité de l'utilisateur. Ne pas ajouter d'attribution à un agent ou à une IA : aucun trailer `Co-Authored-By`, mention « Generated with … » ni lien vers un outil d'IA dans les messages de commit et descriptions de pull request.
