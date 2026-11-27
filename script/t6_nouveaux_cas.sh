#!/usr/bin/env bash
# Références T6 de nouveaux cas seulement (sous Linux : boîtes et PNG provisoires, le PNG est refait sur le Mac) :
#
#   script/t6_nouveaux_cas.sh 'chat/preview_wraps' 'markdown/'
#
# Exporte les cas (golden/canvas/lib/), prépare test_font/ comme golden/canvas/run.sh, puis lance `flutter test
# --update-goldens` sur les seuls tests dont le nom contient un des motifs : les références des autres cas ne sont pas
# réécrites. Comparer ensuite avec `T6_ONLY=<widgets> golden/canvas/run.sh --compare`.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $# -gt 0 ]] || { echo "usage : $0 <motif du nom de cas>…" >&2; exit 2; }
FLUTTER=${FLUTTER:-$HOME/development/flutter/bin/flutter}
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL:-0}
cargo test -p fullapp-build --quiet canvas_t6_export -- --ignored > /dev/null
FONTS=golden/canvas/test_font
mkdir -p "$FONTS"
cp asset/Inter-Regular.ttf asset/Inter-SemiBold.ttf asset/Inter-Bold.ttf "$FONTS/"
fetch() {
  if [[ ! -f "$FONTS/$1" ]] || ! shasum -a 256 "$FONTS/$1" | grep -q "^$2 "; then
    curl -sSfL -o "$FONTS/$1" "https://fonts.gstatic.com/s/a/$2.ttf"
    shasum -a 256 "$FONTS/$1" | grep -q "^$2 " || { echo "$1 : empreinte inattendue" >&2; exit 1; }
  fi
}
fetch InterTight-Regular.ttf d09b8f0d43ec915a1e498032fe7aaf881398894d747b4cefa2f4c0fea9daaf3d
fetch InterTight-SemiBold.ttf 762c775d505b2500346fddfcfbe912b4579d39a2df74f04fd226312ec04ba200
fetch InterTight-Bold.ttf a6d3bb37d0a595f5452ae34e774865633a53e265c0f6b40f64721624d3adebe3
# La police emoji que canvas_test.dart charge (comme golden/canvas/run.sh).
EMOJI=TwemojiMozilla.ttf EMOJI_SHA=6d90152ee0d29e82fe2a87793af5aa4b7ad13e6538360889e141e81ed299ee8e
if [[ ! -f "$FONTS/$EMOJI" ]] || ! shasum -a 256 "$FONTS/$EMOJI" | grep -q "^$EMOJI_SHA "; then
  curl -sSfL -o "$FONTS/$EMOJI" https://github.com/mozilla/twemoji-colr/releases/download/v0.7.0/Twemoji.Mozilla.ttf
  shasum -a 256 "$FONTS/$EMOJI" | grep -q "^$EMOJI_SHA " || { echo "$EMOJI : empreinte inattendue" >&2; exit 1; }
fi
# Une seule expression (plusieurs --plain-name se combinent en ET) : les motifs en alternative, échappés.
pattern=$(printf '%s\n' "$@" | sed 's/[][\\.^$*+?(){}|]/\\&/g' | paste -sd'|')
cd golden/canvas
"$FLUTTER" pub get > /dev/null
"$FLUTTER" test --update-goldens --name "($pattern)"
