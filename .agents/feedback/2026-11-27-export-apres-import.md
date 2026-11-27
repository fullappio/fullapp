---
date: 2026-11-27
type: fonctionnalite
cible: src/codegen/, src/action_exports*, src/widgets/*.rs (export)
statut: ouvert
---

## Observation

Maintenant que l'import lit le reste des modèles (branche `marketplace-import-final`), l'échantillon de compilation de
10 modèles (`--marketplace-compile marketplace-local`) garde 8 erreurs Dart, toutes côté export :

- `lib/actions/action_blocks.dart` : « Expected an identifier » (EsimGlobalCardApp, AI Story Generator App). Un argument
  lié y est encore écrit en jeton.
- AI Receptionist App : `await` hors d'une fonction async, et `myAudio` indéfini (sortie d'un enregistrement audio).
- ai-chat-arena : le paramètre `Message` d'un widget personnalisé reçoit `''` quand l'instance ne le donne pas.

Propriétés lues, mais leur code exporté reste à vérifier :
- Disable Options du Button (liaison `disabled`) ;
- `dark_mode` et `cache_fade` de l'Image ;
- `safe_edges` et `elevation` du Container ;
- les couleurs de la ProgressBar ;
- `navBarItem.show`.

Deux conventions de l'export ne suffisent pas pour ce que l'import lit maintenant :
- les sorties des sélecteurs et des uploads restent locales à leur chaîne ; lues depuis une autre chaîne, elles ne
  compileraient pas ;
- les uploads ne gardent que leur URL. Une image Uploaded File affiche désormais cette URL (`widgets/image.rs`).

## Contexte

Mission « lecture » du 27/11 ; l'agent de l'export travaille en parallèle sur `src/codegen/`.

## Action proposée

Les corriger dans l'export, puis repasser l'échantillon et `--conformity marketplace-local` (colonne « d export »).

## Critère de vérification

`fullapp --marketplace-compile marketplace-local --only ARssuqUP9BjAgbNhUYpG,QaNDghvyalT69wRqUcFe,E82Gz24QBwxVKlEW3rO5,vpfs8WtxCY0wi8OOztwF` : 0 erreur Dart.
