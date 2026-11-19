#!/usr/bin/env python3
"""Pages du corpus écrites « de zéro » par un agent réel (PLAN_CODE_PROPRE.md, phase 0) : combien passent du premier coup.

    FLOWCRAFT_CORPUS_PROJECT=<scratch>/corpus.json cargo test write_the_corpus_project -- --ignored
    golden/dsl_flutter/agent_pages.py --bin <flowcraft-studio> --project <scratch>/corpus.json --out <scratch>/pages [--jobs 5]

Pour chaque demande (dossier <out>/<n>/, qui ne doit pas exister) :
  1. `flowcraft-studio --prepare-agent <out>/<n>/ws --project <corpus.json>` : le dossier d'un tour d'AI Builder
     (AGENTS.md / CLAUDE.md, flowcraft/dsl/README.md, FORMATS.md…), sur le projet que le corpus suppose ;
  2. `claude -p` avec la demande : l'agent lit ce qu'il veut (Read, Glob, Grep) et écrit la page une seule fois
     (Write) ; ni commande, ni outil MCP, ni contrôle : c'est le premier jet qu'on mesure ;
  3. `flowcraft-studio --check-dart` sur ce fichier -> check.txt, et le fichier copié en <out>/<fichier>.dart.
Les fichiers sont ensuite ajoutés au corpus tels quels (33_… à 42_…) ; `cargo test flutter_corpus` les relit.
"""
import argparse
import concurrent.futures
import json
import subprocess
from pathlib import Path

PAGES = [
    ("33_recipe.dart", "Crée une page RecipePage (route /recipe) : une grande photo de la recette, le titre, la durée et le nombre de personnes avec des icônes, la liste des ingrédients, et un bouton « Ajouter aux favoris » qui ajoute 'Tarte aux pommes' à la liste favorites de l'état de l'app et affiche un message."),
    ("34_chat.dart", "Crée une page ChatPage : une barre d'application avec le nom du contact et son avatar, une liste de 6 messages en bulles (à gauche ceux reçus, à droite ceux envoyés, de couleurs différentes), et en bas un champ de saisie avec un bouton d'envoi."),
    ("35_player.dart", "Crée une page PlayerPage de lecteur de musique : pochette aux coins arrondis, titre et artiste, une barre de progression réglable, et les boutons précédent, lecture et suivant."),
    ("36_booking.dart", "Crée une page BookingPage pour réserver une table : nombre de personnes (liste déroulante de 1 à 6), un champ pour une remarque, une case « Terrasse », et un bouton « Réserver » qui affiche « Réservation envoyée » puis revient à l'accueil."),
    ("37_weather.dart", "Crée une page WeatherPage : la ville, la température en très grand, une icône de soleil, puis une rangée de 5 cartes pour les prévisions des jours suivants."),
    ("38_orders.dart", "Crée une page OrdersPage avec l'historique des commandes : 4 cartes avec le numéro, la date, le montant et un badge de statut coloré (Livrée, En cours, Annulée) ; toucher une carte ouvre ProductDetailPage."),
    ("39_stats.dart", "Crée une page StatsPage de suivi sportif : 3 indicateurs en haut (pas, calories, minutes) dans des tuiles colorées, des barres de progression vers les objectifs du jour, et un bouton flottant pour ajouter une activité."),
    ("40_event.dart", "Crée une page EventPage pour un concert : une image, la date et le lieu, une description, et un bouton « S'inscrire » qui ouvre https://example.com/tickets."),
    ("41_plans.dart", "Crée une page PlansPage avec trois offres d'abonnement (Gratuit, Pro, Équipe) en cartes avec leur prix et leurs avantages ; l'offre Pro est mise en avant ; le bouton de chaque offre envoie une requête POST à https://api.example.com/subscribe avec l'offre choisie, puis affiche un message."),
    ("42_support.dart", "Crée une page SupportPage : un champ e-mail, un champ message sur plusieurs lignes, un bouton « Envoyer » qui enregistre l'e-mail dans userName de l'état de l'app et affiche « Message envoyé », et un lien pour appeler le support au 01 23 45 67 89."),
]

RULE = ("\n\nÉcris cette nouvelle page dans flowcraft/dsl/pages/{file}, en une seule fois. Ne lance aucune commande, "
        "aucun contrôle ni outil MCP : écris seulement le fichier (il est vérifié ensuite).")


def run(n, file, request, bin_, project, out):
    d = out / str(n)
    d.mkdir(parents=True)
    ws = d / "ws"
    prep = subprocess.run([bin_, "--prepare-agent", str(ws), "--project", str(project)], capture_output=True, text=True)
    if prep.returncode != 0:
        return file, "prepare: " + prep.stderr
    prompt = request + RULE.format(file=file)
    args = ["claude", "-p", prompt, "--output-format", "stream-json", "--verbose", "--strict-mcp-config",
            "--permission-mode", "acceptEdits", "--permission-prompts", "none",
            "--setting-sources", "project,local", "--disable-slash-commands", "--no-session-persistence",
            "--allowedTools", "Read", "Glob", "Grep", "Write", "--disallowedTools", "Bash", "Edit", "WebFetch", "WebSearch"]
    with open(d / "stream.jsonl", "w") as so, open(d / "stderr.txt", "w") as se:
        subprocess.run(args, cwd=ws, stdout=so, stderr=se, stdin=subprocess.DEVNULL, timeout=900)
    page = ws / "flowcraft/dsl/pages" / file
    if not page.exists():
        return file, "no file written"
    (out / file).write_text(page.read_text())
    check = subprocess.run([bin_, "--check-dart", str(page)], cwd=ws, capture_output=True, text=True)
    (d / "check.txt").write_text(check.stdout + check.stderr)
    return file, "OK" if check.returncode == 0 else check.stdout.strip().splitlines()[0]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True)
    ap.add_argument("--project", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--jobs", type=int, default=5)
    a = ap.parse_args()
    out = Path(a.out).resolve()
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        for file, result in ex.map(lambda r: run(r[0] + 1, r[1][0], r[1][1], a.bin, Path(a.project).resolve(), out), enumerate(PAGES)):
            print(f"{file}: {result}", flush=True)
    print(json.dumps({"written": len(list(out.glob("*.dart")))}))


if __name__ == "__main__":
    main()
