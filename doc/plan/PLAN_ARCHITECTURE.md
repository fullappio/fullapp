# Plan : architecture de FullApp · 27 novembre 2026

Validé le 27/11. But : **savoir tout de suite où est quoi**, accueillir de nouveaux studios sans toucher aux premiers,
ne plus recopier de code, une interface en plusieurs langues et à plusieurs thèmes de couleur. Revue d'architecture
qui a produit les candidats 1 à 9 : voir § 3.

Ce fichier va dans `doc/plan/` à la vague 3 (avec les autres plans).

## 1. Règles pour toute la refonte

1. **Le produit ne change pas pour l'utilisateur**, sauf ce que ce plan ajoute (préférences de thème et de langue).
   En anglais et en thème sombre, l'éditeur est identique au pixel près : les portes le prouvent.
2. **Portes à la fin de chaque lot** (sur mabzawork, `source ~/.cargo/env`, `CARGO_INCREMENTAL=0`,
   `PATH=$HOME/development/flutter/bin:$PATH`) :
   - T1 + T4 + parité des réglages : `cargo test --workspace` (mêmes tests verts qu'au départ ; un test supprimé ou
     changé est dit et justifié dans le commit) ;
   - T5 : `golden/export.sh` (code exporté identique, octet pour octet ; `--no-analyze` si Flutter manque) ;
   - T6 sous Linux : `golden/canvas/run.sh --compare` (boîtes à 100 %) ;
   - banc des pages : `golden/page/` (README) quand le lot touche le canevas ou le rendu.
   **Depuis le 27/11 au soir (accélération demandée)** : pendant les lots, seulement `cargo build`, `cargo test --workspace` et T5 ; parité des réglages, T6, banc des pages et banc des 629 modèles une seule fois, à la vague 5.
   Une référence n'est mise à jour (`--update`) que pour un changement voulu, écrit dans le commit avec sa raison.
3. **Méthode d'AGENTS.md** : tout le code d'un lot s'écrit d'un seul bloc, sans compilation, `cargo check`, test ciblé
   ni micro-vérification pendant le codage. À la fin seulement : une compilation, toutes les portes, une correction en
   bloc et une seule revérification ; puis le découpage en commits.
4. Commits en français, **sans aucune attribution à une IA**. Un commit par étape, qui compile et passe les portes.
5. Ne pas toucher `evidence/`, `shots/`, `marketplace-local/` (liens ou données hors git).
6. Supprimer le cache incrémental et lancer `script/menage.sh` après chaque série de compilations.
7. **Pas de commentaires dans le code.** Le moins possible, idéalement aucun : ni `//`, ni `///`, ni `//!` dans le
   code écrit ou déplacé ; les noms suffisent. Exception : une ligne pour un invariant invisible qui tromperait le
   lecteur. Les explications vont dans le message de commit.
8. **Noms de dossier au singulier** (`module/`, `lib/`, `doc/`, `script/`, `asset/`, `widget/`, `setting/`, `gate/`, `locale/`…). Seules exceptions : les noms imposés par un outil (Cargo `tests/`, `examples/` ; plateformes Flutter `ios/`, `macos/`, `windows/` ; Firebase `functions/` ; dossiers d'outils `.agents/`, `.claude/`, `node_modules/`, `target/`) et les noms qui sont des données (nom d'un projet de test).

## 2. Structure cible (validée)

