#!/usr/bin/env python3
"""Page de suivi de la parité FullApp ↔ FlutterFlow Studio, pour toute l'application.

    python3 scripts/suivi_parite.py        →  evidence/suivi-parite.html

Sources (relues à chaque lancement) : docs/parite_suivi.json (sections, reste à faire, vérifications, tenu à la
main) ; INVENTORY.md (modules de l'original présents dans FullApp) ; evidence/original-screens20261114/panels/
(comparaison partielle du 14/11) ; evidence/settings-parite-20261121/ (exploration complète de Settings :
captures, inventaires, écarts, rendus) ; golden/settings_parity/ (états rejoués). Python 3 standard."""
import json, re, subprocess
from collections import Counter, defaultdict
from datetime import datetime
from html import escape
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
EV = REPO / "evidence"
SET = EV / "settings-parite-20261121"
DATA = json.loads((REPO / "docs" / "parite_suivi.json").read_text())
CLOSED = ("corrige", "defaut-original", "hors-portee")


def load(path, default):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return default


def pngs(folder):
    return sorted(p.stem for p in Path(folder).glob("*.png")) if Path(folder).is_dir() else []


# ------------------------------------------------------------- INVENTORY.md : modules de l'original
modules = {}
for line in (REPO / "INVENTORY.md").read_text().splitlines():
    cells = [c.strip() for c in line.strip().strip("|").split("|")]
    if len(cells) >= 3 and cells[1].isdigit():
        modules[cells[0]] = {"fonctions": int(cells[1]), "statut": cells[2]}

# ------------------------------------------------------------- Settings : pages explorées état par état
ecarts = {p.stem: load(p, []) for p in sorted((SET / "ecarts").glob("*.json"))}
pages = []
for inv_path in sorted((SET / "flutterflow").glob("**/inventory.json")):
    folder = inv_path.parent
    rel = folder.relative_to(SET / "flutterflow").as_posix()
    rub = rel.split("/")[0]
    key = rel.replace("/", "-")
    inv = load(inv_path, {})
    gaps = ecarts.get(key)
    if gaps is None and rub != key:
        gaps = ecarts.get(rub)
    gaps = gaps or []
    caps = pngs(folder)
    apres = set(pngs(SET / "fullapp" / "apres" / rel))
    sf = REPO / "golden" / "settings_parity" / f"{key}.json"
    if not sf.exists():
        sf = REPO / "golden" / "settings_parity" / f"{rub}.json"
    states = load(sf, []) if sf.exists() else []
    st = Counter(g.get("statut") for g in gaps)
    openg = [g for g in gaps if g.get("statut") not in CLOSED]
    missing = [c for c in caps if c not in apres]
    steps = [bool(caps), bool(inv.get("elements")), len(states) >= len(caps), bool(gaps), not openg, not missing]
    pages.append({"rel": rel, "rub": rub, "key": key, "rubrique": inv.get("rubrique", rub), "nom": inv.get("page", rel),
                  "caps": caps, "elements": inv.get("elements", []), "gaps": gaps, "st": st, "open": openg,
                  "missing": missing, "steps": steps, "done": all(steps)})
settings_pages = [p for p in pages if not p["rub"].startswith("07")]
used_keys = {p["key"] for p in pages} | {p["rub"] for p in pages}
extra_gaps = [g for k, v in ecarts.items() if k not in used_keys for g in v]
all_gaps = [g for p in pages for g in p["gaps"]] + extra_gaps
tot = Counter(g.get("statut") for g in all_gaps)
n_open = sum(1 for g in all_gaps if g.get("statut") not in CLOSED)

# ------------------------------------------------------------- niveau de chaque section
P14 = EV / "original-screens20261114" / "panels"
rows = []
for s in DATA["sections"]:
    mods = [modules[m] for m in s.get("modules", []) if m in modules]
    fonctions = sum(m["fonctions"] for m in mods)
    cap14 = len(pngs(P14 / s["captures14"])) if s.get("captures14") else 0
    note, niveau, caps, ecart_txt = "", 1, 0, ""
    if s.get("en_ligne"):
        niveau, note = 0, "non reconstruit (compte et serveurs de FlutterFlow)"
    elif s.get("settings"):
        done = sum(1 for p in settings_pages if p["done"])
        caps = sum(len(p["caps"]) for p in settings_pages)
        g = [x for p in settings_pages for x in p["gaps"]] + extra_gaps
        c = Counter(x.get("statut") for x in g)
        niveau = 3 if done == len(settings_pages) else 2
        note = f"{done}/{len(settings_pages)} pages complètes"
        ecart_txt = f"{c['corrige']}/{len(g)}"
    elif s.get("settings_rubrique"):
        ps = [p for p in pages if p["rub"] == s["settings_rubrique"]]
        caps = sum(len(p["caps"]) for p in ps)
        g = [x for p in ps for x in p["gaps"]]
        ecart_txt = f"{Counter(x.get('statut') for x in g)['corrige']}/{len(g)}"
        niveau, note = 2, "environnement et problèmes à parité ; Logs pas comparé"
    elif cap14:
        niveau, caps, note = 2, cap14, f"{cap14} captures du 14/11"
    else:
        note = s.get("compte", "")
        if mods and any("non intégré" in m["statut"] for m in mods):
            note = (note + " · " if note else "") + "en partie absent"
    rows.append({**s, "niveau": niveau, "fonctions": fonctions, "caps": caps, "note": note, "ecarts": ecart_txt})

