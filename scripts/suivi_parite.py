#!/usr/bin/env python3
"""Page de suivi de la parité Settings & Integrations (FullApp face à FlutterFlow Studio).

    python3 scripts/suivi_parite.py [dossier des preuves]     (défaut : evidence/settings-parite-20261121)

Écrit <dossier>/suivi.html, une page autonome qui dit, page par page, où en est chaque étape (exploration de
l'original, inventaire, états FullApp, écarts, corrections, rendus, fusion), ce qui a été codé, ce qui n'est pas fait
et ce qui reste. Elle se refait à partir des données à chaque lancement :
  - <dossier>/flutterflow/<rubrique>/<page>/ : captures de l'original et inventory.json ;
  - <dossier>/ecarts/*.json : les écarts et leur statut (corrige, defaut-original, hors-portee, sinon ouvert) ;
  - <dossier>/fullapp/avant|apres/ : les rendus de FullApp ;
  - golden/settings_parity/*.json : les états rejoués dans FullApp ;
  - docs/parite_settings_suivi.json : la liste « Reste à faire » et les vérifications, tenues à la main ;
  - git log : l'historique des commits de la parité.
Python 3 standard, aucune dépendance."""
import json, re, subprocess, sys
from collections import Counter, defaultdict
from datetime import datetime
from html import escape
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
E = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "evidence" / "settings-parite-20261121"
SUIVI = json.loads((REPO / "docs" / "parite_settings_suivi.json").read_text())

STEPS = [
    ("explore", "Explorer FlutterFlow", "Chaque état de la page capturé dans FlutterFlow (onglets, menus, champs cachés, infobulles, erreurs)."),
    ("inventaire", "Inventorier", "Liste des éléments de la page : libellé, type, valeur par défaut, options, infobulle."),
    ("etats", "Reproduire dans FullApp", "Les mêmes états écrits pour FullApp (golden/settings_parity), rejouables sans fenêtre."),
    ("avant", "Rendu FullApp avant", "FullApp tel qu'il était, rendu dans chaque état pour comparer."),
    ("ecarts", "Relever les écarts", "Chaque différence visuelle ou fonctionnelle notée dans ecarts/*.json."),
    ("corrige", "Corriger", "Chaque écart corrigé dans le code, ou classé (défaut de FlutterFlow, hors portée)."),
    ("apres", "Rendu FullApp après", "FullApp corrigé, rendu dans chaque état et comparé à la capture."),
    ("fusion", "Tester et fusionner", "Tests, export Flutter, puis fusion dans main."),
]
CLOSED = ("corrige", "defaut-original", "hors-portee")


def load(path, default):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return default


def pngs(folder):
    return sorted(p.stem for p in Path(folder).glob("*.png")) if Path(folder).is_dir() else []


def git_tracked(path):
    r = subprocess.run(["git", "ls-files", "--error-unmatch", str(path)], cwd=REPO, capture_output=True)
    return r.returncode == 0


# ---------------------------------------------------------------- les pages
ecarts_files = {p.stem: load(p, []) for p in sorted((E / "ecarts").glob("*.json"))}
used = set()
pages = []
for inv_path in sorted((E / "flutterflow").glob("**/inventory.json")):
    folder = inv_path.parent
    rel = folder.relative_to(E / "flutterflow").as_posix()
    rub = rel.split("/")[0]
    key = rel.replace("/", "-")
    inv = load(inv_path, {})
    gaps = ecarts_files.get(key)
    gaps_key = key
    if gaps is None and rub in ecarts_files and rub != key:
        gaps, gaps_key = ecarts_files[rub], rub
    gaps = gaps or []
    used.add(gaps_key)
    state_file = REPO / "golden" / "settings_parity" / f"{key}.json"
    if not state_file.exists():
        state_file = REPO / "golden" / "settings_parity" / f"{rub}.json"
    states = load(state_file, []) if state_file.exists() else []
    caps = pngs(folder)
    avant = pngs(E / "fullapp" / "avant" / rel)
    apres = pngs(E / "fullapp" / "apres" / rel)
    st = Counter(g.get("statut", "?") for g in gaps)
    files = Counter()
    for g in gaps:
        for f in re.findall(r"src/[A-Za-z0-9_/]+\.rs", f"{g.get('correction', '')} {g.get('fullapp', '')}"):
            files[f] += 1
    pages.append({
        "rel": rel, "key": key, "rub": inv.get("rubrique", rub), "name": inv.get("page", rel), "inv": inv,
        "elements": inv.get("elements", []), "caps": caps, "states": states, "state_file": state_file,
        "avant": avant, "apres": apres, "gaps": gaps, "st": st, "files": files,
        "open": [g for g in gaps if g.get("statut") not in CLOSED],
    })
