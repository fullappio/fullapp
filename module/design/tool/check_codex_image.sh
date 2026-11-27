#!/bin/zsh
# check_codex_image.sh <out-dir> <picture> : ask Codex, the way the app does with an attached
# picture (--image=<file> before "-"), to describe it in a few words
out=$1; pic=$2
mkdir -p "$out"
cd "$out"
codex=$(ls ~/.local/bin/codex /opt/homebrew/bin/codex 2>/dev/null | head -1)
print -r -- "Describe the attached picture in at most eight words." | "$codex" exec --skip-git-repo-check --ephemeral --sandbox read-only -C "$out" -o "$out/answer.txt" -c model_reasoning_effort=low "--image=$pic" - > "$out/stdout.txt" 2> "$out/err.txt"
echo "answer: $(cat "$out/answer.txt" 2>/dev/null)"
grep -i "error" "$out/err.txt" | head -3