reste = DATA.get("reste", [])
n_sec = sum(1 for r in rows if r["niveau"] > 0)
n_sec3 = sum(1 for r in rows if r["niveau"] == 3)
prochaines = sorted([r for r in rows if 0 < r["niveau"] < 3 and not r.get("settings")], key=lambda r: (r.get("ordre", 99), -r["fonctions"]))

# ------------------------------------------------------------- la page
CSS = """
:root{--bg:#f6f7f9;--card:#fff;--fg:#14171b;--mu:#5d6672;--li:#e2e6eb;--ac:#4338ca;--acs:#eef0ff;
--n3:#15803d;--n3s:#dcfce7;--n2:#b45309;--n2s:#fef3c7;--n1:#1d4ed8;--n1s:#dbeafe;--n0:#6b7280;--n0s:#f1f2f4;--red:#b91c1c;--reds:#fee2e2;
--f:system-ui,-apple-system,'Segoe UI',Inter,sans-serif;--fm:ui-monospace,Menlo,monospace}
@media (prefers-color-scheme:dark){:root:not([data-theme=light]){--bg:#0f1115;--card:#181b21;--fg:#eceff3;--mu:#9aa3ae;--li:#2a2f37;
--ac:#a5b4fc;--acs:#23254a;--n3:#4ade80;--n3s:#12301f;--n2:#fbbf24;--n2s:#3a2c0c;--n1:#93c5fd;--n1s:#172a4a;--n0:#9ca3af;--n0s:#22262d;
--red:#f87171;--reds:#3b1515;color-scheme:dark}}
:root[data-theme=dark]{--bg:#0f1115;--card:#181b21;--fg:#eceff3;--mu:#9aa3ae;--li:#2a2f37;--ac:#a5b4fc;--acs:#23254a;--n3:#4ade80;--n3s:#12301f;
--n2:#fbbf24;--n2s:#3a2c0c;--n1:#93c5fd;--n1s:#172a4a;--n0:#9ca3af;--n0s:#22262d;--red:#f87171;--reds:#3b1515;color-scheme:dark}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 var(--f)}
main{max-width:1150px;margin:0 auto;padding:22px max(16px,env(safe-area-inset-left,0px)) 70px;display:flex;flex-direction:column;gap:30px}
h1{font-size:26px;margin:0}h2{font-size:19px;margin:0}.mu{color:var(--mu)}.sm{font-size:13px}
section{display:flex;flex-direction:column;gap:12px}
.tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:12px}
.tile{background:var(--card);border:1px solid var(--li);border-radius:12px;padding:14px 16px;display:flex;flex-direction:column;gap:6px}
.tile b{font-size:28px;line-height:1;font-variant-numeric:tabular-nums}.tile span{color:var(--mu);font-size:13.5px}
.bar{height:7px;border-radius:4px;background:var(--li);overflow:hidden}.bar i{display:block;height:100%;background:var(--n3)}
.next{background:var(--card);border:1px solid var(--li);border-radius:12px;padding:6px 0}
.next div{display:flex;gap:12px;align-items:center;padding:9px 16px;border-bottom:1px solid var(--li)}.next div:last-child{border:0}
.next .k{width:24px;height:24px;border-radius:50%;background:var(--acs);color:var(--ac);display:grid;place-items:center;font-weight:700;font-size:13px;flex:none}
.next .t{flex:1;min-width:0}
.tw{overflow-x:auto;background:var(--card);border:1px solid var(--li);border-radius:12px}
table{border-collapse:collapse;width:100%;font-size:14px}
th,td{padding:8px 12px;border-bottom:1px solid var(--li);text-align:left;vertical-align:middle}
th{font-size:12px;color:var(--mu);font-weight:600;text-transform:uppercase;letter-spacing:.03em}
tr.z td{background:var(--acs);color:var(--ac);font-weight:700;font-size:13px}
.r{text-align:right;font-variant-numeric:tabular-nums;white-space:nowrap}.c{text-align:center;white-space:nowrap}
.chip{display:inline-block;font-size:12.5px;font-weight:600;padding:2px 9px;border-radius:999px;white-space:nowrap}
.l3{background:var(--n3s);color:var(--n3)}.l2{background:var(--n2s);color:var(--n2)}.l1{background:var(--n1s);color:var(--n1)}.l0{background:var(--n0s);color:var(--n0)}
.todo{background:var(--reds);color:var(--red)}
.d{display:inline-block;width:11px;height:11px;border-radius:50%;background:var(--n3)}.d.no{background:transparent;border:1.5px solid var(--red)}
a{color:var(--ac)}
details{border-bottom:1px solid var(--li)}details:last-child{border:0}
details>summary{cursor:pointer;list-style:none;display:grid;grid-template-columns:minmax(180px,1.6fr) 150px repeat(6,22px) 70px 70px 70px;gap:8px;align-items:center;padding:8px 12px;font-size:14px}
details>summary::-webkit-details-marker{display:none}details>summary:hover{background:var(--acs)}
details>summary:focus-visible{outline:2px solid var(--ac);outline-offset:-2px}
.hd{display:grid;grid-template-columns:minmax(180px,1.6fr) 150px repeat(6,22px) 70px 70px 70px;gap:8px;padding:8px 12px;font-size:12px;color:var(--mu);font-weight:600;text-transform:uppercase;border-bottom:1px solid var(--li)}
.inner{padding:4px 16px 14px;display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:14px;font-size:13.5px}
.inner ul{margin:4px 0 0;padding-left:18px}.inner li{margin:3px 0}.inner h4{margin:6px 0 0;font-size:13.5px}
.list{background:var(--card);border:1px solid var(--li);border-radius:12px}
.list div{display:flex;gap:10px;align-items:center;padding:8px 14px;border-bottom:1px solid var(--li);font-size:14px}.list div:last-child{border:0}
code{font-family:var(--fm);font-size:12.5px;background:var(--acs);padding:1px 5px;border-radius:4px}
.sw{min-width:840px}
"""
LV = {3: ("l3", "Parité complète"), 2: ("l2", "Comparé en partie"), 1: ("l1", "Pas comparé"), 0: ("l0", "En ligne")}
RS = {"a-faire": ("todo", "À faire"), "en-cours": ("l2", "En cours"), "a-decider": ("l1", "À décider"), "fait": ("l3", "Fait")}


