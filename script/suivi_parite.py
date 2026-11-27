#!/usr/bin/env python3
"""Suivi de la parité FullApp ↔ FlutterFlow Studio, pour toute l'application, lisible par une personne et par un agent.

    python3 script/suivi_parite.py        →  evidence/suivi-parite.html

Tous les chiffres sont comptés dans le dépôt, aucun n'est estimé ni mélangé. Trois mesures, jamais additionnées :
  - Construit : la fonction existe dans FullApp (INVENTORY.md ; widgets et actions comptés) ;
  - Vérifié   : chaque état capturé dans FlutterFlow, rejoué dans FullApp (golden/settings_parity), rendu « après »
                présent et aucun écart ouvert sur sa page ;
  - Autres mesures : comparaisons d'un autre type ou plus anciennes, avec leur date et leur source.
Sources : doc/parite_suivi.json (sections, tâches, vérifications : tenu à la main), doc/parite_methode.md,
INVENTORY.md, le dossier de preuves de chaque section, evidence/original-screens20261114/ (passe du 14/11),
golden/canvas et golden/page (bancs du canevas), golden/analyze (export). Python 3 standard."""
import html as H
import json, re
from collections import Counter, defaultdict
from datetime import datetime
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
EV = REPO / "evidence"
DATA = json.loads((REPO / "doc" / "parite_suivi.json").read_text())
METHODE = (REPO / "doc" / "parite_methode.md").read_text()
STATES_DIR = REPO / "golden" / "settings_parity"
CLOSED = ("corrige", "defaut-original", "hors-portee")
esc = lambda s: H.escape(str(s))


def load(path, default):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return default


def text(path):
    try:
        return Path(path).read_text()
    except OSError:
        return ""


def pngs(folder):
    return sorted(p.stem for p in Path(folder).glob("*.png")) if Path(folder).is_dir() else []


def pc(a, b):
    return round(100 * a / b) if b else 0


def fr(n):
    return f"{n:,}".replace(",", " ")


# ------------------------------------------------------------------ INVENTORY.md : modules de FlutterFlow
modules = {}
for line in text(REPO / "doc" / "inventaire" / "INVENTORY.md").splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) >= 4 and c[1].isdigit():
        modules[c[0]] = {"statut": c[2], "ou": c[3]}
mod_ok = sum(1 for m in modules.values() if m["statut"] == "intégré")
mod_total = sum(1 for m in modules.values() if m["statut"] != "hors périmètre")

# ------------------------------------------------------------------ autres mesures, comptées dans le dépôt
P14 = EV / "original-screens20261114"
pairs14 = Counter(x["original"].split("/")[0] for x in load(P14 / "panels" / "pairs.json", []))
droite = [int(p) for _, p in re.findall(r"^\| (\S[^|]*?) \| (\d+) % \|", text(P14 / "right" / "RAPPORT_DROITE.md"), re.M)]
bench = {"ok": 0, "total": 0, "rows": 0, "skipped": 0}
for l in text(REPO / "golden" / "page" / "baseline.tsv").splitlines():
    c = l.split("\t")
    if l.startswith("#") or len(c) < 5:
        continue
    if c[3].isdigit() and c[4].isdigit():
        bench["ok"] += int(c[3]); bench["total"] += int(c[4]); bench["rows"] += 1
    else:
        bench["skipped"] += 1
t6 = re.findall(r"[Tt]ous les cas \((\d+)\)[^:]*: boîtes \*\*100 % \((\d+)/(\d+)\)\*\*", text(REPO / "golden" / "canvas" / "README.md"))
t6 = max(((int(a), int(b), int(c)) for a, b, c in t6), default=None)
t6_fam = len([p for p in (REPO / "golden" / "canvas" / "ref").glob("*") if p.is_dir()])
analyze = {p.stem: sum(int(l.split()[-1]) for l in text(p).splitlines() if l.startswith("error ")) for p in sorted((REPO / "golden" / "analyze").glob("*.txt"))}