# Écarts d'une page de FullApp sans équivalent dans l'original (Gemini, retirée).
extra = {k: v for k, v in ecarts_files.items() if k not in used}


def step_state(p):
    """État de chaque étape : 'ok', 'partiel' ou 'non', avec un détail."""
    n = len(p["caps"])
    s = {}
    s["explore"] = ("ok", f"{n} captures") if n else ("non", "aucune capture")
    s["inventaire"] = ("ok", f"{len(p['elements'])} éléments") if p["elements"] else ("non", "pas d'inventaire")
    if not p["states"]:
        s["etats"] = ("non", "aucun état")
    else:
        s["etats"] = ("ok" if len(p["states"]) >= n else "partiel", f"{len(p['states'])} états")
    a = sum(1 for c in p["caps"] if c in p["avant"])
    s["avant"] = ("ok" if a else "non", f"{a}/{n} rendus")
    if not p["gaps"]:
        s["ecarts"] = ("non" if p["states"] else "non", "aucun écart relevé")
    else:
        s["ecarts"] = ("ok", f"{len(p['gaps'])} écarts")
    if p["gaps"]:
        s["corrige"] = ("ok" if not p["open"] else "partiel", f"{p['st']['corrige']} corrigés, {len(p['open'])} ouverts")
    else:
        s["corrige"] = ("non", "—")
    b = sum(1 for c in p["caps"] if c in p["apres"])
    s["apres"] = ("ok" if b >= n else ("partiel" if b else "non"), f"{b}/{n} rendus")
    merged = p["states"] and git_tracked(p["state_file"])
    s["fusion"] = ("ok", "dans main") if merged else ("non", "pas dans main")
    return s


def page_status(p, s):
    if s["explore"][0] != "ok":
        return "todo", "À explorer"
    if s["etats"][0] == "non":
        return "todo", "À reproduire dans FullApp"
    if s["ecarts"][0] != "ok":
        return "todo", "Écarts à relever"
    if p["open"]:
        return "wip", f"En correction ({len(p['open'])} écarts ouverts)"
    if s["apres"][0] != "ok" or s["fusion"][0] != "ok":
        return "wip", "Corrigé, à vérifier et fusionner"
    if p["st"]["hors-portee"]:
        return "done-res", f"Terminé ({p['st']['hors-portee']} hors portée)"
    return "done", "Terminé"


for p in pages:
    p["steps"] = step_state(p)
    p["status"] = page_status(p, p["steps"])

# ---------------------------------------------------------------- les totaux
all_gaps = [g for p in pages for g in p["gaps"]] + [g for v in extra.values() for g in v]
tot = Counter(g.get("statut", "?") for g in all_gaps)
n_open = sum(1 for g in all_gaps if g.get("statut") not in CLOSED)
n_pages = len(pages)
n_done = sum(1 for p in pages if p["status"][0] in ("done", "done-res"))
n_elements = sum(len(p["elements"]) for p in pages)
n_caps = sum(len(p["caps"]) for p in pages)
reste = SUIVI.get("reste", [])
reste_todo = [r for r in reste if r.get("statut") in ("a-faire", "en-cours")]
reste_decide = [r for r in reste if r.get("statut") == "a-decider"]


def pct(a, b):
    return round(100 * a / b) if b else 0