```
app/
├── Cargo.toml                 espace de travail : membres + versions communes
├── app/fullapp/              LE BINAIRE : main.rs, cli/ (lecture d'argv une fois, table des commandes),
│                              shell/ (barre des studios, registre), preference/ (Apparence, Langue, Agents, Studios),
│                              serveur MCP qui assemble les outils des studios
├── module/                   UN STUDIO = UNE CRATE, rangée par fonctionnalité
│   ├── build/                 l'éditeur actuel (src/ d'aujourd'hui) + locale/
│   ├── design/                + locale/
│   └── screen/                + locale/ (aujourd'hui module/screen)
├── lib/                      LE CODE COMMUN (une bibliothèque = une crate ; créée seulement si 2 modules en ont besoin)
│   ├── module/                contrat Module (dessin, messages, mcp_tools, cli_commands, undo), ProjectDirs, échanges
│   ├── agent/                 trouver Claude/Codex/Gemini, connexion, modèles, lancer/arrêter, lire la sortie,
│   │                          protocole MCP (JSON-RPC)
│   ├── theme/                 jetons de couleur, typographie, preset/dark.toml, light.toml
│   ├── i18n/                  t!(), Fluent, langue courante, repli anglais, textes communs (Cancel, Save…)
│   ├── ui/                    composants (card, section, button, icon_button, pill, field, dropdown, toggle,
│   │                          segmented, modal, backdrop, menu, tooltip), polices et icônes
│   ├── platform/              fenêtre native, son, presse-papiers, dialogues de fichiers, ouvrir avec, http,
│   │                          trouver un outil lancé depuis le Dock
│   └── store/                 écriture sûre (atomic_write + fsync), historique annuler/rétablir, versions
├── doc/ (plan/, revue/, inventaire/, adr/)   golden/  script/  third_party/  asset/
└── AGENTS.md  CONTEXT.md      CONTEXT.md : la carte « où est quoi »
```

Règles de dépendance (Cargo les fait respecter) : une lib ne dépend jamais d'un module ; un module ne dépend que des
libs, jamais d'un autre module (échanges par `ModuleMessage` et les formats de `lib/module`) ; seul `app/fullapp`
connaît les modules.

### Dossiers de `module/build/src/` (fichiers actuels de `src/`)

| Dossier | Fichiers actuels |
|---|---|
| `core/` (sans egui) | model.rs + model/, storage, commands (→ édition, § 3.1), bindings, diagnostics, document_names, dart, project_setting.rs + project_setting/ (clés typées des réglages, § 3.3) |
| `dashboard/` | dashboard.rs + dashboard/ (sauf local_marketplace), project_files |
| `editor/canvas/` | canvas, storyboard, page_overview, page_capture, screen, workspace |
| `editor/left/` | left, palette, palette_search, palette_view, palette_templates, page_elements, widget_templates |
| `editor/data/` | schema, values, variable_sources, variable_icons, sources, custom_classes, yaml_edit |
| `editor/theme/` | theme, theme_presets, theme_widgets |
| `editor/property/` | right, inspector, inspector_export, page_panel, page_tabs, app_bar, app_bar_title, common_props, column_props, column_tabs, layout_props, text_panel, form_kit, form_validation, animations_ui, opacity, widget_specs, icon_picker |
| `editor/code/` | custom, custom_editor, code_check, file_editor |
| `editor/` | bottom_bar, versions, refactor, test_pilot |
| `widget/` | inchangé + extra (absorbé par les specs, § 3.2) |
| `action/` | actions, code_expr, shortcuts, online_actions, export/ (action_exports + _code, _dart, _files) |
| `render/` | render, layout/, text_engine/, media, rive/ (rive_file, rive_paint/), lottie, video, pdf_page, shaders, shader_canvas, status_rules, nav_icons, widget_icons, fa_renamed |
| `setting/` | settings (mod : registre section → page), settings_nav, settings_visual, setting_control (contrôles liés aux réglages), platform_settings, app_settings_pages ; control/ (le kit unique des pages de réglages, → lib/ui à la vague 4) |
| `setting/general/` | app_details, app_assets, nav_bar_settings, nav_bar_component, walkthroughs |
| `setting/project_setup/` | firebase/{page, export}, platforms, permission/{page, model (permission.rs)}, environment/{page, model (dev_environment.rs)}, collab (+ branch.rs), dynamic_links, dependency/{page, dialogs, model}, best_practice/{page, rules} |
| `setting/integration/` | integrations (mod), supabase/{page, backend (supabase_backend.rs)}, sqlite, github, algolia, analytics, maps, admob, mux, onesignal, payment/{model, page}, deployment_hash, service_request |
| `setting/app_setting/` | auth, push, mobile_deployment, live_activity/{page, export, picker}, web_deployment/{page, export, picker}, library/{page, dialog} |
| `localization/` | localization, languages, languages_page, translation_editor |
| `export/` | codegen/, gen_cache, platform_scaffold (+ _files), project_yaml, responsive |
| `import/` | flutterflow/ (ff_import + ff_import_* + action/), project_yaml_read, design_import |
| `marketplace/` | marketplace, import/ (marketplace_import/), template_page/ (dashboard/local_marketplace), test_live |
| `ai/` | builder/ (ai_builder découpé), home/ (home_ai, home_ai_progress), mcp_tools.rs, dsl/, skills, tool_groups, window (agent_window) |
| `run/` | localrun, dart_preview (+ dossier), local_backend/ |
| `gate/` | audit, audit_browser, panel_parity, settings_parity, panel_fingerprint, panel_dump, canvas_t6, canvas_sweep, preview_sweep, pages_bench, render_check, baseline, conformity, marketplace_bench, marketplace_compile, marketplace_pages_bench, fuzz_tests, edit_tests, panel_monkey_tests |
| `cli.rs` | les commandes de Build (sorties de main.rs) |
| vers `lib/` ou `app/` | brand, dialogs, backdrop, light_editor (supprimé, § 3.5), shell/ (→ app), desktop_theme, native_window, sound, clipboard, color_sampler, file_dialog, open_with (→ lib/platform), provider_pages, setup_pages, project_settings, settings_header, general_settings, integration_pages, deployment_pages, settings_ui, setup_kit, general_controls (supprimés ou fondus, § 3.3) |

