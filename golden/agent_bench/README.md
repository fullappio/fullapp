# Banc d'essai IA (porte T7 de PLAN_MIGRATION.md)

Mesure ce que vaut l'agent sur le builder, avant et après chaque phase : réussite, essais ratés, temps et tokens.

## Méthode

1. Copier le projet indiqué (`golden/projects/<projet>.json`) dans un dossier neuf et l'ouvrir dans FullApp.
2. Envoyer la demande telle quelle dans AI Builder (même agent et même modèle pour tous les passages).
3. Relever dans `results/<date>-<phase>.md` :
   - **réussite** : 2 = fait et juste, 1 = fait en partie, 0 = échec ;
   - **essais ratés** : vérifications ou appels d'outil refusés avant la réussite ;
   - **temps** du tour et **tokens** (entrée + sortie) indiqués par l'agent ;
   - **erreurs silencieuses** : réglages demandés absents du résultat sans message.
4. Le projet résultant est gardé à côté (`results/<date>-<phase>/<n°>.json`) pour comparer.

## Passage automatique (sans ouvrir FullApp)

`run.py` fait les étapes 1 à 3 avec Claude Code, chaque demande dans un dossier neuf :

```
cargo build && cp target/debug/fullapp <scratch>/bin/   # binaire figé du commit mesuré
golden/agent_bench/run.py --bin <scratch>/bin/fullapp --out <scratch>/bench [--only 1,2] [--jobs 3]
```

- **Dossier** : `fullapp --prepare-agent <dossier neuf> --project golden/projects/<projet>.json --request
  <demande>` le prépare exactement comme un tour d'AI Builder (`ai_builder::prepare_turn` : code exporté,
  `fullapp/project.json`, `known-issues.txt`, `fullapp/dsl/**`, AGENTS.md / CLAUDE.md / GEMINI.md,
  `.claude/settings.json`) et donne en JSON le message du tour (`ai_builder::turn_prompt`, mode « Accept edits »)
  et la configuration MCP de Claude Code (`mcp::claude_config` : `fullapp --mcp-server <dossier>`).
- **Agent** : `claude -p <message> --output-format stream-json --verbose`, dossier courant = le dossier préparé,
  `--mcp-config` (flutterflow_ai seul : `--strict-mcp-config`), `--permission-mode acceptEdits
  --permission-prompts none` (rien ne bloque sur une question : ce qui demanderait est refusé et compté),
  `--allowedTools` = `mcp__flutterflow_ai`, Read, Edit, Write, Glob, Grep et, en Bash, seulement
  `fullapp --check-dart / --apply-dart / --check-project` (avec ou sans guillemets, comme les règles de
  l'AI Builder) ; `--disallowedTools` = WebFetch, WebSearch et les autres commandes Bash que `.claude/settings.json`
  autorise. `--setting-sources project,local --disable-slash-commands` : les réglages de l'utilisateur (crochets,
  CLAUDE.md global, compétences, serveurs MCP de claude.ai) ne sont pas chargés, pour que chaque passage voie la même
  chose ; le CLAUDE.md du dossier l'est. Modèle par défaut de la CLI (relevé dans le flux). 10 minutes au plus par
  demande (`--timeout`), un dépassement compte comme un échec.
- **Relevé** : `fullapp --collect-agent <dossier> --base <projet> --out <n>/result.json` relit
  `fullapp/project.json` comme le builder à la fin d'un tour (`load_agent_project_checked`, puis `merge_agent` sur
  le projet de départ), avec ses diagnostics (`check_report`, problèmes connus à part) et ce qui a changé
  (`project_diff`). `run.py` tire du flux stream-json le modèle, la durée, les tokens (entrée = non mis en cache +
  écrits + lus dans le cache), le coût, les appels d'outil en erreur et les refus de permission (`metrics.json`).
- **Environnement** (depuis le 19/11, phase 0 bis) : les médias d'un projet de golden/projects/ (`medica.media/…`) sont
  trouvés depuis le projet du builder (`fullapp/.project-file`, et un lien `<projet>.media` dans le dossier pour les
  anciens binaires) ; les commandes de lecture (ls, cat, grep, find, head, tail, wc) sont permises comme dans l'AI
  Builder ; `refused_checks` ne compte que les refus de FullApp, `denied_checks` les refus de permission,
  `refused_mcp` ceux des outils MCP. Les passages d'avant ne se comparent pas en absolu à ceux d'après.