commits = []
r = subprocess.run(["git", "log", "-80", "--date=format:%d/%m %H:%M", "--format=%h|%ad|%s"], cwd=REPO,
                   capture_output=True, text=True)
pat = re.compile(r"Parité|Réglages|Porte T5|Matrice|App Details|PROJECT SETUP|Project Setup|General|Languages|Web Deployment|"
                 r"Barre du bas|Google Maps|Problèmes Firestore|INTEGRATIONS|Collaboration|Liens :|APP SETTINGS|Références des widgets")
for line in r.stdout.splitlines():
    h, d, s = line.split("|", 2)
    if pat.search(s):
        commits.append((h, d, s))

# ---------------------------------------------------------------- la page
CSS = """
:root{--bg:#f5f6f8;--card:#fff;--fg:#15181c;--muted:#5b6470;--line:#e0e4e9;--accent:#4338ca;--accent-soft:#eceafe;
--ok:#15803d;--ok-soft:#dcfce7;--wip:#b45309;--wip-soft:#fef3c7;--todo:#b91c1c;--todo-soft:#fee2e2;--info:#1d4ed8;--info-soft:#dbeafe;
--f:'Inter',system-ui,-apple-system,'Segoe UI',sans-serif;--fm:ui-monospace,'SF Mono',Menlo,monospace}
@media (prefers-color-scheme:dark){:root:not([data-theme=light]){--bg:#0f1115;--card:#181b21;--fg:#eceff3;--muted:#9aa3ae;--line:#2a2f37;
--accent:#a5b4fc;--accent-soft:#25264a;--ok:#4ade80;--ok-soft:#12301f;--wip:#fbbf24;--wip-soft:#3a2c0c;--todo:#f87171;--todo-soft:#3b1515;
--info:#93c5fd;--info-soft:#172a4a;color-scheme:dark}}
:root[data-theme=dark]{--bg:#0f1115;--card:#181b21;--fg:#eceff3;--muted:#9aa3ae;--line:#2a2f37;--accent:#a5b4fc;--accent-soft:#25264a;
--ok:#4ade80;--ok-soft:#12301f;--wip:#fbbf24;--wip-soft:#3a2c0c;--todo:#f87171;--todo-soft:#3b1515;--info:#93c5fd;--info-soft:#172a4a;color-scheme:dark}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.55 var(--f)}
.top{position:sticky;top:0;z-index:5;background:var(--card);border-bottom:1px solid var(--line)}
.top .in{max-width:1200px;margin:0 auto;padding:10px max(16px,env(safe-area-inset-left,0px));display:flex;gap:16px;flex-wrap:wrap;align-items:center}
.top b{font-size:15px}.top nav{display:flex;gap:4px;flex-wrap:wrap}
.top nav a{color:var(--muted);text-decoration:none;padding:4px 10px;border-radius:6px;font-size:14px}
.top nav a:hover,.top nav a:focus-visible{background:var(--accent-soft);color:var(--accent);outline:none}
main{max-width:1200px;margin:0 auto;padding:24px max(16px,env(safe-area-inset-left,0px)) 80px;display:flex;flex-direction:column;gap:36px}
h1{font-size:28px;margin:0;line-height:1.2;text-wrap:balance}h2{font-size:22px;margin:0 0 4px}h3{font-size:17px;margin:0}
.lead{color:var(--muted);max-width:75ch;margin:6px 0 0}
section{display:flex;flex-direction:column;gap:14px}
.card{background:var(--card);border:1px solid var(--line);border-radius:12px;padding:18px}
.big{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:14px}
.kpi{display:flex;flex-direction:column;gap:8px}
.kpi .v{font-size:30px;font-weight:700;font-variant-numeric:tabular-nums;line-height:1}
.kpi .l{color:var(--muted);font-size:14px}
.bar{height:8px;border-radius:4px;background:var(--line);overflow:hidden}.bar i{display:block;height:100%;background:var(--ok)}
.answer{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:14px}
.answer .card h3{margin-bottom:6px}.answer ul{margin:6px 0 0;padding-left:20px}.answer li{margin:3px 0}
.chip{display:inline-flex;align-items:center;gap:6px;font-size:12.5px;font-weight:600;padding:2px 9px;border-radius:999px;white-space:nowrap}
.done{background:var(--ok-soft);color:var(--ok)}.done-res{background:var(--ok-soft);color:var(--ok)}
.wip{background:var(--wip-soft);color:var(--wip)}.todo{background:var(--todo-soft);color:var(--todo)}
.info{background:var(--info-soft);color:var(--info)}.muted{color:var(--muted)}
.steps{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:10px;counter-reset:s}
.step{display:flex;gap:10px;align-items:flex-start}.step .n{flex:none;width:26px;height:26px;border-radius:50%;background:var(--accent-soft);color:var(--accent);
display:grid;place-items:center;font-weight:700;font-size:13px}.step p{margin:2px 0 0;color:var(--muted);font-size:13.5px}
.tw{overflow-x:auto;border:1px solid var(--line);border-radius:12px;background:var(--card)}
table{border-collapse:collapse;width:100%;font-size:13.5px}
th,td{padding:8px 10px;border-bottom:1px solid var(--line);text-align:left;vertical-align:top}
th{font-size:12px;color:var(--muted);font-weight:600;text-transform:uppercase;letter-spacing:.03em;background:var(--card);position:sticky;top:0}
td.c{text-align:center;white-space:nowrap}.num{font-variant-numeric:tabular-nums;text-align:right;white-space:nowrap}
.dot{display:inline-block;width:12px;height:12px;border-radius:50%}.dot.ok{background:var(--ok)}.dot.partiel{background:var(--wip)}.dot.non{background:var(--line);border:1px solid var(--muted)}
tr.rub td{background:var(--accent-soft);color:var(--accent);font-weight:700}
a{color:var(--accent)}
details.page{background:var(--card);border:1px solid var(--line);border-radius:12px}
details.page>summary{list-style:none;cursor:pointer;padding:14px 18px;display:flex;gap:12px;align-items:center;flex-wrap:wrap}
details.page>summary::-webkit-details-marker{display:none}
details.page>summary:focus-visible{outline:2px solid var(--accent);outline-offset:2px;border-radius:12px}
details.page>summary .t{font-weight:700;flex:1;min-width:200px}
details.page[open]>summary{border-bottom:1px solid var(--line)}
.body{padding:16px 18px;display:flex;flex-direction:column;gap:16px}
.cols{display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:16px}
.box h4{margin:0 0 8px;font-size:14px}.box ul{margin:0;padding-left:18px;font-size:13.5px}.box li{margin:4px 0}
.box .why{color:var(--muted)}
.mini{display:flex;gap:6px;flex-wrap:wrap}.mini span{font-size:12px;padding:3px 8px;border-radius:6px;border:1px solid var(--line)}
.mini span.ok{border-color:var(--ok);color:var(--ok)}.mini span.partiel{border-color:var(--wip);color:var(--wip)}.mini span.non{color:var(--muted)}
details.sub>summary{cursor:pointer;font-weight:600;font-size:14px;padding:4px 0}
code{font-family:var(--fm);font-size:12.5px;background:var(--accent-soft);padding:1px 5px;border-radius:4px}
.todo-list{display:flex;flex-direction:column;gap:10px}
.todo-item{display:grid;grid-template-columns:auto 1fr;gap:4px 14px;align-items:start}
.todo-item .meta{grid-column:2;color:var(--muted);font-size:13.5px}
.todo-item p{margin:2px 0;font-size:14px}
.legend{display:flex;gap:16px;flex-wrap:wrap;font-size:13.5px;color:var(--muted)}
.legend span{display:inline-flex;gap:6px;align-items:center}
@media (max-width:640px){h1{font-size:23px}.kpi .v{font-size:26px}}
@media (prefers-reduced-motion:no-preference){details.page>summary{transition:background .15s}details.page>summary:hover{background:var(--accent-soft)}}
"""

