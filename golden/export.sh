#!/usr/bin/env bash
# Porte T5 (PLAN_MIGRATION.md) : génère le code de chaque projet de test et le compare à la référence.
#
#   golden/export.sh            compare ; code de sortie 1 s'il y a une différence
#   golden/export.sh --update   remplace la référence (seulement pour un changement voulu, avec sa raison)
#   golden/export.sh --no-analyze   sans l'analyse Dart (golden/analyze.sh), par exemple sans SDK Flutter
#
# Pour chaque projet, la référence golden/code/<projet>/ contient :
#   - le code produit par le générateur (--generate : codegen::all_files, même si le projet a des erreurs) ;
#   - EXPORT_RESULT.txt : ce que dit l'export complet (« ok » ou ses erreurs), pour suivre la validation.
# Projets : golden/projects/*.json, plus les trois projets intégrés (sample, custom_sample, kitchen_sink).
#
# La référence est celle de macOS. Le résultat de l'export peut dépendre du disque (medica nomme une image par un
# chemin absolu de /Users/… qui n'existe que sur le Mac) : sur un autre système, EXPORT_RESULT.<os>.txt (os = linux…),
# gardé seulement s'il diffère de celui de macOS, remplace EXPORT_RESULT.txt dans la comparaison. --update sur un
# autre système n'écrit que ces fichiers-là pour les résultats d'export.
#
# Ensuite, golden/analyze.sh lance `flutter analyze` sur le code généré : une erreur dans le code du générateur fait
# échouer la porte, et les comptes d'avertissements et d'infos (golden/analyze/<projet>.txt) ne doivent pas augmenter.
# --update refait aussi ces comptes.
set -euo pipefail

cd "$(dirname "$0")/.."
UPDATE=0
ANALYZE=1
for arg in "$@"; do
  case "$arg" in
    --update) UPDATE=1 ;;
    --no-analyze) ANALYZE=0 ;;
    *) echo "option inconnue : $arg"; exit 2 ;;
  esac
done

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

OS=$(uname -s | tr '[:upper:]' '[:lower:]')
[[ "$OS" == darwin ]] && OS=

if (( UPDATE )); then
  # Les résultats d'export propres à un système sont gardés ; hors de macOS, celui de macOS aussi.
  for d in golden/code/*/; do
    name=$(basename "$d")
    [[ -d "$OUT/$name" ]] || continue
    for f in "$d"EXPORT_RESULT.*.txt; do
      [[ -f "$f" ]] && cp "$f" "$OUT/$name/"
    done
    if [[ -n "$OS" && -f "${d}EXPORT_RESULT.txt" ]]; then
      if cmp -s "$OUT/$name/EXPORT_RESULT.txt" "${d}EXPORT_RESULT.txt"; then
        rm -f "$OUT/$name/EXPORT_RESULT.$OS.txt"
      else
        mv "$OUT/$name/EXPORT_RESULT.txt" "$OUT/$name/EXPORT_RESULT.$OS.txt"
      fi
      cp "${d}EXPORT_RESULT.txt" "$OUT/$name/"
    fi
  done
  rm -rf golden/code
  mkdir -p golden/code
  cp -R "$OUT"/. golden/code/
  echo "Référence mise à jour : $(find golden/code -type f | wc -l | tr -d ' ') fichiers."
  if (( ANALYZE )); then golden/analyze.sh "$OUT" --update; fi
  exit 0
fi

EXPECTED=golden/code
if [[ -n "$OS" ]]; then
  EXPECTED=$(mktemp -d)
  trap 'rm -rf "$OUT" "$OUT.diff" "$EXPECTED"' EXIT
  cp -R golden/code/. "$EXPECTED"/
  for f in "$EXPECTED"/*/EXPORT_RESULT."$OS".txt; do
    [[ -f "$f" ]] && mv "$f" "$(dirname "$f")/EXPORT_RESULT.txt"
  done
fi

if diff -r -x 'EXPORT_RESULT.*.txt' "$EXPECTED" "$OUT" > "$OUT.diff"; then
  echo "T5 OK : le code généré et les résultats d'export sont identiques à la référence."
  if (( ANALYZE )); then golden/analyze.sh "$OUT"; fi
else
  echo "T5 ÉCHEC : différences avec la référence :"
  head -200 "$OUT.diff"
  exit 1
fi
