#!/usr/bin/env python3
"""Suivi de la parité FullApp ↔ FlutterFlow Studio, pour toute l'application, lisible par une personne et par un agent.

    python3 scripts/suivi_parite.py        →  evidence/suivi-parite.html

Sources relues à chaque lancement : docs/parite_suivi.json (sections, tâches, vérifications : tenu à la main),
docs/parite_methode.md (méthode, recopiée dans la page), INVENTORY.md (modules de FlutterFlow présents dans FullApp),
le dossier de preuves de chaque section (captures, inventaires, écarts, rendus), golden/settings_parity/ (états
rejoués), evidence/original-screens20261114/panels/ (captures partielles du 14/11). Python 3 standard."""
import html as H
import json, re
from collections import Counter, defaultdict
from datetime import datetime
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
EV = REPO / "evidence"
DATA = json.loads((REPO / "docs" / "parite_suivi.json").read_text())
METHODE = (REPO / "docs" / "parite_methode.md").read_text()
STATES_DIR = REPO / "golden" / "settings_parity"
CLOSED = ("corrige", "defaut-original", "hors-portee")
esc = lambda s: H.escape(str(s))


def load(path, default):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return default


def pngs(folder):
    return sorted(p.stem for p in Path(folder).glob("*.png")) if Path(folder).is_dir() else []


# ------------------------------------------------------------------ INVENTORY.md
modules = {}
for line in (REPO / "INVENTORY.md").read_text().splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) >= 4 and c[1].isdigit():
        modules[c[0]] = {"fonctions": int(c[1]), "statut": c[2], "ou": c[3]}
mod_ok = sum(1 for m in modules.values() if m["statut"] == "intégré")
mod_total = sum(1 for m in modules.values() if m["statut"] != "hors périmètre")

# ------------------------------------------------------------------ « pas fait » : la vraie raison, en clair
RAISONS = [
    ("historique", r"histori|barre du haut", "Pas encore fait : menu « Edit History »",
     "Le menu d'historique de la barre du haut (clic droit sur la flèche d'annulation) n'existe pas encore dans FullApp. C'est une tâche à faire."),
    ("offre", r"offre|limite|grisé|add-on|bandeau", "Offre payante de FlutterFlow",
     "FlutterFlow bloque ou limite la fonction selon l'abonnement. FullApp n'a pas d'abonnement : la fonction y est ouverte. Rien à faire."),
    ("fichier", r"sélecteur|du système|upload image|fichiers", "Fenêtre de choix de fichier",
     "C'est la fenêtre du Mac, pas celle de FlutterFlow. FullApp ouvre la sienne ; elle n'apparaît simplement pas dans les captures de comparaison. Rien à faire."),
    ("chargement", r"chargement", "Attente d'un serveur de FlutterFlow",
     "FlutterFlow attend une réponse de ses serveurs ; FullApp calcule sur place, sans attente. Rien à faire."),
    ("autre", r"panneau firestore|hors de la page", "Dépend d'une autre section",
     "L'état montré vient d'une autre partie de l'éditeur (par exemple Firestore) ; il sera traité avec elle."),
    ("compte", r".", "Demande un compte en ligne",
     "L'action passe par un service en ligne (Firebase, App Store, Google Play, GitHub, Supabase…). FullApp montre le même écran et le même bouton, mais n'envoie rien. Pour la faire, il faut brancher le compte de l'utilisateur : décision à prendre."),
]
DEFAUT = ("Bug de FlutterFlow, non recopié",
          "FlutterFlow a un bug à cet endroit (plantage, saisie ignorée, valeur qui revient…). FullApp a la même apparence mais fonctionne correctement. Rien à faire.")


def raison(g):
    text = f"{g.get('element', '')} {g.get('correction', '')} {g.get('fullapp', '')}".lower()
    for key, pat, *_ in RAISONS:
        if re.search(pat, text):
            return key
    return "compte"


