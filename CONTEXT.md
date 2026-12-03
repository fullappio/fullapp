# FullApp : où est quoi

Un espace de travail Cargo (`Cargo.toml` à la racine) ; le binaire est `target/debug/fullapp`.

## Les parties et leurs dossiers

| Partie | Dossier |
|---|---|
| Le binaire : `main`, ligne de commande lue une fois, serveur MCP qui assemble les outils du studio, coquille Build, Préférences (Apparence, Langue, Agents, Compte ; ⌘,) | `app/fullapp/` (`src/cli/`, `src/mcp.rs`, `src/shell/`, `src/preference/`, `locale/`) |
| Studio Build, son interface : l'éditeur d'apps Flutter, le tableau de bord, le canevas, les panneaux, les bancs | `module/build/` |
| Le cœur de Build, sans egui : le modèle, l'édition, le stockage, les réglages typés, les diagnostics sans mise en page, les déclarations des widgets, l'export Flutter, les imports FlutterFlow et Design, la marketplace locale (import), la relecture du Dart | `module/build/core/` (crate `fullapp-build-core`) |
| Design, l'onglet du rail de Build (couleurs prises au thème, textes `t!()` dans `module/build/locale/<langue>/design.ftl`) | `module/build/src/design/` |
| App Store Screens, l'onglet du rail de Build (captures App Store ; textes `t!()` dans `module/build/locale/<langue>/screen.ftl`) | `module/build/src/screen/` |
| Le contrat d'un studio (`Module`, `ModuleInfo`, `ModuleMessage`, `ProjectDirs`, `Args`, `Command`, `McpTools`) et le document Design que Build importe | `lib/module/` |
| Composants d'interface : barre de titre, polices, contrôles des pages de réglages (`control/`), fonds de fenêtre, rastériseur ; couleurs prises au thème, textes `t!()` | `lib/ui/` |
| Thèmes de couleur : rôles (`Role`), préréglages `preset/dark.toml` et `light.toml`, `color(ui, Role::…)`, choix Sombre / Clair / Système, `recolour` (la table qui dérive les visuels egui clairs des sombres) ; les anciennes constantes (`legacy`, tables `PAIRS`) ne sont plus qu'une table de test « sombre = anciennes valeurs » | `lib/theme/` |
| Langues de l'interface : Fluent, catalogue par crate (`locale/<langue>/<nom>.ftl`, `catalog!`, `t!`), textes communs, contrôles des clés et des libellés en dur | `lib/i18n/` |
| Build aux thèmes et aux langues : catalogue fait de tous les `module/build/locale/<langue>/*.ftl` (rassemblés par `build.rs`, un fichier par zone), éditeur et panneaux des widgets au thème (`editor::tone::region`, rôles `build.*`), noms FlutterFlow traduits à l'affichage (`editor::tone::ff`) | `module/build/locale/`, `module/build/src/editor/tone.rs` |
| Liens avec l'ordinateur : fenêtre native, son, presse-papiers, pipette, ouvrir avec, HTTP, outils lancés depuis le Dock | `lib/platform/` |
| Agents de code (Claude, Codex, Gemini) et protocole MCP | `lib/agent/` |
| Écriture sûre, historique annuler/rétablir, fichier des préférences | `lib/store/` |
| Le compte du studio : client de l'API Account d'Appwrite (sans clé de serveur), ses erreurs en en/fr, la session gardée dans le trousseau (ou un fichier 600), l'adresse et l'ID du projet (préférence `account`, variables `FULLAPP_APPWRITE_*`) | `lib/account/` |
| Documents : plans, revues, inventaires, mesures, méthode des agents | `doc/` (`plan/`, `revue/`, `inventaire/`, `mesure/`, `agent/`, `phase4/`, `phase5/`, `module/`, `chasse_bug/`) |
| Références des portes (T5, T6, pages, parité des réglages) | `golden/` |
| Scripts d'analyse et de ménage | `script/` |
| Polices, icônes, raccourcis de plateforme | `asset/` |
| Code tiers compilé (Yoga) | `third_party/` |

### Le cœur et l'interface de Build

`module/build/core/src/` a la même arborescence que `module/build/src/`. Un fichier présent des deux côtés est coupé : sa
partie données et export est dans le cœur, son dessin dans l'interface, qui commence par
`pub use fullapp_build_core::<chemin>::*;` ; un chemin `crate::…` reste donc le même dans l'interface. Un fichier
présent d'un seul côté est entièrement à ce côté.