def chip(cls, t):
    return f'<span class="chip {cls}">{escape(t)}</span>'


h = []
w = h.append
w('<!doctype html><html lang="fr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
  f'<title>Suivi parité FullApp</title><style>{CSS}</style></head><body><main>')
w(f'<div><h1>Parité FullApp ↔ FlutterFlow</h1><div class="mu sm">Référence : {escape(DATA["reference"])} · '
  f'page refaite le {datetime.now().strftime("%d/%m/%Y %H:%M")}</div></div>')

# En bref
sp = [p for p in settings_pages]
w('<section><div class="tiles">')
w(f'<div class="tile"><b>{n_sec3} / {n_sec}</b><span>sections à parité complète</span><div class="bar"><i style="width:{round(100*n_sec3/max(n_sec,1))}%"></i></div></div>')
w(f'<div class="tile"><b>{sum(1 for p in sp if p["done"])} / {len(sp)}</b><span>pages de Settings terminées</span>'
  f'<div class="bar"><i style="width:{round(100*sum(1 for p in sp if p["done"])/max(len(sp),1))}%"></i></div></div>')
w(f'<div class="tile"><b>{tot["corrige"]} / {len(all_gaps)}</b><span>écarts corrigés (Settings et barre du bas)</span>'
  f'<div class="bar"><i style="width:{round(100*(tot["corrige"]+tot["defaut-original"])/max(len(all_gaps),1))}%"></i></div></div>')
w(f'<div class="tile"><b>{sum(1 for r in reste if r["statut"] in ("a-faire","en-cours"))}</b><span>tâches à faire · '
  f'{sum(1 for r in reste if r["statut"] == "a-decider")} décisions</span></div>')
w('</div></section>')

# Avancer sur
w('<section><h2>Avancer sur, dans cet ordre</h2><div class="mu sm">Pour chaque section : explorer chaque état dans FlutterFlow, le refaire dans FullApp, arriver à 0 écart.</div><div class="next">')
k = 0
for r in [x for x in reste if x["statut"] == "en-cours"]:
    k += 1
    w(f'<div><span class="k">{k}</span><span class="t">{escape(r["titre"])}</span>{chip("l2", "En cours")}</div>')
for r in prochaines[:8]:
    k += 1
    w(f'<div><span class="k">{k}</span><span class="t">{escape(r["nom"])}</span>{chip(*LV[r["niveau"]])}</div>')
w('</div></section>')

