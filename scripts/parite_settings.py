#!/usr/bin/env python3
"""Parité « Settings & Integrations » : la page de comparaison des captures.

    python3 scripts/parite_settings.py [$E]

$E (par défaut la variable d'environnement E, sinon evidence/settings-parite-20261121) contient :
  flutterflow/<rubrique>/<page>/NN-etat.png + inventory.json   (l'original)
  fullapp/avant/<rubrique>/<page>/NN-etat.png                    (FullApp avant les corrections)
  fullapp/apres/<rubrique>/<page>/NN-etat.png                    (FullApp après)
  ecarts/<rubrique>-<page>.json                                  (les écarts relevés)

Écrit $E/comparaison.html (images en taille réelle), $E/vignettes/… (JPEG de 800 de large) et
$E/comparaison-legere.html (seulement les vignettes). Python 3 standard ; les vignettes viennent de Pillow s'il est
installé, sinon de `fullapp --vignettes` (binaire trouvé par $FULLAPP ou dans target/), sinon de `sips` (macOS).
"""
import html
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

SOURCES = [("flutterflow", "FlutterFlow"), ("fullapp/avant", "FullApp avant"), ("fullapp/apres", "FullApp après")]
WIDTH = 800


def esc(s):
    return html.escape(str(s if s is not None else ""))


def load_json(path, default):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        if path.exists():
            print(f"illisible : {path} ({e})", file=sys.stderr)
        return default


def pages(root):
    """(rubrique, page) des dossiers de l'original, dans l'ordre de la colonne."""
    out = []
    for rub in sorted(p for p in (root / "flutterflow").iterdir() if p.is_dir()):
        for page in sorted(p for p in rub.iterdir() if p.is_dir()):
            out.append((rub.name, page.name))
        if any(rub.glob("*.png")):
            out.append((rub.name, None))
    return out


def captures(root, rub, page):
    """Les états d'une page : les noms de capture de l'original, plus ceux que seul FullApp a rendus."""
    names = set()
    for src, _ in SOURCES:
        folder = root / src / rub / (page or "")
        if folder.is_dir():
            names.update(p.stem for p in folder.glob("*.png"))
    return sorted(names)


def fullapp_binary():
    env = os.environ.get("FULLAPP")
    if env and Path(env).exists():
        return env
    here = Path(__file__).resolve().parent.parent
    for profile in ("release", "debug"):
        b = here / "target" / profile / "fullapp"
        if b.exists():
            return str(b)
    return shutil.which("fullapp")


def make_vignettes(jobs):
    """jobs : [(source.png, vignette.jpg)] — seulement ceux à refaire."""
    if not jobs:
        return
    try:
        from PIL import Image  # type: ignore
        for src, dst in jobs:
            dst.parent.mkdir(parents=True, exist_ok=True)
            with Image.open(src) as im:
                h = max(1, round(im.height * WIDTH / im.width))
                im.convert("RGB").resize((WIDTH, h), Image.LANCZOS).save(dst, "JPEG", quality=82)
        return
    except ImportError:
        pass
    binary = fullapp_binary()
    if binary:
        lines = "".join(f"{s}\t{d}\n" for s, d in jobs)
        r = subprocess.run([binary, "--vignettes", str(WIDTH)], input=lines, text=True, capture_output=True)
        if r.returncode == 0:
            return
        print(f"fullapp --vignettes a échoué : {r.stderr.strip()}", file=sys.stderr)
    if shutil.which("sips"):
        for src, dst in jobs:
            dst.parent.mkdir(parents=True, exist_ok=True)
            subprocess.run(["sips", "-s", "format", "jpeg", "--resampleWidth", str(WIDTH), str(src), "--out", str(dst)],
                           capture_output=True)
        return
    print("pas de vignettes : ni Pillow, ni fullapp, ni sips", file=sys.stderr)


