#!/bin/zsh
# time_codex.sh <out-dir> <effort> <prompt-file> [model] : time one Codex request made the way the
# app makes them
out=$1; effort=$2; prompt=$3; model=${4:-}
mkdir -p "$out"
cd "$out"
args=(exec --skip-git-repo-check --ephemeral --sandbox read-only -C "$out" -o "$out/answer.txt" -c "model_reasoning_effort=$effort")
[ -n "$model" ] && args+=(-m "$model")
s=$(python3 -I -c 'import time; print(time.time())')
codex=$(ls ~/.local/bin/codex /opt/homebrew/bin/codex 2>/dev/null | head -1)
"$codex" "${args[@]}" - < "$prompt" > "$out/stdout.txt" 2> "$out/err.txt"
e=$(python3 -I -c 'import time; print(time.time())')
python3 -I -c "
t = open('$out/answer.txt').read() if __import__('os').path.exists('$out/answer.txt') else ''
print('codex $effort wall', round($e - $s, 1), 's; chars', len(t))
"
tail -3 "$out/err.txt"