# Toutes les sections
w('<section><h2>Toutes les sections de FlutterFlow</h2><div class="tw"><table><thead><tr><th>Section</th><th>Niveau</th>'
  '<th class="r">Captures FF</th><th class="r">Écarts corrigés</th><th>Où en est</th></tr></thead><tbody>')
zone = None
for r in rows:
    if r["zone"] != zone:
        zone = r["zone"]
        w(f'<tr class="z"><td colspan="5">{escape(zone)}</td></tr>')
    name = f'<a href="#settings">{escape(r["nom"])}</a>' if r.get("settings") else escape(r["nom"])
    w(f'<tr><td>{name}</td><td>{chip(*LV[r["niveau"]])}</td><td class="r">{r["caps"] or "—"}</td>'
      f'<td class="r">{r["ecarts"] or "—"}</td><td class="mu sm">{escape(r["note"])}</td></tr>')
w('</tbody></table></div><div class="mu sm">' + " · ".join(f'{chip(*LV[n])} {escape(DATA["niveaux"][str(n)])}' for n in (3, 2, 1, 0))
  + '</div></section>')

# Reste à faire
w('<section><h2>Reste à faire</h2><div class="list">')
order = {"en-cours": 0, "a-faire": 1, "a-decider": 2, "fait": 3}
for r in sorted(reste, key=lambda r: order.get(r["statut"], 9)):
    w(f'<div>{chip(*RS.get(r["statut"], ("l1", r["statut"])))}<span>{escape(r["titre"])}</span></div>')
w('</div></section>')

# Settings, page par page
STEPN = ["Capturé", "Inventorié", "Rejoué", "Écarts relevés", "Corrigé", "Rendu après"]
w('<section id="settings"><h2>Settings &amp; Integrations, page par page</h2>'
  '<div class="mu sm">Points : ' + " · ".join(f"{i}. {n}" for i, n in enumerate(STEPN, 1))
  + ' · <a href="settings-parite-20261121/comparaison.html">captures côte à côte</a></div><div class="tw"><div class="sw">')
w('<div class="hd"><span>Page</span><span>État</span>' + "".join(f'<span class="c">{i}</span>' for i in range(1, 7))
  + '<span class="r">Écarts</span><span class="r">Corrigés</span><span class="r">Non faits</span></div>')
for p in pages:
    state = chip("l3", "Terminé") if p["done"] else chip("todo", "À finir")
    nd = [g for g in p["gaps"] if g.get("statut") != "corrige"]
    w(f'<details><summary><span>{escape(p["rubrique"])} › <b>{escape(p["nom"])}</b></span><span>{state}</span>'
      + "".join(f'<span class="c"><span class="d{"" if ok else " no"}" title="{STEPN[i]}"></span></span>' for i, ok in enumerate(p["steps"]))
      + f'<span class="r">{len(p["gaps"])}</span><span class="r">{p["st"]["corrige"]}</span><span class="r">{len(nd)}</span></summary><div class="inner">')
    codé = [g for g in p["gaps"] if g.get("statut") == "corrige"]
    w(f'<div><h4>Codé ({len(codé)})</h4><ul>' + "".join(f'<li>{escape(str(g.get("element", "")))}</li>' for g in codé) + '</ul></div>')
    w(f'<div><h4>Pas fait ({len(nd)})</h4><ul>'
      + "".join(f'<li>{escape(str(g.get("element", "")))} <span class="mu">({"défaut de FlutterFlow" if g.get("statut") == "defaut-original" else "hors portée" if g.get("statut") == "hors-portee" else "ouvert"})</span></li>' for g in nd)
      + (f'<li class="mu">{len(p["missing"])} captures sans rendu FullApp</li>' if p["missing"] else "")
      + '</ul>' + f'<div style="margin-top:8px"><a href="settings-parite-20261121/comparaison.html#{escape(p["key"])}">voir les captures</a></div></div></div></details>')
w('</div></div></section>')

# Vérifications
w('<section><h2>Vérifications</h2><div class="list">')
for v in DATA.get("verifications", []):
    w(f'<div>{chip("l3" if v.get("ok") else "todo", v["resultat"])}<span>{escape(v["quoi"])}</span><span class="mu sm">{escape(v.get("version", ""))}</span></div>')
w('</div></section>')
w('<div class="mu sm">Mettre à jour : changer un statut dans <code>docs/parite_suivi.json</code>, puis <code>python3 scripts/suivi_parite.py</code>.</div>')
w('</main></body></html>')
out = EV / "suivi-parite.html"
out.write_text("\n".join(h))
print(f"{out} : {n_sec3}/{n_sec} sections à parité complète, Settings {sum(1 for p in sp if p['done'])}/{len(sp)}, "
      f"{tot['corrige']}/{len(all_gaps)} écarts corrigés, {n_open} ouverts")