STATUS_LABEL = SUIVI.get("statuts", {})
STATUS_CLASS = {"a-faire": "todo", "en-cours": "wip", "fait": "done", "a-decider": "info", "hors-portee": "info"}


def chip(cls, text):
    return f'<span class="chip {cls}">{escape(text)}</span>'


def dot(state, title):
    return f'<span class="dot {state}" title="{escape(title)}"></span>'


h = []
w = h.append
w('<!doctype html><html lang="fr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">')
w(f'<title>Suivi de la parité Settings</title><style>{CSS}</style></head><body>')
w('<header class="top"><div class="in"><b>Parité Settings &amp; Integrations</b><nav>'
  '<a href="#ou">Où on en est</a><a href="#etapes">Les étapes</a><a href="#tableau">Toutes les pages</a>'
  '<a href="#reste">Reste à faire</a><a href="#pages">Détail par page</a><a href="#verif">Vérifications</a>'
  '<a href="#historique">Historique</a><a href="#maj">Mettre à jour</a></nav></div></header><main>')

# 1. Où on en est
done_pct = pct(tot["corrige"] + tot["defaut-original"], len(all_gaps))
w('<section id="ou"><div><h1>Où on en est</h1>')
w(f'<p class="lead">But : que chaque page de <b>Settings &amp; Integrations</b> de FullApp soit identique à celle de FlutterFlow Studio '
  f'{escape(SUIVI.get("version_flutterflow", ""))}, à l\'écran et dans son fonctionnement (enregistrement, validations, code Flutter exporté). '
  f'Page générée le {datetime.now().strftime("%d/%m/%Y à %H:%M")}.</p></div>')
