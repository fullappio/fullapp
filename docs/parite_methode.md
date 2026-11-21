# Méthode de parité FullApp ↔ FlutterFlow (pour un agent)

Le but : une section de FullApp est **terminée** quand chaque état de la même section dans FlutterFlow Studio
(7.2.44) a été capturé, rejoué dans FullApp, comparé, et qu'il ne reste **aucun écart ouvert**. La méthode a été
appliquée de bout en bout à Settings & Integrations (35 pages, 1 450 états) : c'est le modèle à suivre.

## Où sont les choses

| Quoi | Où |
|---|---|
| Liste des sections, tâches, vérifications (à tenir à jour) | `docs/parite_suivi.json` |
| Page de suivi (générée) | `evidence/suivi-parite.html` ← `python3 scripts/suivi_parite.py` |
| Preuves d'une section (hors git) | `evidence/parite/<id>/` sur le Mac, copie sur mabzawork `/home/mabza/parite/<id>/` |
| … captures FlutterFlow | `evidence/parite/<id>/flutterflow/<page>/NN-etat.png` + `.txt` (OCR) + `inventory.json` |
| … rendus FullApp | `evidence/parite/<id>/fullapp/avant/…` et `…/apres/…`, mêmes noms que les captures |
| … écarts | `evidence/parite/<id>/ecarts/<page>.json` |
| États rejoués dans FullApp (dans git) | `golden/settings_parity/<id>-<page>.json` |
| Modèle complet (Settings) | `evidence/settings-parite-20261121/` (captures, inventaires, écarts, rendus) |
| Outils FlutterFlow (Mac) | `evidence/settings-parite-20261121/tools/ff` et `probe`, mode d'emploi dans `METHODE.md` à côté |
| Outil de rendu FullApp | `fullapp --audit <dossier> --settings-parity [--only <motif>]`, doc `OUTIL.md` (même dossier) |
| Règles du dépôt | `AGENTS.md`, `PLAN_CODE_PROPRE.md` |
| Comparaison partielle du 14/11 (FlutterFlow 7.2.41) | `evidence/original-screens20261114/panels/<NN-section>/` et `RAPPORT.md` |

## Étape 1 — Explorer la section dans FlutterFlow (sur le Mac, écran partagé : un seul agent à la fois)

- FlutterFlow Studio de bureau, fenêtre 1600×1000, **projet de test « mytesta » uniquement** (jamais VocoStar ni un
  autre projet).
- Lire `evidence/settings-parite-20261121/METHODE.md` : outils `ff` (clic, survol, défilement, capture, coller) et
  `probe` (capture + textes apparus), et les pièges (coller au lieu de taper, quitter un champ sans Entrée, ne pas
  cliquer Docs/Tutorial, pas de nombre géant).
- Pour chaque page de la section : haut → bas, chaque onglet, chaque interrupteur allumé puis éteint, chaque liste et
  sous-menu jusqu'au dernier niveau, chaque dialogue ouvert puis annulé, chaque infobulle, chaque validation (vide,
  invalide, trop long). Une capture par état : `NN-etat.png`, noms en français avec des tirets.
- Interdit : publier, déployer, acheter, inviter, connecter un vrai compte, saisir une vraie clé, supprimer ce qui
  existait. Remettre chaque réglage à sa valeur d'origine.

## Étape 2 — Inventorier

`inventory.json` dans le dossier de chaque page, au format de
`evidence/settings-parite-20261121/flutterflow/01-general/01-app-details/inventory.json` : pour chaque élément, son
chemin, son type, son libellé exact, sa valeur par défaut, ses options, son infobulle, ce qui le fait apparaître, ses
validations et sa capture.

## Étape 3 — Rejouer chaque état dans FullApp

- Un fichier d'états `golden/settings_parity/<id>-<page>.json` : un état par capture, **même nom**, avec les gestes qui
  reproduisent le même moment (voir `OUTIL.md` : `click`, `hover`, `scroll`, `type`, `key`, `project`…).
- Si la section n'est pas une page de réglages (palette, arbre, canevas, panneau de droite…), étendre d'abord l'outil
  (`src/settings_parity.rs`) pour qu'un état puisse ouvrir cette vue ; l'audit sait déjà ouvrir ces vues
  (`src/audit.rs`, `src/panel_parity.rs`). Déjà fait : `"panel": "explorer"` (l'éditeur sur une page, File Explorer &
  Widget Tree ouvert) avec `project.page_title`, `project.folders`, `project.open`, `project.children` (voir `OUTIL.md`).
- `--only` compare aussi le nom du fichier d'états : `--only explorer-` rend toute une section.
- Rendu « avant » (code de départ) : `fullapp --audit evidence/parite/<id>/fullapp/avant --settings-parity --only <id>-`.

## Étape 4 — Relever les écarts

Comparer chaque paire (ouvrir les deux images ; l'OCR peut se tromper). Chaque écart va dans
`evidence/parite/<id>/ecarts/<page>.json` :

```json
[{"id": "palette-01", "page": "Widget Palette", "element": "Onglet Templates", "capture": "palette/01-onglets/04-templates",
  "type": "manquant | en-trop | libelle | ordre | visuel | cache | infobulle | validation | comportement | export",
  "flutterflow": "ce que fait l'original", "fullapp": "ce que fait FullApp avant",
  "statut": "ouvert | corrige | defaut-original | hors-portee", "correction": "ce qui a été changé", "preuve": "fullapp/apres/…png"}]
```

- `defaut-original` : un bug de FlutterFlow (plantage, saisie ignorée…) ; FullApp garde l'apparence mais se comporte
  correctement.
- `hors-portee` : seulement un vrai service externe (compte, paiement, publication) ; l'interface reste identique.

## Étape 5 — Corriger

- Travail lourd sur mabzawork (`ssh mabza@mabzawork`, dépôt `/home/mabza/.t3/projects/uncode/app`), un worktree par
  agent, `CARGO_INCREMENTAL=0`, `source ~/.cargo/env`.
- Corriger chaque écart : apparence (mêmes textes, ordre, tailles, couleurs, polices : constantes de
  `src/setup_kit.rs`), champs cachés, validations, enregistrement et relecture, **effet sur le code Flutter exporté**.
- Le produit s'appelle FullApp : là où FlutterFlow écrit son propre nom, FullApp écrit « FullApp ».
- Commits en français, **sans aucune attribution à une IA**.

## Étape 6 — Vérifier

- Rendu « après » : `fullapp --audit evidence/parite/<id>/fullapp/apres --settings-parity --only <id>` → 0 échec, et
  chaque paire correspond.
- `cargo test` complet, `cargo build --release`, `golden/export.sh` sur le Mac (0 erreur nouvelle de `flutter analyze`).
- Fusion dans `main`, worktree et branche supprimés, `scripts/menage.sh`.

## Étape 7 — Mettre à jour le suivi

1. Dans `docs/parite_suivi.json`, la section : `"dossier": "evidence/parite/<id>"` et `"etats": "<id>-"` (préfixe des
   fichiers d'états) dès que l'exploration commence ; les chiffres viennent ensuite tout seuls des fichiers.
2. Une tâche du « Reste à faire » : passer son `statut` à `en-cours`, puis `fait`.
3. `python3 scripts/suivi_parite.py` puis commit de `docs/parite_suivi.json`.

## Terminé, c'est

Toutes les captures de la section ont leur état rejoué et leur rendu « après », tous les écarts sont fermés
(`corrige`, `defaut-original` ou `hors-portee` justifié), les tests et l'export passent, tout est dans `main`.