STYLE = """
:root{color-scheme:dark;--bg:#111214;--panel:#1a1c20;--line:#2c2f36;--text:#e8e8ea;--muted:#9a9ca3;--ok:#3fb950;--ko:#f85149;--warn:#d29922;--accent:#6c63ff}
body{background:var(--bg);color:var(--text);font:14px/1.45 system-ui,-apple-system,sans-serif;margin:0 16px 48px}
h1{font-size:22px;margin:20px 0 4px}h2{font-size:18px;margin:36px 0 8px;border-bottom:1px solid var(--line);padding-bottom:6px}
h3{font-size:16px;margin:28px 0 8px}
.kpis{display:flex;gap:16px;flex-wrap:wrap;margin:16px 0}.kpi{background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:12px 18px;min-width:160px}
.kpi b{display:block;font-size:28px}.kpi span{color:var(--muted)}
.row{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:10px;margin:6px 0 4px}
figure{margin:0}figcaption{color:var(--muted);font-size:12px;margin-bottom:3px}
img{width:100%;border:1px solid var(--line);border-radius:4px;display:block}
.missing{aspect-ratio:16/10;border:1px dashed var(--line);border-radius:4px;display:flex;align-items:center;justify-content:center;color:var(--muted)}
.state{background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:10px 12px;margin:14px 0}
.state>.name{font-weight:600}
table{border-collapse:collapse;width:100%;margin:6px 0}td,th{border-bottom:1px solid var(--line);padding:4px 6px;text-align:left;vertical-align:top;font-size:13px}
th{color:var(--muted);font-weight:500}
.s-corrige{color:var(--ok)}.s-ouvert,.s-a-corriger{color:var(--ko)}.s-hors-portee{color:var(--warn)}
details summary{cursor:pointer;color:var(--muted)}
nav a{color:var(--text);margin-right:12px}
input{background:var(--panel);color:var(--text);border:1px solid var(--line);border-radius:6px;padding:8px;width:min(420px,100%)}
@media (max-width:700px){.row{grid-template-columns:1fr}}
"""


def gap_table(gaps):
    if not gaps:
        return ""
    rows = "".join(
        f"<tr><td>{esc(g.get('id'))}</td><td>{esc(g.get('element'))}</td><td>{esc(g.get('type'))}</td>"
        f"<td>{esc(g.get('flutterflow'))}</td><td>{esc(g.get('fullapp'))}</td>"
        f"<td class='s-{esc(g.get('statut', 'ouvert'))}'>{esc(g.get('statut', 'ouvert'))}</td>"
        f"<td>{esc(g.get('correction'))}</td><td>{esc(g.get('preuve'))}</td></tr>" for g in gaps)
    return ("<table><tr><th>id</th><th>élément</th><th>type</th><th>FlutterFlow</th><th>FullApp avant</th>"
            f"<th>statut</th><th>correction</th><th>preuve</th></tr>{rows}</table>")