# ------------------------------------------------------------------ chiffres de chaque section
P14 = EV / "original-screens20261114" / "panels"
sections = []
all_gaps = []
for s in DATA["sections"]:
    r = dict(s)
    mods = [modules[m] for m in s.get("modules", []) if m in modules]
    r["code"] = sorted({f.strip() for m in mods for part in m["ou"].split(";") for f in part.split("→")[-1].split(",") if f.strip().endswith((".rs", "/"))})
    r["fonctions"] = sum(m["fonctions"] for m in mods)
    r["cap14"] = len(pngs(P14 / s["captures14"])) if s.get("captures14") else 0
    pages = []
    if s.get("dossier"):
        d = REPO / s["dossier"]
        ecarts = {p.stem: load(p, []) for p in sorted((d / "ecarts").glob("*.json"))}
        for inv in sorted((d / "flutterflow").glob("**/inventory.json")):
            rel = inv.parent.relative_to(d / "flutterflow").as_posix()
            rub = rel.split("/")[0]
            if s.get("rubriques") and rub[:2] not in s["rubriques"]:
                continue
            key = rel.replace("/", "-")
            gaps = ecarts.get(key)
            if gaps is None and rub != key:
                gaps = ecarts.get(rub)
            gaps = gaps or []
            caps = pngs(inv.parent)
            sf = STATES_DIR / f"{key}.json"
            if not sf.exists():
                sf = STATES_DIR / f"{rub}.json"
            st = {x.get("capture", "").split("/")[-1] for x in load(sf, [])} if sf.exists() else set()
            apres = set(pngs(d / "fullapp" / "apres" / rel))
            data = load(inv, {})
            pages.append({"rel": rel, "key": key, "rubrique": data.get("rubrique", rub), "nom": data.get("page", rel),
                          "caps": caps, "elements": data.get("elements", []), "gaps": gaps,
                          "etats": sum(1 for c in caps if c in st), "apres": sum(1 for c in caps if c in apres)})
        if s["id"] == "settings":   # écarts d'une page de FullApp sans équivalent (Gemini, retirée)
            used = {p["key"] for p in pages} | {p["rel"].split("/")[0] for p in pages}
            extra = [g for k, v in ecarts.items() if k not in used and not k.startswith("07") for g in v]
            if extra:
                pages.append({"rel": "", "key": "gemini", "rubrique": "INTEGRATIONS", "nom": "Gemini (retirée, absente de FlutterFlow)",
                              "caps": [], "elements": [], "gaps": extra, "etats": 0, "apres": 0})
    r["pages"] = pages
    caps = sum(len(p["caps"]) for p in pages)
    etats = sum(p["etats"] for p in pages)
    apres = sum(p["apres"] for p in pages)
    gaps = [g for p in pages for g in p["gaps"]]
    all_gaps += [(r, g) for g in gaps]
    closed = sum(1 for g in gaps if g.get("statut") in CLOSED)
    r.update(caps=caps, etats=etats, apres=apres, gaps=gaps, closed=closed, open=len(gaps) - closed,
             elements=sum(len(p["elements"]) for p in pages))
    # Avancement : existe 10 + exploré 20 + rejoué 20 + écarts relevés 20 + écarts fermés 30.
    if s.get("en_ligne"):
        r["pct"] = None
    else:
        exists = 10 * (s["present"] / s["total"]) if s.get("total") else (10 if (not mods or all(m["statut"] == "intégré" for m in mods)) else 5)
        explore = 20 if caps else (10 if r["cap14"] else 0)
        rejoue = 20 * min(1, etats / caps) if caps else 0
        releve = 20 if gaps or (caps and etats >= caps) else 0
        ferme = 30 * (closed / len(gaps)) if gaps else (30 if caps and etats >= caps else 0)
        r["pct"] = round(exists + explore + rejoue + releve + ferme)
    # Étape suivante
    if s.get("en_ligne"):
        r["suite"] = "— (non reconstruit)"
    elif not caps:
        r["suite"] = "1. Explorer dans FlutterFlow" + (" (compléter les captures du 14/11)" if r["cap14"] else "")
    elif etats < caps:
        r["suite"] = f"3. Rejouer dans FullApp ({caps - etats} états)"
    elif not gaps and r["pct"] < 100:
        r["suite"] = "4. Relever les écarts"
    elif r["open"]:
        r["suite"] = f"5. Corriger ({r['open']} écarts ouverts)"
    elif apres < caps:
        r["suite"] = f"6. Rendu après ({caps - apres} manquants)"
    else:
        r["suite"] = "Terminé" + (f" · {s['note']}" if s.get("note") else "")
    sections.append(r)

