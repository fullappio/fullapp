#!/usr/bin/env bash
# Porte T5 (PLAN_MIGRATION.md) : génère le code de chaque projet de test et le compare à la référence.
#
#   golden/export.sh            compare ; code de sortie 1 s'il y a une différence
#   golden/export.sh --update   remplace la référence (seulement pour un changement voulu, avec sa raison)
#
# Pour chaque projet, la référence golden/code/<projet>/ contient :
#   - le code produit par le générateur (--generate : codegen::all_files, même si le projet a des erreurs) ;
#   - EXPORT_RESULT.txt : ce que dit l'export complet (« ok » ou ses erreurs), pour suivre la validation.
# Projets : golden/projects/*.json, plus les trois projets intégrés (sample, custom_sample, kitchen_sink).
set -euo pipefail

cd "$(dirname "$0")/.."
UPDATE=0
[[ "${1:-}" == "--update" ]] && UPDATE=1

cargo build --quiet 2>/dev/null || cargo build
BIN=target/debug/flowcraft-studio
OUT=$(mktemp -d)
trap 'rm -rf "$OUT" "$OUT.diff"' EXIT

record() { # <nom> <arguments de flowcraft-studio…>
  local name=$1; shift
  "$BIN" --generate "$OUT/$name" "$@" > /dev/null
  local scratch="$OUT/.export-$name"
  if "$BIN" --export "$scratch" "$@" > /dev/null 2> "$scratch.err"; then
    echo "ok" > "$OUT/$name/EXPORT_RESULT.txt"
  else
    sed "s|$scratch|<export>|g" "$scratch.err" > "$OUT/$name/EXPORT_RESULT.txt"
  fi
  rm -rf "$scratch" "$scratch.err"
}

for f in golden/projects/*.json; do
  record "$(basename "$f" .json)" --project "$f"
done
record sample
record custom_sample --custom-sample
record kitchen_sink --all

if (( UPDATE )); then
  rm -rf golden/code
  mkdir -p golden/code
  cp -R "$OUT"/. golden/code/
  echo "Référence mise à jour : $(find golden/code -type f | wc -l | tr -d ' ') fichiers."
  exit 0
fi

if diff -r golden/code "$OUT" > "$OUT.diff"; then
  echo "T5 OK : le code généré et les résultats d'export sont identiques à la référence."
else
  echo "T5 ÉCHEC : différences avec la référence :"
  head -200 "$OUT.diff"
  exit 1
fi