Noms sans suffixe redondant (`setting/integration/github.rs`, pas `github_page.rs`). Plus aucun `#[path]`.

## 3. Approfondissements (revue d'architecture du 27/11)

1. **Une seule entrée pour modifier un projet.** Toute modification (panneaux, canevas, réglages, fusion IA, import
   Design, MCP, ouverture) passe par le module d'édition (fondé sur `commands.rs`) : appliquer, enregistrer
   l'annulation (regroupement des gestes continus), marquer modifié, incrémenter la révision, invalider les caches
   (diagnostics). Fin du clone et de la comparaison du projet entier à chaque image (`app.rs` `track_changes`).
2. **Un réglage de widget déclaré une fois.** La déclaration d'un réglage (dans le fichier de son widget, `PropSpec`)
   porte : son seul lieu de stockage, son type, son défaut, son chemin FlutterFlow, son argument Dart. Import
   FlutterFlow (`ff_import*`), relecture du Dart (`dsl/flutter.rs`), YAML (`project_yaml`), conformité, défauts
   (`Node::new`, `extra::defaults`, `palette_defaults`, `dart_template`) en sont dérivés. Plus de valeur en double
   (`max_lines` + `widget_fields["maxLines"]`). Test générique : chaque réglage, de « YAML FlutterFlow » à « Dart
   relu », par la même déclaration.
3. **Réglages du projet typés, une page par section.** Un module possède les clés de `Project.settings` (type, défaut,
   validation) ; plus de clés littérales dans 90 fichiers. Registre section → page à la place de la chaîne de `if`.
   Suppression du code mort de `project_settings.rs` (Collaboration, Environments, Supabase jamais affichés,
   `collaboration_page` sans appelant), de `provider_pages.rs`, `setup_pages.rs` ; sa logique (permissions,
   dépendances, branches, `apply_schema`, `extra_export_files`) va à ses propriétaires. Format du fichier projet
   inchangé.