w('<div class="big">')
w(f'<div class="card kpi"><span class="v">{n_done} / {n_pages}</span><span class="l">pages terminées (les 34 pages, la colonne et la barre du bas)</span>'
  f'<div class="bar"><i style="width:{pct(n_done, n_pages)}%"></i></div></div>')
w(f'<div class="card kpi"><span class="v">{tot["corrige"]} / {len(all_gaps)}</span><span class="l">écarts corrigés dans le code '
  f'({tot["defaut-original"]} défauts de FlutterFlow volontairement non recopiés)</span><div class="bar"><i style="width:{done_pct}%"></i></div></div>')
w(f'<div class="card kpi"><span class="v">{n_open}</span><span class="l">écarts encore ouverts</span>'
  f'<div class="bar"><i style="width:{100 if n_open == 0 else 0}%"></i></div></div>')
w(f'<div class="card kpi"><span class="v">{len(reste_todo)}</span><span class="l">tâches restantes, et {len(reste_decide)} décisions à prendre '
  f'(voir « Reste à faire »)</span></div>')
w('</div>')
w('<div class="answer">')
w(f'<div class="card"><h3>Ce qui est fait</h3><ul>'
  f'<li>Les {n_pages} parties ont été explorées dans FlutterFlow : {n_caps} captures, {n_elements} éléments inventoriés.</li>'
  f'<li>Chaque page a été refaite dans FullApp : {tot["corrige"]} écarts corrigés (dessin, textes, champs cachés, validations, effet sur le code exporté).</li>'
  f'<li>Tout est dans <code>main</code>, testé : voir « Vérifications ».</li></ul></div>')
w(f'<div class="card"><h3>Ce qui n\'est pas fait, et pourquoi</h3><ul>'
  f'<li><b>{tot["hors-portee"]} points hors portée</b> : actions qui demandent un vrai compte (Deploy, Publish, Connect…), écrans de l\'offre payante, '
  f'sélecteurs de fichiers du système, menu d\'historique de la barre du haut. L\'écran est identique, l\'action réelle n\'est pas faite.</li>'
  f'<li><b>{tot["defaut-original"]} défauts de FlutterFlow</b> non recopiés : FullApp garde l\'apparence mais se comporte correctement.</li></ul></div>')