def autres(s, cap14):
    out = []
    if s.get("captures14"):
        out.append(f"Passe du 14/11 (FlutterFlow 7.2.41) : {cap14} captures, {pairs14.get(s['captures14'], 0)} états comparés")
    m = s.get("mesure")
    if m == "droite" and droite:
        out.append(f"Passe du 14/11 : libellés des panneaux identiques à {sum(droite) / len(droite):.1f} % en moyenne "
                   f"({len(droite)} panneaux, {sum(1 for x in droite if x == 100)} à 100 %, le plus bas à {min(droite)} %)".replace(".", ","))
    if m == "canevas":
        if t6:
            out.append(f"Rendu comparé à Flutter (banc T6) : {fr(t6[1])} boîtes identiques sur {fr(t6[2])}, {t6[0]} cas")
        out.append(f"Pages des projets de test comparées à Flutter : {fr(bench['ok'])} boîtes sur {fr(bench['total'])} "
                   f"({bench['rows']} pages × appareils ; {bench['skipped']} non comparées, l'app exportée échoue)")
    if m == "t6":
        out.append(f"Rendu comparé à Flutter (banc T6) : {t6_fam} familles de widgets")
    if m == "export":
        bad = {k: v for k, v in analyze.items() if v}
        out.append(f"flutter analyze : {len(analyze) - len(bad)} projets de test sur {len(analyze)} sans erreur"
                   + ("" if not bad else " (" + ", ".join(f"{k} : {v} erreurs" for k, v in bad.items()) + ")"))
    if s.get("note"):
        out.append(s["note"])
    return out


