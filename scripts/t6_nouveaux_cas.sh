#!/usr/bin/env bash
# Références T6 de nouveaux cas seulement (sous Linux : boîtes et PNG provisoires, le PNG est refait sur le Mac) :
#
#   scripts/t6_nouveaux_cas.sh 'chat/preview_wraps' 'markdown/'
#
# Exporte les cas (golden/canvas/lib/), prépare test_fonts/ comme golden/canvas/run.sh, puis lance `flutter test
# --update-goldens` sur les seuls tests dont le nom contient un des motifs : les références des autres cas ne sont pas
# réécrites. Comparer ensuite avec `FLOWCRAFT_EXACT_CANVAS=1 T6_ONLY=<widgets> golden/canvas/run.sh --compare`.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $# -gt 0 ]] || { echo "usage : $0 <motif du nom de cas>…" >&2; exit 2; }
FLUTTER=${FLUTTER:-$HOME/development/flutter/bin/flutter}
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL:-0}
cargo test --quiet canvas_t6_export -- --ignored > /dev/null
FONTS=golden/canvas/test_fonts
mkdir -p "$FONTS"
cp assets/Inter-Regular.ttf assets/Inter-SemiBold.ttf assets/Inter-Bold.ttf "$FONTS/"
fetch() {
  if [[ ! -f "$FONTS/$1" ]] || ! shasum -a 256 "$FONTS/$1" | grep -q "^$2 "; then
    curl -sSfL -o "$FONTS/$1" "https://fonts.gstatic.com/s/a/$2.ttf"
    shasum -a 256 "$FONTS/$1" | grep -q "^$2 " || { echo "$1 : empreinte inattendue" >&2; exit 1; }
  fi
}
fetch InterTight-Regular.ttf d09b8f0d43ec915a1e498032fe7aaf881398894d747b4cefa2f4c0fea9daaf3d
fetch InterTight-SemiBold.ttf 762c775d505b2500346fddfcfbe912b4579d39a2df74f04fd226312ec04ba200
fetch InterTight-Bold.ttf a6d3bb37d0a595f5452ae34e774865633a53e265c0f6b40f64721624d3adebe3
# Une seule expression `--name` (motif1|motif2…, chacun échappé) : plusieurs `--plain-name` doivent tous correspondre au
# même nom de test, aucun test n'était donc lancé dès deux motifs.
regex=""
for p in "$@"; do
  escaped=$(printf '%s' "$p" | sed 's/[][\.*^$+?(){}|/]/\\&/g')
  regex+="${regex:+|}$escaped"
done
args=(--name "($regex)")
cd golden/canvas
"$FLUTTER" pub get > /dev/null
"$FLUTTER" test --update-goldens "${args[@]}"