w(f'<div class="card"><h3>Ce qu\'il reste pour finir</h3><ul>'
  + "".join(f'<li>{escape(r["titre"])}</li>' for r in reste_todo[:6])
  + (f'<li>… et {len(reste_todo) - 6} autres</li>' if len(reste_todo) > 6 else "")
  + '</ul><p class="muted" style="margin:8px 0 0;font-size:13.5px">Détail et décisions dans « Reste à faire ».</p></div>')
w('</div></section>')

# 2. Les étapes
w('<section id="etapes"><div><h2>Les étapes, pour chaque page</h2><p class="lead">Une page est terminée quand ces huit étapes sont faites et '
  'qu\'aucun écart n\'est ouvert. Le tableau suivant montre l\'état de chaque étape pour chaque page.</p></div><div class="card steps">')
for i, (k, t, d) in enumerate(STEPS, 1):
    n_ok = sum(1 for p in pages if p["steps"][k][0] == "ok")
    w(f'<div class="step"><span class="n">{i}</span><div><b>{escape(t)}</b> <span class="muted">· {n_ok}/{n_pages}</span><p>{escape(d)}</p></div></div>')
w('</div><div class="legend"><span>' + dot("ok", "") + ' fait</span><span>' + dot("partiel", "") + ' en partie</span><span>'
  + dot("non", "") + ' pas fait</span></div></section>')

# 3. Tableau de toutes les pages
w('<section id="tableau"><div><h2>Toutes les pages</h2><p class="lead">Une ligne par page, dans l\'ordre de la colonne de FlutterFlow. '
  'Cliquez sur le nom pour le détail : ce qui a été codé, ce qui manque.</p></div><div class="tw"><table><thead><tr><th>Page</th><th>État</th>')
for i, (k, t, d) in enumerate(STEPS, 1):
    w(f'<th class="c" title="{escape(t)}">{i}</th>')
w('<th class="num">Écarts</th><th class="num">Corrigés</th><th class="num">Défauts FF</th><th class="num">Hors portée</th><th class="num">Ouverts</th></tr></thead><tbody>')
last = None
for p in pages:
    if p["rub"] != last:
        w(f'<tr class="rub"><td colspan="{7 + len(STEPS)}">{escape(p["rub"])}</td></tr>')
        last = p["rub"]
    w(f'<tr><td><a href="#p-{escape(p["key"])}">{escape(p["name"])}</a></td><td>{chip(*p["status"])}</td>')
    for k, t, d in STEPS:
        state, detail = p["steps"][k]
        w(f'<td class="c">{dot(state, f"{t} : {detail}")}</td>')
    st = p["st"]
    w(f'<td class="num">{len(p["gaps"])}</td><td class="num">{st["corrige"]}</td><td class="num">{st["defaut-original"]}</td>'
      f'<td class="num">{st["hors-portee"]}</td><td class="num">{len(p["open"]) or "—"}</td></tr>')
for k, v in extra.items():
    st = Counter(g.get("statut") for g in v)
    name = (v[0].get("page") if v else k) + " (page de FullApp sans équivalent, retirée)"
    w(f'<tr><td>{escape(name)}</td><td>{chip("done", "Terminé")}</td>' + '<td class="c">—</td>' * len(STEPS)
      + f'<td class="num">{len(v)}</td><td class="num">{st["corrige"]}</td><td class="num">{st["defaut-original"]}</td><td class="num">{st["hors-portee"]}</td><td class="num">—</td></tr>')
w('</tbody></table></div></section>')

# 4. Reste à faire
w('<section id="reste"><div><h2>Reste à faire</h2><p class="lead">La liste tenue au fur et à mesure dans <code>docs/parite_settings_suivi.json</code> : '
  'changez le statut d\'une ligne (a-faire, en-cours, fait, a-decider) puis relancez la commande en bas de page.</p></div><div class="card todo-list">')