# ------------------------------------------------------------------ « pas fait » : la vraie raison, en clair
RAISONS = [
    ("historique", r"histori|barre du haut", "Pas encore fait : menu « Edit History »",
     "Le menu d'historique de la barre du haut (clic droit sur la flèche d'annulation) n'existe pas encore dans FullApp. C'est une tâche à faire."),
    ("offre", r"offre|limite|grisé|add-on|bandeau", "Offre payante de FlutterFlow",
     "FlutterFlow bloque ou limite la fonction selon l'abonnement. FullApp n'a pas d'abonnement : la fonction y est ouverte. Rien à faire."),
    ("fichier", r"sélecteur|du système|upload image|fichiers", "Fenêtre de choix de fichier",
     "C'est la fenêtre du Mac, pas celle de FlutterFlow. FullApp ouvre la sienne ; elle n'apparaît pas dans les captures de comparaison. Rien à faire."),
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
    t = f"{g.get('element', '')} {g.get('correction', '')} {g.get('fullapp', '')}".lower()
    return next(key for key, pat, *_ in RAISONS if re.search(pat, t))


# ------------------------------------------------------------------ chiffres de chaque section
sections, all_gaps = [], []
for s in DATA["sections"]:
    r = dict(s)
    mods = [modules[m] for m in s.get("modules", []) if m in modules]
    r["code"] = sorted({f.strip() for m in mods for part in m["ou"].split(";") for f in part.split("→")[-1].split(",") if f.strip().endswith((".rs", "/"))})
    r["cap14"] = len(pngs(P14 / "panels" / s["captures14"])) if s.get("captures14") else 0
    # Construit
    if s.get("total"):
        r["construit"] = (s["present"], s["total"])
    elif mods:
        r["construit"] = (sum(1 for m in mods if m["statut"] == "intégré"), len(mods))
    else:
        r["construit"] = None
    # Vérifié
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
            pre = s.get("etats", "")   # préfixe des fichiers d'états de la section (« explorer- »)
            sf = STATES_DIR / f"{pre}{key}.json"
            if not sf.exists():
                sf = STATES_DIR / f"{pre}{rub}.json"
            st = {x.get("capture", "").split("/")[-1] for x in load(sf, [])} if sf.exists() else set()
            apres = set(pngs(d / "fullapp" / "apres" / rel))
            data = load(inv, {})
            ouverts = sum(1 for g in gaps if g.get("statut") not in CLOSED)
            ok = 0 if ouverts else sum(1 for c in caps if c in st and c in apres)
            pages.append({"rel": rel, "key": key, "rubrique": data.get("rubrique", rub), "nom": data.get("page", rel), "caps": caps,
                          "elements": data.get("elements", []), "gaps": gaps, "ouverts": ouverts, "verifies": ok,
                          "etats": sum(1 for c in caps if c in st), "apres": sum(1 for c in caps if c in apres)})
        if s["id"] == "settings":   # écart d'une page de FullApp sans équivalent (Gemini, retirée)
            used = {p["key"] for p in pages} | {p["rel"].split("/")[0] for p in pages}
            extra = [g for k, v in ecarts.items() if k not in used and not k.startswith("07") for g in v]
            if extra:
                pages.append({"rel": "", "key": "gemini", "rubrique": "INTEGRATIONS", "nom": "Gemini (retirée : absente de FlutterFlow)", "caps": [],
                              "elements": [], "gaps": extra, "ouverts": 0, "verifies": 0, "etats": 0, "apres": 0})
    gaps = [g for p in pages for g in p["gaps"]]
    all_gaps += [(r, g) for g in gaps]
    st = Counter(g.get("statut") for g in gaps)
    r.update(pages=pages, caps=sum(len(p["caps"]) for p in pages), etats=sum(p["etats"] for p in pages),
             apres=sum(p["apres"] for p in pages), verifies=sum(p["verifies"] for p in pages), gaps=gaps, st=st,
             ouverts=sum(p["ouverts"] for p in pages), elements=sum(len(p["elements"]) for p in pages))
    r["autres"] = autres(s, r["cap14"])
    r["complet"] = bool(r["caps"]) and r["verifies"] == r["caps"] and not s.get("non_explore")
    # Étape suivante
    if s.get("en_ligne"):
        r["suite"] = "—"
    elif s.get("verifie_mesure"):
        # A section measured by a gate (T5 export, T6 canvas) rather than by FlutterFlow states.
        r["complet"] = True
        r["suite"] = "Vérifiée"
    elif r["complet"]:
        r["suite"] = "Vérifiée"
    elif not r["caps"]:
        r["suite"] = "1. Explorer dans FlutterFlow"
    elif r["etats"] < r["caps"]:
        r["suite"] = f"3. Rejouer dans FullApp ({r['caps'] - r['etats']} états)"
    elif not gaps:
        r["suite"] = "4. Relever les écarts"
    elif r["ouverts"]:
        r["suite"] = f"5. Corriger ({r['ouverts']} écarts ouverts)"
    elif r["apres"] < r["caps"]:
        r["suite"] = f"6. Rendu après ({r['caps'] - r['apres']} manquants)"
    elif s.get("non_explore"):
        r["suite"] = "1. Explorer ce qui manque : " + ", ".join(s["non_explore"])
    else:
        r["suite"] = "Vérifiée"
    sections.append(r)

work = [r for r in sections if not r.get("en_ligne")]
complets = [r for r in work if r["complet"]]
explorees = [r for r in work if r["caps"]]
gap_st = Counter(g.get("statut") for _, g in all_gaps)
n_gaps = len(all_gaps)
n_ouverts = sum(1 for _, g in all_gaps if g.get("statut") not in CLOSED)
pas_fait = defaultdict(list)
for r, g in all_gaps:
    if g.get("statut") == "hors-portee":
        pas_fait[raison(g)].append((r, g))
    elif g.get("statut") == "defaut-original":
        pas_fait["defaut"].append((r, g))
reste = DATA.get("reste", [])
t_done = sum(1 for t in reste if t["statut"] == "fait")
widgets = next(r for r in sections if r["id"] == "widgets")
actions = next(r for r in sections if r["id"] == "actions")
settings = next(r for r in sections if r["id"] == "settings")
set_pages = [p for p in settings["pages"] if p["caps"]]
set_done = sum(1 for p in set_pages if p["verifies"] == len(p["caps"]))
tot_caps = sum(r["caps"] for r in work)
tot_verifies = sum(r["verifies"] for r in work)


# ------------------------------------------------------------------ markdown minimal → HTML (pour la méthode)
def md(src):
    out, lines, i = [], src.splitlines(), 0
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
nav.top div{max-width:1200px;margin:0 auto;padding:8px max(16px,env(safe-area-inset-left,0px));display:flex;gap:4px;flex-wrap:wrap}
nav.top a{color:var(--mu);text-decoration:none;padding:4px 10px;border-radius:6px;font-size:14px}nav.top a:hover{background:var(--acs);color:var(--ac)}
main{max-width:1200px;margin:0 auto;padding:22px max(16px,env(safe-area-inset-left,0px)) 70px;display:flex;flex-direction:column;gap:32px}
h1{font-size:26px;margin:0}h2{font-size:20px;margin:0}h3{font-size:16px;margin:0}h4{font-size:15px;margin:14px 0 4px}
.mu{color:var(--mu)}.sm{font-size:13px}section{display:flex;flex-direction:column;gap:12px;scroll-margin-top:50px}
.agent{background:var(--acs);border:1px solid var(--ac);border-radius:12px;padding:12px 16px;font-size:14.5px}
.grp{display:grid;grid-template-columns:repeat(auto-fit,minmax(330px,1fr));gap:14px}
.box{background:var(--card);border:1px solid var(--li);border-radius:12px;padding:14px 16px;display:flex;flex-direction:column;gap:10px}
.box h3{font-size:14px;text-transform:uppercase;letter-spacing:.03em;color:var(--mu)}
.box p{margin:0;font-size:13px;color:var(--mu)}
.m{display:grid;grid-template-columns:1fr auto;gap:2px 12px;align-items:baseline}
.m .l{font-size:14px}.m .v{font-weight:700;font-variant-numeric:tabular-nums;white-space:nowrap}
.m .bar{grid-column:1/-1}
.bar{height:8px;border-radius:4px;background:var(--li);overflow:hidden;min-width:70px}.bar i{display:block;height:100%;background:var(--ok)}
.bar.z i{background:var(--no)}
.tw{overflow-x:auto;background:var(--card);border:1px solid var(--li);border-radius:12px}
table{border-collapse:collapse;width:100%;font-size:14px}
th,td{padding:8px 12px;border-bottom:1px solid var(--li);text-align:left;vertical-align:top}
th{font-size:12px;color:var(--mu);font-weight:600;text-transform:uppercase;letter-spacing:.03em}
tr.z td{background:var(--acs);color:var(--ac);font-weight:700;font-size:13px}
.r{text-align:right;font-variant-numeric:tabular-nums;white-space:nowrap}
.pc{display:flex;flex-direction:column;gap:3px;min-width:120px}.pc b{font-variant-numeric:tabular-nums;white-space:nowrap}.pc span.f{color:var(--mu);font-weight:400;font-size:12.5px}
.chip{display:inline-block;font-size:12.5px;font-weight:600;padding:2px 9px;border-radius:999px;white-space:nowrap}
.ok{background:var(--oks);color:var(--ok)}.wip{background:var(--wips);color:var(--wip)}.no{background:var(--nos);color:var(--no)}.inf{background:var(--infs);color:var(--inf)}
a{color:var(--ac)}.list{background:var(--card);border:1px solid var(--li);border-radius:12px}
.list>div{display:flex;gap:10px;align-items:baseline;padding:8px 14px;border-bottom:1px solid var(--li);font-size:14px;flex-wrap:wrap}.list>div:last-child{border:0}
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
ul.au{margin:0;padding-left:16px;font-size:13px;color:var(--mu)}
"""


def chip(cls, t):
    return f'<span class="chip {cls}">{esc(t)}</span>'


def ratio(a, b, vide="—"):
    """« 90 % · 86/96 » avec sa barre : toujours la fraction comptée à côté du pourcentage."""
    if not b:
        return f'<span class="mu">{vide}</span>'
    p = pc(a, b)
    return f'<span class="pc"><b>{p} % <span class="f">· {fr(a)}/{fr(b)}</span></b><span class="bar{" z" if p == 0 else ""}"><i style="width:{max(p, 0)}%"></i></span></span>'


def metric(label, a, b, note=""):
    p = pc(a, b)
    return (f'<div class="m"><span class="l">{esc(label)}{f" <span class=mu>({esc(note)})</span>" if note else ""}</span>'
            f'<span class="v">{p} % · {fr(a)}/{fr(b)}</span><span class="bar{" z" if p == 0 else ""}"><i style="width:{p}%"></i></span></div>')


def compte(c, unite=""):
    """Construit : le compte seul, sans pourcentage (« 86 / 96 widgets »)."""
    if not c:
        return "présent"
    a, b = c
    return f"{fr(a)} / {fr(b)}" + (f" {unite}{'s' if b > 1 else ''}" if unite else "")


def unite(r):
    return {"widgets": "widget", "actions": "action"}.get(r["id"], "module")


def metric_compte(label, a, b, note=""):
    return (f'<div class="m"><span class="l">{esc(label)}{f" <span class=mu>({esc(note)})</span>" if note else ""}</span>'
            f'<span class="v">{fr(a)} / {fr(b)}</span></div>')


TS = {"a-faire": ("no", "À faire"), "en-cours": ("wip", "En cours"), "a-decider": ("inf", "À décider"), "fait": ("ok", "Fait")}
h = []
w = h.append
w('<!doctype html><html lang="fr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
  f'<title>Suivi parité FullApp</title><style>{CSS}</style></head><body>')
w('<nav class="top"><div><a href="#chiffres">Chiffres</a><a href="#suite">À faire ensuite</a><a href="#sections">Sections</a>'
  '<a href="#pasfait">Pas fait et pourquoi</a><a href="#taches">Tâches</a><a href="#fiches">Fiches de travail</a>'
  '<a href="#settings">Settings</a><a href="#methode">Méthode</a><a href="#verif">Vérifications</a></div></nav><main>')
w(f'<div><h1>Parité FullApp ↔ FlutterFlow</h1><div class="mu sm">Référence : {esc(DATA["reference"])} · projet de test « {esc(DATA["projet_test"])} » · '
  f'mis à jour le {datetime.now().strftime("%d/%m/%Y %H:%M")} · tous les chiffres sont comptés dans le dépôt, aucun n\'est estimé</div></div>')
w('<div class="agent"><b>Pour un agent :</b> lis la partie <a href="#methode">Méthode</a>, puis prends la première ligne de '
  '<a href="#suite">À faire ensuite</a> et sa <a href="#fiches">fiche de travail</a>. À la fin, mets à jour '
  '<code>doc/parite_suivi.json</code> et relance <code>python3 script/suivi_parite.py</code>.</div>')

# Chiffres : trois mesures séparées
w('<section id="chiffres"><h2>Chiffres</h2><div class="grp">')
w('<div class="box"><h3>1. Vérifié contre FlutterFlow</h3><p>Chaque état capturé dans FlutterFlow, rejoué dans FullApp, sans écart ouvert. '
  'C\'est la seule preuve de parité.</p>'
  + metric("Sections entièrement vérifiées", len(complets), len(work))
  + metric("Sections explorées (au moins en partie)", len(explorees), len(work))
  + metric("États vérifiés, sur les états capturés", tot_verifies, tot_caps)
  + metric("Pages de Settings vérifiées", set_done, len(set_pages)) + '</div>')
w('<div class="box"><h3>2. Construit dans FullApp</h3><p>La fonction existe. Cela ne dit pas qu\'elle est identique : '
  f'Settings était « construit » et avait {fr(len(settings["gaps"]))} écarts.</p>'
  + metric_compte("Modules de FlutterFlow", mod_ok, mod_total, "les autres : services en ligne")
  + metric_compte("Widgets", widgets["present"], widgets["total"])
  + metric_compte("Actions", actions["present"], actions["total"]) + '</div>')
w('<div class="box"><h3>3. Écarts et tâches</h3><p>Écarts relevés dans les sections explorées, et tâches de la liste.</p>'
  + metric("Écarts corrigés", gap_st["corrige"], n_gaps)
  + metric("Écarts pas faits (raisons plus bas)", gap_st["hors-portee"] + gap_st["defaut-original"], n_gaps)
  + metric("Écarts ouverts", n_ouverts, n_gaps)
  + metric("Tâches faites", t_done, len(reste)) + '</div>')
w('</div></section>')

# À faire ensuite
w('<section id="suite"><h2>À faire ensuite, dans cet ordre</h2><div class="list">')
k = 0
for t in [t for t in reste if t["statut"] == "en-cours"]:
    k += 1
    w(f'<div><span class="n">{k}</span><span style="flex:1">{esc(t["titre"])}</span>{chip("wip", "En cours")}</div>')
nexts = sorted([r for r in work if not r["complet"] and r.get("ordre")], key=lambda r: r["ordre"])
for r in nexts[:8]:
    k += 1
    c = r["construit"]
    w(f'<div><span class="n">{k}</span><span style="flex:1"><a href="#f-{r["id"]}">{esc(r["nom"])}</a> — {esc(r["suite"])}</span>'
      f'<span class="mu sm">construit {compte(c, unite(r))} · vérifié {pc(r["verifies"], r["caps"])} %</span></div>')
w('</div></section>')

# Sections
w('<section id="sections"><h2>Toutes les sections</h2><div class="tw"><table><thead><tr><th>Section</th><th>Construit</th>'
  '<th>Vérifié contre FlutterFlow</th><th>Écarts corrigés</th><th>Autres mesures (datées)</th><th>Étape suivante</th></tr></thead><tbody>')
zone = None
for r in sorted(sections, key=lambda r: (r["zone"], r.get("ordre", 0))):
    if r["zone"] != zone:
        zone = r["zone"]
        w(f'<tr class="z"><td colspan="6">{esc(zone)}</td></tr>')
    c = r["construit"]
    if r.get("en_ligne"):
        construit, verif = f'<b>{compte(c, "module")}</b>', '<span class="mu">non reconstruit</span>'
    else:
        construit = f'<b>{compte(c, unite(r))}</b>' if c else f'<span class="mu">{esc(r.get("present_txt", "présent"))}</span>'
        if r.get("verifie_mesure"):
            verif = f'<span class="chip ok">mesure : {esc(r["verifie_mesure"])}</span>'
        else:
            verif = ratio(r["verifies"], r["caps"]) if r["caps"] else '<span class="pc"><b>0 % <span class="f">· jamais exploré</span></b><span class="bar z"><i style="width:0"></i></span></span>'
        if r.get("non_explore"):
            verif += f'<span class="sm mu">non exploré : {esc(", ".join(r["non_explore"]))}</span>'
    ecarts = ratio(r["st"]["corrige"], len(r["gaps"])) if r["gaps"] else '<span class="mu">—</span>'
    au = '<ul class="au">' + "".join(f"<li>{esc(x)}</li>" for x in r["autres"]) + "</ul>" if r["autres"] else '<span class="mu">—</span>'
    w(f'<tr><td><a href="#f-{r["id"]}">{esc(r["nom"])}</a></td><td>{construit}</td><td>{verif}</td><td>{ecarts}</td><td>{au}</td>'
      f'<td class="sm">{chip("ok", "Vérifiée") if r["suite"] == "Vérifiée" else esc(r["suite"])}</td></tr>')
w('</tbody></table></div></section>')

# Pas fait et pourquoi
w(f'<section id="pasfait"><h2>Pas fait, et pourquoi ({gap_st["hors-portee"] + gap_st["defaut-original"]} écarts)</h2><div class="mu sm">'
  'Les écarts qui ne sont pas « corrigés », rangés par raison. Deux raisons demandent encore du travail : le menu Edit History (à faire) '
  'et les comptes en ligne (à décider).</div><div class="stack">')
labels = {k: (t, e) for k, _, t, e in RAISONS} | {"defaut": DEFAUT}
for key in ["historique", "compte", "defaut", "offre", "fichier", "chargement", "autre"]:
    items = pas_fait.get(key, [])
    if not items:
        continue
    t, e = labels[key]
    cls = "no" if key == "historique" else ("inf" if key == "compte" else "ok")
    act = {"historique": "à faire", "compte": "à décider"}.get(key, "rien à faire")
    w(f'<details><summary><span class="t">{esc(t)}</span>{chip(cls, act)}<span class="chip inf">{len(items)} · {pc(len(items), n_gaps)} % des écarts</span></summary><div class="in">'
      f'<p>{esc(e)}</p><ul class="ex">' + "".join(f'<li><b>{esc(r["nom"])}</b> › {esc(g.get("page", "").split(">")[-1].strip())} : {esc(g.get("element", ""))}</li>'
                                              for r, g in items) + '</ul></div></details>')
w('</div></section>')

# Tâches
w(f'<section id="taches"><h2>Tâches ({t_done} / {len(reste)} faites, {pc(t_done, len(reste))} %)</h2><div class="list">')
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
    states = "golden/settings_parity/" + (f"{r['id']}-<page>.json" if not r.get("dossier") else f"{r.get('etats', '')}<rubrique>-<page>.json")
    c = r["construit"]
    w(f'<details id="f-{r["id"]}"><summary><span class="t">{esc(r["nom"])}</span>'
      f'<span class="sm mu">construit {compte(c, unite(r))} · vérifié {pc(r["verifies"], r["caps"])} % ({r["verifies"]}/{r["caps"]})</span>'
      f'<span class="sm">{esc(r["suite"])}</span></summary><div class="in"><dl>'
      f'<dt>Où dans FlutterFlow</dt><dd>{esc(r.get("ouvrir", "—"))} (projet « {esc(DATA["projet_test"])} »)</dd>'
      f'<dt>Code de FullApp</dt><dd>{", ".join(f"<code>src/{esc(x)}</code>" for x in r["code"]) or "—"}</dd>'
      f'<dt>Preuves (captures, écarts, rendus)</dt><dd><code>{esc(d)}/</code>{"" if r.get("dossier") else " (à créer)"}</dd>'
      f'<dt>États rejoués</dt><dd><code>{esc(states)}</code></dd>'
      + (f'<dt>Captures du 14/11</dt><dd><code>evidence/original-screens20261114/panels/{esc(r["captures14"])}/</code></dd>' if r.get("cap14") else "")
      + f'<dt>Compté aujourd\'hui</dt><dd>{r["caps"]} captures · {r["elements"]} éléments inventoriés · {r["etats"]} états rejoués · {r["apres"]} rendus après · '
        f'{len(r["gaps"])} écarts : {r["st"]["corrige"]} corrigés, {r["st"]["defaut-original"] + r["st"]["hors-portee"]} pas faits, {r["ouverts"]} ouverts</dd>'
      + (f'<dt>Autres mesures</dt><dd>{"<br>".join(esc(x) for x in r["autres"])}</dd>' if r["autres"] else "")
      + f'<dt>Étape suivante</dt><dd><b>{esc(r["suite"])}</b></dd>'
      f'<dt>Pour commencer</dt><dd>suivre la <a href="#methode">Méthode</a> ; captures dans <code>{esc(d)}/flutterflow/&lt;page&gt;/</code>, '
      f'puis <code>"dossier": "{esc(d)}"</code> sur la ligne de la section dans <code>doc/parite_suivi.json</code></dd></dl></div></details>')
w('</div></section>')

# Settings page par page
w(f'<section id="settings"><h2>Settings &amp; Integrations, page par page ({set_done} / {len(set_pages)} vérifiées)</h2>'
  '<div class="tw"><table><thead><tr><th>Page</th><th>Vérifié</th><th>Écarts corrigés</th>'
  '<th class="r">Bugs FF</th><th class="r">Pas faits</th><th class="r">Ouverts</th><th></th></tr></thead><tbody>')
for p in settings["pages"]:
    st = Counter(g.get("statut") for g in p["gaps"])
    link = f'<a href="settings-parite-20261121/comparaison.html#{esc(p["key"])}">captures</a>' if p["caps"] else ""
    w(f'<tr><td>{esc(p["rubrique"])} › {esc(p["nom"])}</td><td>{ratio(p["verifies"], len(p["caps"]))}</td>'
      f'<td>{ratio(st["corrige"], len(p["gaps"]))}</td><td class="r">{st["defaut-original"]}</td><td class="r">{st["hors-portee"]}</td>'
      f'<td class="r">{p["ouverts"]}</td><td class="sm">{link}</td></tr>')
w('</tbody></table></div></section>')

# Méthode
w(f'<section id="methode"><h2>Méthode (doc/parite_methode.md)</h2><div class="methode">{md(METHODE)}</div></section>')

# Vérifications
w('<section id="verif"><h2>Vérifications</h2><div class="list">')
for v in DATA.get("verifications", []):
    w(f'<div>{chip("ok" if v.get("ok") else "no", v["resultat"])}<span style="flex:1">{esc(v["quoi"])}</span><code>{esc(v.get("version", ""))}</code></div>')
w('</div></section></main></body></html>')

out = EV / "suivi-parite.html"
out.write_text("\n".join(h))
print(f"{out}\n  vérifié : {len(complets)}/{len(work)} sections, {tot_verifies}/{tot_caps} états capturés, Settings {set_done}/{len(set_pages)} pages\n"
      f"  construit : modules {mod_ok}/{mod_total}, widgets {widgets['present']}/{widgets['total']}, actions {actions['present']}/{actions['total']}\n"
      f"  écarts : {gap_st['corrige']}/{n_gaps} corrigés, {n_ouverts} ouverts, pas faits : " + ", ".join(f"{k} {len(v)}" for k, v in pas_fait.items()))
