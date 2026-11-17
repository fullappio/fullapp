# FlowCraft Studio

Plan et portes de test : `PLAN_MIGRATION.md`. Messages de commit en français, sans aucune attribution à une IA.

## Taille des dossiers

Budgets (au-delà, faire le ménage avant de continuer) :

| Dossier | Budget | Remarque |
|---|---|---|
| `target/` | 15 Go | `cargo clean --profile dev` s’il dépasse ; le cache incrémental est supprimé après chaque série de compilations |
| `.claude/worktrees/` | 3 worktrees | un worktree fusionné est supprimé avec sa branche |
| `evidence/`, `shots/` | jamais copiés | hors git ; dans un worktree, un lien symbolique vers ceux du dépôt principal |
| `golden/` | pas de gros fichiers | seulement les références des portes (images PNG du banc T6, code exporté) |

- `scripts/menage.sh` fait ce ménage : caches incrémentaux, sorties des bancs (`target/t6*`), worktrees déjà fusionnés et
  sans changement, `cargo clean --profile dev` si `target/` dépasse 15 Go. Lancez-le après chaque fusion d’agent et avant une série
  de compilations.
- Dans un worktree d’agent : `CARGO_INCREMENTAL=0`. Sur macOS, le dossier de compilation peut être cloné depuis le dépôt
  principal (`cp -Rc`, sans coût disque) ; sous Linux, compilez à neuf (la copie prendrait toute la place).
- Les compilations lourdes et les agents tournent sur mabzawork (`/home/mabza/.t3/projects/uncode/app`, distant git
  `mabzawork`) ; le Mac mini sert à voir le résultat.
