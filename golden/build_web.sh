#!/usr/bin/env bash
# Compilation réelle des projets de test (PLAN_CODE_PROPRE.md, phase 1) : `flutter build web` sur l'app exportée de
# chaque projet de la porte T5, pour trouver ce que `flutter analyze` ne voit pas. Pas une porte (plusieurs minutes) :
# à lancer après un changement du générateur qui touche beaucoup de code exporté.
#
#   golden/build_web.sh [projet…]     tous les projets si aucun n'est donné (tiny, vocostar, sample…)
#   CODE_STYLE=standard golden/build_web.sh …   l'export en style standard (PLAN_CODE_PROPRE.md phase 4)
#
# Chaque app est faite comme l'aperçu Dart compilé (src/dart_preview.rs) : `flutter create --platforms=web --empty`,
# puis l'export du projet par-dessus. Un projet dont l'export est refusé (EXPORT_RESULT.txt) est construit avec le code
# de --generate ; ses médias absents sont remplacés par des fichiers vides (la compilation vérifie le Dart, pas les
# médias). Les dossiers sont supprimés à la fin ; FLOWCRAFT_BUILD_DIR=<dossier> les garde.
set -uo pipefail

cd "$(dirname "$0")/.."
FLUTTER=${FLUTTER:-$(command -v flutter || echo "$HOME/development/flutter/bin/flutter")}
[[ -x "$FLUTTER" ]] || { echo "Flutter introuvable (FLUTTER=$FLUTTER)"; exit 1; }
cargo build --quiet 2>/dev/null || cargo build || exit 1
BIN=$PWD/target/debug/flowcraft-studio
WORK=${FLOWCRAFT_BUILD_DIR:-$(mktemp -d)}
mkdir -p "$WORK"
[[ -z "${FLOWCRAFT_BUILD_DIR:-}" ]] && trap 'rm -rf "$WORK"' EXIT

args_of() { # <projet> : les arguments de flowcraft-studio qui le désignent, comme dans golden/export.sh
  echo --code-style "${CODE_STYLE:-flutterflow}"
  case "$1" in
    sample) ;;
    custom_sample) echo --custom-sample ;;
    kitchen_sink) echo --all ;;
    *) echo --project "$PWD/golden/projects/$1.json" ;;
  esac
}

PROJECTS=("$@")
if (( ${#PROJECTS[@]} == 0 )); then
  for f in golden/projects/*.json; do PROJECTS+=("$(basename "$f" .json)"); done
  PROJECTS+=(sample custom_sample kitchen_sink)
fi

FAIL=0
for name in "${PROJECTS[@]}"; do
  dir="$WORK/$name"
  rm -rf "$dir"
  mkdir -p "$dir"
  # shellcheck disable=SC2046
  "$BIN" --generate "$dir.gen" $(args_of "$name") > /dev/null || { echo "$name : --generate a échoué"; FAIL=1; continue; }
  package=$(awk '/^name:/ { print $2; exit }' "$dir.gen/pubspec.yaml")
  (cd "$dir" && "$FLUTTER" create --platforms=web --no-pub --empty --project-name "$package" . > /dev/null) \
    || { echo "$name : flutter create a échoué"; FAIL=1; continue; }
  rm -rf "$dir/test"
  how=export
  # shellcheck disable=SC2046
  if ! "$BIN" --export "$dir" $(args_of "$name") > /dev/null 2> "$dir.err"; then
    how="generate (export refusé)"
    cp -R "$dir.gen"/. "$dir"/
    awk '/^  assets:/ { a = 1; next } a && /^    - / { print $2; next } { a = 0 }' "$dir/pubspec.yaml" \
      | while read -r asset; do [[ -e "$dir/$asset" ]] || { mkdir -p "$dir/$(dirname "$asset")"; : > "$dir/$asset"; }; done
  fi
  rm -rf "$dir.gen" "$dir.err"
  start=$(date +%s)
  if (cd "$dir" && "$FLUTTER" pub get --offline --suppress-analytics > "$dir.log" 2>&1 \
        || "$FLUTTER" pub get --suppress-analytics >> "$dir.log" 2>&1) \
     && (cd "$dir" && "$FLUTTER" build web --no-pub --suppress-analytics >> "$dir.log" 2>&1); then
    echo "$name : build web OK en $(( $(date +%s) - start )) s ($how)"
  else
    echo "$name : build web ÉCHEC en $(( $(date +%s) - start )) s ($how) :"
    grep -E 'Error:|error:|Error ' "$dir.log" | head -30 | sed 's/^/    /'
    FAIL=1
  fi
  [[ -z "${FLOWCRAFT_BUILD_DIR:-}" ]] && rm -rf "$dir"
done
exit $FAIL
