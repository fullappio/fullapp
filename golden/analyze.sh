#!/usr/bin/env bash
# Porte T5, deuxième moitié (PLAN_CODE_PROPRE.md, phase 1) : `flutter analyze` sur le code généré des projets de test.
#
#   golden/analyze.sh <dossier>            analyse et compare aux comptes de référence ; code de sortie 1 en cas d'échec
#   golden/analyze.sh <dossier> --update   remplace les comptes de référence (golden/analyze/<projet>.txt)
#
# <dossier> contient un projet généré par sous-dossier (ce que golden/export.sh produit avec --generate). Chaque projet
# est copié à part (le dossier n'est pas modifié), puis `flutter pub get --offline` (le cache pub partagé ; pub.dev
# seulement s'il manque un paquet) et `flutter analyze`.
#
# La porte échoue :
#   - sur toute erreur d'analyse hors de lib/custom_code/ (le code écrit par le générateur) ;
#   - si un compte (gravité + règle) dépasse celui de la référence : erreurs du code de l'utilisateur, avertissements
#     et infos ne doivent pas augmenter. Un compte qui baisse est signalé : refaire la référence avec --update.
# La référence note la version de Flutter. Avec une autre version, les nouvelles règles ou dépréciations changent les
# comptes : seules les erreurs du générateur font alors échouer la porte, les hausses sont seulement affichées.
#
# Flutter : $FLUTTER, sinon `flutter` du PATH, sinon ~/development/flutter/bin/flutter.
set -euo pipefail

cd "$(dirname "$0")/.."
SRC=${1:?usage: golden/analyze.sh <dossier> [--update]}
UPDATE=0
[[ "${2:-}" == "--update" ]] && UPDATE=1
# Les comptes de référence : golden/analyze (ANALYZE_REF pour un autre dossier).
REF=${ANALYZE_REF:-golden/analyze}

FLUTTER=${FLUTTER:-$(command -v flutter || echo "$HOME/development/flutter/bin/flutter")}
[[ -x "$FLUTTER" ]] || { echo "Analyse T5 : Flutter introuvable (FLUTTER=$FLUTTER)"; exit 1; }
VERSION=$("$FLUTTER" --version --suppress-analytics 2>/dev/null | head -1 | awk '{print $2}')

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
FAIL=0
[[ $UPDATE == 1 ]] && mkdir -p "$REF"

for d in "$SRC"/*/; do
  name=$(basename "$d")
  [[ -f "$d/pubspec.yaml" ]] || continue
  cp -R "$d" "$WORK/$name"
  if ! (cd "$WORK/$name" && "$FLUTTER" pub get --offline --suppress-analytics > "$WORK/$name.pub" 2>&1); then
    (cd "$WORK/$name" && "$FLUTTER" pub get --suppress-analytics > "$WORK/$name.pub" 2>&1) || {
      echo "Analyse T5 ÉCHEC : $name : flutter pub get a échoué"; tail -20 "$WORK/$name.pub"; FAIL=1; continue; }
  fi
  # Code de sortie de flutter analyze ignoré : ce sont les comptes qui décident.
  (cd "$WORK/$name" && "$FLUTTER" analyze --no-pub --no-fatal-infos --no-fatal-warnings --suppress-analytics > "$WORK/$name.log" 2>&1) || true
  # Lignes « gravité • message • fichier:ligne:colonne • règle » ; un message sur plusieurs lignes (les suivantes
  # indentées) est remis sur une seule, pour que la règle soit le dernier champ.
  awk '/^ *(error|warning|info) • / { if (cur != "") print cur; cur = $0; next }
       cur != "" && /^ +[^ ]/ { line = $0; sub(/^ +/, " ", line); cur = cur line; next }
       { if (cur != "") print cur; cur = "" }
       END { if (cur != "") print cur }' "$WORK/$name.log" > "$WORK/$name.issues" || true
  awk -F' • ' '{ s = $1; gsub(/ /, "", s); print s, $NF }' "$WORK/$name.issues" | sort | uniq -c \
    | awk '{ print $2, $3, $1 }' > "$WORK/$name.counts"
  if ! grep -q 'issues\? found\|No issues found' "$WORK/$name.log"; then
    echo "Analyse T5 ÉCHEC : $name : flutter analyze n'a pas abouti"; tail -20 "$WORK/$name.log"; FAIL=1; continue
  fi
  n() { awk -v s="$1" '$1 == s { t += $3 } END { print t + 0 }' "$WORK/$name.counts"; }
  echo "  $name : $(n error) erreur(s), $(n warning) avertissement(s), $(n info) info(s)"

  if (( UPDATE )); then
    { echo "# flutter analyze du code généré, par gravité et par règle (golden/analyze.sh). Flutter $VERSION"
      cat "$WORK/$name.counts"; } > "$REF/$name.txt"
    continue
  fi

  generator_errors=$(grep -E '^ *error • ' "$WORK/$name.issues" | grep -v ' • lib/custom_code/' || true)
  if [[ -n "$generator_errors" ]]; then
    echo "Analyse T5 ÉCHEC : $name : erreurs dans le code généré :"; echo "$generator_errors" | head -40; FAIL=1
  fi
  ref="$REF/$name.txt"
  [[ -f "$ref" ]] || { echo "Analyse T5 ÉCHEC : $name : pas de référence $ref (golden/export.sh --update)"; FAIL=1; continue; }
  ref_version=$(head -1 "$ref" | awk '{print $NF}')
  # Comptes comparés règle par règle : hausse = échec (même version de Flutter), baisse = référence à refaire.
  changes=$(awk 'NR == FNR { if ($0 !~ /^#/) old[$1 " " $2] = $3; next } { new[$1 " " $2] = $3 }
    END { for (k in new) if (new[k] > old[k] + 0) print "hausse", k, old[k] + 0, "->", new[k]
          for (k in old) if (old[k] > new[k] + 0) print "baisse", k, old[k], "->", new[k] + 0 }' "$ref" "$WORK/$name.counts" | sort)
  if grep -q '^hausse' <<< "$changes"; then
    if [[ "$ref_version" == "$VERSION" ]]; then
      echo "Analyse T5 ÉCHEC : $name : des comptes augmentent :"; FAIL=1
    else
      echo "  $name : comptes en hausse, mais la référence vient de Flutter $ref_version (ici $VERSION) :"
    fi
    grep '^hausse' <<< "$changes" | sed 's/^/    /'
    # Les règles en hausse passent par un fichier : un `awk -v` sur plusieurs lignes échoue (« newline in string »).
    grep '^hausse' <<< "$changes" | awk '{print $3}' > "$WORK/$name.rules"
    awk -F' • ' 'NR == FNR { want[$0] = 1; next } want[$NF]' "$WORK/$name.rules" "$WORK/$name.issues" \
      | head -20 | sed 's/^ */      /'
  fi
  if grep -q '^baisse' <<< "$changes"; then
    echo "  $name : comptes en baisse (refaire la référence : golden/export.sh --update) :"
    grep '^baisse' <<< "$changes" | sed 's/^/    /'
  fi
done

if (( UPDATE )); then
  echo "Références d'analyse mises à jour (Flutter $VERSION)."
elif (( FAIL )); then
  exit 1
else
  echo "Analyse T5 OK : aucune erreur dans le code généré, aucun compte en hausse (Flutter $VERSION)."
fi