4. **Lanceur d'agents partagé.** `lib/agent` (adaptateurs Claude, Codex, Gemini) remplace la recherche, la connexion,
   le lancement de `ai_builder.rs` et `design/agents.rs` ; une seule façon de dire « connecté ». `ai_builder.rs`
   découpé (adaptateurs CLI, échange du projet, tours, interface, fusion). MCP : protocole dans `lib/agent`, outils
   déclarés par chaque studio (`Module::mcp_tools`), un seul serveur (`fullapp --mcp-server`), noms préfixés.
5. **Couleurs et polices en jetons.** `lib/theme` : rôles (`bg.window`, `surface.panel`, `surface.header`, `line`,
   `field.edge`, `text`, `text.muted`, `selection`, `danger`, `accent`, accents des studios…). Sombre = valeurs
   actuelles, clair = l'ancienne table de recoloration (`fullapp_theme::recolour`, qui ne sert plus qu'à dériver les
   visuels egui clairs) ; Système suit l'OS. Recoloration après coup supprimée à la vague 5 (`light_editor.rs`). Une
   seule série de polices (MaterialIcons en double supprimé).
6. **FlowApp découpé en états de fonctionnalité.** Chaque fonctionnalité reçoit son état et l'édition, pas `&mut
   FlowApp`. Constructeur de test explicite (plus de chemin de capture qui sert d'interrupteur « hors ligne » ; un test
   n'écrit jamais dans le dossier des projets de l'utilisateur).
7. **Le modèle sans egui.** Types de données (enregistrement de l'inspecteur, identifiant d'icône, montées de format)
   rejoignent `core/` ; le dessin reste à l'interface.
8. **Écriture sûre et historique partagés** (`lib/store`) : tout fichier du projet écrit par `atomic_write` (fsync) ;
   un historique commun aux trois studios (crochet `undo` du contrat).
9. **Ligne de commande lue une fois** : argv lu une fois en valeur typée, table des commandes, chaque studio déclare
   les siennes (`Module::cli_commands`) ; plus de `position(|a| a == …)` recopié.

## 4. Langues et thèmes de l'interface

- **i18n** : Fluent (`fluent-bundle`). Anglais = référence et repli ; français complet. Fichiers
  `module/<studio>/locale/<langue>/<studio>.ftl` et `lib/i18n/locale/<langue>/common.ftl`. Préférences › Langue
  (défaut : langue du système). Tests de garde : chaque clé existe dans chaque langue ; aucun libellé en dur dans le
  code d'interface. Les portes tournent en anglais. `localization/` (langues de l'app créée) est une autre chose.
- **Thèmes** : Préférences › Apparence : Sombre, Clair, Système. Un thème = un fichier TOML. Les portes tournent en
  sombre. Les couleurs dessinées dans l'écran de l'app (canevas, aperçu) restent celles du thème du projet.

## 5. Vagues

| Vague | Lots (en parallèle dans une vague) |
|---|---|
| 1 | A : § 3.2 + § 3.7 · B : § 3.4 + § 3.9 · D : § 3.1 + § 3.8 |
| 2 | C : § 3.3 · E : § 3.6 (hors pages de réglages, qui sont à C) |
| 3 | Rangement : espace de travail (app/, module/, lib/), noms de dossier au singulier partout (src, golden/, doc/, asset/, script/…), dossiers par fonctionnalité, doc/, CONTEXT.md, AGENTS.md ; nettoyage des commentaires de tout le dépôt (la provenance des mesures — captures, adresses — va dans `doc/`) |
| 4a | Fondations : lib/theme, lib/i18n, lib/ui, préférences, tests de garde |
| 4b | Conversion (composants, jetons, textes en/fr) par zones : réglages + dashboard + marketplace · éditeur + actions + IA + run · Design + Screens |
| 5 | Validation finale : toutes les portes, thème clair, interface en français, ménage |

## 6. État au 28/11/2026 (fin de la refonte)

| Vague | État |
|---|---|
| 1 (A, B, D) | faite : modèle sans egui, widgets déclarés dans leur fichier ; `lib/agent`, `lib/platform`, MCP et ligne de commande par studio ; module d'édition et `lib/store` |
| 2 (C, E) | faite : réglages du projet typés, registre des sections, un seul kit de contrôles ; `FlowApp` découpé en états de fonctionnalité |
| 3 | faite : espace de travail `app/`, `module/`, `lib/`, dossiers au singulier, `doc/`, `CONTEXT.md`, commentaires retirés ; cœur de Build en crate sans egui (3c) |
| 4a | faite : `lib/theme`, `lib/i18n`, `lib/ui`, Préférences (Apparence, Langue, Agents, Studios), gardes |
| 4b, 4c | faites : Design, Screen, puis les trois zones de Build aux thèmes et aux langues |
| 5 | faite : recoloration après coup supprimée (`light_editor.rs`, marquages `themed`/`plain`/`exempt`, constantes `legacy` hors des tests) ; en clair, tout le studio est dessiné aux visuels egui clairs et aux rôles ; validation complète |

Validation finale (base `main` b8226b72, compilée dans son propre worktree) :

| Porte | Base | Refonte |
|---|---|---|
| `cargo build --workspace --all-targets` | — | 0 avertissement |
| `cargo test --workspace --no-fail-fast` | — | 1 967 réussis, 0 échec, 42 ignorés |
| T5 `golden/export.sh` (avec analyse Flutter) | identique | identique |
| T6 `golden/canvas/run.sh --compare` | 93,2 % (949/1018) | 93,2 % après correction du chemin des images des cas (relatif au dossier courant depuis la vague 3) |
| Parité des réglages, 2 888 états, sombre/anglais | 14 échecs | les mêmes 14 ; 84 images diffèrent de la base, toutes déjà à `bd5259cd` (vagues 1 à 4) et expliquées, aucune due à la vague 5 |
| Banc des 629 modèles | 16 erreurs, 601 avertissements, 3 valeurs non lues, 0 échec | identique (rapport JSON identique octet pour octet) |
| `--export` / `--generate` sur `--custom-sample` | — | identiques |
| MCP `tools/list`, `tools/call` | 18 outils | les mêmes, préfixés `build_`, plus `design_list_frames` ; `build_get_page_dart` écrit `mainAxisSize` dans `spec` (format 9 du lot A) |
| Captures sombre/anglais (tableau de bord, éditeur, réglages) | — | identiques octet pour octet |

Ce qui reste :

- **Banc des pages** (`golden/page/run.sh --compare`) : 88,8 % des boîtes (2 657/2 992) au lieu du 100 % de la base sur
  20 pages ; identique à `bd5259cd`, donc venu des vagues 1 à 4. Causes vues : le libellé d'un TextField dessiné avec
  la police de repli (hauteur 48 au lieu de 53 ; ai_small, tasks, rendez_vous, et en cascade travel_app, sample),
  des nœuds absents du canevas (ComponentRef, ConditionalBuilder, colonnes racines : online_actions, vocostar,
  custom_sample), 20 dp de plus sur des pages vocostar, une ListView de 40 dp devenue 382. À reprendre avant de
  regarder `baseline.tsv` (voir `.agents/feedback/2026-11-28-banc-pages-regressions.md`).
- **Questions ouvertes du lot C, gardées telles quelles** : les défauts contradictoires de `platform.web` (faux dans
  sa déclaration, vrai ailleurs) et de `navbar.unselected_border` / `navbar.safe_area` (déclarés vrais, lus faux à un
  autre endroit). Le comportement n'a pas changé ; trancher demande de savoir ce que fait FlutterFlow.
- Textes encore en anglais dans l'interface française : « Synced », « Analyzer ready » (états de `render::status_rules`).