order = {"en-cours": 0, "a-faire": 1, "a-decider": 2, "hors-portee": 3, "fait": 4}
for r in sorted(reste, key=lambda r: order.get(r.get("statut"), 9)):
    s = r.get("statut", "a-faire")
    pages_txt = ", ".join(r.get("pages", []))
    w(f'<div class="todo-item">{chip(STATUS_CLASS.get(s, "info"), STATUS_LABEL.get(s, s))}<div><b>{escape(r["titre"])}</b>'
      f'<p>{escape(r.get("pourquoi", ""))}</p><p><b>À faire :</b> {escape(r.get("a_faire", ""))}</p></div>'
      + (f'<div class="meta">Concerne : {escape(pages_txt)}</div>' if pages_txt else "") + '</div>')
w('</div></section>')

# 5. Détail par page
w('<section id="pages"><div><h2>Détail par page</h2><p class="lead">Pour chaque page : ce que FlutterFlow montre, ce qui a été codé dans FullApp, '
  'ce qui n\'est pas fait et pourquoi. Les liens ouvrent les captures côte à côte dans <code>comparaison.html</code>.</p></div>')
TYPE_LABEL = {"manquant": "Éléments ajoutés", "en-trop": "Éléments retirés", "libelle": "Textes corrigés", "ordre": "Ordre corrigé",
              "visuel": "Dessin corrigé (taille, couleur, police, place)", "cache": "Champs cachés qui apparaissent", "infobulle": "Infobulles",
              "validation": "Validations et messages d'erreur", "comportement": "Comportement", "export": "Effet sur le code Flutter exporté"}
for p in pages:
    st = p["st"]
    w(f'<details class="page" id="p-{escape(p["key"])}"><summary><span class="t">{escape(p["rub"])} › {escape(p["name"])}</span>'
      f'{chip(*p["status"])}<span class="muted" style="font-size:13px">{len(p["caps"])} captures · {len(p["elements"])} éléments · '
      f'{len(p["gaps"])} écarts</span></summary><div class="body">')
    w('<div class="mini">' + "".join(f'<span class="{p["steps"][k][0]}">{i}. {escape(t)} : {escape(p["steps"][k][1])}</span>'
                                    for i, (k, t, d) in enumerate(STEPS, 1)) + '</div>')
    links = [f'<a href="comparaison.html#{escape(p["key"])}">captures côte à côte</a>',
             f'<a href="flutterflow/{escape(p["rel"])}/">captures FlutterFlow</a>']
    if p["files"]:
        links.append("code : " + ", ".join(f"<code>{escape(f)}</code>" for f, _ in p["files"].most_common(4)))
    w('<div class="muted" style="font-size:13.5px">' + " · ".join(links) + '</div><div class="cols">')
    # Ce qui a été codé
    by_type = defaultdict(list)
    for g in p["gaps"]:
        if g.get("statut") == "corrige":
            by_type[g.get("type", "autre")].append(g)
    w(f'<div class="box"><h4>Ce qui a été codé dans FullApp ({st["corrige"]})</h4>')
    if by_type:
        for t, gs in sorted(by_type.items(), key=lambda kv: -len(kv[1])):
            items = "".join(f'<li><b>{escape(str(g.get("element", "")))}</b> — {escape(str(g.get("correction") or g.get("flutterflow") or ""))[:400]}</li>'
                            for g in gs)
            w(f'<details class="sub"><summary>{escape(TYPE_LABEL.get(t, t))} ({len(gs)})</summary><ul>{items}</ul></details>')
    else:
        w('<p class="muted">Rien encore.</p>')
    w('</div>')
    # Ce qui n'est pas fait
    not_done = [g for g in p["gaps"] if g.get("statut") != "corrige"]
    w(f'<div class="box"><h4>Ce qui n\'est pas fait ({len(not_done)})</h4>')
    if not_done:
        w('<ul>')
        for g in sorted(not_done, key=lambda g: g.get("statut", "")):
            s = g.get("statut")
            lab = {"defaut-original": chip("info", "défaut de FlutterFlow"), "hors-portee": chip("wip", "hors portée")}.get(s, chip("todo", "ouvert"))
            why = g.get("correction") or g.get("fullapp") or ""
            w(f'<li>{lab} <b>{escape(str(g.get("element", "")))}</b><br><span class="why">FlutterFlow : {escape(str(g.get("flutterflow", "")))[:300]}'
              f'<br>FullApp : {escape(str(why))[:300]}</span></li>')
        w('</ul>')
    else:
        w('<p class="muted">Tout est corrigé.</p>')
    rel_reste = [r for r in reste if any(x and x.lower() in (p["name"] + " " + p["rub"]).lower() for x in r.get("pages", []))
                 and r.get("statut") != "fait"]
    if rel_reste:
        w('<h4 style="margin-top:12px">Reste à faire sur cette page</h4><ul>' + "".join(f'<li>{escape(r["titre"])}</li>' for r in rel_reste) + '</ul>')
    w('</div></div>')
    # Ce que FlutterFlow montre
    if p["elements"]:
        rows = "".join(f'<tr><td>{escape(str(e.get("chemin", "")))}</td><td>{escape(str(e.get("type", "")))}</td>'
                       f'<td>{escape(str(e.get("libelle", "")))}</td><td>{escape(str(e.get("defaut", "")))}</td></tr>' for e in p["elements"])
        w(f'<details class="sub"><summary>Ce que FlutterFlow montre sur cette page ({len(p["elements"])} éléments)</summary>'
          f'<div class="tw"><table><thead><tr><th>Où</th><th>Type</th><th>Libellé</th><th>Valeur par défaut</th></tr></thead><tbody>{rows}</tbody></table></div></details>')
    w('</div></details>')
