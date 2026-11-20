#!/bin/zsh
# run_test_copy.sh <scratch-dir>: start the rebuild on the test data (/tmp/ffd2/testdata),
# after keeping a copy of its projects in <scratch-dir>; prints the new process id
out=$1
mkdir -p "$out"
cp /tmp/ffd2/testdata/designs.json "$out/designs.before.json"
cp /tmp/ffd2/testdata/settings.json "$out/settings.before.json"
cd /Users/appmonster/Workspace/fullappdesign/app
SCREEN_DESIGNER_DATA=/tmp/ffd2/testdata nohup ./target/debug/screen-designer >"$out/app.log" 2>&1 &
print $!