work = [r for r in sections if r["pct"] is not None]
avg = round(sum(r["pct"] for r in work) / len(work))
done_sec = [r for r in work if r["pct"] >= 100]
gap_st = Counter(g.get("statut") for _, g in all_gaps)
n_gaps = len(all_gaps)
pas_fait = defaultdict(list)
for r, g in all_gaps:
    if g.get("statut") == "hors-portee":
        pas_fait[raison(g)].append((r, g))
    elif g.get("statut") == "defaut-original":
        pas_fait["defaut"].append((r, g))
reste = DATA.get("reste", [])
t_done = sum(1 for t in reste if t["statut"] == "fait")
widgets = next((r for r in sections if r["id"] == "widgets"), {})
actions = next((r for r in sections if r["id"] == "actions"), {})
settings = next(r for r in sections if r["id"] == "settings")
set_pages = [p for p in settings["pages"] if p["caps"]]
set_done = sum(1 for p in set_pages if p["etats"] >= len(p["caps"]) and p["apres"] >= len(p["caps"]) and all(g.get("statut") in CLOSED for g in p["gaps"]))


def pc(a, b):
    return round(100 * a / b) if b else 0


# ------------------------------------------------------------------ markdown minimal → HTML (pour la méthode)
def md(text):
    out, lines, i = [], text.splitlines(), 0
    inline = lambda s: re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", re.sub(r"`([^`]+)`", r"<code>\1</code>", esc(s)))
    while i < len(lines):
        l = lines[i]
        if l.startswith("```"):
            j = i + 1
            while j < len(lines) and not lines[j].startswith("```"):
                j += 1
            out.append("<pre>" + esc("\n".join(lines[i + 1:j])) + "</pre>")
            i = j + 1
            continue
        if l.startswith("#"):
            n = len(l) - len(l.lstrip("#"))
            out.append(f"<h{n + 2}>{inline(l.lstrip('#').strip())}</h{n + 2}>")
        elif l.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                cells = [c.strip() for c in lines[i].strip().strip("|").split("|")]
                if not all(set(c) <= set("-: ") for c in cells):
                    rows.append(cells)
                i += 1
            out.append('<div class="tw"><table>' + "".join(
                "<tr>" + "".join(f"<{'th' if k == 0 else 'td'}>{inline(c)}</{'th' if k == 0 else 'td'}>" for c in row) + "</tr>"
                for k, row in enumerate(rows)) + "</table></div>")
            continue
        elif re.match(r"^(\s*)(-|\d+\.) ", l):
            tag = "ol" if re.match(r"^\s*\d+\.", l) else "ul"
            items = []
            while i < len(lines) and (re.match(r"^\s*(-|\d+\.) ", lines[i]) or (lines[i].startswith("  ") and items)):
                if re.match(r"^\s*(-|\d+\.) ", lines[i]):
                    items.append(re.sub(r"^\s*(-|\d+\.) ", "", lines[i]))
                else:
                    items[-1] += " " + lines[i].strip()
                i += 1
            out.append(f"<{tag}>" + "".join(f"<li>{inline(x)}</li>" for x in items) + f"</{tag}>")
            continue
        elif l.strip():
            para = [l]
            while i + 1 < len(lines) and lines[i + 1].strip() and not re.match(r"^(#|\||```|\s*(-|\d+\.) )", lines[i + 1]):
                i += 1
                para.append(lines[i])
            out.append(f"<p>{inline(' '.join(para))}</p>")
        i += 1
    return "\n".join(out)