def build(root):
    root = Path(root)
    vign_jobs = []
    total_elements = total_gaps = total_fixed = total_out = total_defect = total_states = 0
    nav = []
    body = {False: [], True: []}
    last_rub = None
    for rub, page in pages(root):
        key = f"{rub}-{page}" if page else rub
        folder = root / "flutterflow" / rub / (page or "")
        inv = load_json(folder / "inventory.json", {})
        elements = inv.get("elements", []) if isinstance(inv, dict) else []
        gaps = load_json(root / "ecarts" / f"{key}.json", None)
        if gaps is None and page:
            # A section-wide file (ecarts/07-barre-du-bas.json) holds the gaps of its only page.
            gaps = load_json(root / "ecarts" / f"{rub}.json", [])
        if not isinstance(gaps, list):
            gaps = []
        total_elements += len(elements)
        total_gaps += len(gaps)
        total_fixed += sum(1 for g in gaps if g.get("statut") == "corrige")
        total_out += sum(1 for g in gaps if g.get("statut") == "hors-portee")
        total_defect += sum(1 for g in gaps if g.get("statut") == "defaut-original")
        title = f"{inv.get('rubrique', rub)} › {inv.get('page', page or '')}" if inv else f"{rub} › {page or ''}"
        names = captures(root, rub, page)
        total_states += len(names)
        for light in (False, True):
            parts = body[light]
            if rub != last_rub:
                parts.append(f"<h2>{esc(rub)}</h2>")
            open_count = sum(1 for g in gaps if g.get("statut") not in ("corrige", "hors-portee", "defaut-original"))
            parts.append(f"<h3 id='{esc(key)}'>{esc(title)} — {len(names)} états, {len(elements)} éléments, "
                         f"{len(gaps)} écarts, {open_count} ouverts</h3>")
            if elements:
                rows = "".join(
                    f"<tr><td>{esc(e.get('chemin'))}</td><td>{esc(e.get('type'))}</td><td>{esc(e.get('libelle'))}</td>"
                    f"<td>{esc(e.get('defaut', ''))}</td><td>{esc(', '.join(map(str, e.get('options', []))))}</td>"
                    f"<td>{esc(e.get('infobulle', ''))}</td></tr>" for e in elements)
                parts.append(f"<details><summary>Inventaire ({len(elements)} éléments)</summary><table><tr><th>chemin</th>"
                             f"<th>type</th><th>libellé</th><th>défaut</th><th>options</th><th>infobulle</th></tr>{rows}</table></details>")
            loose = [g for g in gaps if not g.get("capture") or g.get("capture", "").split("/")[-1] not in names]
            if loose:
                parts.append(f"<details open><summary>Écarts sans état ({len(loose)})</summary>{gap_table(loose)}</details>")
            for name in names:
                cap = f"{rub}/{page}/{name}" if page else f"{rub}/{name}"
                figs = []
                for src, label in SOURCES:
                    png = root / src / f"{cap}.png"
                    if not png.exists():
                        figs.append(f"<figure><figcaption>{esc(label)}</figcaption><div class='missing'>absent</div></figure>")
                        continue
                    if light:
                        jpg = root / "vignettes" / src / f"{cap}.jpg"
                        if not jpg.exists() or jpg.stat().st_mtime < png.stat().st_mtime:
                            vign_jobs.append((png, jpg))
                        shown = jpg.relative_to(root).as_posix()
                    else:
                        shown = png.relative_to(root).as_posix()
                    figs.append(f"<figure><figcaption>{esc(label)}</figcaption><a href='{esc(png.relative_to(root).as_posix())}'>"
                                f"<img loading='lazy' src='{esc(shown)}' alt='{esc(label)} {esc(name)}'></a></figure>")
                mine = [g for g in gaps if g.get("capture", "").split("/")[-1] == name]
                parts.append(f"<div class='state' data-name='{esc(cap)}'><div class='name'>{esc(name)}</div>"
                             f"<div class='row'>{''.join(figs)}</div>{gap_table(mine)}</div>")
        nav.append(f"<a href='#{esc(key)}'>{esc(title)}</a>")
        last_rub = rub
    make_vignettes(vign_jobs)
    kpis = (f"<div class='kpis'><div class='kpi'><b>{total_elements}</b><span>éléments inventoriés</span></div>"
            f"<div class='kpi'><b>{total_gaps}</b><span>écarts trouvés</span></div>"
            f"<div class='kpi'><b>{total_fixed}</b><span>écarts corrigés</span></div>"
            f"<div class='kpi'><b>{total_defect}</b><span>défauts de l'original non reproduits</span></div>"
            f"<div class='kpi'><b>{total_out}</b><span>hors portée</span></div>"
            f"<div class='kpi'><b>{total_states}</b><span>états</span></div></div>")
    script = ("<script>document.querySelector('#f').oninput=e=>{const q=e.target.value.toLowerCase();"
              "document.querySelectorAll('.state').forEach(s=>s.hidden=q&&!s.dataset.name.toLowerCase().includes(q))}</script>")
    for light, name in ((False, "comparaison.html"), (True, "comparaison-legere.html")):
        other = "comparaison.html" if light else "comparaison-legere.html"
        page = (f"<!doctype html><html lang='fr'><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'>"
                f"<title>Parité des réglages</title><style>{STYLE}</style><h1>Parité « Settings &amp; Integrations »</h1>"
                f"<p>FlutterFlow | FullApp avant | FullApp après. <a href='{other}'>{'Images entières' if light else 'Version légère'}</a></p>"
                f"{kpis}<nav>{''.join(nav)}</nav><p><input id='f' placeholder='Filtrer les états…'></p>"
                f"{''.join(body[light])}{script}</html>")
        (root / name).write_text(page, encoding="utf-8")
    print(f"{root / 'comparaison.html'} : {total_elements} éléments, {total_gaps} écarts, {total_fixed} corrigés, "
          f"{total_defect} défauts de l'original, {total_out} hors portée, {total_states} états, {len(vign_jobs)} vignettes refaites")


if __name__ == "__main__":
    default = os.environ.get("E") or "evidence/settings-parite-20261121"
    build(sys.argv[1] if len(sys.argv) > 1 else default)
