#!/bin/zsh
# time_cli.sh <out-dir> <model> <effort|-> <prompt-file> [settings-json] : time one Claude Code
# request made the way the app makes them; print the wall time, time to first token, output
# and thinking tokens
out=$1; model=$2; effort=$3; prompt=$4; settings=${5:-}
mkdir -p "$out"
cd "$out"
args=(-p --output-format json --tools "" --strict-mcp-config --no-session-persistence --setting-sources ""
  --system-prompt "You design app screens and answer with JSON only, minified." --model "$model")
[ "$effort" != "-" ] && args+=(--effort "$effort")
[ -n "$settings" ] && args+=(--settings "$settings")
s=$(python3 -I -c 'import time; print(time.time())')
/opt/homebrew/bin/claude "${args[@]}" < "$prompt" > "$out/reply.json" 2> "$out/err.txt"
e=$(python3 -I -c 'import time; print(time.time())')
python3 -I -c "
import json
d = json.load(open('$out/reply.json'))
u = d.get('usage') or {}
print('wall', round($e - $s, 1), 's; ttft', d.get('ttft_ms'), 'ms; out tokens', u.get('output_tokens'), '; thinking', (u.get('output_tokens_details') or {}).get('thinking_tokens'), '; chars', len(d.get('result') or ''))
"
