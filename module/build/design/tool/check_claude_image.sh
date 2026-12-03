#!/bin/zsh
# check_claude_image.sh <out-dir> <picture> : ask Claude Code, the way the app does with an
# attached picture (a copy in its folder, only the Read tool allowed), to describe it
out=$1; pic=$2
mkdir -p "$out"
cd "$out"
cp "$pic" "$out/ref-test.jpg"
print -r -- "Reference pictures from the person: ./ref-test.jpg. Open it with the Read tool, then describe it in at most eight words." | \
  /opt/homebrew/bin/claude -p --output-format json --tools Read --allowedTools Read --strict-mcp-config --no-session-persistence \
  --setting-sources "" --system-prompt "You answer briefly." --model claude-haiku-5-5 --effort low > "$out/reply.json" 2> "$out/err.txt"
python3 -I -c "
import json
d = json.load(open('$out/reply.json'))
print('answer:', d.get('result'), '| error:', d.get('is_error'), '| turns:', d.get('num_turns'))
"
rm -f "$out/ref-test.jpg"