# ------------------------------------------------------------------ la page
CSS = """
:root{--bg:#f6f7f9;--card:#fff;--fg:#14171b;--mu:#5d6672;--li:#e2e6eb;--ac:#4338ca;--acs:#eef0ff;--ok:#15803d;--oks:#dcfce7;
--wip:#b45309;--wips:#fef3c7;--no:#b91c1c;--nos:#fee2e2;--inf:#1d4ed8;--infs:#dbeafe;--f:system-ui,-apple-system,'Segoe UI',Inter,sans-serif;--fm:ui-monospace,Menlo,monospace}
@media (prefers-color-scheme:dark){:root:not([data-theme=light]){--bg:#0f1115;--card:#181b21;--fg:#eceff3;--mu:#9aa3ae;--li:#2a2f37;--ac:#a5b4fc;--acs:#23254a;
--ok:#4ade80;--oks:#12301f;--wip:#fbbf24;--wips:#3a2c0c;--no:#f87171;--nos:#3b1515;--inf:#93c5fd;--infs:#172a4a;color-scheme:dark}}
:root[data-theme=dark]{--bg:#0f1115;--card:#181b21;--fg:#eceff3;--mu:#9aa3ae;--li:#2a2f37;--ac:#a5b4fc;--acs:#23254a;--ok:#4ade80;--oks:#12301f;
--wip:#fbbf24;--wips:#3a2c0c;--no:#f87171;--nos:#3b1515;--inf:#93c5fd;--infs:#172a4a;color-scheme:dark}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 var(--f)}
nav.top{position:sticky;top:0;z-index:5;background:var(--card);border-bottom:1px solid var(--li)}
nav.top div{max-width:1150px;margin:0 auto;padding:8px max(16px,env(safe-area-inset-left,0px));display:flex;gap:4px;flex-wrap:wrap}
nav.top a{color:var(--mu);text-decoration:none;padding:4px 10px;border-radius:6px;font-size:14px}nav.top a:hover{background:var(--acs);color:var(--ac)}
main{max-width:1150px;margin:0 auto;padding:22px max(16px,env(safe-area-inset-left,0px)) 70px;display:flex;flex-direction:column;gap:32px}
h1{font-size:26px;margin:0}h2{font-size:20px;margin:0}h3{font-size:16px;margin:0}h4{font-size:15px;margin:14px 0 4px}
.mu{color:var(--mu)}.sm{font-size:13px}section{display:flex;flex-direction:column;gap:12px;scroll-margin-top:50px}
.agent{background:var(--acs);border:1px solid var(--ac);border-radius:12px;padding:12px 16px;font-size:14.5px}
.tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:12px}
.tile{background:var(--card);border:1px solid var(--li);border-radius:12px;padding:14px 16px;display:flex;flex-direction:column;gap:6px}
.tile .p{font-size:30px;font-weight:700;line-height:1;font-variant-numeric:tabular-nums}.tile .v{font-size:14px;font-weight:600}.tile span{color:var(--mu);font-size:13px}
.bar{height:8px;border-radius:4px;background:var(--li);overflow:hidden;min-width:80px}.bar i{display:block;height:100%;background:var(--ok)}
.bar.w i{background:var(--wip)}.bar.n i{background:var(--no)}
.tw{overflow-x:auto;background:var(--card);border:1px solid var(--li);border-radius:12px}
table{border-collapse:collapse;width:100%;font-size:14px}
th,td{padding:8px 12px;border-bottom:1px solid var(--li);text-align:left;vertical-align:middle}
th{font-size:12px;color:var(--mu);font-weight:600;text-transform:uppercase;letter-spacing:.03em}
tr.z td{background:var(--acs);color:var(--ac);font-weight:700;font-size:13px}
.r{text-align:right;font-variant-numeric:tabular-nums;white-space:nowrap}
.pc{display:flex;align-items:center;gap:8px;min-width:150px}.pc b{width:38px;text-align:right;font-variant-numeric:tabular-nums}.pc .bar{flex:1}
.chip{display:inline-block;font-size:12.5px;font-weight:600;padding:2px 9px;border-radius:999px;white-space:nowrap}
.ok{background:var(--oks);color:var(--ok)}.wip{background:var(--wips);color:var(--wip)}.no{background:var(--nos);color:var(--no)}.inf{background:var(--infs);color:var(--inf)}
a{color:var(--ac)}.list{background:var(--card);border:1px solid var(--li);border-radius:12px}
.list>div{display:flex;gap:10px;align-items:baseline;padding:8px 14px;border-bottom:1px solid var(--li);font-size:14px}.list>div:last-child{border:0}
.n{flex:none;width:24px;height:24px;border-radius:50%;background:var(--acs);color:var(--ac);display:inline-grid;place-items:center;font-weight:700;font-size:12.5px}
details{background:var(--card);border:1px solid var(--li);border-radius:12px}
details>summary{cursor:pointer;list-style:none;padding:11px 16px;display:flex;gap:12px;align-items:center;flex-wrap:wrap}
details>summary::-webkit-details-marker{display:none}details>summary:hover{background:var(--acs)}
details>summary:focus-visible{outline:2px solid var(--ac);outline-offset:-2px}details>summary .t{flex:1;min-width:220px;font-weight:600}
details .in{padding:2px 18px 16px;font-size:14px}
dl{display:grid;grid-template-columns:max-content 1fr;gap:6px 16px;margin:8px 0}dt{color:var(--mu)}dd{margin:0}
code{font-family:var(--fm);font-size:12.5px;background:var(--acs);padding:1px 5px;border-radius:4px;word-break:break-word}
pre{font-family:var(--fm);font-size:12.5px;background:var(--acs);padding:10px;border-radius:8px;overflow-x:auto}
.methode{background:var(--card);border:1px solid var(--li);border-radius:12px;padding:6px 20px 16px}
.methode h3{margin-top:12px}.methode h4{margin-top:16px}.methode li{margin:3px 0}
.stack{display:flex;flex-direction:column;gap:8px}
ul.ex{margin:6px 0 0;padding-left:18px;font-size:13.5px}ul.ex li{margin:2px 0}
"""


