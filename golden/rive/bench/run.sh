#!/bin/bash
# golden/rive/bench/run.sh <cases file> <output dir>
# References drawn by the Dart runtime of the exported app (rive 0.13.20, rive_common 0.4.15 with its native library
# for text and layout), then the gap measured by `cargo test rive_measure -- --ignored`.
#
# Cases: file|artboard (empty: the first)|animations (comma separated; `-` none: the first; `!` none at all, a Rive
# widget drawing the artboard as is)|once or loop|autoplay|BoxFit|width|height|name[|seconds played]
# The Dart side pumps a first frame, then frames of 16 ms; `conv.py` gives the measure the frames to play.
set -e
HERE=$(dirname $(readlink -f $0)); ROOT=$(readlink -f $HERE/../../..)
CASES=$(readlink -f $1); OUT=$(readlink -f $2); WORK=${RIVE_BENCH_WORK:-/tmp/rive_bench}
export PATH=$HOME/development/flutter/bin:$PATH
R=$HOME/.pub-cache/hosted/pub.dev/rive_common-0.4.15
if [ ! -f $WORK/rive_ref/shared_lib/build/bin/debug/librive_text.so ]; then
  mkdir -p $WORK/native && cd $WORK
  { echo 'cmake_minimum_required(VERSION 3.14)'; echo 'project(rive_text LANGUAGES CXX C)'
    sed -n '/^set (CMAKE_CXX_STANDARD/,/^add_library/p' $R/linux/CMakeLists.txt | grep -v "^add_library\|^#" | sed "s#\.\./macos#$R/macos#g"
    echo "add_library(rive_text SHARED \${PLUGIN_SOURCES})"
    echo "target_include_directories(rive_text PRIVATE $R/macos/harfbuzz/src $R/macos/rive-cpp/skia/renderer/include $R/macos/rive-cpp/include $R/macos/SheenBidi/Headers $R/macos/miniaudio $R/macos/yoga)"
    echo 'target_link_libraries(rive_text PRIVATE pthread dl m)'; } > native/CMakeLists.txt
  cmake -G Ninja -S native -B native/build -DCMAKE_BUILD_TYPE=Release -DCMAKE_C_COMPILER=clang -DCMAKE_CXX_COMPILER=clang++ > /dev/null
  ninja -C native/build > /dev/null
  flutter create --offline --platforms=linux -t app --project-name rive_ref rive_ref > /dev/null
  cd rive_ref && sed -i 's/^dependencies:/dependencies:\n  rive: 0.13.20/' pubspec.yaml && flutter pub get --offline > /dev/null
  rm -f test/widget_test.dart && mkdir -p test out shared_lib/build/bin/debug
  cp ../native/build/librive_text.so shared_lib/build/bin/debug/
fi
cp $HERE/ref_test.dart $WORK/rive_ref/test/ref_test.dart
mkdir -p $OUT && rm -f $WORK/rive_ref/out/*
cd $WORK/rive_ref && CASES=$CASES flutter test test/ref_test.dart 2>&1 | grep -E "\+[0-9]+.*(All|Some)" | tail -1
python3 -I $HERE/topng.py $WORK/rive_ref/out $OUT
python3 -I $HERE/conv.py $CASES $OUT/cases.txt
cd $ROOT && RIVE_DART_REFERENCES=$OUT cargo test rive_measure -- --ignored --nocapture 2>&1 | grep -E "mean|no reference|nothing drawn|not read"
