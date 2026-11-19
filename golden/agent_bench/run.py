#!/usr/bin/env python3
"""Banc T7 : lance Claude Code sur les demandes de README.md, chacune dans un dossier neuf.

    golden/agent_bench/run.py --bin <fullapp> --out <dossier des passages> [--only 1,2] [--jobs 3]

Pour chaque demande n (dossier <out>/<n>/, qui ne doit pas exister) :
  1. `fullapp --prepare-agent <out>/<n>/ws --project golden/projects/<projet>.json --request <demande>` :
     le dossier exactement comme un tour d'AI Builder le prépare (ai_builder::prepare_turn) et le message que le
     tour envoie (ai_builder::turn_prompt, mode « Accept edits ») -> prepare.json ;
  2. `claude -p <message> --output-format stream-json --verbose` dans ce dossier (voir claude_args) -> stream.jsonl,
     arrêté au bout de --timeout secondes (échec) ;
  3. `fullapp --collect-agent <out>/<n>/ws --base <projet> --out <out>/<n>/result.json` : le projet que le
     builder relirait, ses diagnostics et ce qui a changé -> collect.json ;
  4. les mesures du flux (modèle, durée, tokens, coût, appels d'outil en erreur, refus) -> metrics.json.
Les notes de réussite (2/1/0) se donnent ensuite à la main, en lisant collect.json et le Dart.
"""
import argparse
import concurrent.futures
import json
import os
import re
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BENCH = Path(__file__).resolve().parent
CHECKS = ["--check-dart", "--apply-dart", "--check-project"]
READ_ONLY = ["ls", "cat", "grep", "find", "head", "tail", "wc"]


def requests():
    rows = []
    for line in (BENCH / "README.md").read_text().splitlines():
        m = re.match(r"^\| (\d+) \| (\w+) \| (.+) \|$", line)
        if m:
            rows.append((int(m.group(1)), m.group(2), m.group(3).strip()))
    return rows


def claude_args(prep, ws):
    """Ce que l'AI Builder passe à Claude Code en mode « Accept edits » (ai_builder::args_rules), resserré pour le banc :
    seuls les outils MCP de FullApp (serveur `fullapp`, `flutterflow_ai` pour un binaire d'avant la phase 6 de
    PLAN_CODE_PROPRE.md), Read/Edit/Write/Glob/Grep et, en Bash, les trois commandes de contrôle de
    FullApp ; pas d'outils web. Les réglages de l'utilisateur (crochets, CLAUDE.md global, compétences, serveurs MCP
    de claude.ai) sont laissés de côté pour que chaque passage voie la même chose ; ceux du dossier
    (.claude/settings.json, CLAUDE.md) restent."""
    exe = prep["exe"]
    allow = ["mcp__fullapp", "mcp__flutterflow_ai", "Read", "Edit", "Write", "Glob", "Grep"]
    for flag in CHECKS:
        allow += [f"Bash({exe} {flag}:*)", f'Bash("{exe}" {flag}:*)']
    # .claude/settings.json (écrit par FullApp) autorise aussi flutter, dart, ls, cat… et les outils web. Les
    # commandes qui ne font que lire (ls, cat, grep, find, head, tail, wc) restent permises comme dans l'AI Builder :
    # l'agent passe souvent la sortie d'un contrôle dans `| head -40`, que le banc refusait (des refus que l'AI Builder
    # n'a pas). flutter, dart, pod, mkdir et le web restent refusés (longs, ou hors du banc).
    settings = json.loads((ws / ".claude/settings.json").read_text())
    allow += [r for r in settings["permissions"]["allow"] if r.startswith("Bash(") and r.split("(")[1].split(":")[0] in READ_ONLY]
    deny = ["WebFetch", "WebSearch"] + [r for r in settings["permissions"]["allow"] if r.startswith("Bash(") and r not in allow]
    return [
        "-p", prep["prompt"], "--output-format", "stream-json", "--verbose",
        "--mcp-config", prep["mcp_config"], "--strict-mcp-config",
        "--permission-mode", "acceptEdits", "--permission-prompts", "none",
        "--setting-sources", "project,local", "--disable-slash-commands", "--no-session-persistence",
        "--allowedTools", *allow, "--disallowedTools", *deny,
    ]