def bar(p, cls=""):
    p = max(0, min(100, p))
    return f'<span class="pc"><b>{p} %</b><span class="bar {cls}"><i style="width:{p}%"></i></span></span>'


def chip(cls, t):
    return f'<span class="chip {cls}">{esc(t)}</span>'


TS = {"a-faire": ("no", "À faire"), "en-cours": ("wip", "En cours"), "a-decider": ("inf", "À décider"), "fait": ("ok", "Fait")}
h = []
w = h.append
w('<!doctype html><html lang="fr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
  f'<title>Suivi parité FullApp</title><style>{CSS}</style></head><body>')
w('<nav class="top"><div><a href="#chiffres">Chiffres</a><a href="#suite">À faire ensuite</a><a href="#sections">Sections</a>'
  '<a href="#pasfait">Pas fait et pourquoi</a><a href="#taches">Tâches</a><a href="#fiches">Fiches de travail</a>'
  '<a href="#settings">Settings</a><a href="#methode">Méthode</a><a href="#verif">Vérifications</a></div></nav><main>')
w(f'<div><h1>Parité FullApp ↔ FlutterFlow</h1><div class="mu sm">Référence : {esc(DATA["reference"])} · projet de test « {esc(DATA["projet_test"])} » · '
  f'mis à jour le {datetime.now().strftime("%d/%m/%Y %H:%M")}</div></div>')
w('<div class="agent"><b>Pour un agent :</b> lis la partie <a href="#methode">Méthode</a>, puis prends la première ligne de '
  '<a href="#suite">À faire ensuite</a> et sa <a href="#fiches">fiche de travail</a>. À la fin, mets à jour '
  '<code>docs/parite_suivi.json</code> et relance <code>python3 scripts/suivi_parite.py</code>.</div>')

# Chiffres
w('<section id="chiffres"><h2>Chiffres</h2><div class="tiles">')
tiles = [
    (avg, f"{avg} %", "Avancement global", "moyenne des sections (calcul ci-dessous)"),
    (pc(len(done_sec), len(work)), f"{len(done_sec)} / {len(work)}", "Sections terminées", "chaque état comparé, 0 écart ouvert"),
    (pc(set_done, len(set_pages)), f"{set_done} / {len(set_pages)}", "Pages de Settings terminées", "Settings & Integrations"),
    (pc(mod_ok, mod_total), f"{mod_ok} / {mod_total}", "Modules de FlutterFlow présents", "INVENTORY.md (les autres : services en ligne)"),
    (pc(widgets.get("present", 0), widgets.get("total", 1)), f"{widgets.get('present')} / {widgets.get('total')}", "Widgets présents", "types de widgets de FlutterFlow"),
    (pc(actions.get("present", 0), actions.get("total", 1)), f"{actions.get('present')} / {actions.get('total')}", "Actions présentes", "types d'actions"),
    (pc(gap_st["corrige"] + gap_st["defaut-original"], n_gaps), f"{gap_st['corrige']} / {n_gaps}", "Écarts corrigés",
     f"{gap_st['defaut-original']} bugs de FlutterFlow non recopiés, {gap_st['hors-portee']} pas faits (voir pourquoi)"),
    (pc(t_done, len(reste)), f"{t_done} / {len(reste)}", "Tâches faites", "liste « Tâches »"),
]
for p, v, t, sub in tiles:
    w(f'<div class="tile"><span class="p">{p} %</span><span class="v">{esc(t)} · {esc(v)}</span><span>{esc(sub)}</span>'
      f'<span class="bar"><i style="width:{p}%"></i></span></div>')
w('</div><div class="mu sm">Avancement d\'une section = existe dans FullApp 10 % + explorée dans FlutterFlow 20 % + chaque état rejoué dans FullApp 20 % '
  '+ écarts relevés 20 % + écarts fermés 30 %. Les captures partielles du 14/11 comptent pour 10 % d\'exploration.</div></section>')

