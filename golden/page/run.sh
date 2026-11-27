#!/usr/bin/env bash
# Banc des pages (golden/page/README.md) : chaque page des vrais projets, dessinée par l'app Flutter exportée et par le
# canevas, sur un iPhone et un Android ; boîtes, pixels et erreurs de l'app comparés.
#
#   golden/page/run.sh             exporte les apps, refait les références (flutter test --update-goldens : les images
#                                   ref/<projet>/<appareil>/<page>.png et les boîtes <page>.json), compare
#   golden/page/run.sh --check     pareil, mais flutter test sans --update-goldens : les références doivent revenir
#   golden/page/run.sh --compare   compare seulement (références déjà là)
#
# Variables : FLUTTER (défaut ~/development/flutter/bin/flutter), PUB_CACHE, PAGES_OUT (les apps et les sorties,
# défaut target/pages), PAGES_ONLY (projets séparés par des virgules), PAGES_BASELINE=update (réécrit baseline.tsv).
set -euo pipefail

cd "$(dirname "$0")/../.."
FLUTTER=${FLUTTER:-$HOME/development/flutter/bin/flutter}
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL:-0}
OUT=${PAGES_OUT:-$PWD/target/pages}
export PAGES_OUT=$OUT

if [[ "${1:-}" != "--compare" ]]; then
  cargo test -p fullapp-build --quiet gate::pages_bench::tests::pages_export -- --ignored --exact --nocapture
  UPDATE=--update-goldens
  [[ "${1:-}" == "--check" ]] && UPDATE=
  status=0
  for app in "$OUT"/*/; do
    [[ -f "$app/pubspec.yaml" && -f "$app/lib/pages_bench.dart" ]] || continue
    name=$(basename "$app")
    if [[ -n "${PAGES_ONLY:-}" && ",$PAGES_ONLY," != *",$name,"* ]]; then continue; fi
    echo "== $name"
    (cd "$app" && "$FLUTTER" pub get --offline > /dev/null 2>&1 || "$FLUTTER" pub get > /dev/null) || { echo "$name : pub get a échoué" >&2; status=1; continue; }
    (cd "$app" && "$FLUTTER" test $UPDATE --reporter compact) || status=1
  done
  (( status == 0 )) || { echo "flutter test a échoué pour au moins un projet" >&2; exit 1; }
fi
cargo test -p fullapp-build gate::pages_bench::tests::pages_bench -- --ignored --exact --nocapture