def denied(text):
    return "has been denied" in text or "was denied" in text[:200]


def metrics(stream_file, timed_out, wall, ws=""):
    model, mcp, calls, results, final = None, None, {}, [], None
    per_message = {}  # usage of each API call (an interrupted run has no final result)
    for line in Path(stream_file).read_text(errors="replace").splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        t = m.get("type")
        if t == "system" and m.get("subtype") == "init":
            model, mcp = m.get("model"), m.get("mcp_servers")
        elif t == "assistant":
            if m.get("parent_tool_use_id") is None and m.get("message", {}).get("id"):
                per_message[m["message"]["id"]] = m["message"].get("usage") or {}
            for b in m.get("message", {}).get("content", []):
                if b.get("type") == "tool_use":
                    calls[b["id"]] = {"tool": b["name"], "input": b.get("input", {})}
        elif t == "user":
            content = m.get("message", {}).get("content", [])
            for b in content if isinstance(content, list) else []:
                if b.get("type") == "tool_result":
                    text = b.get("content")
                    if isinstance(text, list):
                        text = "\n".join(x.get("text", "") for x in text if isinstance(x, dict))
                    results.append((b.get("tool_use_id"), bool(b.get("is_error")), str(text or "")))
        elif t == "result":
            final = m
    log = []
    for tid, err, text in results:
        c = calls.get(tid, {"tool": "?", "input": {}})
        inp = c["input"]
        what = str(inp.get("command") or inp.get("file_path") or inp.get("pattern") or inp.get("page") or inp.get("name") or "")
        what = what.replace(str(ws) + "/", "")
        kind = c["tool"]
        if kind == "Bash" and any(f in str(what) for f in CHECKS):
            kind = "Bash " + next(f for f in CHECKS if f in str(what))
        log.append({"tool": kind, "what": str(what)[:160], "error": err, "denied": err and denied(text), "text": text[:600]})
    # Without a final result (time limit), the input comes from each call's usage (the same sum as the result's on
    # complete runs); the output there is cut short, so it stays unknown.
    usage = (final or {}).get("usage") or {k: sum((u.get(k) or 0) for u in per_message.values()) for k in ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"]}
    tokens_in = sum(usage.get(k, 0) or 0 for k in ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"])
    return {
        "model": model,
        "model_usage": list(((final or {}).get("modelUsage") or {}).keys()),
        "mcp_servers": mcp,
        "timed_out": timed_out,
        "wall_s": round(wall, 1),
        "duration_s": round((final or {}).get("duration_ms", 0) / 1000, 1) if final else None,
        "num_turns": (final or {}).get("num_turns"),
        "result_subtype": (final or {}).get("subtype"),
        "is_error": (final or {}).get("is_error"),
        "tokens_in": tokens_in,
        "tokens_in_uncached": usage.get("input_tokens"),
        "tokens_cache_read": usage.get("cache_read_input_tokens"),
        "tokens_cache_write": usage.get("cache_creation_input_tokens"),
        "tokens_out": usage.get("output_tokens"),
        "cost_usd": (final or {}).get("total_cost_usd"),
        "tool_calls": len(log),
        "tool_errors": sum(1 for x in log if x["error"]),
        # Un contrôle refusé par FullApp ; une commande que la permission a bloquée (« has been denied ») à part.
        "refused_checks": sum(1 for x in log if x["tool"].startswith("Bash --") and x["error"] and not x["denied"]),
        "denied_checks": sum(1 for x in log if x["tool"].startswith("Bash --") and x["denied"]),
        "refused_mcp": sum(1 for x in log if x["tool"].startswith("mcp__") and x["error"]),
        "permission_denials": (final or {}).get("permission_denials", []),
        "final_text": (final or {}).get("result"),
        "log": log,
    }


def run(n, project, request, bin_, out, timeout):
    d = out / str(n)
    d.mkdir(parents=True)
    ws = d / "ws"
    base = ROOT / "golden/projects" / f"{project}.json"
    prep_out = subprocess.run([bin_, "--prepare-agent", str(ws), "--project", str(base), "--request", request], capture_output=True, text=True)
    if prep_out.returncode != 0:
        (d / "error.txt").write_text(prep_out.stderr)
        return n, {"error": "prepare: " + prep_out.stderr.strip()}
    (d / "prepare.json").write_text(prep_out.stdout)
    prep = json.loads(prep_out.stdout)
    # Les médias des projets de golden/projects/ sont écrits `medica.media/x.jpg`, à côté du projet. Les contrôles de
    # l'agent tournent dans son dossier : sans ce lien, un binaire d'avant `.project-file` (ai_builder) les y
    # cherchait et disait chaque image du projet introuvable (refus « Image unavailable » sous Linux, pas l'agent).
    media = base.with_suffix(".media")
    if media.is_dir() and not (ws / media.name).exists():
        (ws / media.name).symlink_to(media)
    args = claude_args(prep, ws)
    (d / "claude_args.json").write_text(json.dumps(args, indent=1, ensure_ascii=False))
    env = dict(os.environ, NO_COLOR="1")
    if prep.get("flutter"):
        # comme le tour : le SDK de Local Run en tête du PATH
        env["PATH"] = prep["flutter"].rsplit(" (", 1)[0] + "/bin:" + env["PATH"]
    start, timed_out = time.time(), False
    with open(d / "stream.jsonl", "w") as so, open(d / "stderr.txt", "w") as se:
        p = subprocess.Popen(["claude", *args], cwd=ws, stdout=so, stderr=se, stdin=subprocess.DEVNULL, env=env, start_new_session=True)
        try:
            p.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            os.killpg(p.pid, signal.SIGTERM)
            try:
                p.wait(timeout=20)
            except subprocess.TimeoutExpired:
                os.killpg(p.pid, signal.SIGKILL)
                p.wait()
    wall = time.time() - start
    col = subprocess.run([bin_, "--collect-agent", str(ws), "--base", str(base), "--out", str(d / "result.json")], capture_output=True, text=True)
    (d / "collect.json").write_text(col.stdout or json.dumps({"loaded": False, "error": col.stderr}))
    m = metrics(d / "stream.jsonl", timed_out, wall, ws)
    m["exit_code"] = p.returncode
    (d / "metrics.json").write_text(json.dumps(m, indent=1, ensure_ascii=False))
    return n, m


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True, help="fullapp construit depuis le commit mesuré")
    ap.add_argument("--out", required=True, help="dossier des passages (hors du dépôt et du dossier des projets)")
    ap.add_argument("--only", default="", help="numéros, ex. 1,2")
    ap.add_argument("--jobs", type=int, default=1)
    ap.add_argument("--timeout", type=int, default=600)
    a = ap.parse_args()
    out = Path(a.out).resolve()
    if str(out).startswith(str(ROOT)) or any(n in str(out) for n in ("FullApp", "FlowCraft Studio")):  # dossier des données, et son lien sous l'ancien nom
        sys.exit("--out doit être hors du dépôt et du dossier des projets")
    only = {int(x) for x in a.only.split(",") if x}
    todo = [r for r in requests() if not only or r[0] in only]
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        for n, m in ex.map(lambda r: run(*r, a.bin, out, a.timeout), todo):
            if "error" in m:
                print(f"{n}: {m['error']}")
            else:
                print(f"{n}: {'TIMEOUT ' if m['timed_out'] else ''}{m['duration_s']}s, in {m['tokens_in']} out {m['tokens_out']}, ${m['cost_usd']}, {m['tool_calls']} calls, {m['tool_errors']} errors, model {m['model']}", flush=True)


if __name__ == "__main__":
    main()