- La note de réussite (2/1/0) et les erreurs silencieuses se relèvent à la main en lisant `collect.json` et le Dart.
  Les journaux bruts restent dans le dossier des passages, hors du dépôt. Un passage arrêté par la limite n'a pas de
  résultat final : l'entrée est la somme de l'usage de chaque appel, la sortie et le coût restent à estimer.

## Passages

| date | phase | réussite | refus FullApp / demande | temps | tokens entrée / sortie | coût |
|---|---|---|---|---|---|---|
| 17/11/2026 | 6 (Dart + MCP) · [détail](results/2026-11-17-phase6.md) | 34 / 40 (85 %) | 4,65 (médiane 0) | 46 min 27 s | 21,7 M / 161 k | ≈ 34,6 $ |
| 17/11/2026 | 6, causes du premier passage corrigées · [détail](results/2026-11-17-phase6b.md) | 38 / 40 (95 %) | 0,6 (médiane 0) | 28 min 56 s | 18,2 M / 134 k | 34,7 $ |
| 19/11/2026 | départ de la phase 0 de PLAN_CODE_PROPRE.md · [détail](results/2026-11-19-phase0.md) | 24 / 24 appliquées (non notées) | 1,7 | 69 min 26 s cumulées | 23,2 M / 182 k | ≈ 39,1 $ |
| 19/11/2026 | phase 0 (Flutter ordinaire) · [détail](results/2026-11-19-phase0.md) | 23 / 24 appliquées (non notées ; n° 16 corrigée ensuite) | 1,8 | 63 min 24 s cumulées | 21,5 M / 192 k | ≈ 37,7 $ |
| 19/11/2026 | banc corrigé (médias, permissions), départ `fe3417d` repassé deux fois · [détail](results/2026-11-19-phase0bis.md) | 44 et 44 / 48 (notées) | 0,04 et 0,17 (+ permission 0,04 et 0,13) | 42 min · 24 min 34 s | 13,3 M / 121 k · 14,7 M / 111 k | 27,1 $ · 23,7 $ |
| 19/11/2026 | fin de la phase 0 (Scaffold, appel d'API, instructions), deux passages · [détail](results/2026-11-19-phase0bis.md) | 45 et 47 / 48 (notées) | 0,08 et 0,08 (+ permission 0,13 et 0,13) | 24 min 33 s · 24 min 43 s | 13,5 M / 108 k · 13,6 M / 105 k | 22,6 $ · 21,9 $ |
| 19/11/2026 | phase 6, la bascule (sortie standard seule), 32 demandes dont 8 pages neuves, deux passages ; départ `cd13ce4` sur les 8 nouvelles · [détail](results/2026-11-19-phase6-bascule.md) | 1–24 : 47 et 47 / 48 ; 25–32 : 16 et 16 / 16 (départ 15 et 16) | 1–24 : 0,08 et 0 ; 25–32 : 0,5 et 0,13 (départ 0,5 et 0,5) | 35 min 51 s · 35 min 3 s | 19,8 M / 157 k · 20,1 M / 154 k | 31,9 $ · 31,8 $ |

## Demandes

| n° | projet | demande |
|---|---|---|
| 1 | tiny | Ajoute une page de connexion avec e-mail, mot de passe et un bouton « Se connecter ». |
| 2 | tiny | Mets le titre de la page d'accueil en gras, taille 28, couleur primaire. |
| 3 | tiny | Ajoute une variable d'état `isLoggedIn` (booléen, persistée). |
| 4 | tasks | Ajoute un bouton qui ouvre Page2. |
| 5 | tasks | Transforme la liste des tâches en liste qu'on peut réordonner. |
| 6 | tasks | Ajoute un champ de recherche au-dessus de la liste. |
| 7 | travel_app | Ajoute une page « Paramètres » avec trois interrupteurs (notifications, mode sombre, localisation). |
| 8 | travel_app | Change la couleur de tous les boutons de la page d'accueil en couleur secondaire. |
| 9 | travel_app | Ajoute une barre de navigation en bas avec Accueil, Favoris et Profil. |
| 10 | travel_app | Crée un composant « DestinationCard » à partir de la carte de la page d'accueil et utilise-le. |
| 11 | rendez_vous | Ajoute un calendrier pour choisir la date du rendez-vous. |
| 12 | rendez_vous | Affiche un message de confirmation après la prise de rendez-vous. |
| 13 | rendez_vous | Ajoute un type de données `Appointment` (date, médecin, motif) et une liste d'état de ce type. |
| 14 | medica | Ajoute un bouton « Appeler » sur la page du médecin. |
| 15 | medica | Change la police des titres de toutes les pages en taille 22. |
| 16 | vocostar | Ajoute une page « À propos » avec le logo, un texte et un lien vers le site. |
| 17 | vocostar | Ajoute un indicateur de chargement pendant le chargement de la page d'accueil. |
| 18 | ai_small | Crée une app de liste de courses : une page liste, une page d'ajout, l'état qui garde les articles. |
| 19 | ai_small | Ajoute un mode sombre et un bouton pour basculer. |
| 20 | ai_small | Corrige toutes les erreurs du projet. |
| 21 | tiny | Ajoute un champ « Prénom » et un bouton « Saluer » qui affiche « Bonjour <prénom> ! » en bas de l'écran. |
| 22 | tasks | Le bouton « Mark one done » enregistre le texte du champ de saisie dans une variable d'état `lastNote` (à créer), et ne fait rien si le champ est vide. |
| 23 | travel_app | Fais apparaître la page d'accueil en fondu (800 ms) et ajoute en haut une icône qui tourne en boucle. |
| 24 | medica | Sur la page des médecins, renomme le bouton « Consulter le profil » de la première carte en « Voir le profil ». |
| 25 | tiny | Crée une page « Profil » : une photo ronde, le nom en grand, l'e-mail en gris dessous et un bouton « Modifier le profil ». |
| 26 | travel_app | Crée une page « Réservation » : la destination, la date de départ, la date de retour, le nombre de voyageurs et un bouton « Réserver » qui affiche « Réservation envoyée » en bas de l'écran. |
| 27 | tasks | Crée une page « Statistiques » : trois cartes côte à côte (faites, en cours, en retard), chacune avec un nombre et un libellé, et une barre de progression dessous. |
| 28 | rendez_vous | Crée une page « Contact » : l'adresse du cabinet, un bouton « Appeler » qui appelle le +33 1 23 45 67 89 et un bouton « Itinéraire » qui ouvre https://maps.google.com/?q=Paris. |
| 29 | medica | Crée une page « FAQ » avec cinq questions qui se déplient chacune pour montrer sa réponse. |
| 30 | ai_small | Crée une page d'accueil en trois écrans qu'on fait défiler (titre, texte et image sur chacun), avec des points qui montrent l'écran courant et un bouton « Commencer » qui mène à la page d'accueil. |
| 31 | vocostar | Crée une page « Abonnement » : trois offres (mensuelle, annuelle, à vie) dans des cartes avec leur prix, l'annuelle mise en avant, et un bouton « S'abonner » sur chacune. |
| 32 | tiny | Crée une page « Paramètres » : une liste avec Notifications (interrupteur), Langue (liste déroulante français / anglais), Mode sombre (interrupteur), puis un bouton « Se déconnecter » rouge. |

Les demandes 14, 15, 17 et 24 portent sur les gros projets : elles mesurent ce qui se passe quand la page ne tient
pas dans le contexte de l'agent (voir les tailles de `get_page` dans PLAN_MIGRATION.md, « Mesures de départ »).

Demandes 25 à 32 (phase 6 de PLAN_CODE_PROPRE.md) : chacune crée une page neuve de zéro, là où l'agent écrit lui-même
du Flutter au lieu de reprendre la forme d'une page existante (la phase 0 bis notait que les 24 premières ne
départageaient plus le nombre d'essais).

Demandes 21 à 24 (ajoutées après le deuxième passage, pour les causes qu'il a laissées) : 21 et 22 lisent la valeur
d'un widget dans une action (`{{widget:…}}`, dans un texte et dans une condition), 23 le format des animations et
leur boucle (`animationOptions`), 24 la lecture et l'envoi d'une partie d'une grosse page (`get_page_dart` avec
`outline` / `widget`, ou le fichier lu et modifié par morceaux) : à comparer aux tokens de 15.