# À faire ensuite
w('<section id="suite"><h2>À faire ensuite, dans cet ordre</h2><div class="list">')
k = 0
for t in [t for t in reste if t["statut"] == "en-cours"]:
    k += 1
    w(f'<div><span class="n">{k}</span><span style="flex:1">{esc(t["titre"])}</span>{chip("wip", "En cours")}</div>')
nexts = sorted([r for r in work if r["pct"] < 100 and r.get("ordre")], key=lambda r: r["ordre"])
for r in nexts[:8]:
    k += 1
    w(f'<div><span class="n">{k}</span><span style="flex:1"><a href="#f-{r["id"]}">{esc(r["nom"])}</a> — {esc(r["suite"])}</span>{bar(r["pct"], "w")}</div>')
w('</div></section>')

# Sections
w('<section id="sections"><h2>Toutes les sections</h2><div class="tw"><table><thead><tr><th>Section</th><th>Avancement</th>'
  '<th class="r">Captures FF</th><th class="r">États rejoués</th><th class="r">Écarts fermés</th><th>Étape suivante</th></tr></thead><tbody>')
zone = None
for r in sorted(sections, key=lambda r: (r["zone"], r.get("ordre", 0))):
    if r["zone"] != zone:
        zone = r["zone"]
        w(f'<tr class="z"><td colspan="6">{esc(zone)}</td></tr>')
    pct = bar(r["pct"], "" if (r["pct"] or 0) >= 100 else "w") if r["pct"] is not None else '<span class="mu sm">non reconstruit</span>'
    caps = r["caps"] or (f'<span class="mu">{r["cap14"]} (14/11)</span>' if r["cap14"] else "—")
    w(f'<tr><td><a href="#f-{r["id"]}">{esc(r["nom"])}</a></td><td>{pct}</td><td class="r">{caps}</td>'
      f'<td class="r">{r["etats"] or "—"}</td><td class="r">{f"{r["closed"]} / {len(r["gaps"])}" if r["gaps"] else "—"}</td><td class="sm">{esc(r["suite"])}</td></tr>')
w('</tbody></table></div></section>')

# Pas fait et pourquoi
w('<section id="pasfait"><h2>Pas fait, et pourquoi</h2><div class="mu sm">Les écarts qui ne sont pas « corrigés », rangés par raison. '
  'Seules deux raisons demandent encore du travail : le menu Edit History (à faire) et les comptes en ligne (à décider).</div><div class="stack">')
labels = {k: (t, e) for k, _, t, e in RAISONS} | {"defaut": DEFAUT}
for key in ["historique", "compte", "defaut", "offre", "fichier", "chargement", "autre"]:
    items = pas_fait.get(key, [])
    if not items:
        continue
    t, e = labels[key]
    cls = "no" if key == "historique" else ("inf" if key == "compte" else "ok")
    act = {"historique": "à faire", "compte": "à décider"}.get(key, "rien à faire")
    w(f'<details><summary><span class="t">{esc(t)}</span>{chip(cls, act)}<span class="chip inf">{len(items)}</span></summary><div class="in">'
      f'<p>{esc(e)}</p><ul class="ex">' + "".join(f'<li><b>{esc(r["nom"])}</b> › {esc(g.get("page", "").split(">")[-1].strip())} : {esc(g.get("element", ""))}</li>'
                                              for r, g in items) + '</ul></div></details>')
w('</div></section>')

# Tâches
w(f'<section id="taches"><h2>Tâches ({t_done} / {len(reste)} faites)</h2><div class="list">')
order = {"en-cours": 0, "a-faire": 1, "a-decider": 2, "fait": 3}
for t in sorted(reste, key=lambda t: order.get(t["statut"], 9)):
    cls, lab = TS.get(t["statut"], ("inf", t["statut"]))
    sec = next((r["nom"] for r in sections if r["id"] == t.get("section")), "")
    w(f'<div>{chip(cls, lab)}<span style="flex:1">{esc(t["titre"])}</span><span class="mu sm">{esc(sec)}</span></div>')
w('</div></section>')

