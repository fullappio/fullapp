#!/usr/bin/env bash
# Porte T6 (PLAN_MIGRATION.md, phase 5) : les références Flutter, puis le canevas comparé à elles.
#
#   golden/canvas/run.sh            exporte les cas, refait les références (flutter test --update-goldens : les images
#                                   refs/<widget>/<cas>.png et les boîtes refs/<widget>/<cas>.boxes.json), compare
#   golden/canvas/run.sh --check    exporte les cas et vérifie que Flutter redonne les mêmes références, puis compare
#   golden/canvas/run.sh --compare  compare seulement (références déjà là)
#
# Variables : FLUTTER (défaut ~/development/flutter/bin/flutter), PUB_CACHE, T6_OUT (images du canevas, cartes des
# différences, boîtes du canevas et tableaux ; défaut target/t6). FLOWCRAFT_EXACT_CANVAS=1 : les boîtes du canevas
# viennent du dump du moteur exact ($T6_DUMP/<widget>/<cas>.json tant que layout/dump.rs n'est pas branché) au lieu
# des Placed du canevas actuel.
set -euo pipefail

cd "$(dirname "$0")/../.."
FLUTTER=${FLUTTER:-$HOME/development/flutter/bin/flutter}
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL:-0}

if [[ "${1:-}" != "--compare" ]]; then
  cargo test --quiet canvas_t6_export -- --ignored > /dev/null
  # Les polices que le code généré demande à google_fonts (GoogleFonts.inter, GoogleFonts.interTight), sous les noms
  # de fichiers qu'il cherche : Inter vient de assets/ (les fichiers du canevas, identiques à ceux de google_fonts
  # 6.3.3), Inter Tight de fonts.gstatic.com (l'adresse et l'empreinte que google_fonts 6.3.3 utilise).
  FONTS=golden/canvas/test_fonts
  mkdir -p "$FONTS"
  cp assets/Inter-Regular.ttf assets/Inter-SemiBold.ttf assets/Inter-Bold.ttf "$FONTS/"
  fetch() { # <fichier> <sha256>
    if [[ ! -f "$FONTS/$1" ]] || ! shasum -a 256 "$FONTS/$1" | grep -q "^$2 "; then
      curl -sSfL -o "$FONTS/$1" "https://fonts.gstatic.com/s/a/$2.ttf"
      shasum -a 256 "$FONTS/$1" | grep -q "^$2 " || { echo "$1 : empreinte inattendue" >&2; exit 1; }
    fi
  }
  fetch InterTight-Regular.ttf d09b8f0d43ec915a1e498032fe7aaf881398894d747b4cefa2f4c0fea9daaf3d
  fetch InterTight-SemiBold.ttf 762c775d505b2500346fddfcfbe912b4579d39a2df74f04fd226312ec04ba200
  fetch InterTight-Bold.ttf a6d3bb37d0a595f5452ae34e774865633a53e265c0f6b40f64721624d3adebe3
  UPDATE=--update-goldens
  [[ "${1:-}" == "--check" ]] && UPDATE=
  (cd golden/canvas && "$FLUTTER" pub get > /dev/null && "$FLUTTER" test $UPDATE)
fi
cargo test canvas_t6::tests::canvas_t6 -- --ignored --exact --nocapture
