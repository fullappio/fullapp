#!/usr/bin/env bash
# Porte T6 (PLAN_MIGRATION.md, phase 5) : les références Flutter, puis le canevas comparé à elles.
#
#   golden/canvas/run.sh            exporte les cas, refait les références (flutter test --update-goldens : les images
#                                   ref/<widget>/<cas>.png et les boîtes ref/<widget>/<cas>.boxes.json), compare
#   golden/canvas/run.sh --check    exporte les cas et vérifie que Flutter redonne les mêmes références, puis compare
#   golden/canvas/run.sh --compare  compare seulement (références déjà là)
#
# Variables : FLUTTER (défaut ~/development/flutter/bin/flutter), PUB_CACHE, T6_OUT (images du canevas, cartes des
# différences, boîtes du canevas et tableaux ; défaut target/t6), T6_DUMP (les boîtes du canevas sont le dump du
# moteur exact, layout::dump, ou $T6_DUMP/<widget>/<cas>.json s'il existe).
set -euo pipefail

cd "$(dirname "$0")/../.."
FLUTTER=${FLUTTER:-$HOME/development/flutter/bin/flutter}
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL:-0}

if [[ "${1:-}" != "--compare" ]]; then
  cargo test -p fullapp-build --quiet canvas_t6_export -- --ignored > /dev/null
  # Les polices que le code généré demande à google_fonts (GoogleFonts.inter, GoogleFonts.interTight), sous les noms
  # de fichiers qu'il cherche : Inter vient de assets/ (les fichiers du canevas, identiques à ceux de google_fonts
  # 6.3.3), Inter Tight de fonts.gstatic.com (l'adresse et l'empreinte que google_fonts 6.3.3 utilise).
  FONTS=golden/canvas/test_font
  mkdir -p "$FONTS"
  cp asset/Inter-Regular.ttf asset/Inter-SemiBold.ttf asset/Inter-Bold.ttf "$FONTS/"
  fetch() { # <fichier> <sha256>
    if [[ ! -f "$FONTS/$1" ]] || ! shasum -a 256 "$FONTS/$1" | grep -q "^$2 "; then
      curl -sSfL -o "$FONTS/$1" "https://fonts.gstatic.com/s/a/$2.ttf"
      shasum -a 256 "$FONTS/$1" | grep -q "^$2 " || { echo "$1 : empreinte inattendue" >&2; exit 1; }
    fi
  }
  fetch InterTight-Regular.ttf d09b8f0d43ec915a1e498032fe7aaf881398894d747b4cefa2f4c0fea9daaf3d
  fetch InterTight-SemiBold.ttf 762c775d505b2500346fddfcfbe912b4579d39a2df74f04fd226312ec04ba200
  fetch InterTight-Bold.ttf a6d3bb37d0a595f5452ae34e774865633a53e265c0f6b40f64721624d3adebe3
  # Les emoji : flutter test n'a pas de police de secours ; le test charge Twemoji Mozilla 0.7.0 (COLRv0, peinte en
  # couleur par CoreText comme par FreeType), le fichier que le canevas prend aussi dans le banc
  # (fonts::TWEMOJI_COLR, layout::text::app::set_test_fonts).
  EMOJI=TwemojiMozilla.ttf EMOJI_SHA=6d90152ee0d29e82fe2a87793af5aa4b7ad13e6538360889e141e81ed299ee8e
  if [[ ! -f "$FONTS/$EMOJI" ]] || ! shasum -a 256 "$FONTS/$EMOJI" | grep -q "^$EMOJI_SHA "; then
    curl -sSfL -o "$FONTS/$EMOJI" https://github.com/mozilla/twemoji-colr/releases/download/v0.7.0/Twemoji.Mozilla.ttf
    shasum -a 256 "$FONTS/$EMOJI" | grep -q "^$EMOJI_SHA " || { echo "$EMOJI : empreinte inattendue" >&2; exit 1; }
  fi
  UPDATE=--update-goldens
  [[ "${1:-}" == "--check" ]] && UPDATE=
  (cd golden/canvas && "$FLUTTER" pub get > /dev/null && "$FLUTTER" test $UPDATE)
fi
cargo test -p fullapp-build gate::canvas_t6::tests::canvas_t6 -- --ignored --exact --nocapture