- **Le cœur ne dessine jamais** : il ne dépend ni d'egui, ni d'eframe, ni de skia (`cargo tree -p fullapp-build-core`) ;
  `fullapp-module` et `fullapp-platform` y sont pris sans leur fonctionnalité `ui`. Seul `ecolor` y est (le type
  `Color32` des couleurs exportées, le même qu'`egui::Color32`).
- Ce qui a besoin de la mise en page ou du dessin reste à l'interface : les diagnostics complets
  (`core::diagnostics::of_project`, `DocDiagnostics`, qui ajoutent ceux de la mise en page), la vérification et
  l'écriture des fichiers Dart de l'agent (`ai::dsl::workspace::check`, `put`) et donc la plupart des outils MCP, les
  bancs et audits (`gate/`).
- Les aides de test du cœur dont les tests de l'interface se servent sont sous
  `#[cfg(any(test, feature = "test-support"))]` ; l'interface active `test-support` en dépendance de développement.

### Dans `module/build/src/` (et `module/build/core/src/` pour leur partie sans dessin)

| Dossier | Contenu |
|---|---|
| `core/` | le modèle du projet, l'édition (une seule entrée pour modifier), le stockage, les liaisons, les diagnostics, les clés typées des réglages (cœur, sauf le dessin des liaisons et les diagnostics de mise en page) |
| `studio/` | `FlowApp` (l'état de Build), `Build` (son `Module`), la fenêtre que l'app installe (`window.rs`), les dialogues, le thème du bureau ; `look.rs` : zones peintes aux visuels clairs de la barre et des fenêtres (`zone`, `over`) ; en clair, tout l'éditeur est dessiné aux visuels clairs (`light_visuals`, posés par `fullapp_ui::chrome::sync_studio_visuals`) et aux rôles, sans recoloration après coup |
| `dashboard/` | le tableau de bord (liste des projets) ; couleurs prises au thème (`build.dashboard.*`, valeurs claires propres) ; `account.rs` : l'écran de connexion du lancement et l'état du compte (`Mode` : local, vérification, connexion, connecté) |
| `editor/` | l'état d'édition ; `canvas/`, `left/` (palette, arbre), `data/` (schéma, valeurs, sources), `theme/`, `property/` (panneau de droite), `code/` (code personnalisé), l'aperçu |
| `widget/` | la déclaration de chaque widget (réglages, défauts, chemin FlutterFlow, argument Dart), au cœur ; `widget/ui/` son dessin, à l'interface |
| `action/` | les actions, leurs expressions, raccourcis, actions en ligne ; `export/` leur code |
| `render/` | le rendu du canevas : mise en page (`layout/`), texte (`text_engine/`), médias, Rive, Lottie, vidéo, PDF, shaders |
| `setting/` | les pages de réglages : `general/`, `project_setup/`, `integration/`, `app_setting/` ; une fonctionnalité = sa page, sa logique et son export dans son dossier. Avec `dashboard/`, `marketplace/` et `localization/`, la zone 1 aux thèmes et aux langues : rôles `build.setting.*`…, textes `t!()` dans `module/build/locale/<langue>/build-setting.ftl`, dessin clair par `setting::look::zone`, gardes dans `setting/zone_tests.rs` |
| `localization/` | les langues de l'app créée |
| `export/` | le code Flutter exporté (`codegen/`), la plateforme, le YAML |
| `import/` | FlutterFlow (`flutterflow/`), le YAML relu, un cadre Design |
| `marketplace/` | la marketplace locale, son import (`import/`), sa page (`template_page/`), Test Live |
| `ai/` | AI Builder (`builder/`), l'IA de l'accueil, le DSL Dart, les outils MCP de Build |
| `run/` | Local Run, l'aperçu Dart, le backend local |
| `gate/` | les audits et les bancs (parité des réglages, T6, pages, conformité, marketplace) |
| `cli.rs`, `repo.rs`, `brand.rs` | les commandes de Build, la racine du dépôt, le nom et l'icône |
| `lib.rs` | `LOCALE` : le catalogue de Build, un fichier `.ftl` par zone (`catalog!("build", "build-setting", …)`) |

## Règles de dépendance (Cargo les fait respecter)

- Une lib (`lib/*`) ne dépend jamais d'un module.
- Un module (`module/*`) ne dépend que des libs, jamais d'un autre module : les studios échangent par `ModuleMessage`
  et les formats de `lib/module` (Design envoie un cadre par `design::DesignFrame`, Build l'importe).
- Seul `app/fullapp` connaît les studios.
- Le cœur d'un studio (`module/build/core/`) ne dépend que des libs, sans leur fonctionnalité `ui` ; l'interface du
  studio dépend de son cœur, jamais l'inverse.

## Où ajouter

- **Un studio** : une crate `module/<nom>/` qui implémente `fullapp_module::Module` (et donne `module()`, ses
  `CLI_COMMANDS`, ses `MCP_TOOLS`, ses polices) ; un `ModuleId` dans `lib/module` ; son `ModuleInfo` dans le registre de
  `app/fullapp/src/shell/mod.rs` ; la crate dans les membres du `Cargo.toml` racine.
- **Une lib** : `lib/<nom>/`, seulement quand deux modules en ont besoin ; membre et `[workspace.dependencies]` du
  `Cargo.toml` racine.
- **Une page de réglages** : `module/build/src/setting/<section>/<page>.rs` pour son dessin, sa logique et son export dans
  le même chemin sous `module/build/core/src/`, ses clés dans `module/build/core/src/core/project_setting/<section>.rs`,
  la page dans le registre section → page de `setting/mod.rs`.
- **Un widget** : sa déclaration `module/build/core/src/widget/<widget>.rs`, son dessin
  `module/build/src/widget/ui/<widget>.rs`, sa place dans la liste de `widget/mod.rs` (cœur) et dans celle de
  `widget/ui/mod.rs` (interface).
- **Une commande** : celles de Build dans `module/build/src/cli.rs` (`COMMANDS`), celles d'un autre studio dans ses
  `CLI_COMMANDS`, celles de l'app dans `app/fullapp/src/cli/mod.rs`.
- **Un outil MCP** : ceux de Build dans `module/build/src/ai/mcp_tools.rs`, ceux d'un autre studio dans ses
  `MCP_TOOLS` (préfixe du studio) ; le serveur `app/fullapp/src/mcp.rs` les assemble.
- **Un fichier du dépôt lu par un test ou un banc** : par `crate::repo::root()` (jamais un chemin relatif au dossier
  courant).