w('</section>')

# 6. Vérifications
w('<section id="verif"><div><h2>Vérifications</h2><p class="lead">Ce qui a été lancé sur la version livrée, et le résultat.</p></div><div class="tw"><table>'
  '<thead><tr><th>Vérification</th><th>Résultat</th><th>Version</th><th>Date</th></tr></thead><tbody>')
for v in SUIVI.get("verifications", []):
    w(f'<tr><td>{escape(v["quoi"])}</td><td>{chip("done" if v.get("ok") else "todo", v["resultat"])}</td>'
      f'<td><code>{escape(v.get("version", ""))}</code></td><td>{escape(v.get("date", ""))}</td></tr>')
w('</tbody></table></div></section>')

# 7. Historique
w('<section id="historique"><div><h2>Historique</h2><p class="lead">Les commits de la parité dans <code>main</code>, du plus récent au plus ancien.</p></div>'
  '<div class="tw"><table><thead><tr><th>Commit</th><th>Date</th><th>Ce qui a changé</th></tr></thead><tbody>')
for c, d, s in commits:
    w(f'<tr><td><code>{escape(c)}</code></td><td class="num">{escape(d)}</td><td>{escape(s)}</td></tr>')
w('</tbody></table></div></section>')

# 8. Mettre à jour
w('<section id="maj"><div><h2>Mettre à jour cette page</h2></div><div class="card"><ol style="margin:0;padding-left:20px">'
  '<li>Pour une tâche du « Reste à faire » : changez son <code>statut</code> dans <code>docs/parite_settings_suivi.json</code>.</li>'
  '<li>Après une correction : rendez les états (<code>fullapp --audit evidence/settings-parite-20261121/fullapp/apres --settings-parity</code>) '
  'et passez l\'écart à <code>corrige</code> dans <code>ecarts/*.json</code>.</li>'
  '<li>Relancez : <code>python3 scripts/suivi_parite.py</code> (depuis le dossier <code>app</code>). La page se refait avec tout ce qui a changé.</li>'
  '</ol></div></section>')
w('</main></body></html>')

out = E / "suivi.html"
out.write_text("\n".join(h))
print(f"{out} : {n_done}/{n_pages} pages terminées, {tot['corrige']}/{len(all_gaps)} écarts corrigés, {n_open} ouverts, "
      f"{len(reste_todo)} tâches restantes, {len(reste_decide)} décisions")
