#!/usr/bin/env bash
# Ménage des dossiers volumineux (AGENTS.md, « Taille des dossiers ») : caches incrémentaux, sorties des bancs,
# worktrees d'agents déjà fusionnés dans main et sans changement, et la compilation de développement vidée si target/ dépasse son budget.
#
#   scripts/menage.sh          fait le ménage et affiche les tailles
#   scripts/menage.sh --voir   affiche seulement les tailles
set -euo pipefail

cd "$(dirname "$0")/.."
BUDGET_GO=${BUDGET_GO:-15}

taille() { du -sh "$@" 2>/dev/null || true; }

if [[ "${1:-}" != "--voir" ]]; then
  # Les sorties des bancs : T6 (target/t6*) et le banc des pages (target/pages : ses apps, refaites par golden/pages/run.sh).
  rm -rf target/debug/incremental target/release/incremental target/t6_* target/t6 target/pages
  git worktree prune
  for w in .claude/worktrees/*/; do
    [[ -d "$w" ]] || continue
    branche=$(git -C "$w" symbolic-ref --short -q HEAD) || continue
    if git merge-base --is-ancestor "$branche" main && [[ -z "$(git -C "$w" status --porcelain --untracked-files=no)" ]]; then
      git worktree remove --force "$w"
      git branch -D "$branche" > /dev/null
      echo "worktree fusionné supprimé : $w ($branche)"
    else
      rm -rf "$w/target/debug/incremental"
    fi
  done
  if [[ -d target ]] && (( $(du -sk target | cut -f1) > BUDGET_GO * 1024 * 1024 )); then
    echo "target/ dépasse ${BUDGET_GO} Go : cargo clean --profile dev (la version release est gardée)"
    cargo clean --profile dev
  fi
fi

taille target .claude/worktrees/* evidence shots
df -h ~ | tail -1