# Fiches de travail
w('<section id="fiches"><h2>Fiches de travail (une par section)</h2><div class="mu sm">Tout ce qu\'un agent doit savoir pour avancer sur une section.</div><div class="stack">')
for r in sorted(work, key=lambda r: r.get("ordre", 0)):
    d = r.get("dossier") or f"evidence/parite/{r['id']}"
    states = "golden/settings_parity/" + (f"{r['id']}-<page>.json" if not r.get("dossier") else "<rubrique>-<page>.json")
    w(f'<details id="f-{r["id"]}"><summary><span class="t">{esc(r["nom"])}</span>{bar(r["pct"], "" if r["pct"] >= 100 else "w")}'
      f'<span class="sm mu">{esc(r["suite"])}</span></summary><div class="in"><dl>'
      f'<dt>Où dans FlutterFlow</dt><dd>{esc(r.get("ouvrir", "—"))} (projet « {esc(DATA["projet_test"])} »)</dd>'
      f'<dt>Code de FullApp</dt><dd>{", ".join(f"<code>src/{esc(c)}</code>" for c in r["code"]) or "—"}</dd>'
      f'<dt>Preuves (captures, écarts, rendus)</dt><dd><code>{esc(d)}/</code>{"" if r.get("dossier") else " (à créer)"}</dd>'
      f'<dt>États rejoués</dt><dd><code>{esc(states)}</code></dd>'
      + (f'<dt>Captures partielles du 14/11</dt><dd><code>evidence/original-screens20261114/panels/{esc(r["captures14"])}/</code> ({r["cap14"]} captures, FlutterFlow 7.2.41)</dd>' if r.get("cap14") else "")
      + f'<dt>Chiffres</dt><dd>{r["caps"]} captures · {r["elements"]} éléments inventoriés · {r["etats"]} états rejoués · '
        f'{len(r["gaps"])} écarts, {r["closed"]} fermés, {r["open"]} ouverts · {r["apres"]} rendus après</dd>'
      f'<dt>Étape suivante</dt><dd><b>{esc(r["suite"])}</b></dd>'
      f'<dt>Pour commencer</dt><dd>suivre la <a href="#methode">Méthode</a> ; dossier <code>{esc(d)}/flutterflow/&lt;page&gt;/</code>, '
      f'puis <code>"dossier": "{esc(d)}"</code> dans <code>docs/parite_suivi.json</code></dd></dl></div></details>')
w('</div></section>')

# Settings page par page
w(f'<section id="settings"><h2>Settings &amp; Integrations, page par page ({set_done} / {len(set_pages)})</h2>'
  '<div class="tw"><table><thead><tr><th>Page</th><th class="r">Captures</th><th class="r">Rejoués</th><th class="r">Rendus après</th>'
  '<th class="r">Écarts</th><th class="r">Corrigés</th><th class="r">Bugs FF</th><th class="r">Pas faits</th><th></th></tr></thead><tbody>')
for p in settings["pages"]:
    st = Counter(g.get("statut") for g in p["gaps"])
    link = f'<a href="settings-parite-20261121/comparaison.html#{esc(p["key"])}">captures</a>' if p["caps"] else ""
    w(f'<tr><td>{esc(p["rubrique"])} › {esc(p["nom"])}</td><td class="r">{len(p["caps"])}</td><td class="r">{p["etats"]}</td>'
      f'<td class="r">{p["apres"]}</td><td class="r">{len(p["gaps"])}</td><td class="r">{st["corrige"]}</td>'
      f'<td class="r">{st["defaut-original"]}</td><td class="r">{st["hors-portee"]}</td><td class="sm">{link}</td></tr>')
w('</tbody></table></div></section>')

# Méthode
w(f'<section id="methode"><h2>Méthode (docs/parite_methode.md)</h2><div class="methode">{md(METHODE)}</div></section>')

# Vérifications
w('<section id="verif"><h2>Vérifications</h2><div class="list">')
for v in DATA.get("verifications", []):
    w(f'<div>{chip("ok" if v.get("ok") else "no", v["resultat"])}<span style="flex:1">{esc(v["quoi"])}</span><code>{esc(v.get("version", ""))}</code></div>')
w('</div></section></main></body></html>')

out = EV / "suivi-parite.html"
out.write_text("\n".join(h))
print(f"{out} : avancement {avg} %, {len(done_sec)}/{len(work)} sections terminées, Settings {set_done}/{len(set_pages)}, "
      f"{gap_st['corrige']}/{n_gaps} écarts corrigés, pas faits : " + ", ".join(f"{k} {len(v)}" for k, v in pas_fait.items()))
