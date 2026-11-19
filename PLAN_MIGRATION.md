# Plan de migration · générateur, éditeur visuel et IA · 16 novembre 2026

Objectif : passer de l'architecture actuelle (option 1) à la cible (option 5 + canevas exact), sans casser
la parité avec FlutterFlow 7.2.41 et sans grande réécriture d'un coup. Chaque phase se termine sur une
application qui marche, avec les mêmes tests que [PLAN_PARITE.md](PLAN_PARITE.md).

## La cible en une image

```
            Registre des widgets  (un module par widget, 91 types)
            props typées aux noms Flutter · défauts · règles · Dart · dessin · schéma
                                        │
   ┌───────────────┬───────────────┬────┴───────────┬────────────────┬────────────────┐
 Panneau        Canevas exact    Validation      Générateur       Lecteur / écrivain
 (auto)         (contraintes     (diagnostics)   (arbre de code   du Dart pour l'IA
                Flutter + Skia)                   → Dart)          (dsl/*.dart)
   └───────────────┴──── Couche de commandes (annuler, versions, concurrence) ───┘
                          ▲                                        ▲
                    éditeur visuel                          agent IA (MCP / fichiers)
```

- **Source de vérité** : le modèle du projet (`project.json`), comme FlutterFlow.
- **L'IA** lit et écrit les pages en Dart (`dsl/*.dart`). FlowCraft relit ce Dart, le valide et l'applique
  au modèle, comme le fait aujourd'hui `flutterflow ai` (fft check / fft push), mais en local.
- **Le canevas** dessine exactement comme Flutter pour les widgets intégrés, à froid, sans moteur Flutter.

## Ce qu'on part de (relevé le 16/11/2026)

- `codegen.rs` : 7 271 lignes, `Gen::widget()` ≈ 1 200 lignes ; 91 types de widgets (`Kind`).
- Le savoir d'un widget est réparti entre `codegen.rs` (330 cas `Kind::`), `right.rs` (189), `render.rs` (165),
  `inspector.rs` (113), `audit.rs` (48).
- `Props` est commun à tous les widgets, avec une table de textes libres `spec: BTreeMap<String, String>`.
- 368 tests ; portes T1 à T4 de PLAN_PARITE.md ; SDK Flutter local disponible.
- Le dossier n'est **pas** sous git.

## Règles pour toute la migration

1. **Jamais de grande réécriture** : l'ancien et le nouveau chemin coexistent ; un widget migré passe par le
   registre, les autres gardent l'ancien code jusqu'à leur tour.
2. **Le Dart exporté ne change pas** sauf décision écrite : la porte T5 compare l'export à l'export de référence.
3. **Les anciens projets s'ouvrent toujours** : chaque changement de format a sa conversion automatique.
4. **Une phase = une application utilisable** ; on peut s'arrêter après n'importe laquelle.
5. **Les défauts des widgets font partie du format** (depuis le format 2) : un projet enregistré ne garde que ce qui
   diffère d'un widget neuf (`widgets::template`), épinglé par `golden/templates/<Kind>.json` (test
   `templates_are_the_ones_saved_files_rely_on`). Changer un défaut demande une étape de format dans `model::upgrade`
   (`PROJECT_FORMAT` + 1) qui écrit l'ancien défaut dans les widgets des anciens fichiers qui l'avaient omis, puis
   `cargo test record_templates -- --ignored`. Un nouveau type n'a besoin que de l'enregistrement.

## Portes de test

Celles de PLAN_PARITE.md (T1 `cargo test`, T2 `dart analyze` du projet exporté complet, T3 vérification
Craft Anything, T4 captures de l'éditeur), plus :

- **T5 · Code de référence** : les projets de test (`kitchen_sink()`, « My App », ModulesTest, projets
  importés) sont exportés et comparés fichier par fichier à leur export de référence. Toute différence est
  soit corrigée, soit acceptée explicitement (mise à jour de la référence avec sa raison).
- **T6 · Canevas de référence** : pour chaque widget et chaque réglage testé, l'image produite par
  `flutter test` (golden) est comparée à l'image du canevas Rust. Score par widget, objectif 100 %.
- **T7 · Banc d'essai IA** : une vingtaine de demandes types (« page de connexion », « liste de produits avec
  filtre », « change la couleur du bouton »…) lancées avec un agent ; on mesure réussite, nombre d'essais ratés,
  temps et tokens.

Les portes tournent aussi sous Linux (machine de compilation) ; macOS reste la plateforme de référence. Là où le
résultat dépend du système, une référence propre au système, à côté de celle de macOS et seulement si elle en diffère :
moteur de texte `golden/text/flutter.linux.json` et `flutter_settings.linux.json` (glyphes mis à l'échelle par
FreeType au lieu de CoreText, ≈ 1e-4 px), panneaux `golden/panels/<widget>/<cas>.linux.txt` (pas de bouton Pick : la
pipette d'écran est celle d'AppKit ; les caractères absents d'Inter, ✕…, pris dans les polices de secours d'egui faute
d'Arial Unicode), T5 `golden/code/medica/EXPORT_RESULT.linux.txt` (medica nomme une image par un chemin de /Users/…
qui n'existe que sur le Mac). T6 sous Linux : `--check` échoue sur les 11 cas avec texte (images et décimales des
boîtes de Flutter), boîtes du canevas à 100 %. **Règle décidée le 17/11** : sous Linux, T6 ne juge que les boîtes
(`--compare`) ; le Mac est la seule référence des pixels (les PNG des nouveaux cas sont refaits sur le Mac à la fusion).

---

## Phase 0 · Préparation (faite le 16/11/2026, sauf le premier passage T7)

But : pouvoir tout mesurer et tout annuler avant de toucher au code.

- ☑ `app/` sous git (`target/`, `shots/`, `evidence/` exclus : 46 Go et 18 Go) ; commit de départ `32b8739`.
- ☑ Référence T5 : `golden/projects/` (7 projets réels copiés depuis le dossier des projets) + les 3 projets
  intégrés ; `golden/export.sh` génère leur code (`--generate`, nouvelle option : le code même quand le projet a
  des erreurs) et le résultat de l'export complet (`EXPORT_RESULT.txt`), puis compare à `golden/code/`.
  Génération vérifiée déterministe. `golden/export.sh --update` pour une différence voulue.
- ☑ `--project` refuse maintenant un fichier illisible au lieu d'exporter le projet d'exemple à sa place.
- ☑ Numéro de format : `format_version` dans `project.json` (`PROJECT_FORMAT = 1`, 2 depuis la fin de la phase 4) ; toutes les lectures de
  projet de l'application passent par `model::project_from_json` / `project_from_value`, qui convertiront les
  anciens formats et refusent un format plus récent avec un message. Deux tests ajoutés.
- ☑ Mesures : `src/baseline.rs` (`cargo test --release baseline -- --ignored --nocapture`), résultats ci-dessous.
- ☑ Banc T7 écrit : `golden/agent_bench/README.md` (20 demandes, méthode de relevé).
- ☐ Premier passage T7 sur l'état actuel (lance un agent 20 fois avec votre compte : à faire sur accord).

### Mesures de départ (16/11/2026, build release)

| projet | pages | widgets | all_files (onglet Code, par image) | page_file la plus lente | project.json | get_page le plus gros |
|---|---|---|---|---|---|---|
| kitchen_sink | 1 | 153 | 4.1 ms | 3.52 ms | 4150 Ko (≈ 1062 k tokens) | 1460 Ko (≈ 373 k tokens) |
| ai_small | 2 | 12 | 0.3 ms | 0.10 ms | 278 Ko (≈ 71 k tokens) | 67 Ko (≈ 17 k tokens) |
| medica | 9 | 1155 | 136.3 ms | 21.82 ms | 41081 Ko (≈ 10516 k tokens) | 1866 Ko (≈ 477 k tokens) |
| rendez_vous | 4 | 135 | 8.0 ms | 3.47 ms | 4397 Ko (≈ 1125 k tokens) | 740 Ko (≈ 189 k tokens) |
| tasks | 2 | 19 | 0.4 ms | 0.17 ms | 431 Ko (≈ 110 k tokens) | 105 Ko (≈ 27 k tokens) |
| tiny | 2 | 3 | 0.1 ms | 0.03 ms | 73 Ko (≈ 18 k tokens) | 19 Ko (≈ 5 k tokens) |
| travel_app | 4 | 86 | 1.8 ms | 0.59 ms | 2283 Ko (≈ 584 k tokens) | 344 Ko (≈ 88 k tokens) |
| vocostar | 23 | 484 | 8.6 ms | 0.38 ms | 13975 Ko (≈ 3577 k tokens) | 278 Ko (≈ 71 k tokens) |

Tokens estimés à 4 caractères par token.

Ce que ça montre :

- **L'agent ne peut pas lire les gros projets.** Sur medica, une seule page renvoyée par `get_page` fait
  ≈ 477 k tokens et `project.json` ≈ 10 M tokens : bien au-delà du contexte d'un agent. Même la page de
  travel_app (86 widgets) coûte ≈ 88 k tokens.
- **Cause : chaque widget porte les réglages de tous les types de widgets** (`Props` commun). Sur travel_app,
  un widget pèse ≈ 10 Ko de `props`, dont les réglages de formulaire (1,8 Ko), de tableau (1,1 Ko), de puces
  (1,1 Ko), de Tab Bar (0,9 Ko), de shader (0,7 Ko)… même pour un simple Text. Le registre (phase 3) et
  `get_page` compact (phase 1) règlent ce point ; c'est le gain le plus important pour l'IA.
- **La génération elle-même est rapide** (≤ 9 ms sauf medica), mais l'onglet Code la refait à chaque image :
  sur medica, 136 ms par image, donc l'interface tombe à ≈ 7 images par seconde tant qu'il est ouvert.
  Le cache de la phase 1 règle ce point.
- **5 projets sur 7 ne s'exportent pas** : sources de données supprimées (« Select an existing data source »)
  ou images absentes du disque. Ce sont des erreurs réelles de ces projets, enregistrées dans la référence.
- **Un projet illisible disparaît sans message du tableau de bord** (`FlowApp::reload_projects`) : à corriger
  en phase 2 avec les diagnostics, avant le premier changement de format.

## Phase 1 · Correctifs rapides (faite le 16/11/2026, sauf le passage T7)

But : une IA plus fiable et une interface plus fluide tout de suite, sans changer l'architecture.

- ☑ **Cache de génération** : `FlowApp::revision` augmente à chaque changement du projet (modification, annuler,
  rétablir, autre projet) ; `generated_files()` et `generated_screen()` gardent le code jusqu'au changement
  suivant. La fenêtre Code et l'onglet Code ne régénèrent plus à chaque image.
- ☑ **`--check-project` complet** (`ai_builder::check_report`) : toutes les erreurs de la barre d'état de
  l'éditeur (`FlowApp::project_issues`, extrait de `issues()`), les noms refusés à l'export, les images absentes,
  chacune avec sa page et son widget (« HomePage › Text #12 : … »). Les réglages du fichier sont gardés (avant :
  un projet vide servait de base et faussait les sources de données).
- ☑ **Erreurs d'avant l'agent** : au début de chaque tour, `flowcraft/known-issues.txt` liste les erreurs déjà
  présentes ; le contrôle les montre à part (« Already there before this change ») sans échouer, pour que
  l'agent ne « répare » pas ce qu'il n'a pas cassé (5 des 7 projets de test en ont).
- ☑ **Champs inexistants** : détectés avec `serde_ignored` (nouvelle dépendance) ; `--check-project` échoue avec
  « "fontsize" doesn't exist and was ignored; did you mean "font_size"? » ; les outils MCP refusent le widget
  (« Nothing was changed »).
- ☑ **MCP** : `get_page` ne liste que ce qui diffère d'un nouveau widget du même type (`compact_node`, relu à
  l'identique : test sur tous les widgets de tous les projets de test) ; nouveaux outils `get_diagnostics` et
  `get_widget_code` ; AGENTS.md à jour.
- ☑ `Node::any` (s'arrête au premier résultat) remplace 6 parcours complets dans `codegen.rs`.
- Portes : T1 ✓ (370 tests), T5 ✓ (code exporté identique, donc T2 inchangé), T7 non lancé.

### Mesures après la phase 1

| projet | `get_page` le plus gros, avant | après |
|---|---|---|
| medica (1 155 widgets) | ≈ 477 k tokens | **≈ 22 k tokens** |
| kitchen_sink (153) | ≈ 373 k tokens | ≈ 6 k tokens |
| rendez_vous (135) | ≈ 189 k tokens | ≈ 6 k tokens |
| travel_app (86) | ≈ 88 k tokens | ≈ 3 k tokens |
| vocostar (484) | ≈ 71 k tokens | ≈ 1 k tokens |

- La génération elle-même n'a pas changé (medica : 139 ms), mais elle ne tourne plus qu'après un changement.
- La copie et la comparaison du projet à chaque image (détection des changements) coûtent au plus 3,1 ms
  (medica) : à supprimer avec la couche de commandes (phase 2), pas urgent.
- Reste lourd : `flowcraft/project.json`, que l'agent lit s'il n'a pas les outils MCP (medica ≈ 10 M tokens).
  `compact_node` peut aussi l'alléger, à condition que tout ce qui lit ce fichier passe par
  `load_agent_project` : à faire en phase 2.

## Phase 2 · Fondations communes (faite le 16/11/2026, sauf ce qui est reporté ci-dessous)

But : les trois briques que tout le reste utilise.

### 2a · Diagnostics unifiés
- ☑ `src/diagnostics.rs` : `Diagnostic { severity, message, at (page ou composant, widget), blocks_export }` et
  `of_project(project)`, une seule liste : ce qui bloque l'export (`export_groups` : noms, fichiers, requêtes,
  paquets, code personnalisé, sources ; plus `missing_media`), puis les vérifications de l'éditeur
  (`FlowApp::project_issues`), sans doublon.
- ☑ Utilisée par : la barre d'état (`issues()`, qui montre maintenant aussi pourquoi l'export échouerait),
  l'export (`export_report` prend le premier groupe bloquant, messages identiques : T5), `--check-project` et
  `get_diagnostics` (`describe` : « Page › Kind #id : message »).
- ☐ Reporté à la phase 3/4 : `code` et `correction` dans chaque diagnostic. Ils viendront des règles de chaque
  widget dans le registre ; les ajouter maintenant voudrait dire reprendre des centaines de messages deux fois.
- Mesure : la liste coûte au plus 0,4 ms (medica), calculée deux fois par image : pas besoin de cache.

### 2b · Couche de commandes
- ☑ `src/commands.rs` : `AddPage`, `DeletePage`, `InsertWidget`, `ReplaceWidget`, `DeleteWidget`, `MoveWidget`,
  `SetProps`, `SetAppState`, `SetDataType`. Chaque commande vérifie ce qu'on lui donne et ne change rien si elle
  refuse (un widget ne peut plus être déplacé dans lui-même ; avant, il disparaissait de la copie en mémoire).
- ☑ Le serveur MCP passe par ces commandes ; nouvel outil `set_props` (quelques props d'un widget, les autres
  restent ; prop inexistante refusée avec le bon nom).
- ☐ Reporté à la phase 4 : faire passer les panneaux de l'éditeur par les commandes. Ces panneaux
  (`right.rs`, 6 000 lignes) seront remplacés par ceux du registre : les convertir maintenant serait du travail
  jeté. L'annulation de l'éditeur marche déjà (instantanés), et les commandes de l'agent y entrent aussi.
- ☐ `SetActions` et `SetTheme` : avec le registre (le format des actions et du thème y sera décrit).

### 2c · Versions et concurrence
- ☑ **Fusion au lieu d'écrasement** : avant, à la fin d'un tour, le projet de l'agent remplaçait celui de
  l'éditeur, et tout ce que la personne avait changé pendant le tour était perdu. Maintenant
  (`ai_builder::merge_agent`, fusion à trois versions `project_settings::merge_json`) : base = projet au début du
  tour puis dernier import de l'agent ; ce que chacun a changé est gardé ; si les deux ont changé la même
  valeur, la version de la personne reste et celle de l'agent est enregistrée dans Versions.
- ☑ Une version « Before AI: <demande> » est enregistrée au début de chaque tour (`versions::capture`).
- ☑ Projets illisibles : listés sur le tableau de bord (« ⚠ n unreadable », détail au survol) au lieu de
  disparaître ; `dashboard.json` n'est plus pris pour un projet.

- Portes : T1 ✓ (378 tests), T5 ✓ (identique), T7 non lancé.
- Reste noté : `flowcraft/project.json` encore complet pour l'agent sans MCP (≈ 10 M tokens sur medica) ; la
  phase 6 le remplace par les fichiers Dart. Les instantanés de `versions.rs` se lisent sans
  `project_from_json` : à brancher avant le premier changement de format (phase 3).

## Phase 3 · avancement (16/11/2026)

Fait (commit `9a6e06e`, 382 tests, T5 identique) :
- ☑ `src/dart.rs` : arbre de code (`Call` : nom, arguments en ligne, arguments nommés, enfant) imprimé dans la
  mise en page du générateur ; chaque appel déclare ses imports, que `Gen` récolte (`Gen::imports`).
- ☑ `src/widgets/` : registre (`WidgetSpec`, `PropSpec` : nom Flutter, libellé du panneau, type, variable ⚙,
  champs de stockage, lecture / écriture). Text y est décrit une fois : 21 props, règle « selectable + actions »,
  code (Text / AutoSizeText / GradientText / SelectionArea / AnimatedDefaultTextStyle), paquets.
- ☑ Bug corrigé : un Text sélectionnable ou animé recevait ses enveloppes deux fois (marge, alignement, gestes,
  visibilité, animations), par exemple `Padding(SelectionArea(Padding(Text)))` : 16 px au lieu de 8 dans l'app.
- ☑ `insert_additional` visait le « Text » de `AnimatedDefaultTextStyle` : il vise le vrai constructeur.
- ☑ L'agent lit (`get_page`) et écrit (`insert_widget`, `set_props`, `project.json`) les props de Text sous leurs
  noms Flutter (`fontSize`, `textAlign`, `maxLines`…) ; outil `get_schema` ; aller-retour exact vérifié sur tous
  les widgets des projets de test.
- ☑ Bug corrigé : AGENTS.md indiquait les couleurs `{"Hex": "#FF5722"}`, une forme que le format refusait (tout le
  projet de l'agent était rejeté). Acceptée maintenant, ainsi que `"#FF5722"` et `"Primary"` dans les props de Text.
- ☑ Les instantanés de Versions passent par la conversion de format.

- ☑ **Panneau de Text produit par le registre** (16/11). Le registre décrit la composition (`WidgetSpec::panel` :
  lignes, lignes doubles, conditions, notes, interrupteurs) ; `src/widgets/panel.rs` dessine des éditeurs
  partagés (style du thème, police, graisse, barre de style, taille, nombre, couleur, alignement, ombres,
  débordement) qui serviront à Button, TextField et aux ~12 widgets du `text_block` ; les éditeurs propres à
  Text (dégradé, animation) sont dans `text.rs`. La branche Text de `right.rs` est supprimée (−107 lignes nettes).
- ☑ **Porte T4 automatique** (`src/panel_fingerprint.rs`, `golden/panels/`) : le panneau est dessiné sans fenêtre et
  chaque forme (texte, position, taille, couleur) est comparée à la référence enregistrée **avant** le changement :
  identique pour Text (8 états : simple, stylé, auto size, dégradés linéaire et radial, animation, sélectionnable,
  variable) et pour TextField (référence prise avec l'ancien `right.rs`). Un test de clics vérifie que le
  panneau modifie bien le Text (italique, alignement, Selectable).
- ☐ Dessin du canevas de Text : avec la phase 5 (moteur de mise en page exact), pas avant.

**Décision de fin de phase 3 (16/11) : conception validée**, avec les deux ajustements ci-dessous (stockage
reporté, composition du panneau dans le registre). Phase 4 : même méthode widget par widget, chacun avec sa
signature de panneau enregistrée avant et T5.

Décisions prises par le pilote (changent le plan) :
- **Stockage** : les props restent dans `model::Props` jusqu'à ce que tous les widgets soient dans le registre.
  Text range sa police et ses ombres dans la structure du Button (`Props.button`) : changer le stockage d'un seul
  type mélangerait deux formats dans les mêmes structures. Comme chaque prop du registre dit déjà où elle est
  rangée (`fields`), le passage au format 2 (props par type) se fera d'un coup en fin de phase 4, par une
  conversion automatique.
- **Frontière du générateur** : le registre produit le widget lui-même ; les enveloppes communes (marge,
  alignement, gestes, focus, visibilité, requêtes, animations) restent dans `Gen::node_inner` et deviendront des
  appels de l'arbre de code en phase 7, avec la suppression des retouches de texte (`apply_advanced`,
  `insert_additional`).
- **Disque** : `target/debug` avait rempli le disque (50 Go). Les fichiers objets laissés par d'anciennes
  compilations (11 Go) et le cache incrémental (12 Go) ont été supprimés le 16/11 ; à surveiller.

## Phase 3 · Registre et arbre de code, pilote sur Text (≈ 2 semaines)

But : valider la conception complète sur un seul widget avant de l'étendre.

- ☐ **Interface d'un widget** (un module `widgets/<nom>.rs`), sur le modèle des classes `…CodeGen` de
  l'original :
  - `props()` : liste typée (nom Flutter, type, défaut, plage, liable à une variable, ligne du panneau) ;
  - `rules()` : diagnostics propres au widget ;
  - `code()` : construit l'arbre de code (pas de texte) ;
  - `imports()` / `packages()` / `state_values()` ;
  - `layout()` / `paint()` pour le canevas.
- ☐ **Stockage des props** : valeurs typées rangées par nom (`BTreeMap<&str, Value>`), validées par le registre.
  Conversion automatique depuis l'ancien `Props` + `spec` (format 1 → 2).
- ☐ **Arbre de code Dart** (`dart_ir.rs`) : appels, arguments nommés, listes, fonctions, imports portés par les
  nœuds ; une imprimante qui produit exactement la mise en forme actuelle (T5 identique).
- ☐ **Panneau produit par le registre** pour Text, comparé à la capture de l'original (T4).
- ☐ **Schéma** : `get_schema("Text")` en JSON, produit par le registre.
- ☐ Le chemin de Text dans `Gen::widget()`, `right.rs`, `render.rs`, `inspector.rs`, `audit.rs` est supprimé.
- Portes : T1 à T5. Décision écrite : on continue, ou on ajuste l'interface avant de l'étendre.

## Phase 4 · Migration de tous les widgets, famille par famille (≈ 6 à 10 semaines)

Pour chaque widget, la même liste (méthode validée sur Text) :
☐ signature du panneau enregistrée **avant** (golden/panels/<widget>/) · ☐ module du registre (props aux noms
Flutter, `fields`, règles, code en arbre, paquets, panneau) · ☐ panneau identique (T4) · ☐ export identique (T5) ·
☐ aller-retour de l'agent exact · ☐ ancien code supprimé de `codegen.rs`, `right.rs`, `app.rs` · ☐ schéma publié.
Le stockage (format 2) change une seule fois, à la fin de la phase (fait le 16/11 : widgets enregistrés compacts, voir
« À la fin de la phase » ; le `Props` commun en mémoire reste, sa suppression est l'étape suivante).

Ordre (du plus utilisé et du plus structurant au plus rare) :

1. ☑ **Mise en page** (terminée le 16/11) : ☑ Container, ☑ Row, ☑ Column, ☑ Flex, ☑ Stack, ☑ Wrap, ☑ Spacer,
   ☑ Divider, ☑ VerticalDivider (registre, 16/11). Padding, Align, Expanded / Flexible et SizedBox ne sont pas des
   types de widgets dans FlowCraft : ce sont des réglages communs à tous (enveloppes de `Gen::node_inner`), traités
   en phase 7.
   Enfants (16/11) : `dart::Call` porte le code de ses enfants (`Child::Lines`, lignes à niveau relatif) que
   `Gen::children_block` / `Gen::block` écrit là où l'appel sera imprimé (imports dans `Gen::imports`, corps
   d'actions laissés à la marge) ; Row, Column, Flex et ListView s'en serviront.
   Notes (16/11) : `dart::Call` a une mise en page sur une ligne (`Spacer(flex: 1),`) ; la largeur des
   séparateurs s'appelle `lineWidth` pour l'agent, pas `width` : son project.json peut porter le champ stocké
   `width` (un autre champ), le nom Flutter viendra avec le format 2.
   Container (16/11) : `fillColor` et non `color` pour la même raison (le champ stocké `color` est la couleur
   d'un texte) ; width / height restent des champs stockés communs, comme pour Stack. `dart::Arg::Call` écrit un
   argument sur plusieurs lignes (`decoration: BoxDecoration(`) et `Child::Same` un enfant au niveau de son
   parent (`SafeArea(…, child:` puis `Container(`) ; `Gen::child_block` écrit « child: » et le premier enfant.
   Un prop peut ranger une entrée de `spec` (`spec.radii`, `spec.min_width_unit`…) : la relecture de l'agent
   retire une entrée absente au lieu d'écrire null. Card et Tooltip gardent leur branche de `Gen::widget` et
   partagent `Gen::radius_code` et l'éditeur `Radius`.
   Row, Column, Flex (16/11) : un module (`widgets/flex.rs`, trois SPEC) ; props `mainAxisAlignment`,
   `crossAxisAlignment`, `scrollable`, `physics` (classe Flutter ou null), `spacing`, `applyToStartEnd`,
   `startSpacing`, `endSpacing`, plus `primary` / `intrinsicWidth` (Column), `intrinsicHeight` (Row), `direction`
   (Flex). Main Axis Size n'est pas un prop : c'est le champ « mainAxisSize » des Additional Properties
   (`inspector.widget_fields`), que le panneau modifie par `PanelCtx::fields` (avec `children` et `undone` pour
   Scrollable, refusé au-dessus d'un enfant Expanded / Spacer). `Gen::children_block_ends` écrit la liste avec
   `.addToStart` / `.addToEnd`. Les déclencheurs de défilement, Start at End, la liste positionnée et les
   séparateurs ne concernent que ListView, qui garde sa branche (famille 4) et partage les champs d'espacement.
   Règles partagées (`widgets/rules.rs`) : `nested_dynamic` est dans les règles de Row, Column, Flex, Wrap et Stack,
   `project_issues` l'appelle encore pour ListView et GridView ; `nested_primary_scroll` reste appelée par
   `project_issues` pour tous les widgets, à sa place (avant les vérifications propres au widget : la mettre dans
   les règles de Column changerait l'ordre). La vérification RichTextSpan passe avant les règles du registre pour
   garder l'ordre (`layout_issues_come_as_before`).
2. ☑ **Base** (terminée le 16/11) : ☑ RichText (et ses enfants RichTextSpan), ☑ Icon, ☑ Image, ☑ CircleImage,
   ☑ Button, ☑ IconButton, ☑ Card, ☑ ToggleIcon, ☑ Badge (registre, 16/11).
   Icon, IconButton, ToggleIcon (16/11) : `widgets/icon.rs` donne `Icon(icon, color:, size:)` sur une ligne aux trois ;
   props `icon`, `size`, `color` (Icon), `iconSize` / `iconColor` / `buttonSize` (nombre ou « <n>% »), `fillColor`,
   `borderColor`, `borderWidth`, `borderRadius`, `showLoadingIndicator`, `disabled`, `disabledColor`,
   `disabledIconColor`, `hoverStyle`, `hoverColor`, `hoverIconColor` (IconButton), `initialValue` (pas `value` : le
   champ stocké `value` est un nombre), `onIcon…`, `offIcon…` (ToggleIcon ; un `offIcon` vide suit l'icône allumée).
   `dart::Arg::Lines` : un argument écrit par le générateur au milieu des autres (`onPressed: () async {`, les actions,
   `},`). Les panneaux ont des sections après la leur (`WidgetSpec::sections` : Icon Properties et les lignes
   chargement / Disable / survol d'IconButton). La note « has no action » (Button, IconButton) est
   `rules::missing_action`, appelée par `project_issues` à sa place.
   Badge (16/11) : les props du bloc de texte sont celles de Text (consts de `widgets/text.rs`), l'éditeur
   `Editor::TextBlock` est `right::text_block` (servira aux autres widgets du bloc) ; `badgePadding` et non `padding`
   (le champ stocké est la marge du widget), `alignment` (`topStart` / `topEnd`), `isLabelVisible`, `backgroundColor`.
   Image, CircleImage (16/11) : `widgets/image.rs`, deux SPEC. Props `path`, `fit`, `borderRadius` (la const de
   Container), `cacheWidth` / `cacheHeight` (Mem Width / Height, spec `mem_w` / `mem_h`), `cached`, `showErrorImage`
   (un interrupteur ; `errorBuilder` est le builder), `useBlurHash` / `blurHash` (null tant que le panneau n'a rien
   écrit dans `spec` : relecture exacte de « false » comme de l'absence), `alignment` (Alignment, sur
   `form.image_align`), `expandable`, `hero` ; CircleImage : `diameter` (largeur stockée et son unité, comme
   `buttonSize` : `widgets::width_value` / `set_width_value`, éditeur partagé `panel::width_cell`), sans alignement,
   Hero ni Blur Hash ; width / height restent des champs stockés communs. `dart::Child::Open` (`ClipRRect(…, child:
   Image.network(…,` puis `)),`) et `Child::Continued` (l'InkWell de Make Expandable, dont la première ligne
   s'ouvre sur `InteractiveViewer(child:`) ; OctoImage / CachedNetworkImage et les anciens remplacements de texte
   (`memCacheWidth`, `errorWidget`) sont refaits sur les appels. Les imports octo_image / cached_network_image
   restent posés par la passe de `all_files` (fichiers identiques). `PanelCtx` porte `media_directory` et
   `imported` (image choisie sur le disque). Règles « wider than most screens » et « Image file is missing » dans
   le registre, à la place de ses règles dans la liste. Signatures T4 : le panneau ne lit ni le disque ni le
   réseau (`media::preset`, tests).
   Button (16/11) : `widgets/button.rs`. Le bloc de texte reprend les props de Text (`color` y est la couleur du
   texte) ; `icon`, `iconSize`, `iconColor`, `iconAlignment` (`start` / `end`), `iconPadding`, `fillColor`,
   `elevation`, `borderColor`, `borderWidth`, `borderRadius` (la const de Container), `buttonPadding` (et non
   `padding` : le champ stocké d'un Button est le padding de FFButtonOptions, celui des autres widgets est autour
   d'eux ; le padding autour du bouton est `spec.outer_padding`), `showLoadingIndicator`, `disableOptions` (et non
   `disabled` : l'interrupteur n'active que les options, le bouton est désactivé tant que la condition ⚙
   « disabled » tient), `disabledColor`, `disabledTextColor`, `disablePreview`, `hoverStyle`, `hoverColor`,
   `hoverBorderColor`, `hoverTextColor`, `hoverElevation` ; width / height restent des champs stockés communs.
   onPressed est un `Arg::Lines` (`Gen::block`), FFButtonOptions un `Arg::Call`. La bordure de focus
   (FFFocusIndicator autour du bouton, hors de son alignement) et le padding extérieur restent des enveloppes de
   `Gen::node_inner`. Le panneau garde ses éditeurs propres là où il diffère de Text (Font Family vide et « Theme
   font », Font Weight qui ignore Bold, Shadows en gras, style « bs ») ; `panel::Section::Always` dessine les
   lignes de Disable et de survol quelle que soit la recherche, comme avant ; le ⚙ d'Icon Properties est dessiné
   après la section, à la place qu'il avait. Signature T4 : la configuration crée le style de widget du thème
   choisi.
   Card (16/11) : `widgets/card.rs`. Props `fillColor` (libellé Color, ⚙ `fill` ; pas `color`, le champ stocké d'un
   texte, comme Container), `elevation`, `borderRadius` (la const de Container, ses coins et leurs ⚙) ; panneau
   Color ⚙ | Elevation ⚙ (`Editor::Value`) et l'éditeur des coins (`Editor::Radius`). Le code écrit le premier enfant
   dans un Padding quand la Card en a un (`Gen::padded_child_block` ; `child_block` en est le cas sans padding).
   Tooltip, qui partageait la branche de Card, garde la sienne dans `Gen::widget` (famille 6 ; registre le 16/11, 6A).
   RichText, RichTextSpan (16/11) : `widgets/rich_text.rs`, deux SPEC (`SPEC`, `SPAN`). Props de la RichText :
   `themeStyle`, `fontFamily`, `fontWeight`, `bold`, `fontSize`, `color` (⚙ `text_color`), `lineHeight`,
   `letterSpacing`, `textAlign`, `maxLines` (consts de `widgets/text.rs`, aide « not exported » là où l'export les
   ignore) ; du span : `text`, `themeStyle`, `color` (sa couleur, le même champ stocké), `fontSize`, `bold` (w700),
   `italic`, `underline`, avec les clés de variable que l'export lit (`text`, `color`, `font_size`) bien que le
   panneau du span n'ait pas de ⚙. Le code construit les spans en appels (`TextSpan`, `recognizer` en `Arg::Lines`,
   `WidgetSpan` / `FFFocusIndicator` pour une bordure de focus) ; `dart.rs` gagne `Arg::List` (`children: [`…`],`),
   `Child::Function` (`Builder(builder: (context) {`…`}),`) et `Call::statement` (`final richText = RichText(`…`);`,
   `return MouseRegion(`…`);`) pour la RichText de l'app sélectionnable. L'import `package:flutter/gestures.dart`
   reste posé par `page_file` / `component_file` quand l'arbre a une RichText (`rich_text::GESTURES_IMPORT`) : un
   `Call::import` ne verrait pas les RichText écrites par un autre `Gen`. Le span est un type enfant : son panneau
   remplace tout le panneau (`rich_text::span_panel` : « Back to RichText », puis `SPAN.panel` et `SPAN.sections`
   Text Style et Testing ; `PanelCtx::testing_key`) ; l'éditeur des spans (« Rich Text Content », au-dessus de
   Visibility) est `rich_text::spans_editor` ; tous deux prennent l'éditeur (sélection, insertion annulable).
   La vérification « RichTextSpan can only be used as a child of RichText » est `rules::misplaced_spans`, appelée
   par `project_issues` à sa place (sur le parent, avant ses règles). Signatures T4 : Card 8 états, RichText 7,
   RichTextSpan 5 (le span choisi dans sa RichText) ; export : `cards_and_rich_texts_export_as_before`.
3. ☑ **Formulaires** (terminée le 16/11) : ☑ TextField, ☑ Checkbox, ☑ CheckboxListTile, ☑ CheckboxGroup, ☑ Switch,
   ☑ SwitchListTile, ☑ RadioButton, ☑ DropDown, ☑ ChoiceChips, ☑ Slider, ☑ RatingBar, ☑ CountController, ☑ PinCode,
   ☑ CreditCardForm, ☑ Signature (registre, 16/11).
   Checkbox, CheckboxListTile, Switch, SwitchListTile (16/11) : `widgets/checkbox.rs` et `widgets/switch.rs` (deux
   SPEC chacun), avec ce qu'ils partagent dans `widgets/toggle.rs` (valeur, onChanged, Disable Options) et
   `widgets/list_tile.rs` (la tuile). Props : `initialValue` (pas `value` : le champ stocké est un nombre ; ⚙
   « checked »), `disableOptions` (⚙ « disabled » : la condition), `disablePreview`, les couleurs désactivées (une case
   de `form.disabled_colors` chacune : `disabledCheckColor` ; `disabledActiveColor` / `disabledActiveThumbColor`,
   `disabledActiveTrackColor`, `disabledInactiveTrackColor`, `disabledInactiveThumbColor`), `platformType` (adaptive /
   android) ; Checkbox : `activeColor`, `borderColor` (Flutter `side` ; « Unchecked Color » sur la tuile), `checkColor`,
   `borderRadius` (⚙ « radius »), `circularCheck` (pas `circular` : champ stocké d'une ProgressBar), `visualDensity`
   (standard / compact) ; la tuile a `checkboxRadius` (exporté, sans ligne du panneau) ; Switch : `activeColor` (tuile :
   `activeThumbColor`), `activeTrackColor`, `inactiveTrackColor`, `inactiveThumbColor` ; tuiles : `title`, `subtitle`
   (vide pour aucun), `titleStyle` / `subtitleStyle` (le TextLook en objet aux clés de Text, clés absentes gardées),
   `tileColor`, `contentPadding` (null ou [start, top, end, bottom]), `borderRadius` (null, un nombre ou les quatre
   coins, ⚙ par coin), `dense`, `controlAffinity` (trailing / leading). Aucune règle propre dans `project_issues`.
   `dart::Arg::Callback` : onChanged dont le corps est à la marge (`Gen::callback_body`, toujours sur un générateur à
   part : bug « (tous) » ci-dessous), qui garde `}, activeColor: …` sur un appel d'une ligne ; `widget_callbacks` ne
   réécrit plus ces types. `dart::Child::SameJoined` : la tuile au niveau de son `Material(color: Colors.transparent,
   child:`, les deux fermés par `)),`. thumbColor / trackColor d'une SwitchListTile restent sur une ligne
   (`Arg::Lines`). La section Platform reste dans `right.rs` (partagée avec Slider, fermée par défaut : la signature
   « android » est celle du Switch neuf) ; les sections Title / Subtitle sont `list_tile::SECTIONS`, dessinées par
   `right::list_tile_text`, que ListTile appelle aussi (signature ListTile prise avant). Limite de la relecture de
   l'agent : une Checkbox ne montre que la case 0 de `form.disabled_colors` ; les cases 1 à 3 (celles d'un Switch,
   sans effet sur une Checkbox, que seul un project.json écrit à la main peut poser) ne reviennent pas. Signatures
   T4 : Checkbox 8 états, Switch 7, CheckboxListTile 8, SwitchListTile 8, ListTile 3 ; export :
   `form_toggles_export_as_before` (page entière, `golden/widgets/form_toggles.dart`).
   DropDown, RadioButton, ChoiceChips, CheckboxGroup (16/11) : un module chacun (`widgets/drop_down.rs`,
   `radio_button.rs`, `choice_chips.rs`, `checkbox_group.rs`) et ce qu'ils partagent dans `widgets/options.rs`
   (`options`, ⚙ « options » pour une variable liste, « Define Options », onChanged en `Arg::Callback` avec les
   actions On Selected). Les lignes de spec (`Props.spec`, widget_specs.rs) deviennent des props aux noms Flutter
   par `widgets::spec_prop!` / `SpecValue` : null tant que l'entrée n'est pas écrite (le défaut de la ligne), la
   valeur typée quand le texte stocké est sa forme, sinon le texte tel quel (« 40.0 » tapé, « » vidé) : relecture
   exacte, sauf une couleur écrite à la main sous une autre forme que celle du panneau (même couleur, forme du
   panneau). Les tables de lignes de DropDown, RadioButton et CheckboxGroup sont les `ROWS` de leurs modules
   (`widget_specs::rows` y renvoie ; `right::spec_ui` les dessine toujours). Noms : `menuElevation` (le champ stocké
   `elevation` est une ombre), `dropdownIcon` (champ stocké `icon`), `optionSpacing` (champ stocké `spacing`),
   `initialValue` (champ stocké `value`), `chipSpacing` (rangé dans `spacing`), `selectedChipColor` (rangé dans
   `fill`), `buttonPosition` (left / right : Flutter `buttonOnRight`), `fixPosition` (`isOverButton: false`) ; les
   styles de puce sont des objets (`backgroundColor`, `iconColor`, …, `textStyle` comme le `titleStyle` d'une
   tuile), le style sélectionné du RadioButton et le style non coché du CheckboxGroup des props à plat
   (`selectedThemeStyle`, `uncheckedFontSize`…). `dart::Call::trailing_comma` : `FlutterFlowRadioButton(…,
   buttonOnRight: false,),`. La relecture de l'agent écrit une clé de spec contenant des points (« selected.size »)
   comme une seule entrée. Les sections Layout, Disable et Selected / Unselected Chip Style de ChoiceChips sont ses
   `sections`. Aucune règle propre dans `project_issues` ; `variable_sources` inchangé. Signatures T4 : DropDown 7
   états, RadioButton 6, ChoiceChips 6, CheckboxGroup 5 ; export : `form_options_export_as_before` (page entière,
   `golden/widgets/form_options.dart`).
   TextField (16/11) : `widgets/text_field.rs`, 45 props. `initialValue` (pas `value` : champ stocké d'un nombre, auquel
   sa ⚙ est liée), le bloc de texte de Text, `labelText` / `hintText` (champs stockés `label` / `hint`),
   `alignLabelWithHint`, les styles personnalisés en lignes de spec (`customLabelStyle`, `labelThemeStyle`,
   `labelFontSize`, `labelColor`, de même `hint…` et `error…` ; la table TEXT_FIELD devient `text_field::ROWS`),
   `borderType` (outline / underline / none ; null : outline), `filled`, `borderColor`, `fillColor`, `focusBorderColor`,
   `errorBorderColor`, `borderWidth`, `borderRadius`, `hoverColor`, `contentPadding`, `isDense`, `prefixIcon` (« star »,
   celle d'un champ neuf, n'est pas exportée), `obscureText` (champ stocké `obscure`), `showPasswordToggle`,
   `passwordIconAllowKeyboardTraversal`. Le type de clavier, Max Length, Min / Max Lines, le masque, le filtre, l'icône
   d'effacement… restent des champs des Additional Properties (`inspector.widget_fields`, comme Main Axis Size) :
   leur table (`text_field::ADVANCED`), les lignes du mot de passe, les arguments « special » et l'insertion
   TextFormField ↔ Text sont dans le module, `inspector.rs` les appelle à leur place. onFieldSubmitted est un argument
   en ligne (`TextFormField(onFieldSubmitted: (value) async {` sur la première ligne, comme la réécriture de texte qu'il
   remplace), onChanged un `Arg::Callback` ; On Focus Change reste le Focus de `widget_callbacks`, la bordure de focus
   entoure l'œil du mot de passe (TextField reste exclu du FFFocusIndicator de `node_inner`). Le panneau partage les lignes du
   bloc de texte de Text (`text.rs` : THEME_STYLE_ROW…OVERFLOW_ROW) ; le groupe sans titre Width / Min Lines / Max Lines
   avant la section est `text_field::LEAD`, dessiné par right.rs. Aucune règle propre ; `variable_sources` inchangé
   (valeur et nœud de focus de la page). Signature T4 : 21 états (le harnais clique une section repliée par défaut,
   Icon Properties) ; export : `text_fields_export_as_before` (page entière, `golden/widgets/text_fields.dart`).
   Slider, RatingBar, CountController (16/11) : `widgets/slider.rs`, `rating_bar.rs`, `count_controller.rs` et ce
   qu'ils partagent dans `widgets/value.rs` (la valeur en double, `_ffValues` ou la variable ⚙ « value » ; la fonction
   de rappel en `Arg::Callback` avec les actions On Changed / On Selected ; un nombre entier rangé dans un flottant lu
   comme un entier). Slider : `initialValue`, `min` / `max` (les mêmes champs stockés), `stepSize` (form.step ; pas
   `step`, champ stocké d'un CountController), `activeColor`, `inactiveColor`, `showValue` (le `label` de Flutter),
   `roundValue`, `decimals`, `disabled`, `platformType` (celui de Switch, Android pour un Slider neuf) ; RatingBar :
   `initialRating`, `ignoreGestures` (Interactive inversé), `itemCount` (champ stocké `max`), `itemSize`, `icon` (vide :
   star_rounded), `ratedColor`, `unratedColor`, `itemPadding`, `direction` ; CountController : `count`, `stepSize`
   (champ stocké `step`), `minimum` / `maximum` (les limites des anciens projets, `limit` avec `min` / `max`, restent
   des champs stockés), `decrementIcon`, `incrementIcon`, `iconSize`, `decrementColor`, `incrementColor`,
   `disabledColor`, le bloc de texte de Text (`themeStyle` vide : Title Large), `contentPadding`, et la boîte :
   `fillColor`, `borderColor`, `borderWidth`, `borderRadius`, `elevation`. `widget_callbacks` ne réécrit plus ces types ;
   avec Round Value, onChanged reste `(v) => safeSetState(…)` sans actions (bug ci-dessous). RatingBar.builder garde sa
   virgule finale (`trailing_comma`), le CountController son Container (`Child::Inline`). Le panneau reprend les mêmes
   appels de dessin ; la section Platform reste dans `right.rs` ; `PanelCtx::query` (la recherche du panneau) garde
   ouvertes les sous-sections Style Properties et Container Properties du CountController, comme `sub_section(ui, &q,
   …)` avant. Aucune règle propre ; `variable_sources` inchangé (la valeur `value` de la page). Signatures T4 : Slider
   10 états (la section Platform ouverte), RatingBar 4, CountController 8 (sous-sections repliées) ; export :
   `form_values_export_as_before` (page entière, `golden/widgets/form_values.dart`).
   PinCode, CreditCardForm, Signature (16/11) : `widgets/pin_code.rs`, `credit_card_form.rs`, `signature.rs` ; les tables
   PIN_CODE et CREDIT_CARD de widget_specs.rs deviennent leurs `ROWS` (`widget_specs::rows` y renvoie, `right::spec_ui`
   les dessine ; `CURVES` devient pub(crate)). PinCode : `length` (champ stocké `columns`, ⚙ « columns »), les lignes en
   props aux noms de PinCodeTextField / PinTheme (`keyboardType`, `animationType`, `animationCurve` dont « unset »,
   `animationDuration`, `obscureText`, `obscuringCharacter`, `blinkWhenObscuring`, `blinkDuration`, `hintCharacter`,
   `autoFocus`, `enablePinAutofill`, `mainAxisAlignment`, `shape`, `fieldHeight`, `fieldWidth`, `borderRadius`,
   `borderWidth`, `activeColor`, `inactiveColor`, `selectedColor`, `errorTextSpace`, `errorBorderWidth`,
   `errorBorderColor`, `readOnly`, `useHapticFeedback`, `enableActiveFill`, `showCursor`, `cursorColor`), plus
   `showHintCharacter` (sans argument Flutter : hintCharacter écrit tant qu'il est allumé) et `backgroundColor` (les
   trois couleurs de remplissage de PinTheme), et le bloc de texte de Text (Pin Code Text Style, non exporté) ;
   onCompleted reste un argument en ligne de la première ligne (`PinCodeTextField(onCompleted: (value) async {`, comme
   la réécriture qu'il remplace), onChanged un `Arg::Callback` ; `widget_callbacks` ne réécrit plus le PinCode.
   CreditCardForm : `obscureNumber`, `obscureCvv`, `lineSpacing` (le `spacing` de FFCreditCardForm ; champ stocké
   `spacing` d'un autre sens), le bloc de texte de Text (exporté, sauf Text Align et Overflow), `borderType` (outline /
   underline / none), `filled`, `borderColor`, `fillColor`, `borderWidth`, `borderRadius`, `contentPadding`, `dense` ; un
   appel sur une ligne. Signature : `penColor` (champ stocké `color`), `penStrokeWidth`, `backgroundColor` (champ stocké
   `fill`), `exportBackgroundColor` ; width / height restent des champs stockés communs ; `ClipRect(child: Signature(…,),),`
   sur une ligne (`trailing_comma`). Les signatures gardent leur contrôleur à l'export (`_ffSignatures` de l'état de la
   page) ; Clear / Upload Signature restent dans actions.rs. Paquets (pin_code_fields, signature) et la classe
   FFCreditCardForm de flutter_flow_widgets.dart restent dans codegen.rs (fichiers identiques). Panneaux : les mêmes
   appels (Pin Length ⚙ puis `spec_ui` ; `spec_ui` ; la paire de tailles et les couleurs de Signature, aides au survol) ;
   la branche « Length » inaccessible de `widget_props` et celle de CreditCardForm dans `extra_props` (Card color,
   Gradient To, jamais dessinée) sont supprimées. Aucune règle propre ; `variable_sources` inchangé. Signatures T4 :
   PinCode 6 états, CreditCardForm 5, Signature 5 ; export : `form_specialised_widgets_export_as_before` (page entière,
   flutter_flow_widgets.dart et pubspec.yaml, `golden/widgets/form_specialised*`).
4. ☑ **Listes et collections** (terminée le 16/11) : ☑ ListView, ☑ GridView, ☑ StaggeredView (registre, 16/11),
   ☑ ReorderableList (pas un type de widget : c'est l'option Reorderable de ListView, passée au registre avec elle),
   ☑ PaginatedDataTable et ses enfants DataTableHeader, ☑ DataTable (registre, 16/11), ☑ ListTile, ☑ SlidableListTile
   et ses enfants SlidableActionWidget (registre, 16/11).
   ListTile, SlidableListTile, SlidableActionWidget (16/11) : ListTile dans `widgets/list_tile.rs` (avec ce que les
   tuiles de la famille 3 partageaient déjà : Title / Subtitle, `titleStyle` / `subtitleStyle`), SlidableListTile et
   son type enfant dans `widgets/slidable_list_tile.rs` (`SPEC`, `ACTION`). Props de ListTile : `title`, `subtitle`,
   `titleStyle`, `subtitleStyle`, `tileColor` (champ stocké `fill`, ⚙ « fill » pour l'agent), `contentPadding` (null :
   12, 0, 12, 0), `borderRadius` (champ stocké `radius`, ⚙ « radius » : BorderRadius.circular), `cornerRadii`
   (`list_tile.radius`, null tant que le panneau ne l'a pas posé, ⚙ par coin ; le `borderRadius` des tuiles de la
   famille 3 est ce champ-là, ici il est `radius`), `dense`, `leadingIcon` (spec `leading_icon`), `trailingIcon`,
   `trailingIconSize`, `trailingIconColor` (champs stockés `icon`, `icon_size`, `color`) ; SlidableListTile : `title`,
   `titleThemeStyle` (champ stocké `style`), `subtitle`, `subtitleThemeStyle`, `trailingIcon`, `tileColor`,
   `borderRadius` (sans ligne du panneau, écrit dans `shape`) ; SlidableActionWidget : `actionLabel` (le `label` de
   Flutter ; le champ stocké `label` est un autre champ), `backgroundColor`, `icon`. Code : `Child::Open` pour
   `Material(color: Colors.transparent, child: ListTile(` … `)),` ; le Slidable en arbre (`endActionPane` en
   `Arg::Call`, les SlidableAction en `Arg::List`, onPressed avec actions en `Arg::Lines` de `Gen::block`) ; le paquet
   flutter_slidable reste dans codegen.rs. Panneau : les mêmes appels ; les ⚙ de Leading / Trailing Icon Properties,
   placées d'après le curseur avant la section et dessinées après elle quelle que soit la recherche, sont des
   `Section::Always` ; « Slidable Properties » (bascule ListTile ↔ SlidableListTile, Add Action), qui change le type
   et les enfants, est `slidable_list_tile::slidable_properties`, appelée par right.rs à sa place ; le panneau de
   l'action remplace tout le panneau (`action_panel`, comme celui d'un RichTextSpan). La règle « ListTile is slidable
   but has no Slidable Actions » est `slidable_list_tile::missing_actions`, appelée par `project_issues` à sa place.
   Signatures T4 : ListTile 8 états, SlidableListTile 7, SlidableActionWidget 6 ; export : `list_tiles_export_as_before`
   (page entière, flutter_flow_widgets.dart et pubspec.yaml, `golden/widgets/list_tiles*`).
   ListView (16/11) : `widgets/list_view.rs`, 20 props : `separatorType` (spacing / component), `separatorComponent`,
   `dragHandleComponent`, `emptyListComponent` (l'id du composant, null pour aucun), `separatorWidth` / `separatorHeight`,
   `spacing`, `applyToStartEnd`, `startSpacing`, `endSpacing` (les consts de `flex.rs` : mêmes champs, mêmes ⚙, et la
   ligne Start | End Spacing `flex::ENDS`), `startAtEnd`, `reorderable`, `dragHandle` (default / entireItem / custom),
   `showEmptyListWidget`, `emptyListWidgetType` (null : component, ou image), `emptyListImage`, `emptyListViewInBuilder`,
   `emptyListWidth` / `emptyListHeight`, `emptyListCenter`. Axis, Shrink Wrap, Primary, Reverse et Scroll Physics ne sont
   pas des props : ce sont les champs des Additional Properties (`scrollDirection`, `shrinkWrap`, `primary`, `reverse`,
   `physics`), comme Main Axis Size de Column ; la description du schéma les nomme, leur table est `list_view::ADVANCED`
   (GridView la partage, ainsi que `list_view::physics_choice`) et `apply_advanced` les écrit toujours dans le code
   produit (`written_default`, `advanced_left_out`, `constructor`). Le code est un arbre : `ListView(` et ses enfants
   (`Gen::children_block`), `ReorderableListView.builder` / `ScrollablePositionedList.builder|separated` en `return …;`
   dans `Builder(builder: (context) {` (`Child::Function`), itemBuilder et onReorder en `Arg::Lines`, la poignée custom en
   appels (`Positioned.fill(child: Align(…))`), les écouteurs de défilement en `Child::Line`, Start at End et les index
   visibles en `Builder(` / `builder: (context) {` / `return` / la liste en `Call::statement("")`, l'Empty List Widget
   autour. FFBackendQuery (défilement infini) reste une enveloppe de `Gen::node_inner` ; `variable_sources` inchangé (il
   appelle `starts_at_end_as_plain_list` / `uses_scroll_direction_trigger` à leur nouvelle place). Panneau : les mêmes
   appels ; la section Empty List Widget, avant ListView Properties, est `list_view::EMPTY`, dessinée par right.rs à sa
   place ; `PanelCtx` gagne `components`, `paginated`, `index_host` et `name`. Règles : `rules::multi_child` (nested
   dynamic, à sa place) ; les erreurs de ListViewCodeGen et l'indice Shrink Wrap sont `list_view::issues`, appelée par
   `project_issues` à sa place ; `scroll_to_index_error` reste une règle de l'action. Signatures T4 : 21 états ; export :
   `list_views_export_as_before` (page entière et pubspec.yaml, `golden/widgets/list_views*`, 17 ListView) ; diagnostics :
   `list_view_issues_come_as_before` (la liste complète de `FlowApp::issues()`).
   GridView, StaggeredView (16/11) : `widgets/grid_view.rs` et `widgets/staggered_view.rs`. GridView, 6 props :
   `crossAxisCount` (champ stocké `columns`, ⚙ « columns » ; pas `columns`, le champ d'une longueur de PinCode),
   `crossAxisSpacing` (`spacing`), `mainAxisSpacing` (`form.main_spacing`, null : crossAxisSpacing), `childAspectRatio`
   (`aspect`), `startSpacing` / `endSpacing` (les consts de `flex.rs`) ; Axis (Is Horizontal, ⚙ « scroll_horizontal »),
   Shrink Wrap ⚙, Primary ⚙ et Scroll Physics restent les champs des Additional Properties de ListView
   (`list_view::ADVANCED`, `list_view::physics_choice`), nommés par la description du schéma. StaggeredView, 7 props :
   les mêmes `crossAxisCount`, `crossAxisSpacing`, `mainAxisSpacing` (consts de `grid_view.rs`, avec les clés de ⚙ du
   panneau `cross_axis_count`, `cross_axis_spacing`, `main_axis_spacing` et l'aide « isn't exported »), `startSpacing` /
   `endSpacing`, `shrinkWrap` et `scrollable` (`spec_prop!` sur `spec.shrink_wrap` / `spec.scrollable`). Code en arbre :
   `GridView(` et ses enfants (`Gen::children_block`) ; `Builder(builder: (context) {` (`Child::Function`), `final
   children =` la liste, puis `return MasonryGridView.count(…);` sur une ligne (`Call::statement`) ; `Gen::dynamic_list`
   et `Gen::list` deviennent pub(crate) ; le paquet flutter_staggered_grid_view reste dans codegen.rs ; `apply_advanced`
   relit le texte comme avant (doublons compris). Panneau : les mêmes appels ; Start | End Spacing est `grid_view::ends`
   (deux cellules `Cell::bound` sur `Editor::OptionalBox`), partagé par les deux ; `right::field_switch_bound` devient
   pub(crate). Règles : `rules::multi_child` pour GridView (à sa place), aucune pour StaggeredView ; le repli de
   `project_issues` (nested dynamic des types hors registre) est supprimé, plus aucun type n'en relevait.
   `variable_sources`, `inspector.rs` et `widget_specs.rs` inchangés. Signatures T4 : GridView 8 états, StaggeredView 7 ;
   export : `grids_export_as_before` (page entière et pubspec.yaml, `golden/widgets/grids*`, 13 GridView et 7
   StaggeredView) ; diagnostics : `grid_issues_come_as_before`.
   PaginatedDataTable, DataTableHeader, DataTable (16/11) : `widgets/data_table.rs`, trois SPEC (`SPEC`, `HEADER`,
   `DATA_TABLE`). PaginatedDataTable, 32 props aux noms de FlutterFlowDataTable : `numRows`, `builderRows`,
   `builderColumns` (non exporté), `paginated`, `selectableRows` (pas `selectable` : champ stocké d'un Text),
   `rebuildOnSelect`, `hidePaginator`, `showFirstLastButtons`, `tableWidth` / `tableHeight` / `minWidth` (pas `width` /
   `height`, la taille du widget : null, un nombre, « <n>% », « infinity » ; le choix PX | % gardé sans taille se lit
   « % », avec ∞ « infinity% », pour une relecture exacte), `headingRowHeight`, `dataRowHeight`, `columnSpacing`,
   `headingRowColor`, `rowColor`, `alternateRowColor` (null : rowColor), `sortIconColor`, `borderRadius`,
   `addHorizontalDivider`, `horizontalDividerColor`, `horizontalDividerThickness`, `addTopAndBottomDivider`,
   `hideDefaultHorizontalDivider`, `addVerticalDivider`, `verticalDividerColor`, `verticalDividerThickness`,
   `checkboxSelectedFillColor`, `checkboxUnselectedFillColor`, `checkboxUnselectedBorderColor`,
   `checkboxSelectedBorderColor`, `checkboxCheckColor`. Number of Columns n'est pas un prop : c'est le nombre d'en-têtes
   (un DataTableHeader et une cellule par colonne, `extra::resize_table_columns`), avec sa ⚙ « num_columns » (Dynamic
   Column Index) ; la description le dit, comme les lignes d'une liste et les valeurs Widget State. DataTableHeader :
   `widthMode` (auto / fixed / fill), `fixedWidth` (champ stocké `width`), `sortable`. DataTable (hors palette) :
   `columnLabels` (champ stocké `options`), `rowCount` (champ stocké `columns`, ⚙ « columns »). Code en arbre :
   `FlutterFlowDataTable<dynamic>(` ; columnsBuilder écrit par `Gen::block` (chaque DataColumn2 un appel, `label:
   DefaultTextStyle.merge(` en `Arg::Call`, l'enfant en `Arg::Lines`), dataRowBuilder en `Arg::Call` nommé `(item,
   index, selected, onSelectChanged) => DataRow`, les cellules en `Arg::Lines` ; `Gen::data_column` est supprimé. Le
   paquet data_table_2, l'import et `flutter_flow_data_table.dart` restent dans codegen.rs ; `variable_sources`
   (valeurs Widget State), `actions.rs` (action Data Table) et `extra.rs` (enfants, conversion des anciennes tables)
   inchangés. Panneau : les mêmes appels ; les sections de la table sont ses `sections` (dessinées à la place de
   l'ancien `table_sections` : rien ne s'intercale, la section commune est sautée), Selectable Checkbox Properties est
   un `panel::Section::When` (nouveau) ; Number of Columns passe par `PanelCtx::columns` (nouveau), que right.rs applique
   aux enfants après le dessin ; le panneau d'un en-tête remplace tout le panneau (`data_table::header_panel`) ; celui
   de DataTable est son `panel` dans la section commune (`right::options_editor` devient pub(crate)). Règles : les
   erreurs de paginatedDataTableErrors sont `data_table::issues`, appelée par `project_issues` à sa place. Signatures
   T4 : PaginatedDataTable 12 états, DataTableHeader 5, DataTable 3 ; export : `data_tables_export_as_before` (page
   entière, un composant, pubspec.yaml et le fichier de support, `golden/widgets/data_tables*`, 10 PaginatedDataTable
   et 3 DataTable) ; diagnostics : `data_table_issues_come_as_before`.
5. ☑ **Navigation et pages** (terminée le 16/11) : ☑ TabBar et ses enfants Tab (registre, 16/11), ☑ PageView, ☑ Carousel,
   ☑ Expandable, ☑ StickyHeader (registre, 16/11). AppBar et NavBar ne sont pas des types de widgets dans FlowCraft : ce sont des réglages de la page
   (Scaffold, barre de navigation de l'app), traités avec les enveloppes communes en phase 7.
   TabBar, Tab (16/11) : `widgets/tab_bar.rs`, deux SPEC (`SPEC`, `TAB`). TabBar, 44 props aux noms de TabBar /
   FlutterFlowButtonTabBar : `tabBarStyle` (indicator / button / toggleButton), `labelColor` (champ stocké `color`, ⚙
   « color »), `unselectedLabelColor` (⚙ « unselected_color »), `labelPadding` (null : défaut de Flutter), le style du
   libellé sur les champs d'un Text (`labelThemeStyle`, `labelFontFamily`, `labelFontWeight`, `labelBold`,
   `labelFontSize`, `labelLineHeight`, `labelLetterSpacing` avec leurs ⚙, `labelTextAlign` et `labelOverflow` non
   exportés, `labelShadows`, et `labelItalic` / `labelUnderline` / `labelLineThrough`, sans ligne du panneau mais
   exportés), `customUnselectedLabelStyle` et les `unselectedLabel…` (⚙ « unselected_size », « unselected_line_height »,
   « unselected_letter_spacing »), `indicatorColor`, `indicatorWeight` (⚙), `backgroundColor`, `unselectedBackgroundColor`,
   `borderColor`, `unselectedBorderColor`, `borderWidth`, `borderRadius`, `buttonElevation` (pas `elevation` : champ
   stocké d'une ombre), `buttonMargin`, `tabBarMargin` (le `padding` de TabBar ; le champ stocké `padding` est la
   marge du widget), `initialIndex` (⚙ « initial_tab_index »), `tabBarPosition` (top / bottom), `isScrollable`,
   `tabBarAlignment`, `preventSwipe` (⚙), `keepAlive`. Les onglets ne sont pas un prop : ce sont les enfants Tab et
   leurs pages PlaceholderWidget (« TabBar Page ») alternés, que la description explique ; l'onglet actif de
   l'éditeur (`tab_bar.active`, jamais enregistré) non plus. Tab : `text` (⚙ « text », lue par l'export sans ⚙ au
   panneau), `icon`, `iconSize`, `iconColor` (champ stocké `color`), `alignHorizontally` (`icon_inline`), `iconMargin`
   (champ stocké `padding`). Code en arbre : `DefaultTabController(` et `Column(` en appels, la barre `Align(` /
   `TabBar(` ou `FlutterFlowButtonTabBar(` en `Arg::Call`, les onglets en `Arg::List` (`Tab(` sur plusieurs lignes, ou
   `Row(` avec l'icône et `Tab(text: …,)` sur une ligne), onTap et les pages (KeepAliveWidgetWrapper, `Container()`
   pour une page manquante) écrits par `Gen::block`. Le contrôleur d'onglets n'est pas dans l'état de la page : le
   `DefaultTabController` le tient (l'original le garde dans le modèle de la page). `uses_button_tab_bar` et l'import
   du fichier de support sont dans le module ; `flutter_flow_button_tabbar.dart` reste ajouté par `all_files`.
   Panneau : les mêmes appels ; Label, Tab et General Properties sont ses `sections` (la section commune est sautée,
   rien ne s'intercale) ; Active Tab (avec « + Add Tab ») est `tab_bar::active_tab`, appelée par right.rs à sa place ;
   le panneau d'un onglet remplace tout le panneau (`tab_bar::tab_panel`) et « Edit Label Style » passe par
   `PanelCtx::select_parent` (nouveau), que l'appelant applique après le dessin. Règles : « TabBar has no tabs » et
   « TabBar is improperly configured… » sont `tab_bar::issues`, appelée par `project_issues` à sa place (après les
   entrées d'actions, avant la bordure de focus). `extra.rs` (onglets par défaut, conversion des anciennes barres), la
   suppression d'un onglet avec sa page (app.rs), left.rs et le canevas inchangés. Signatures T4 : TabBar 12 états,
   Tab 6 ; export : `tab_bars_export_as_before` (page entière, un composant, pubspec.yaml et le fichier de support,
   `golden/widgets/tab_bars*`, 12 TabBar) ; diagnostics : `tab_bar_issues_come_as_before`.
   PageView, Carousel, Expandable, StickyHeader (16/11) : `widgets/page_view.rs`, `carousel.rs`, `expandable.rs`,
   `sticky_header.rs`. PageView, 18 props aux noms de PageView / SmoothPageIndicator : `scrollDirection` (horizontal /
   vertical), `allowSwipe` (false : NeverScrollableScrollPhysics), `keepAlive`, `updateOnSwipe`, `margin`, `initialPage` (⚙
   « initial_page_index »), `showIndicator`, `indicatorAlignment` (les noms d'AlignmentDirectional de Stack, ou {x, y} hors
   de la grille), `indicatorPadding`, `dotColor` / `activeDotColor` (⚙ « indicator_inactive » / « indicator_active »),
   `dotWidth`, `dotHeight`, `dotSpacing` et `dotRadius` (le `spacing` / `radius` de l'effet ; les champs stockés `spacing`
   et `radius` sont d'un autre sens), `expansionFactor`, `paintStyle` (fill / stroke : l'interrupteur Outline),
   `activePage` (spec « active_page », la page que montre le canevas, non exportée). Carousel, 11 props aux noms de
   CarouselOptions : `scrollDirection`, `initialPage`, `enableInfiniteScroll`, `disableCenter` (Wrap items in Center
   inversé, comme `ignoreGestures` de RatingBar), `viewportFraction`, `enlargeFactor` (0 : enlargeCenterPage false),
   `autoPlay`, `autoPlayAnimationDuration` (ms), `autoPlayDelay` (ms, sans nom Flutter : autoPlayInterval en est la
   somme), `pauseAutoPlayInFiniteScroll` (Replay inversé, sans ligne du panneau), `activePage`. Expandable, 13 props :
   `title` (le texte de l'en-tête, champ stocké `text`, ⚙ « text ») et ses lignes de spec (la table EXPANDABLE de
   widget_specs.rs devient `expandable::ROWS`) : `activeView`, `initiallyExpanded`, `tapHeaderToExpand`,
   `tapBodyToExpand`, `tapBodyToCollapse`, `backgroundColor`, `expandedAlignment` (center / start / end),
   `showTrailingIcon`, `expandIcon` / `collapseIcon` (Collapsed / Expanded Icon, noms du paquet expandable), `iconSize`,
   `iconColor`. StickyHeader : `overlapHeaders` (spec « overlap » ; la table devient `sticky_header::ROWS`). width /
   height restent des champs stockés communs. Le code est un arbre : PageView en `Container(` / `Stack(` (`Arg::List`),
   la marge en `Padding(…, child:` (`Child::Inline`), les pages écrites par `Gen::block`, On Page Swipe en argument en
   ligne de la première ligne (`PageView(onPageChanged: (value) async {`, comme la réécriture de `widget_callbacks` qu'il
   remplace, supprimée), les points en `Align(…, child: Padding(…, child:` (`Child::Open` d'un Padding `Child::Inline`) ;
   Carousel en `Container(` / `CarouselSlider(` / `CarouselOptions(`, les items par `Gen::block` ; Expandable en
   `ExpansionTile(` et ses enfants (l'original écrit un ExpandablePanel du paquet expandable ; l'écart est gardé) (`Gen::children_block` ; `Gen::children` n'avait plus d'appelant, supprimé) ;
   StickyHeader en appel dont `header:` / `content:` sont écrits par `Gen::block` (`Gen::one` devient pub(crate)). Aucune
   extension de `dart.rs`. `uses_page_indicator` et l'import préfixé de smooth_page_indicator sont dans `page_view.rs` ;
   les paquets (smooth_page_indicator, carousel_slider, sticky_headers) restent dans codegen.rs. Panneau : les mêmes
   appels ; PageView et Carousel sont un `Editor::Custom` chacun (Indicator Properties et Auto Play Properties restent
   leurs repliables internes) ; Expandable est Header (`Row::Property`, `Editor::TextLine`) puis `spec_ui` ; StickyHeader
   `spec_ui`. Le sélecteur « Active Page » au-dessus de Visibility est `page_view::active_page`, appelé par right.rs pour
   PageView, Carousel et SwipeableStack. Supprimés de right.rs : la branche PageView, la branche Carousel
   d'`extra_props`, le Header d'Expandable dans la branche des lignes de spec, et deux branches mortes (Expandable
   après la branche des lignes de spec, StickyHeader dans `extra_props` : une note et un curseur Spacing jamais
   dessinés ; un avertissement de compilation de moins). Aucune règle propre (`project_issues` inchangé) ; `extra.rs`
   (pages par défaut, dernière page non supprimable dans app.rs), `variable_sources` (`_ffPageControllers`,
   `_ffCarouselControllers`), actions.rs, left.rs et le canevas inchangés. Signatures T4 : PageView 10 états, Carousel 8,
   Expandable 7, StickyHeader 3 ; export : `navigation_widgets_export_as_before` (page entière, un composant,
   flutter_flow_widgets.dart et pubspec.yaml, `golden/widgets/navigation*`, 9 PageView, 7 Carousel, 4 Expandable,
   5 StickyHeader) ; diagnostics : `navigation_widget_issues_come_as_before`.
6. ☑ **Spécialisés** (terminée le 16/11 ; liste complète relevée le 16/11 dans `Kind` : le plan en oubliait 17), par groupes :
   ☑ 6A ProgressBar, Timer, Tooltip, AspectRatio, Blur, Transform (registre, 16/11) ;
   ☑ 6B Form, ConditionalBuilder, MouseRegion, Draggable, DragTarget, SwipeableStack, FlippableCard (registre, 16/11) ;
   ☑ 6C Markdown, HtmlView, Barcode, LottieAnimation, RiveAnimation (registre, 16/11) ;
   ☑ 6D VideoPlayer, AudioPlayer, YoutubePlayer, MediaDisplay, WebView, PdfViewer (registre, 16/11) ;
   ☑ 6E GoogleMap, StaticMap, PlacePicker, LanguageSelector, Calendar (registre, 16/11) ;
   ☑ 6F Chart (registre, 16/11) ;
   ☑ 6G MuxBroadcast, AdBanner, ChatPage, ChatPreview, GenUIChat (registre, 16/11).
   6A (16/11) : `widgets/progress_bar.rs`, `timer.rs`, `tooltip.rs`, `aspect_ratio.rs`, `blur.rs`, `transform.rs`.
   ProgressBar, 22 props aux noms de percent_indicator : `percent` (champ stocké `value`, ⚙ « value »), `circular`,
   `diameter` (nombre ou « <n>% », `form.diameter` et spec `diameter_unit`, le double du `radius` de Flutter),
   `lineWidth` (Thickness : champ stocké `height`, ⚙ « height »), `startAngle`, `animation` (⚙ « animate »),
   `progressColor` (champ stocké `color`, que la Text Color du bloc de texte montre et modifie aussi), `backgroundColor`
   (`fill`), puis le texte du milieu (`text`) et le bloc de texte (consts de `widgets/text.rs`, sans `color`). Timer, 18
   props : `initialTime` (en ms ; le champ stocké `value` est en secondes, la lecture de l'agent rend exactement les
   mêmes secondes), `countUp`, `format`, `updateInterval`, le bloc de texte. Tooltip, 26 props aux noms
   d'AlignedTooltip : `message` (champ stocké `text`), le bloc de texte, `triggerMode` (tap / longPress / manual),
   `preferredDirection` (down / up), et ses lignes de spec (la table TOOLTIP de widget_specs.rs devient
   `tooltip::ROWS`) : `showOnFocus`, `tailBaseWidth`, `tailLength`, `backgroundColor`, `offset`, `borderRadius`,
   `tooltipElevation` (pas `elevation` : le champ stocké est celui d'une Card), `waitDuration`, `showDuration`.
   AspectRatio : `aspectRatio` (champ stocké `aspect`), `ratioPreset` (spec « ratio »). Blur : `sigmaX` (champ stocké
   `value`), `sigmaY`, `applyBlur`, `backdrop`, `borderRadius` (`radius`), `fillColor` (`fill`), les deux derniers
   sans ligne du panneau. Transform (la table TRANSFORM devient `transform::ROWS`) : `transformType` (rotate / scale /
   translate), `angleDegrees`, `scale`, `dx`, `dy`, `alignment` (Transform Origin and Alignment), `implicitAnimation` ;
   le curseur Scale d'un ancien projet (champ stocké `value`) reste un champ stocké, toujours lu par l'export. Code en
   arbre : ProgressBar et Timer sur une ligne, Tooltip en `AlignedTooltip(` (enfant par `Gen::child_block`), les trois
   enveloppes à un enfant par `Gen::one_child_block` (nouveau : `child:` puis `[enfant][0],`), le Blur avec fond en
   `ClipRRect(…, child: BackdropFilter(` (`Child::Open`, le Container teinté en `Arg::Call`). `dart.rs` gagne
   `Call::open` : la première ligne finit sur son dernier code en ligne, sans la virgule ni le `child:` que la mise en
   page de l'enfant ajoute (`FFTooltipOnFocus(builder: (tooltipController) =>` puis l'AlignedTooltip à son niveau,
   `Builder(builder: (context) => ` d'un Blur sans Should Apply Blur). Les paquets (percent_indicator, aligned_tooltip)
   et les classes FlutterFlowTimer / FFTooltipOnFocus restent dans codegen.rs. Panneaux : un `Editor::Custom` chacun
   (les mêmes appels ; Transform et la fin de Tooltip par `spec_ui`) ; supprimés de right.rs : les branches
   ProgressBar, Tooltip et Timer, Transform de la branche des lignes de spec, et dans `extra_props` les branches
   AspectRatio et Blur, et une branche morte (Transform, un curseur Scale jamais dessiné). Aucune règle propre
   (`project_issues` inchangé) ; les actions Timer (actions.rs), `variable_sources`, `extra.rs` et le canevas
   inchangés. Signatures T4 : ProgressBar 11 états, Timer 6, Tooltip 7, AspectRatio 5, Blur 5, Transform 7 ; export :
   `specialised_a_widgets_export_as_before` (page entière, un composant, flutter_flow_widgets.dart et pubspec.yaml,
   `golden/widgets/specialised_a*`, 7 ProgressBar, 3 Timer et un bouton d'action Timer, 7 Tooltip, 4 AspectRatio,
   6 Blur, 10 Transform) ; diagnostics : `specialised_a_widget_issues_come_as_before` ; relecture de l'agent :
   `specialised_a_widgets_with_their_props_read_back_the_same`.
   6B (16/11) : `widgets/form.rs`, `conditional_builder.rs`, `mouse_region.rs`, `draggable.rs`, `drag_target.rs`,
   `swipeable_stack.rs`, `flippable_card.rs`. Form : `spacing` (le même champ stocké, ⚙ « spacing ») ; autovalidateMode
   reste fixe. ConditionalBuilder : `condition` (la première condition, champ stocké `label`), `elseIfConditions` (liste,
   spec « else_if », une ligne chacune), `shownBranch` (spec « cb_show », la branche du canevas, non exportée) ; « cb_branches »
   (le nombre d'enfants que le panneau garde) reste une entrée de spec visible telle quelle. MouseRegion : `opaque`,
   `cursor` (les noms de SystemMouseCursors, `defer` pour Automatic). Draggable : `dataType` (string / int / double /
   bool), `data` (le texte tapé, ⚙ « value »), `childWhenDragging`, `customFeedback`. DragTarget : `borderColor`
   (champ stocké `border_color`), `borderRadius` (champ stocké `radius`, sans ligne du panneau) ; la hauteur reste un champ
   stocké commun. SwipeableStack (les noms de FFSwipeableStack) : `loop`, `direction` (all / horizontal / vertical),
   `displayCount`, `nextCardScale`, `threshold`, `maxAngle`, `backCardOffsetX` / `backCardOffsetY`, `cardPadding`,
   `activePage` (la const partagée de `page_view.rs`). FlippableCard (les noms de FlipCard) : `flipOnTouch`, `direction`
   (horizontal / vertical), `speed` (ms), `editBack` (la face du canevas, non exportée). Les tables SWIPEABLE, DRAGGABLE,
   MOUSE_REGION et FLIPPABLE de widget_specs.rs deviennent les `ROWS` de leurs modules. Code en arbre : MouseRegion par
   `Gen::one_child_block` ; Form en `Form(` dont `child: Column(…` est un `Arg::Call` (enfants par `Gen::children_block`) ;
   Draggable, DragTarget et FlipCard en appels dont les enfants sont écrits par `Gen::block` (le feedback de Draggable
   rend toujours l'enfant avant de l'écrire) ; FFSwipeableStack en appel `open` (`…, children:` puis la liste ou la
   liste générée). `dart.rs` gagne `Call::picked` : une liste des branches et celle choisie (`[`, les branches,
   `][FFAppState().flag ? 0 : 1],`) pour ConditionalBuilder. Les paquets (flip_card) et la classe FFSwipeableStack
   restent dans codegen.rs ; les actions (Validate Form, Swipeable Stack, Flippable Card) dans actions.rs. Panneaux :
   les mêmes appels ; les quatre widgets à lignes de spec partagent l'éditeur `panel::spec_rows` ; Form (Spacing ⚙ en
   curseur), DragTarget (Border Color ⚙) et ConditionalBuilder sont des `Editor::Custom` ; `PanelCtx` gagne `vars`
   (les variables qu'une condition peut nommer) ; l'ajustement des enfants aux branches est
   `conditional_builder::fit_branches`, appelé par right.rs à sa place, après le panneau ; le sélecteur « Active Page »
   de SwipeableStack reste `page_view::active_page`. Supprimés de right.rs : `conditional_builder_ui`, `child_names`, les
   branches Form, ConditionalBuilder et DragTarget d'`extra_props` et quatre branches mortes (SwipeableStack,
   FlippableCard, MouseRegion, Draggable : des notes jamais dessinées, la branche des lignes de spec passant avant).
   Aucune règle propre (`project_issues` inchangé) ; `variable_sources`, `extra.rs`, actions.rs et le canevas inchangés.
   Signatures T4 : Form 5 états, ConditionalBuilder 6 (le menu des conditions ouvert ; le harnais donne trois variables
   d'app à ce widget), MouseRegion 4, Draggable 8 (sections repliées puis ouvertes), DragTarget 4, SwipeableStack 5,
   FlippableCard 4 ; export : `specialised_b_widgets_export_as_before` (page entière, un composant,
   flutter_flow_widgets.dart et pubspec.yaml, `golden/widgets/specialised_b*`, 4 Form, 5 ConditionalBuilder,
   5 MouseRegion, 9 Draggable, 4 DragTarget, 6 SwipeableStack, 5 FlippableCard et trois boutons d'action) ;
   diagnostics : `specialised_b_widget_issues_come_as_before` ; relecture de l'agent :
   `specialised_b_widgets_with_their_props_read_back_the_same`.
   6C (16/11) : `widgets/markdown.rs` (deux SPEC : `SPEC`, `HTML`), `barcode.rs`, `animation.rs` (deux SPEC : `LOTTIE`, `RIVE`).
   Markdown : `data` (champ stocké `text`, ⚙ « text »), `selectableText` (et non `selectable` : le champ stocké `selectable`
   est celui d'un Text ; ici `form.selectable`). HtmlView : `html` (champ stocké `text`, clé de variable « text » que l'export
   lit, sans ⚙ dans le panneau). Barcode, aux noms de BarcodeWidget : `dimensions` (2D / 1D), `barcode2D` (qrCode, dataMatrix,
   pdf417, aztec) et `barcode1D` (code128 … itf), les constructeurs de Barcode, `data` (Barcode Value, spec « value » ; le champ
   stocké `text`, la Data des anciens projets, reste un champ stocké que l'export lit tant qu'aucune valeur n'est tapée),
   `barcodeWidth` / `barcodeHeight`, `foregroundColor` (la `color` de BarcodeWidget : le champ stocké `color` n'est pas
   exporté), `backgroundColor`, `drawText`. LottieAnimation, aux noms de lottie : `source` (network / asset), `path` (le
   champ stocké `label`, chemin des anciens projets, reste un champ stocké lu tant qu'aucun Path n'est tapé), `animate` (Auto
   Animate), `repeat` (Animation Type : true pour Loop, false pour Once, le texte stocké sinon), `frameRate`,
   `animationWidth` / `animationHeight`, `fit` (les noms de BoxFit). RiveAnimation : `source`, `path`, `artboard`,
   `animations` (liste de noms, ou le texte stocké quand la liste ne le redonnerait pas : « A,B » sans l'espace du panneau),
   `animationType` (once / loop), `animate`, `previewAnimations` (le canevas, non exporté), `animationWidth` /
   `animationHeight`, `fit`. Les tailles des lignes de spec (spec « w » / « h » et leur unité « w_unit » / « h_unit ») sont
   lues par `widgets::spec_size_value` (un nombre, « <n>% », « inf », null tant qu'elles ne sont pas rangées) et
   `spec_size_prop!`, qui serviront aux lecteurs de 6D. Les tables BARCODE, LOTTIE et RIVE de widget_specs.rs deviennent
   `barcode::ROWS`, `animation::LOTTIE_ROWS` et `animation::RIVE_ROWS` (`widget_specs::SOURCE` partagé). Code en arbre : les
   cinq sur une ligne (`Call::one_line`), le Rive en `Container(…, child: RiveAnimation.network(…))` (`arg_call`) ;
   `codegen::fit_dart` devient `pub(crate)`. Les paquets (flutter_markdown, flutter_widget_from_html_core, barcode_widget,
   lottie, rive) restent dans codegen.rs, les actions Lottie Animation et Rive Animation dans actions.rs, la lecture des
   fichiers dans `rive_file.rs` et `lottie.rs`, l'export des médias inchangé. Panneaux : les mêmes appels ; Markdown et
   HtmlView sont des `Editor::Custom` (la branche d'`extra_props`), Barcode, Lottie et Rive l'éditeur partagé
   `panel::spec_rows` ; les éditeurs de lignes propres à ces widgets (Show Text grisé d'un code 2D, taille sans ∞ d'un Lottie,
   Artboard et Animations lus dans le fichier .riv, case Auto Animate) restent dans `right::spec_cell`, partagé. Supprimés de
   right.rs : la branche Markdown / HtmlView d'`extra_props` et deux branches mortes (Barcode : Data et Color ; Lottie / Rive :
   Animation URL et Color, jamais dessinées, la branche des lignes de spec passant avant). Aucune règle propre
   (`project_issues` inchangé) ; `variable_sources`, `extra.rs`, `ff_import.rs` et le canevas inchangés. Signatures T4 :
   Markdown 5 états, HtmlView 4, Barcode 7, LottieAnimation 6, RiveAnimation 9 (le contenu du fichier .riv donné d'avance au
   chemin par `rive_file::preset`, pour les tests : chargement, prêt, introuvable) ; export :
   `specialised_c_widgets_export_as_before` (page entière, un composant, flutter_flow_widgets.dart et pubspec.yaml,
   `golden/widgets/specialised_c*`, 6 Markdown, 4 HtmlView, 23 Barcode, 13 Lottie, 14 Rive et deux boutons d'action) ;
   diagnostics : `specialised_c_widget_issues_come_as_before` ; relecture de l'agent :
   `specialised_c_widgets_with_their_props_read_back_the_same`.
   6D (16/11) : `widgets/video_player.rs` (deux SPEC : `SPEC` pour VideoPlayer, `MEDIA` pour MediaDisplay, qui partagent
   FFVideoPlayer), `audio_player.rs`, `youtube_player.rs`, `web_view.rs`, `pdf_viewer.rs`, aux noms des arguments des classes
   d'aide de flutter_flow_widgets.dart. VideoPlayer : `aspectRatio` (spec « aspect »), `isAsset` (Video Type : true pour Asset,
   false pour Network, le texte stocké sinon ; partagé par AudioPlayer et PdfViewer, `video_player::IS_ASSET`), `path`,
   `autoPlay`, `looping`, `showControls`, `allowFullScreen`, `allowPlaybackSpeedChanging`, `loadOnPageLoad` et
   `pauseOnForwardNavigation` (non exportés). AudioPlayer : `title`, `isAsset` (Audio Type), `url` (Path), `pauseOnForwardNavigation`,
   `playInBackground` (disabledRestoreOnForeground / disabled / enabled, non exporté), `fillColor`, `playbackButtonColor`,
   `activeTrackColor`, `inactiveTrackColor` (« » : Unset, l'argument est omis), `playerElevation` (et non `elevation` : le champ
   stocké est un autre champ), le bloc de texte de Text (Title Text Style ; `themeStyle` vide : Title Large ; Text Align et Text
   Overflow non exportés) et `durationThemeStyle` / `durationFontSize` / `durationColor` (clés de spec à point « duration.… »).
   YoutubePlayer : `url`, `mute`, `showControls`, `showFullScreen`, `pauseOnForwardNavigation`, `strictRelatedVideos`.
   MediaDisplay : `path` (Media Path), `uiBuilderView` (image / video, le canevas seul), `borderRadius` (spec « radius » ; le champ
   stocké `radius` est un autre champ), `fit` (les noms de BoxFit), `cached`, puis les props vidéo de VideoPlayer (sans
   `isAsset` : la vidéo d'un MediaDisplay est toujours réseau). WebView : `url`, `loadFromHtml` (« html_on »), `html`,
   `bypassDomainRestrictions` (non exporté), `verticalScroll`, `horizontalScroll`. PdfViewer : `isAsset` (PDF Source), `path`
   (Network Path), `horizontal`, `useProxy` (non exporté), `useCustomProxyUrl`, `proxyUrl`. Width / Height de ces widgets sont la
   paire de tailles du widget (`F::Size`) : la largeur / hauteur stockées communes (⚙ « width » / « height », unité % dans spec
   « width_unit » / « height_unit »), pas des lignes de spec « w » / « h » : `spec_size_prop!` ne sert pas ici. Les tables
   VIDEO, AUDIO, YOUTUBE, MEDIA, PDF et WEB_VIEW de widget_specs.rs deviennent `video_player::ROWS` / `MEDIA_ROWS`,
   `audio_player::ROWS`, `youtube_player::ROWS`, `web_view::ROWS`, `pdf_viewer::ROWS` ; `widget_specs::title`, `VARIABLE_SWITCHES`
   et `PLAIN_HALF` restent partagés. Code en arbre : les six sur une ligne (`Call::one_line`), l'image de MediaDisplay en
   `ClipRRect(…, child: Image.network(…))` (`arg_call`) ; `Gen::video` est remplacé par `video_player::video_code`,
   `codegen::local_time_zone` devient `pub(crate)` (le proxy régional du PdfViewer). Les classes d'aide (`VIDEO_HELPER`,
   `AUDIO_HELPER`, `YOUTUBE_HELPER`, `WEBVIEW_HELPER`, `PDF_HELPER`), leurs imports et leurs paquets (video_player, chewie,
   assets_audio_player et sa version web, youtube_player_iframe, webview_flutter, pdfx, internet_file) restent écrits par
   codegen.rs quand le projet a ces widgets (fichiers identiques) ; Play Sound / Stop Sound (just_audio) restent dans actions.rs.
   Panneaux : les mêmes appels (`panel::spec_rows`) ; le titre caché de la section AudioPlayer, l'aide des titres et les cellules
   propres (taille sans ∞ d'une WebView, bloc de texte sans Styling de l'AudioPlayer) restent dans right.rs, partagés. Supprimés de
   right.rs : trois branches mortes d'`extra_props` (MediaDisplay : Media path et Corner radius ; VideoPlayer / YoutubePlayer /
   WebView / PdfViewer : URL ; AudioPlayer : Title, Audio URL et Color, jamais dessinées, la branche des lignes de spec passant
   avant) et la fermeture `url` qu'elles seules utilisaient ; un `use` inutilisé de codegen.rs disparaît (41 avertissements au
   lieu de 42). Aucune règle propre (`project_issues` inchangé) ; `variable_sources`, `extra.rs`, `ff_import.rs`, `video.rs` et
   le canevas inchangés. Limite de la relecture de l'agent (commune aux props `spec_prop!` à choix) : un choix stocké hors de la
   liste du panneau (écrit à la main, « Sometimes ») est relu comme texte puis refusé à l'écriture. Signatures T4 : VideoPlayer
   6 états, AudioPlayer 7 (Audio Options et Audio Player Properties repliées), YoutubePlayer 6, MediaDisplay 7 (Image et Video
   Player Properties repliées), WebView 7, PdfViewer 8 (Proxy Settings repliée) ; export : `specialised_d_widgets_export_as_before`
   (page entière, un composant, flutter_flow_widgets.dart et pubspec.yaml, `golden/widgets/specialised_d*`, 7 VideoPlayer,
   7 AudioPlayer, 6 YoutubePlayer, 18 MediaDisplay, 9 WebView, 8 PdfViewer ; le proxy régional, qui dépend du fuseau horaire de
   l'ordinateur, est remplacé par « <region proxy> » avant la comparaison) ; diagnostics :
   `specialised_d_widget_issues_come_as_before` ; relecture de l'agent : `specialised_d_widgets_with_their_props_read_back_the_same`.
   6E (16/11) : `widgets/google_map.rs`, `static_map.rs`, `place_picker.rs`, `language_selector.rs`, `calendar.rs`. GoogleMap, aux
   noms de FFGoogleMap : `numMarkers` (multiple / single / none), `markerType` (document / latLng / dataType), les sources
   `markerDocument`, `markerLatLng`, `markerDataType`, `markerDocuments`, `markerLatLngs`, `markerDataTypes` (texte : « lat, lng » par
   ligne ou le nom d'une variable d'app LatLng, liste ou type de données), `markerIcon`, `markerHue` (violet … rose, BitmapDescriptor),
   `mapType` (normal / satellite / terrain / hybrid), `mapStyle` (et non `style`, le champ stocké d'un texte), `lat`, `lng`, `zoom`,
   `interactive`, `zooming`, `zoomButtons`, `gesturePreference`, `myLocation`, `compass`, `toolbar`, `traffic`, `centerOnMarkerTap`,
   `updatePageOnMapMove`. StaticMap (les noms de FlutterFlowStaticMap) : `apiKey`, `lat`, `lng`, `mapStyle` (light … satellite),
   `zoom`, `tilt`, `rotation`, `markerColor`, `markerUrl`, `borderRadius` (et non `radius`), `cached`, `fit` (les noms de BoxFit,
   partagés avec `video_player::FITS`). Les coordonnées sont un nouveau `SpecValue::Decimal` (lues et écrites en 64 bits, gardées
   comme tapées : en f32, « -59.613158 » perdait des chiffres). PlacePicker (FFButtonWidget / FFButtonOptions) : `buttonWidth` /
   `buttonHeight` (lignes de spec « w » / « h » : `spec_size_prop!`, un nombre, « <n>% » ou « inf » ; la paire stockée 200 × 40
   d'un nouveau sélecteur n'a pas de ligne et n'est jamais exportée), `fillColor`, `buttonElevation`, `borderColor`, `borderWidth`,
   `borderRadius`, `text` (la const de Text), le bloc de texte de Text (sans ligne Styling), `maxLines` (spec « max_lines »),
   `buttonIcon` (et non `icon`, le champ stocké d'un Button ; « » : pas d'icône), `iconSize`, `iconColor`, `iconPadding`.
   LanguageSelector : `backgroundColor`, `borderRadius`, `borderColor`, `dropdownColor`, `iconEnabledColor` (les arguments de
   DropdownButton), `flagSize`, `flagTextGap`, `hideFlags`, le bloc de texte (sans Styling) ; les langues sont celles du projet
   (`FFLocalizations.supportedLocales`, crate::localization), le drapeau calculé dans l'app d'après le code de pays ; les `options`
   stockées d'un nouveau sélecteur (quatre langues) ne sont ni montrées ni exportées. Calendar (FFCalendar) : `calendarStyle`
   (modern / classic), `rangeSelection` (Selection : true pour Date Range, false pour Single Date, le texte stocké sinon, comme
   `isAsset`), `initialDate`, `calendarColor` (et non `color`), `iconColor`, `weekView`, `startOnMonday`, `rowHeight`, `showHeader`
   (Header : true pour Label, false pour Hidden), `monthsShown`, `cellRadius`, `showOutsideDays`, `fixedWeeks`, `showWeekNumbers`,
   `showNavigation`, `bookedDates` (les dates réservées, séparées par virgules ou lignes), et les sept styles (`titleStyle`,
   `dayOfWeekStyle`, `dateStyle`, `selectedDateStyle`, `todayDateStyle`, `bookedDateStyle`, `inactiveDateStyle`) ; les dates choisies
   restent dans `_ffValues` (valeur Widget State, `variable_sources` inchangé). Width / Height de GoogleMap, StaticMap et
   LanguageSelector sont la paire de tailles stockée (GoogleMap n'a pas de ligne de taille dans sa section). Les tables GOOGLE_MAP,
   STATIC_MAP, PLACE_PICKER, LANGUAGE et CALENDAR de widget_specs.rs deviennent les `ROWS` des modules (`widget_specs::head_var`
   devient `pub(crate)`) ; `widget_specs::map_markers` et `codegen::map_markers_code` passent dans `google_map.rs`,
   `codegen::percent_encode` dans `static_map.rs` ; `widget_specs::tip`, `VARIABLE_SWITCHES` et les cellules propres de
   right.rs (menu « Set from Variable » des marqueurs, rayon et texte du PlacePicker, Max Lines à côté de Text Align) restent
   partagés. Code en arbre : les cinq sur une ligne (`Call::one_line`), FFButtonOptions, l'Image.network de la carte statique et
   le DropdownButton du LanguageSelector en `arg_call`. Les classes d'aide FFGoogleMap (son contrôleur dans son propre état,
   `kFFMapStyles`) et FFCalendar (la grille maison, toujours écrite), leurs imports, le paquet google_maps_flutter et lat_lng.dart
   restent écrits par codegen.rs (fichiers identiques) ; l'action Google Map reste dans actions.rs ; les clés d'API (`maps.*`)
   ne sont pas lues par l'export. Panneaux : les mêmes appels (`panel::spec_rows`). Supprimés de right.rs : la branche des lignes
   de spec de ces cinq widgets (Chart garde la sienne) et quatre branches mortes d'`extra_props` (Calendar : Selected / Background
   Color ; CheckboxGroup / LanguageSelector : Options / Languages ; PlacePicker : Button Text et Fill Color ; GoogleMap / StaticMap :
   Zoom, Marker Color, Corner radius, jamais dessinées, la branche des lignes de spec passant avant) ; de codegen.rs la variable
   `widget_id` d'`extra_widget`, que Calendar seul lisait. Aucune règle propre (`project_issues` inchangé) ; `variable_sources`,
   `extra.rs` (dont les jours du calendrier du canevas, tirés de la date du jour) et le canevas inchangés. Rien de l'export ni des
   panneaux ne dépend de la date ou de l'ordinateur : aucun masque n'est nécessaire (le canevas, qui lit la date, est hors des
   signatures). Limite de la relecture de l'agent (commune aux props `spec_prop!` à choix ou à nombre) : un choix hors de la liste
   ou un nombre illisible écrits à la main (« Sepia », « abc ») sont relus comme texte puis refusés à l'écriture. Signatures T4 :
   GoogleMap 11 états (chaque couple Num Markers / Marker Type, le menu « Set from Variable » ouvert : le harnais donne deux
   variables LatLng à ce widget), StaticMap 7 (Static Map Image repliée), PlacePicker 8 (Button Text repliée), LanguageSelector 8
   (Text Style repliée), Calendar 5 ; export : `specialised_e_widgets_export_as_before` (page entière, un composant,
   flutter_flow_widgets.dart, pubspec.yaml et lat_lng.dart, `golden/widgets/specialised_e*`, 32 GoogleMap, 15 StaticMap,
   9 PlacePicker, 9 LanguageSelector, 7 Calendar) ; diagnostics : `specialised_e_widget_issues_come_as_before` ; relecture de
   l'agent : `specialised_e_widgets_with_their_props_read_back_the_same`.
   6F (16/11) : `widgets/chart.rs`, aux noms de fl_chart. Chart : `chartType` (line / bar / pie ; null : le type d'un ancien
   graphique, gardé dans le champ stocké `hint`), la première série (Chart Data 1) : `values` (Data Source tapée, nombres séparés
   par virgules ; null : Unset, les `options` stockées alors, points d'exemple d'un graphique neuf ; sa variable, clé « values »,
   est une liste de nombres choisie dans la liste de Data Source, sans ⚙), `legendName`, `lineColor` (et non `color`, le champ
   stocké d'un texte), `barWidth` (Line Thickness ; une barre en fait 6 fois plus, au moins 4), `isCurved`,
   `preventCurveOverShooting`, `dashed`, `showDots`, `fillBelowLine`, `belowBarColor` (et non `fill`) ; `seriesCount` (spec
   « series ») et `moreSeries` (les séries 2, 3… : une liste d'objets aux noms de la première, chaque entrée « clé@i » stockée ;
   un objet vide pour une série sans entrée) ; `chartWidth` / `chartHeight` (`spec_size_prop!`, lignes « w » / « h » : la
   largeur / hauteur stockées d'un graphique neuf ne sont ni montrées ni exportées), `showLegend`, `backgroundColor`, `showGrid`,
   `showBorder`, `enableTooltip`, `minX`, `minY`, `maxX`, `maxY`, et les axes (X : bottomTitles, Y : leftTitles), vingt props
   chacun : `xAxisTitle`, `xAxisTitleStyle`, `xAxisTitleFontFamily` (secondary / primary, non exporté), `xAxisTitleFontWeight`
   (w100 … w900), `xAxisTitleFontSize`, `xAxisTitleColor`, `xAxisTitleTextAlign` (start / center / end / justify),
   `xAxisTitleShadows` (texte « x,y,blur;… »), `xAxisTitleOverflow`, `xAxisShowTitles` (Show Labels), `xAxisInterval`,
   `xAxisReservedSize`, puis `xAxisLabel…` (Style, FontFamily, FontWeight, FontSize, Color, TextAlign non exporté, Shadows,
   Overflow), et de même `yAxis…` (64 props). Le registre gagne les champs numérotés : un champ qui finit par « @* »
   (`spec.color@*`) couvre chaque entrée « color@1 », « color@2 »… (nombre entier depuis 1, sans zéro devant :
   `widgets::field_covers`), lu par `agent_props` et récrit par `ai_builder::set_named_props` (les entrées stockées remplacent
   celles du widget). La table CHART de widget_specs.rs devient `chart::ROWS` (avec ses constantes WEIGHTS / OVERFLOW / ALIGN4
   et les lignes par quatre des bornes) ; `chart_series_ui`, `series_key` et `intern` de right.rs deviennent l'éditeur
   `chart::series_panel` (un `Editor::Custom` : les lignes avant Chart Data, un cadre par série, Add Data, le reste, par
   `right::spec_ui` / `spec_cell`, partagés), et la cellule Data Source de `right::spec_cell` devient `chart::data_source`
   (appelée à sa place). Le titre caché de la section (« \0Chart Properties ») reste dans right.rs, partagé. Code en arbre :
   `Container(…, child: …)` sur une ligne (`Call::one_line`), LineChart / BarChart / PieChart, leurs données, les axes
   (AxisTitles, Text du nom, SideTitles), LineChartBarData et la légende (Stack, Align, Container, Column, Row) en appels
   aplatis. Le paquet fl_chart et la classe FFChart (inutilisée) restent dans codegen.rs (fichiers identiques). Supprimés :
   la branche Chart de `Gen::widget` (−98 lignes), de right.rs la branche Chart de la section, `chart_series_ui`, la cellule
   Data Source et une branche morte d'`extra_props` (Chart Type par `hint`, Values par `options`, Color et Background Color,
   jamais dessinées, la branche de la section passant avant) (−161 lignes), de widget_specs.rs la table et ses constantes
   (−77 lignes). Aucune règle propre (`project_issues` inchangé) ; `variable_sources` (aucune valeur Widget State),
   `extra.rs` (dont les points d'exemple d'un graphique neuf), actions.rs et le canevas inchangés. Limite de la relecture de
   l'agent (commune aux props `spec_prop!` à choix ou à nombre) : un choix ou un nombre écrits à la main hors du panneau
   (« Area », « Bold », « abc » séries) sont relus comme texte puis refusés à l'écriture. Signatures T4 : Chart 21 états (Bar,
   Pie, un ancien graphique, les réglages de ligne et de graphique, ∞ et %, valeurs tapées, une liste, le menu Data Source
   ouvert, deux et trois séries, le menu ⋮ d'une série, une série, Line Properties et Chart Data repliées, les deux axes
   ouverts, neufs puis tout changé, vidés, chaque ⚙ ; le harnais donne deux listes de nombres à ce widget) ; export :
   `chart_widgets_export_as_before` (page entière, un composant, flutter_flow_widgets.dart et pubspec.yaml,
   `golden/widgets/chart*`, 42 Chart dont 2 dans le composant) ; diagnostics : `chart_widget_issues_come_as_before` ;
   relecture de l'agent : `charts_with_their_props_read_back_the_same`.
   6G (16/11) : `widgets/embed.rs` (deux SPEC : `MUX` pour MuxBroadcast, `AD_BANNER` pour AdBanner) et `widgets/chat.rs` (trois
   SPEC : `CHAT_PAGE`, `GEN_UI_CHAT`, `PREVIEW` pour ChatPreview). Services en ligne que l'export ne reproduit pas hors ligne
   (RESTE_A_FAIRE.md, « Impossible hors ligne » : chat de groupe, IA, flux vidéo, publicité) : MuxBroadcast, AdBanner, ChatPage
   et GenUIChat restent écrits comme la boîte de remplacement FFEmbed de flutter_flow_widgets.dart (toujours écrite, aucun
   paquet), « Live broadcast » et « Chat » / « AI chat » à la hauteur stockée, « Ad banner » à 50 ; l'appel commun est
   `embed::stand_in` (`Gen::embed` est supprimé). MuxBroadcast et AdBanner n'ont aucun prop (leur panneau est une note ; la
   description le dit, avec les réglages Mux Livestream / AdMob, `mux.*` / `admob.*` de crate::settings, que l'export ne lit
   pas ; leur taille est la largeur / hauteur stockées communes). ChatPage et GenUIChat : `hintText` (Input hint, champ stocké
   `hint`) et `bubbleColor` (Bubble Color, champ stocké `fill`), montrés par le canevas, non exportés, sans ⚙. ChatPreview, un
   ListTile : `title` (Name, champ stocké `text`), `subtitle` (Last message, champ stocké `label`), `tileColor` (champ stocké
   `fill`, sans ligne du panneau), avec les clés de variable que l'export lit (« text », « label », « fill ») bien que le panneau
   n'ait pas de ⚙. Code en arbre : les cinq sur une ligne (`Call::one_line`), le ListTile avec CircleAvatar et Text en `arg_call`.
   Panneaux : les mêmes appels (un `Editor::Custom` chacun ; les notes gardent leur taille 12, pas celle de `Row::Note`) ; la
   section garde son titre « <type> Properties ». Supprimées de right.rs les quatre branches d'`extra_props` (−21 lignes) ; de
   codegen.rs les cinq branches d'`extra_widget` et `Gen::embed`. Aucune règle propre (`project_issues` inchangé) ;
   `variable_sources` (aucune valeur Widget State), `extra.rs`, `localization.rs`, `provider_pages.rs` et le canevas inchangés.
   ChatPage et ChatPreview, hors palette, rejoignent la liste du test des noms. Signatures T4 : MuxBroadcast 2 états,
   AdBanner 2, ChatPage 4, GenUIChat 3, ChatPreview 4 (dont les ⚙ que le panneau ne montre pas) ; export :
   `specialised_g_widgets_export_as_before` (page entière, la même en deux langues, un composant, flutter_flow_widgets.dart et
   pubspec.yaml, `golden/widgets/specialised_g*`, 4 MuxBroadcast, 2 AdBanner, 3 ChatPage, 2 GenUIChat, 6 ChatPreview, AdMob et
   Mux activés dans les réglages) ; diagnostics : `specialised_g_widget_issues_come_as_before` ; relecture de l'agent :
   `specialised_g_widgets_with_their_props_read_back_the_same`.
7. ☑ **Shaders et composants** (terminée le 16/11) : ☑ 7A ShaderWrapper, ShaderFill (38 effets) (registre, 16/11) ;
   ☑ 7B CustomWidget, ComponentRef, ChildSlot (emplacements Child Widget), PlaceholderWidget (registre, 16/11).
   7A (16/11) : `widgets/shader.rs` (deux SPEC : `WRAPPER`, `FILL`), 26 props chacun aux noms de material_palette :
   `shaderMode` (preset / asset, champ stocké `shader.custom`), `shaderPath` (Shader Asset, le fichier .frag), `uniforms` (liste de
   nombres), `preset` (le nom de l'enum, les 19 du type dans le schéma ; l'agent peut aussi écrire un des 38 ou « » (Unset), qu'un
   projet enregistré peut porter ; un autre preset repart de ses paramètres par défaut, comme dans le panneau), `params` et `colors`
   (les ShaderParams : null tant qu'ils sont ceux du preset, sinon `[[nom, valeur], …]` dans l'ordre d'export ; l'agent peut écrire
   `{nom: valeur}` pour en changer quelques-uns, ou null pour revenir aux défauts ; une liste de paires parce que serde_json trie
   les clés d'un objet et que l'ordre est celui du Dart), `interactive`, `animationMode` (implicit / continuous / explicit),
   `time`, `curve` (noms de Curves, null : Unset), `duration`, `delay` (ms), `loop`, `reverse`, `invert`, `rangeStart`, `rangeEnd`
   (l'animationConfig d'Explicit), `persistTaps`, `tapCurve`, `tapDuration`, `tapDelay`, `tapReverse`, `tapInvert`, `tapRangeStart`,
   `tapRangeEnd` (le tapConfig, champ stocké `shader.tap` commun aux sept), `cache` ; aucune ⚙ (ni le panneau ni l'export n'en
   lisent). La taille d'un ShaderFill reste les champs stockés communs width / height (la description le dit). La table des presets,
   les réglages et leurs défauts restent dans `shaders.rs` (le canevas les lit) ; le code des propriétés (`params`,
   `properties`, `tap_config`, uniforms, `fill_dimension`) passe dans le module (−132 lignes dans shaders.rs) et devient des
   arguments d'appel : `<Classe>(` et `child:` / `child: Container(),` (`Gen::child_block`), `ShaderWrap(shaderPath:, uniformsCallback:`
   en `Arg::Lines`, le ShaderFill en `return …;` (`Call::statement`) dans le bloc `builder: (context, constraints) {` du LayoutBuilder.
   L'import est `shader::IMPORT`, posé par `page_file` / `component_file` quand l'arbre a un shader (`shader::uses_shaders`) ; le
   paquet material_palette, la liste `shaders:` de pubspec.yaml et les fichiers .frag (`media::sources`) restent où ils étaient ;
   l'action Shader Animation reste dans actions.rs / variable_sources.rs (le drapeau `_ffShaderAnimRunning` lu par le module). Panneau :
   les mêmes appels (un `Editor::Custom`, la section « <type> Properties ») ; supprimés de right.rs `shader_props` et sa branche
   d'`extra_props` (−175 lignes, +1), de codegen.rs les quatre branches d'`extra_widget` (−100 lignes, +9). Aucune règle propre
   (`project_issues` inchangé ; un .frag manquant est signalé par la vérification des médias) ; `variable_sources`, `extra.rs` et le
   canevas (`shader_canvas.rs`, phase 5) inchangés. Signatures T4 : ShaderWrapper 18 états (Ripple, Burn, Pixel Dissolve, Clickable
   Ripple, Tappable Smoke réglé, paramètres changés, preset posé sans ses paramètres, Implicit, Explicit vide et réglé, Cache, Shader
   Asset vide et avec fichier, preset inconnu, menus Preset et Time Animation Behavior ouverts, ⚙ non montrées), ShaderFill 12 ;
   export : `shaders_export_as_before` (page entière, un composant, flutter_flow_widgets.dart et pubspec.yaml,
   `golden/widgets/shaders*`, 13 ShaderWrapper, 9 ShaderFill, trois boutons Start / Stop / Reset Shader Animation) ; diagnostics :
   `shader_issues_come_as_before` ; relecture de l'agent : `shaders_with_their_props_read_back_the_same`.
   7B (16/11) : `widgets/component_ref.rs`, `custom_widget.rs`, `child_slot.rs`, `placeholder_widget.rs`. Les paramètres d'une
   instance ou d'un widget de code sont des valeurs par instance dont les noms viennent du composant / du code : l'agent les
   voit dans un objet `parameters` (le champ stocké `custom_args`, le texte de chaque valeur par nom de paramètre ; un objet
   change les valeurs qu'il nomme, null en retire une, null les retire toutes ; un nombre, un booléen ou une liste écrits par
   l'agent sont rangés comme leur texte JSON) : relecture exacte. ComponentRef : `component` (l'id du composant, le même champ
   stocké), `parameters` (les valeurs d'un import, `custom_args`) ; les valeurs que donne le panneau restent le champ stocké
   `inspector.component_arguments` (hors `Props` : une entrée par paramètre, littéral ou variable, prioritaire sur
   `parameters`), la description le dit ; les paramètres Child Widget sont les enfants PlaceholderWidget nommés d'après eux.
   CustomWidget : `widgetName` (champ stocké `custom_name` ; pas `name`, le nom du nœud), `parameters` (la valeur d'un
   paramètre Action est le déclencheur, « On Tap »…), `enforceWidthAndHeight` (champ stocké
   `enforce_custom_widget_dimensions`) ; width / height restent des champs stockés communs. ChildSlot : `parameterName` (champ
   stocké `label`) ; sa taille d'aperçu est la largeur / hauteur stockées communes. PlaceholderWidget : `color` (le même champ
   stocké, ⚙ « color », la boîte vide du canevas, non exportée). Code : l'instance en `Call::one_line` (`<Nom>Widget(…)`, le
   widget d'un emplacement écrit d'abord par `Gen::node` à la marge et donné tel quel), le widget de code en `Call`
   (`custom_widgets.<Nom>(width:, height:, …` en arguments en ligne, chaque callback en `Arg::Lines` de `Gen::block` ou
   `null`, sur une ligne sans callback) ou `custom_widget::MISSING` (définition exclue ou absente), le ChildSlot en
   expression (`child_slot::code`), le PlaceholderWidget par `placeholder_widget::code` (son enfant par `Gen::node`, sinon
   `Container()` en appel) : TabBar, PageView, Carousel et ConditionalBuilder l'écrivent toujours par `Gen::node`, à
   l'identique. Le Container d'Enforce Width and Height reste une enveloppe de `Gen::node_inner`, sa ligne donnée par
   `custom_widget::enforced_size` (`codegen::dim` devient pub(crate)) ; le geste On Tap laissé au callback est
   `custom_widget::tap_is_a_callback`. `component_default_args` devient `component_ref::default_args` (ListView s'en sert
   pour ses séparateurs et son Empty List Widget) ; l'import d'un composant est `component_ref::import` (page_file et
   component_file), celui de `custom_widgets` `custom_widget::IMPORT`. `codegen::current_component` (le composant en cours
   de génération, lu par Execute Callback) appartient au fichier du composant, pas à ses instances : il reste dans
   codegen.rs ; `extra::child_slot_names` (modèle de données) reste dans extra.rs. Aucune extension de `dart.rs`. Panneaux :
   les mêmes appels ; `PanelCtx` gagne `custom_code`, `component_definitions`, `component_arguments` et deux demandes que
   right.rs applique après le dessin (`open_custom` : ouvrir le code, `open_flow` : éditer le flux d'un callback) ; la
   section « Custom Widget » (Width | Height et Enforce Width and Height) est la `sections` de CustomWidget ; le panneau d'un
   ChildSlot remplace tout le panneau (`child_slot::panel`, la section Preview Dimensions). Supprimés de right.rs les
   branches CustomWidget et ComponentRef, `child_slot_props`, la section Custom Widget et `extra_props` (plus aucun type
   n'y passait) (−75 lignes, +17) ; de codegen.rs les branches CustomWidget, ComponentRef, ChildSlot et PlaceholderWidget et
   `component_default_args` (−77, +27) ; d'app.rs (−17, +10) et custom.rs (−25, +8) les règles devenues des fonctions du
   registre. Règles, à leur place (l'ordre de `FlowApp::issues()` ne change pas) : `child_slot::orphaned` (_orphanedChildSlotErrors,
   après les erreurs de l'inspecteur), `component_ref::missing_component` et `component_ref::orphaned_slots` (dans le parcours
   des pages), `custom_widget::missing_definition` et `custom_widget::dimension_error` (dans `custom::project_errors`, triées
   avec les autres erreurs du code personnalisé). `variable_sources`, `extra.rs` (emplacements des instances, défauts),
   left.rs, actions.rs et le canevas inchangés. ComponentRef, CustomWidget, ChildSlot et PlaceholderWidget, hors palette,
   rejoignent la liste du test des noms. Signatures T4 : ComponentRef 8 états, CustomWidget 10, ChildSlot 4, PlaceholderWidget 10
   (le harnais donne aux deux premiers deux composants, trois widgets de code et deux variables ; les menus Component et
   Custom Widget ne peuvent pas être ouverts par le harnais : leur libellé est aussi celui de la liste de gauche) ; export :
   `components_export_as_before` (page entière, trois composants, flutter_flow_widgets.dart et pubspec.yaml,
   `golden/widgets/components*`, 10 CustomWidget, 7 instances, 2 ChildSlot, 17 PlaceholderWidget dont les pages d'un PageView,
   d'un TabBar, d'un Carousel et les branches d'un ConditionalBuilder) ; diagnostics : `component_issues_come_as_before` ;
   relecture de l'agent : `components_with_their_props_read_back_the_same`.

À la fin de la phase :
- ☑ **Tous les types de widgets passent par le registre** (16/11 : 91 SPEC dans `widgets::ALL`, les familles 1 à 7
  terminées).
- ☑ **Format 2 : projets enregistrés compacts** (16/11, commits `0e0089f`, `a41067e`, `c0168c3`). Le modèle en mémoire
  (`Props`, `spec`) ne change pas ; seul le fichier change, et rien ne change pour la personne ni dans l'export (T5).
  - **Ce qui est compact** : chaque widget de chaque arbre (racine des pages et des composants, les seuls endroits du
    projet qui portent des widgets) ne garde que ce qui diffère d'un widget neuf de son type (`widgets::template`,
    comparaison champ par champ, les couleurs entières : `WHOLE_FIELDS`). Un champ que le modèle a et que le widget
    laisse à son défaut serde est écrit vide (`[]`, `{}`, `""`, null) : relu à l'identique (test sur chaque champ de
    chaque type).
  - **Ce qui ne l'est pas** : `id`, `kind` et `children` de chaque widget sont toujours écrits (`children: []` compris :
    jamais repris du modèle) ; tout le reste du projet (pages hors racine, thème, données, réglages…) est écrit en entier.
    Les props gardent leurs noms stockés ; seule la vue de l'agent (`get_page`) les montre sous leurs noms Flutter.
  - **Code** : `src/storage.rs` (comparaison partagée avec la vue de l'agent : `compact_own`, `fill_missing`,
    `strip_defaults` ; `compact_project` / `expand_project`). Écriture : `model::project_to_json` (un seul chemin :
    enregistrement et nouveau projet par `save_project`, duplication, création par l'IA, instantanés de Versions et de
    branches, partage d'un projet, `flowcraft/project.json` de l'agent et serveur MCP, `binding-project.json` de
    l'audit). Lecture : `model::upgrade` refuse un format plus récent, applique les étapes de format, puis remplit les
    arbres d'un fichier de format ≥ 2 ; `project_from_json` / `project_from_value` pour tout fichier,
    `project_from_full_value` pour un JSON tiré d'un `Project` en mémoire (fusion des branches et de l'agent, qui
    comparent des JSON complets), `upgrade_keeping_trees` pour l'agent (`fix_node` complète les widgets et lit les
    noms du registre). Un fichier de format 1 s'ouvre comme avant et devient format 2 au premier enregistrement ; les
    anciens instantanés (Versions, branches) restent lisibles et fusionnables. Les projets de test de
    `golden/projects/` restent en format 1 (ils testent la conversion) ; `golden/format2/tasks.json` est le même projet
    en format 2. La bibliothèque de modèles (`marketplace`) et « Save as Template » ne sont pas des fichiers de projet :
    inchangés (complets).
  - **Les défauts font partie du format** (règle 5) : `golden/templates/` épingle le modèle des 91 types ; en changer un
    demande une étape de format dans `model::upgrade`.
  - **Tailles** (fichier écrit par l'enregistrement avant → après ; temps d'écriture comparables, build de test) :

    | projet | format 1 | format 2 |
    |---|---|---|
    | kitchen_sink | 4 150 Ko | 93 Ko (2,2 %) |
    | ai_small | 278 Ko | 18 Ko (6,8 %) |
    | medica | 41 081 Ko | 2 356 Ko (5,7 %) |
    | rendez_vous | 4 397 Ko | 197 Ko (4,5 %) |
    | tasks | 431 Ko | 28 Ko (6,6 %) |
    | tiny | 73 Ko | 12 Ko (17,4 %) |
    | travel_app | 2 283 Ko | 120 Ko (5,3 %) |
    | vocostar | 13 975 Ko | 298 Ko (2,1 %) |

    (`cargo test format_2_sizes -- --ignored --nocapture`.) `flowcraft/project.json` de l'agent sans MCP passe donc de
    ≈ 10 M à ≈ 0,6 M tokens sur medica.
  - Bugs de l'agent corrigés au passage : la couleur stockée « None » relue comme une couleur du thème nommée None ; une
    racine de page enregistrée complétée avec la Column d'une page neuve.
  - Bug trouvé puis **corrigé le 17/11** (`e66e709` : `insert_widget` / `replace_widget` complètent le widget avec son propre modèle, `fix_node`, une racine de page avec celle d'une page neuve, `fix_page_root` ; tests `inserted_widgets_are_completed_from_their_own_kind`, `a_new_page_root_is_completed_from_its_own_kind`) : un widget inséré par MCP (`insert_widget`,
    `replace_widget`, `add_page`) est complété avec la Column racine d'une page neuve avant son propre modèle : un Text
    inséré sans largeur ni hauteur reçoit Fill / Fill, `cross_axis` Start, etc.
  - **Étape suivante, séparée** : supprimer le `Props` commun en mémoire (props par type, rangées par le registre),
    avec sa propre étape de format.
- ☑ `Gen::widget()`, `extra_widget()` et la table `spec` sont supprimés : l'export passe uniquement par le registre
  (chantier G, fusion 75c4ab3). ◐ Le struct `Props` commun est allégé (format 5 : chaque widget ne garde que les
  champs de son type ; widget 6–10 Ko → 2–4 Ko en mémoire ; medica 2 356 → 977 Ko sur disque). ☑ Le struct `Props`
  commun est supprimé : chaque widget porte les props de son type (`model::WidgetProps`, accesseurs typés
  `p.text()`, `p.text_mut()`… ; chantier H, `docs/phase4/props_par_type.md`).
- ☑ `codegen.rs` ne garde que l'assemblage des fichiers, découpé en `src/codegen/` (14 modules, −5 223 lignes ;
  chantier G).
- Portes : T1 à T5 après chaque famille.

### Format 3 (17/11)

Le SlidableListTile devient la ListTile complète dans un Slidable, comme l'original (décision 6 du 17/11, `2fcc64a`).
`PROJECT_FORMAT = 3` : `model::upgrade` convertit les tuiles glissantes des fichiers de format 1 ou 2
(`upgrade_to_format_3`, test sur `golden/format2/slidable_tiles.json` enregistré par la version précédente). Les props
de l'agent pour ces tuiles sont celles de la ListTile (`titleStyle` / `subtitleStyle` au lieu de `titleThemeStyle` /
`subtitleThemeStyle`). Aucun défaut épinglé n'a changé (`golden/templates/` identique).

### Tests instables (16/11)

- `integration_pages::…supabase_schema_button…` et `dart_preview::serves_flutter_assets…` : petits serveurs locaux,
  échecs rares de délai ; passent seuls.
- `ai_builder::compact_tests::compact_widgets_read_back_the_same` (et `grids_with_their_props_read_back_the_same`) :
  **cause trouvée et corrigée le 16/11** — un vrai bug, pas un défaut de test. Un widget neuf reçoit une photo
  d'exemple à graine variable (`model::default_photo`, tirée du compteur d'identifiants) ; la vue de l'agent comparait
  aux widgets neufs, donc une photo stockée qui tombait sur la graine du moment (≈ 1 / 1 000) disparaissait de la vue
  et revenait comme une autre photo. Les modèles de comparaison sont maintenant fixes (`widgets::template`) ; test
  `seeded_photos_and_emptied_children_read_back_the_same` (échoue sans la correction). Au passage : un StaggeredView
  sans enfants récupérait ses 6 photos d'exemple après un aller-retour ; corrigé aussi.

- `cargo test panel_fingerprint` (16/11, groupe 7B) : une exécution sur 110 a donné « 101 passed; 1 failed » juste après
  la suite complète et T5, sans que le message soit gardé ; 108 exécutions suivantes toutes vertes. Cause non trouvée ; à
  garder à l'œil (garder la sortie complète la prochaine fois).

### Bugs trouvés pendant la migration (tous corrigés ou conformes à l'original au 17/11)

| widget | bug | effet dans l'app ou l'éditeur |
|---|---|---|
| Stack | La largeur et la hauteur ne sont jamais exportées, sauf si elles viennent d'une variable | **Corrigé le 16/11** (`7ef8320`) : le Stack est placé dans un `Container(width, height)`, comme l'original dimensionne ses Stack ; 8 Stack de la référence T5 concernés |
| Stack | La grille « Default Child Alignment » réutilise les identifiants de la grille « Alignment » commune ; les deux modifient `align` | **Corrigé le 17/11** (`2d48dc7`) : la grille du Stack a ses propres identifiants (`align_grid_keyed`) ; la grille commune « Alignment » règle `align_self` (l'Align autour du widget, ce que l'export écrit), plus `align` ; test `alignment_grids_are_apart` |
| Wrap | L'import FlutterFlow ne lit que l'espacement | **Corrigé le 17/11** (`f78f138`) : l'import lit runSpacingValue, childAlignment, runAlignment, crossAxisAlignment, direction, verticalDirection et clipBehavior (noms et valeurs de FFWrap, evidence/scaffold-deep/snapshot) ; test `a_wrap_reads_all_its_settings` |
| Divider, VerticalDivider | Une hauteur liée à une variable ajoute un `SizedBox(width: null, height: …)` extérieur en plus du sien (lu dans le code, non testé) | **Corrigé le 17/11** (`fa0b456`) : une taille liée à une variable n'est écrite qu'une fois : `widgets::own_bound_size` dit les axes que le widget écrit lui-même, le `SizedBox` commun de `Gen::node_inner` ne porte plus que les autres (test `a_bound_size_is_written_once`) |
| VerticalDivider | `VerticalDivider( thickness: …` avec une espace en trop ; `Node::new` met `width = 2.0`, jamais lu | **Corrigé le 17/11** (`66a0ce0`) : écrit `VerticalDivider(thickness: …` (Call::pad retiré ; 2 lignes de la référence T5). Le `width = 2.0` de `Node::new`, jamais lu, est gardé : les fichiers de projet sont comparés à `Node::new`, le changer changerait la relecture des projets existants, sans effet visible |
| Divider | « Line Style » ne propose que « Solid » et n'enregistre rien | **Corrigé le 17/11** (`76c5c0b`) : Solid, Dashed, Dotted, Dash Dotted (FFDividerLineStyle), rangés dans spec « line_style » ; hors Solid, l'export écrit StyledDivider / StyledVerticalDivider du paquet styled_divider (1.0.6) avec `lineStyle:`, l'import et le paquet ; l'agent (« lineStyle ») et l'import FlutterFlow les lisent ; vaut aussi pour le VerticalDivider (même ligne) ; le canevas dessine toujours une ligne pleine ; test `a_line_style_is_exported` ; **canevas corrigé le 17/11** (`0dea1cb`) : lignes non pleines dessinées comme styled_divider 1.0.6 ; test `a_styled_line_is_drawn_dashed` |
| Spacer | Le panneau borne flex à 1–99, l'agent peut écrire 0 ou plus ; 0 est exporté comme 1 | **Corrigé le 17/11** (`558b6fb`) : l'agent ne peut plus écrire plus de 99 ; 0 reste accepté (des projets existants le contiennent, dont medica) et vaut 1 partout (panneau, canevas, export), comme avant |
| (tous) | Les corps des callbacks d'actions sont générés sur un `Gen` séparé : leurs imports et `uses_state` sont perdus | **Corrigé le 17/11** (`9122062`) : `callback_body` rend ses imports et `uses_state` au générateur appelant (cellules) ; test `a_callback_body_keeps_its_state_and_imports` |
| Container | ∞ dans Min / Max W et H était rangé comme `f32::INFINITY`, que serde_json écrit `null` et ne relit pas | **Corrigé le 16/11** (le projet ne se rouvrait plus) : enregistré `"infinity"`, un ancien `null` se relit comme ∞ ; test `an_infinite_container_size_saves_and_opens_again` |
| PaginatedDataTable | ∞ sur Table Width / Table Height / Min Width était écrit `null` à l'enregistrement et relu comme « non réglé » | **Corrigé le 16/11** (perte de données) : enregistré `"infinity"` ; un ancien `null` reste « non réglé » (∞ et non réglé étaient confondus) ; test `an_infinite_table_size_survives_saving` |
| Container | La grille « Child Alignment » réutilise les identifiants de la grille « Alignment » commune ; les deux modifient `align` | **Corrigé le 17/11** (`2d48dc7`) : comme pour le Stack, grille à identifiants propres ; la grille commune règle `align_self` |
| Container | Une largeur ou une hauteur liée à une variable ajoute un `SizedBox(width: …, height: null)` extérieur en plus de la sienne | **Corrigé le 17/11** (`fa0b456`) : une taille liée à une variable n'est écrite qu'une fois : `widgets::own_bound_size` dit les axes que le widget écrit lui-même, le `SizedBox` commun de `Gen::node_inner` ne porte plus que les autres (test `a_bound_size_is_written_once`) |
| Row, Column, Flex | Main Axis Size « min » (choix du panneau) écrit `mainAxisSize: MainAxisSize.min` deux fois : l'argument du widget, puis la copie que `apply_advanced` ajoute à la marge avant `)` (vu dans `rows_columns_and_flex_export_as_before`) | **Corrigé le 16/11** (`47e8406`) : le Dart ne compilait pas ; les propriétés avancées n'ajoutent plus mainAxisSize à Row / Column / Flex |
| Flex | Apply to Start & End, Start Spacing et End Spacing sont affichés et enregistrés, jamais exportés | **Corrigé le 16/11** : Flex passe par la même étape que Row et Column (`.addToStart` / `.addToEnd`) |
| Row, Column, Flex | Une variable sur Main Axis Size, Main ou Cross Axis Alignment (⚙, type String) est écrite telle quelle : `mainAxisSize: FFAppState().axis` (vu dans le test) | **Corrigé le 16/11** : la variable texte est lue comme la valeur qu'elle nomme (`spaceBetween` ou « Space Between ») ; sinon la valeur du panneau |
| Row, Column | Une variable sur Start / End Spacing est écrite sans `.toDouble()` (`SizedBox(height: FFAppState().value)`), alors qu'Items Spacing l'a (lu dans le code, non testé avec un Integer) | **Corrigé le 16/11** : `(…).toDouble()` comme Items Spacing |
| Row, Column, Flex | Des actions On Scrolled To End / Start / Scroll Direction Changed (agent, ancien projet ; le panneau ne les propose qu'à ListView) sont ignorées à l'export | **Corrigé le 17/11** (`9fccb2a`) : un avertissement par déclencheur qui a des actions (« Column: On Scrolled To End actions aren't exported; only a ListView has this trigger. ») ; elles restent hors du Dart, comme l'original qui ne les propose qu'à une ListView ; test `scroll_actions_outside_a_list_warn` |
| Icon (canevas) | Une taille d'icône à 0 (champ Icon Size vidé dans le panneau, ou `size: 0` écrit par l'agent) fait paniquer egui au dessin du canevas (`Bad px_scale_factor: 0`, render.rs `Kind::Icon`) : l'éditeur se ferme ; un projet enregistré par l'agent avec cette valeur se referme à l'ouverture de la page (vu en préparant la porte T4) | **Corrigé le 16/11** : la taille des glyphes est bornée (`icon_picker::font`, et `render::font` pour le texte, un style de thème de taille 0 plantait de même) ; test `a_zero_size_icon_draws_without_crashing` (Icon, IconButton, ToggleIcon, Button, Text) ; export inchangé |
| IconButton | « Button Size » en % est affiché et enregistré (`spec.width_unit`), exporté comme un nombre : `buttonSize: 20.0` (vu dans `icons_and_badges_export_as_before`) | **Corrigé le 17/11** (`6e82e38`) : `buttonSize: MediaQuery.sizeOf(context).width * 0.20` (Gen::dimension) ; test `percent_size_and_bound_border_are_exported` |
| IconButton | Une variable sur Border Color ou Border Width est ignorée tant que la couleur n'est pas choisie ou que la largeur vaut 0 (le test porte sur la valeur du panneau) (vu dans le test) | **Corrigé le 17/11** (`6e82e38`) : borderColor / borderWidth écrits dès qu'une variable les porte |
| ToggleIcon | Une variable sur l'icône éteinte (⚙ de « Off Icon Properties », type String) est écrite telle quelle : `Icon(FFAppState().name, …)` ; l'icône allumée, elle, garde l'icône choisie (vu dans le test) | **Corrigé le 16/11** (`9adb42a`) : une variable String garde l'icône choisie, comme l'icône allumée (`Gen::bound_icon`) ; test `a_toggle_icon_off_icon_from_a_string_keeps_the_chosen_icon` |
| ToggleIcon | Lié à une variable (Toggle Value), onPressed inverse `_ffValues[…]` que rien ne lit : `value:` lit la variable (vu dans le test) | **Corrigé le 17/11** (`b5ebda1`) : liée à une variable d'état (app, page, composant), onPressed la bascule (`safeSetState(() => FFAppState().x = !FFAppState().x);`), comme l'original l'exige ; test `a_bound_toggle_flips_its_variable` |
| Badge | Son enfant (agent, import) n'est jamais exporté ; Elevation (et sa ⚙), Animate, Text Align et Text Overflow Replacement sont affichés et enregistrés, jamais exportés (vu dans le test) | **Décidé le 17/11 (`f97753b`)** : option (a), le Badge est exporté avec le paquet badges de l'original (2.0.2, la version de round16/deps ; importé `as badges` dans les pages et composants) comme BadgeCodeGen (round19/code/Badge.dart) : `badges.Badge(badgeContent:, showBadge:, shape: badges.BadgeShape.circle, badgeColor:, elevation:, padding:, position: badges.BadgePosition.topStart()/topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate:, child:)` ; Elevation (et sa ⚙) et Animate sont exportés, la couleur du texte reste dans le style de l'étiquette ; T5 : sample, travel_app, kitchen_sink (import, ligne du Badge, `badges: 2.0.2` du pubspec) ; MECHANICS.md ne le classe plus « différent par conception » ; test `elevation_and_animate_are_exported_with_the_badges_package` ; **vérifié le 17/11** : Text Align et Text Overflow Replacement sont exportés sur le Text de l'étiquette (test `elevation_and_animate_are_exported_with_the_badges_package`) |
| Image | Cached avec Mem Width / Height : `CachedNetworkImage(…, cacheWidth: 300,` (CachedNetworkImage n'a que memCacheWidth / memCacheHeight) (vu dans `images_export_as_before`) | **Corrigé le 16/11** (`24f63f9`) : `memCacheWidth:` / `memCacheHeight:` sur CachedNetworkImage ; test `a_cached_image_writes_mem_cache_width_and_height` |
| Image | Cached, chemin d'une URL mais lié à une variable, et Show Error Image : `Image(image: …, errorWidget: …)` (le renommage pour CachedNetworkImage s'applique à Image) (vu dans le test) | **Corrigé le 16/11** (`2e9e4c2`) : l'Image garde `errorBuilder:`, errorWidget n'est écrit que sur CachedNetworkImage ; test `a_cached_image_from_a_variable_writes_error_builder` |
| Image | Cached avec Show Error Image lié à une variable : `errorBuilder: (v) ? … : null` reste sur CachedNetworkImage, qui n'a que errorWidget (lu dans le code, non testé) | **Corrigé le 16/11** (`230345d`) : `errorWidget: (v) ? … : null` sur CachedNetworkImage ; test `a_cached_image_with_a_bound_error_image_writes_error_widget` |
| Image | Les ⚙ de Mem Width et Mem Height sont affichées et enregistrées, jamais exportées (vu dans le test) | **Corrigé le 17/11** (`a23c0ad`) : `cacheWidth: (FFAppState().n).toInt()` (memCache… sous Cached / Blur Hash), aussi dans le visualiseur et le CircleImage ; test `bound_memory_sizes_are_exported` |
| Image | La grille « Image Alignment » réutilise les identifiants de la grille « Alignment » commune | **Corrigé le 17/11** (`2d48dc7`) : identifiants propres (« image-align-dot ») |
| CircleImage | Cached et Make Expandable sont affichés et enregistrés, jamais exportés ; Show Error Image on Failure (et sa ⚙) est sans effet : l'icône d'erreur est toujours écrite (vu dans le test) ; un cercle Cached d'une URL ajoute quand même cached_network_image au pubspec (lu dans le code) | **Corrigé le 17/11** (`a57410a`) : Cached d'une URL → CachedNetworkImage (le paquet du pubspec sert donc), l'icône d'erreur seulement avec Show Error Image on Failure (sous sa ⚙), Make Expandable → l'InkWell plein écran ; 12 cercles de la référence T5 perdent leur errorBuilder ; test `circle_settings_are_exported` |
| CircleImage | « Diameter » en % est affiché et enregistré, exporté comme un nombre : `Container(width: 30.0, height: 30.0` (vu dans le test), comme Button Size d'IconButton | **Corrigé le 17/11** (`6e82e38`) : `Container(width: MediaQuery.sizeOf(context).width * 0.30, height: … * 0.30` ; test `a_percent_diameter_is_exported` |
| CircleImage | Le panneau recopie la largeur dans la hauteur à chaque dessin : sélectionner un cercle d'une autre hauteur (agent, import) modifie le projet | **Corrigé le 17/11** (`38b79ea`) : la hauteur ne suit la largeur que quand Diameter change ; test `drawing_a_circle_panel_changes_nothing` |
| Button | Une Font Weight à 0 (« celle du style », écrite par l'agent ou par l'import d'un poids qui n'est pas `w<n>`) est exportée `fontWeight: FontWeight.w0` (Text l'omet) (lu dans le code, non testé) | **Corrigé le 16/11** (`10c09bc`) : 0 n'écrit plus de fontWeight, comme 400, sur Button et sur Text (qui écrivait aussi `w0`) ; test `a_zero_font_weight_writes_no_font_weight` (chaque widget de la palette) |
| Button | Bold (champ stocké, copié par un style de widget du thème, que l'éditeur de styles propose) épaissit le texte sur le canevas mais n'est ni affiché dans le panneau ni exporté (lu dans le code) | **Corrigé le 17/11** (`919f817`) : Bold vaut 600 tant qu'aucun poids n'est choisi : export `fontWeight: FontWeight.w600`, Font Weight montre 600, choisir un poids enlève Bold, l'agent lit « bold » ; tests `bold_is_exported`, `a_bold_button_shows_its_weight` |
| Button | Text Overflow Replacement est affiché et enregistré, jamais exporté (lu dans le code) | **Corrigé le 17/11** (`967be5b`) : FFButtonOptions (fichier d'aide) prend `textOverflow`, que son Text lit ; le Button l'écrit quand il est réglé ; test `text_overflow_is_exported` |
| Button | La section commune « Padding » modifie le padding intérieur (le même champ que Button Padding) ; le padding autour du bouton (`spec.outer_padding`, posé par l'import) n'a aucune ligne dans le panneau (lu dans le code) | **Corrigé le 17/11** (`5ee91e7`) : pour un Button, la section Padding lit et écrit spec « outer_padding » (le padding autour, que l'export et le canevas lisent déjà) ; Button Padding garde l'intérieur ; test `a_button_padding_section_is_the_one_around_it` |
| Button | Une largeur ou une hauteur liée à une variable ajoute un `SizedBox(width: …, height: …)` extérieur en plus de celles de FFButtonOptions (vu dans `buttons_export_as_before`) | **Corrigé le 17/11** (`fa0b456`) : une taille liée à une variable n'est écrite qu'une fois : `widgets::own_bound_size` dit les axes que le widget écrit lui-même, le `SizedBox` commun de `Gen::node_inner` ne porte plus que les autres (test `a_bound_size_is_written_once`) |
| Text | « Min Font Size » affichait `10.100000381469727` pour 10.1 (f32 affiché en f64) ; le registre affiche `10.1` | **Corrigé** (de fait, par le passage au registre ; revu le 17/11) : le panneau affiche `10.1` ; affichage seulement |
| RichText | Font Size, Text Color, Font Family, Font Weight, Line Height et Letter Spacing (et leurs ⚙) sont affichés et enregistrés, jamais exportés : le TextSpan racine n'a que le style du thème (vu dans `cards_and_rich_texts_export_as_before`) | **Corrigé le 17/11** (`7441740`) : ils forment le style sous les spans (`….override(color:, fontSize:, fontWeight:, fontFamily:, letterSpacing:, lineHeight:)`, chacun de sa ⚙ si elle est posée ; Primary / Secondary Family → la police du thème) ; test `the_rich_text_style_is_exported` |
| RichText | La ⚙ de Max Lines est affichée et enregistrée, jamais exportée : `maxLines` écrit la valeur du panneau (vu dans le test) | **Corrigé le 17/11** (`7441740`) : `maxLines: (FFAppState().n).toInt()` |
| RichText | Le panneau écrit « Body Medium » dans un style de thème vide à chaque dessin (lu dans le code) ; « Primary Family » est enregistré comme un nom de police | **Corrigé le 17/11** (`7441740`) : Body Medium est montré sans être écrit (l'export le prend pour un style vide, au lieu d'un `FlutterFlowTheme.of(context).` invalide) ; « Primary Family » reste rangé sous ce nom mais s'exporte avec la police du thème ; test `drawing_a_rich_text_panel_keeps_its_empty_style` |
| RichTextSpan | Un span lié à une variable (texte, couleur, taille : import FlutterFlow, agent) est exporté avec la variable, mais son panneau n'a aucune ⚙ : il montre et modifie le texte écrit, rien ne montre ni n'enlève la variable (lu dans le code, export vu dans le test) | **Corrigé le 17/11** (`db9f86d`) : Text, Color et Font Size du span ont leur ⚙ (montre « App State · x » et la croix pour l'enlever) ; test `a_bound_span_shows_its_variables` |
| CheckboxListTile, SwitchListTile (et ListTile, même code) | Une variable sur Font Size, Text Color, Line Height ou Letter Spacing du Title / Subtitle s'ajoute à la valeur du style au lieu de la remplacer : `override(fontSize: FFAppState().value, color: FFAppState().tint, color: FlutterFlowTheme.of(context).primaryText)` ; la couleur est posée par défaut, donc toute ⚙ de Text Color double l'argument (vu dans `form_toggles_export_as_before`) | **Corrigé le 16/11** (`7344d6f`) : la valeur liée remplace celle du style (`override(fontSize: FFAppState().value, color: FFAppState().tint)`) ; test `a_list_tile_text_variable_replaces_the_style_value` |
| Checkbox | Border Radius en mode « chaque coin » : seul le coin haut gauche est gardé (les autres reviennent à sa valeur), et les ⚙ des coins (`radius_tl`…) sont enregistrées mais jamais exportées (l'export lit « radius ») (lu dans le code) | **Corrigé le 17/11** (`6aa6fcc`) : les coins différents sont gardés dans spec « check_radii » (Border Radius reste le coin haut gauche) ; BorderRadius.only quand ils diffèrent ou qu'un coin a sa ⚙ (radius_tl…), sinon BorderRadius.circular ; borderRadius de l'agent prend aussi un objet de coins |
| CheckboxListTile, SwitchListTile | La ⚙ de Border Radius en mode « tous les coins » (clé « radius », le mode affiché par défaut sur une CheckboxListTile) est enregistrée mais jamais exportée : l'export ne lit que les ⚙ des coins (lu dans le code) | **Corrigé le 17/11** (`6aa6fcc`) : la ⚙ « radius » est exportée, BorderRadius.circular de la variable, quand aucun coin n'a de variable à lui (list_tile::code, commun aux deux) |
| CheckboxListTile | Le rayon de la case (`form.check_radius`, 4 par défaut) est exporté dans `checkboxShape` mais n'a aucune ligne dans le panneau (lu dans le code) | **Décidé le 17/11 (`54443b9`)** : option (b), comme l'original : `checkboxShape: const CircleBorder()` seulement avec Circular Check, sinon aucune checkboxShape (coins de Flutter) ; la prop checkboxRadius de l'agent est retirée (form.check_radius enregistré reste, inutilisé par l'export) ; T5 : 4 lignes `checkboxShape: …circular(4.0)` retirées (kitchen_sink 1, tasks 3), golden/widgets/form_toggles.dart 2 ; test `the_tile_writes_a_checkbox_shape_only_with_circular_check` ; plus rien d'affiché ni d'inerte (vérifié le 17/11) |
| DropDown | La ⚙ d'Initial Option Value (« initial_option ») est affichée et enregistrée, jamais exportée (vu dans `form_options_export_as_before`) | **Corrigé le 17/11** (`2e58714`) : initialOption lit la variable |
| DropDown | En multi sélection, les actions On Selected ne sont jamais lancées : seul onChanged les porte, onMultiChanged ne fait que garder les valeurs (vu dans le test) | **Corrigé le 17/11** (`2e58714`) : onMultiChanged garde les valeurs puis lance les actions On Selected / On Changed |
| DropDown | La ⚙ de Text Color du panneau est rangée sous « text_color », l'export lit « color » (lu dans le code) | **Corrigé le 17/11** (`2e58714`) : la variable « text_color » du panneau colore le texte (celle de l'agent, « color », d'abord) |
| DropDown | Les ⚙ de Max Height, Hides Underline, du décalage du menu (Horizontal / Vertical) et de l'icône, et Max Height en %, sont affichées et enregistrées, jamais exportées (Max Height en % est écrite en pixels) (lu dans le code) | **Corrigé le 17/11** (`2e58714`) : maxHeight, hidesUnderline et menuOffset lisent leurs variables ; l'icône passe par Gen::bound_icon (une variable String garde l'icône choisie, comme partout) ; Max Height en % est MediaQuery.sizeOf(context).height * part |
| DropDown | La largeur en %, ∞ ou automatique (Width du panneau) est exportée comme un nombre : `width: 50.0` (lu dans le code) | **Corrigé le 17/11** (`2e58714`) : width suit son mode (Gen::dimension) : % de l'écran, double.infinity, rien quand non réglée |
| DropDown | « Primary Family » dans Font Family de son style de texte est enregistré comme un nom de police : `fontFamily: 'Primary Family'` (lu dans le code) ; le panneau écrit « Body Medium » dans un style de thème vide à chaque dessin | **Corrigé le 17/11** (`2e58714`) : « Primary Family » devient la police principale du thème ; le panneau affiche Body Medium sans l'écrire |
| DropDown | « Add Shadow » et Text Overflow Replacement de son style de texte ne font rien ; des ombres posées par l'agent sont exportées (lu dans le code) | **Corrigé le 17/11** (`2e58714`) : « Add Shadow » ajoute une ombre (ligne x / y / flou / ×) ; Text Overflow Replacement est gardé et exporté (textOverflow, nouvel argument de FlutterFlowDropDown) ; prop overflow pour l'agent |
| DropDown, RadioButton, CheckboxGroup | La ⚙ de chaque option (« option_0 »…) est affichée et enregistrée, jamais exportée (seule ChoiceChips la lit) (lu dans le code) | **Corrigé le 17/11** (`2e58714`) : options::written lit la ⚙ de chaque option (DropDown, RadioButton, CheckboxGroup) |
| RadioButton | Les ⚙ de Font Size du style sélectionné et d'Option Spacing sont affichées et enregistrées, jamais exportées ; celles d'Option Height et Option Width (clés « height » / « width », celles de la taille du widget) ajoutent un `SizedBox` autour du widget (lu dans le code) | **Corrigé le 17/11** (`128098b` pour Font Size du style sélectionné, Gen::spec_style ; `2e58714` pour le reste) : spacing, optionHeight et optionWidth lisent leurs variables, plus de SizedBox autour du widget pour « height » / « width » d'un RadioButton |
| CheckboxGroup | La ⚙ de Font Size du style non coché est affichée et enregistrée, jamais exportée (lu dans le code) | **Corrigé le 17/11** (`128098b`) : Gen::spec_style exporte la ⚙ de Font Size |
| ChoiceChips | Row Spacing non réglé suit la valeur écrite de Chip Spacing, pas sa variable (vu dans le test) | **Corrigé le 17/11** (`2e58714`) : Row Spacing non réglé suit Chip Spacing et sa variable |
| TextField | La ⚙ d'Initial Value (liée à « value », un Double) est affichée et enregistrée, jamais exportée : `initialValue` écrit le texte du panneau (vu dans `text_fields_export_as_before`) | **Corrigé le 17/11** (`128098b`) : initialValue est (_ffValues[id] ?? variable).toString() |
| TextField | La ⚙ de Font Size des styles personnalisés du label, du hint et de l'erreur (« label.size »…) est affichée et enregistrée, jamais exportée (vu dans le test) | **Corrigé le 17/11** (`128098b`) : Gen::spec_style exporte la ⚙ de Font Size (label, hint, erreur ; aussi le style de durée de l'AudioPlayer) |
| TextField | Une largeur fixe n'est jamais exportée ; seule une largeur liée à une variable l'est (SizedBox de `node_inner`) (vu dans le test ; en %, lu dans le code) | **Corrigé le 17/11** (`128098b`) : une largeur fixe (px ou %) est un SizedBox(width: …) autour du champ ; une largeur liée reste celle de Gen::node_inner, une seule fois |
| TextField | Mask et Filter ensemble écrivent `inputFormatters:` deux fois (vu dans le test) | **Corrigé le 16/11** (`658f3d6`) : une seule liste, le filtre puis le masque (`inputFormatters: [FilteringTextInputFormatter.allow(…), MaskTextInputFormatter(…)]`) ; un seul formateur s'écrit comme avant ; test `a_text_field_with_mask_and_filter_writes_one_input_formatters` |
| TextField | Avec des actions On Focus Change, les Additional Properties (Max Length…) vont dans le premier `Text(` du code, celui d'une action (une SnackBar) : `SnackBar(content: TextFormField('Focus', maxLength: 10,)…`, et le champ devient `Text(onFieldSubmitted: …` (vu dans le test) | **Corrigé le 16/11** (`11e4ff1`) : les Additional Properties vont dans le TextFormField du champ (celui de son `focusNode`), la SnackBar garde `Text(` ; test `a_text_field_additional_properties_go_into_its_text_form_field` |
| TextField | Les Additional Flutter Properties ne sont jamais écrites : `insert_additional` cherche « TextField », absent du code (`TextFormField(`) (vu dans le test) | **Corrigé le 16/11** (`11e4ff1`) : écrites à la fin du TextFormField du champ, comme les Additional Properties ; même test |
| TextField | Un label vide écrit `labelText: ''` (vu dans le test) | **Corrigé le 17/11** (`128098b`) : labelText n'est écrit que pour un label non vide ou lié |
| Slider | Avec Round Value (allumé sur un Slider neuf), onChanged arrondit la valeur mais ne lance aucune action On Selected / On Changed : seule la forme `(v) => safeSetState(() { _ffValues[…] = v; })` était réécrite avec les actions (vu dans `form_values_export_as_before`) | **Corrigé le 17/11** (`eb0c48e`) : onChanged arrondit, garde la valeur puis lance les actions (forme sur une ligne gardée sans action) |
| Slider | Lié à une variable (⚙ d'Initial Value), `value:` lit la variable et onChanged écrit `_ffValues[…]` que rien ne lit (vu dans le test) | **Corrigé le 17/11** (`eb0c48e`) : value: est (_ffValues[id] ?? variable) : le curseur part de la variable et suit le choix de la personne |
| Slider | Avec Step Size, les divisions sont calculées avec Minimum et Maximum du panneau même quand ils viennent de variables (lu dans le code) | **Corrigé le 17/11** (`eb0c48e`) : avec une limite liée, divisions = ((max - min) / pas).round().clamp(1, 1000000).toInt() en Dart |
| Slider, CountController | Une largeur (ou hauteur) liée à une variable ajoute un `SizedBox(width: …, height: …)` extérieur en plus de la sienne (vu dans le test) | **Corrigé le 17/11** (`fa0b456`, lot 1) : une taille liée à une variable n'est écrite qu'une fois : `widgets::own_bound_size` dit les axes que le widget écrit lui-même, le `SizedBox` commun de `Gen::node_inner` ne porte plus que les autres (test `a_bound_size_is_written_once`) ; le Slider écrit sa largeur liée même hors mode Fixed |
| CountController | Les ⚙ de Border Color et d'Elevation sont affichées et enregistrées, jamais exportées (vu dans le test) | **Corrigé le 17/11** (`eb0c48e`) : la bordure et le boxShadow lisent leurs variables |
| CountController | Une variable sur Decrement / Increment Icon (type String) est écrite telle quelle : `decrementIcon: FFAppState().name` (vu dans le test) | **Corrigé le 16/11** (`1278a33`) : une variable String garde l'icône choisie (`decrementIcon: Icons.remove_rounded`) ; test `a_count_controller_icon_from_a_string_keeps_the_chosen_icon` |
| CountController | Text Align et Text Overflow Replacement de Count Text Style sont affichés et enregistrés, jamais exportés (lu dans le code) | **Corrigé le 17/11** (`eb0c48e`) : textAlign et overflow exportés, deux nouveaux arguments de FlutterFlowCountController posés sur le Text du compte |
| PinCode | Pin Code Text Style (style du thème, police, graisse, styles, taille, couleur, interligne, espacement, alignement, ombres, débordement, et leurs ⚙) est affiché et enregistré, jamais exporté : PinCodeTextField n'a pas de textStyle (vu dans `form_specialised_widgets_export_as_before`) | **Décidé le 17/11 (`35b9640`)** : option (b), Text Align et Text Overflow Replacement restent (affichés, enregistrés, inertes) ; leur aide de l'agent dit qu'ils n'ont aucun effet sur un PinCode (PinCodeTextField n'a pas cet argument) ; pas d'infobulle (les lignes du bloc texte n'en ont pas) ; export inchangé ; test `text_align_and_overflow_say_they_have_no_effect` ; **conforme à l'original** (vérifié le 17/11) : PinCodeTextField n'a que `textStyle` (`evidence/original-screens20261113/round19/code/PinCode.dart`, lignes présentes dans le panneau de l'original) |
| PinCode | Les ⚙ d'Animation Duration, Blink Duration et Error Border Width sont affichées et enregistrées, jamais exportées : la valeur du panneau est écrite, ou rien (vu dans le test) | **Corrigé le 17/11** (`49eb234`) : Duration(milliseconds: (variable).toInt()) pour les deux durées, errorBorderWidth de la variable |
| Signature | Une largeur fixe ou en % est affichée et enregistrée, jamais exportée ; seule une largeur liée à une variable l'est (SizedBox de `node_inner`) (vu dans le test) | **Corrigé le 17/11** (`49eb234`) : une largeur fixe, en % ou liée est width: du Signature ; ∞ ou non réglée, celle du parent |
| Signature | Une hauteur (ou largeur) liée à une variable ajoute un `SizedBox(width: …, height: …)` extérieur en plus de sa `height` (vu dans le test) | **Corrigé le 17/11** (`fa0b456`, lot 1) : une taille liée à une variable n'est écrite qu'une fois : `widgets::own_bound_size` dit les axes que le widget écrit lui-même, le `SizedBox` commun de `Gen::node_inner` ne porte plus que les autres (test `a_bound_size_is_written_once`) ; une largeur liée reste seule dans le SizedBox commun (la Signature n'en écrit pas) |
| CreditCardForm | Text Align et Text Overflow Replacement de Text Style sont affichés et enregistrés, jamais exportés (lu dans le code) | **Décidé le 17/11 (`a29ad91`)** : option (b), Text Overflow Replacement reste (affiché, enregistré, inerte) ; son aide de l'agent dit qu'il n'a aucun effet sur un CreditCardForm (ses champs n'ont pas cet argument) ; pas d'infobulle ; export inchangé ; test `text_overflow_says_it_has_no_effect` ; **conforme à l'original** (vérifié le 17/11) : FlutterFlowCreditCardForm n'a que `textStyle` (round19/code/CreditCardForm.dart) |
| ListTile | Une variable sur l'icône de tête (⚙ de « Leading Icon Properties », type String) est écrite telle quelle : `leading: Icon(FFAppState().name)` (vu dans `list_tiles_export_as_before`) | **Corrigé le 16/11** (`7d65fab`) : une variable String garde l'icône choisie (`Gen::bound_icon`), pas d'icône de tête sans icône choisie ; test `a_list_tile_leading_icon_from_a_string_keeps_the_chosen_icon` |
| ListTile | La ⚙ de Color (la couleur de la tuile) est rangée sous « color », la clé de la ⚙ d'Icon Color : elle colore l'icône de fin, jamais `tileColor` (l'export lit « fill ») ; les deux ⚙ ont le même identifiant egui (vu dans le test et dans les signatures T4) | **Corrigé le 17/11** (`edcfdb8`) : la ⚙ de Color est rangée sous « fill », celle que l'export lit (`tileColor`) ; les ⚙ de Color et d'Icon Color ont deux identifiants egui |
| ListTile | Avec Icon Color vide (« Unset »), sa ⚙ est ignorée : l'icône de fin reste Secondary Text (vu dans le test) | **Corrigé le 17/11** (`edcfdb8`) : Icon Color vide (« Unset ») avec sa ⚙ écrit la variable sur l'icône de fin ; Secondary Text seulement sans couleur ni variable |
| ListTile | Les ⚙ de Dense et de Trailing Icon Properties sont affichées et enregistrées, jamais exportées (vu dans le test) | **Corrigé le 17/11** (`edcfdb8`) : la ⚙ de Dense est exportée (`dense: <variable>`) ; celle de Trailing Icon Properties l'est comme celle de Leading Icon (une variable qui donne une icône l'écrit, une variable String garde l'icône choisie, faute d'IconData) |
| ListTile | Une ⚙ de coin sur une tuile dont les coins n'ont jamais été posés (import, agent, panneau pas encore ouvert) est ignorée : `BorderRadius.circular(…)` (lu dans le code) | **Corrigé le 17/11** (`edcfdb8`) : des coins jamais posés valent Border Radius chacun ; une ⚙ de coin écrit `BorderRadius.only` avec Border Radius dans les autres coins |
| ListTile | Le panneau pose les coins (Border Radius recopié) quand ils manquent et recopie le coin haut gauche dans Border Radius, à chaque dessin (lu dans le code) | **Corrigé le 17/11** (`edcfdb8`) : le panneau montre Border Radius dans chaque coin sans rien écrire ; il ne pose les coins (et Border Radius, celui du coin haut gauche) que quand la personne en change un ; l'export lit les coins posés, et borderRadius de l'agent les règle tous quand ils sont posés |
| SlidableListTile | La ⚙ de Color est rangée sous « color », l'export lit « fill » (vu dans le test) | **Corrigé le 17/11** (`edcfdb8`) : la ⚙ de Color est rangée sous « fill », celle que l'export lit |
| SlidableListTile | Une ListTile rendue Slidable garde ses props, mais l'export ne lit que le style du thème `style` (Body Medium pour une ListTile : le titre passe de Title Large à bodyMedium) ; les looks du titre et du sous-titre, l'icône de tête, la taille et la couleur de l'icône de fin, Content Padding, les coins et Dense sont ignorés, et le panneau ne les montre plus (vu dans le test) | **Corrigé le 17/11** (`2fcc64a`) : option A, comme l'original (FFSlidableListTileClass 0xee7280 est une ListTile avec Slidable, ListTileCodeGen 0x45ab84) : la SlidableListTile garde son type mais a les props, le panneau (Style Properties, Title, Subtitle, Leading / Trailing Icon Properties, puis Slidable Properties) et le code de la ListTile, écrit dans le Slidable ; l'interrupteur Slidable garde tout le réglage. Format 3 : les tuiles des fichiers de format 1 et 2 s'ouvrent montrant ce qu'elles montraient (`style` / `subtitle_style` deviennent les styles de thème des looks ; ce qu'elles ne montraient ni n'exportaient redevient celui d'une tuile neuve). Aucun modèle changé. L'agent lit et écrit les noms de la ListTile (titleStyle / subtitleStyle au lieu de titleThemeStyle / subtitleThemeStyle) |
| SlidableListTile | `extentRatio` vaut 0,25 par action : au-delà de 4 actions il dépasse 1 (`extentRatio: 1.25`), et 0 sans action, ce que refuse `ActionPane` (`assert(extentRatio > 0 && extentRatio <= 1)`, flutter_slidable 3.1) (lu dans le code ; sans action, le projet a déjà une erreur) | **Corrigé le 17/11** (`edcfdb8`) : `extentRatio` vaut 0,25 par action, au plus 1 (toute la largeur), et 0,25 sans action |
| SlidableListTile | Border Radius (`radius`, écrit dans `shape`) n'a aucune ligne dans le panneau (lu dans le code) | **Corrigé le 17/11** (`edcfdb8`) : ligne « Border Radius ⚙ » (sur « radius ») ajoutée en bas du panneau |
| ListView | Une variable Integer sur Start Spacing ou End Spacing (⚙) est écrite telle quelle : `padding: EdgeInsets.fromLTRB(0, FFAppState().count, 0, 0)`, sans `.toDouble()` (Items Spacing l'a ; Row et Column l'ont depuis le 16/11) (vu dans un test jetable) | **Corrigé le 16/11** (`8eae7a4`) : `(…).toDouble()` comme Items Spacing ; test `a_list_view_integer_start_end_spacing_is_a_double` |
| ListView | Les ⚙ de Width et Height du séparateur composant sont rangées sous « width » / « height », les clés de la taille de la liste (`bindings::field` lit le libellé) : la variable met toute la liste dans un `SizedBox(width: …, height: null)`, le séparateur garde la valeur du panneau (vu dans un test jetable ; signature T4 « bound ») | **Corrigé le 17/11** (`19f9614`) : les ⚙ de Width / Height du séparateur sont rangées sous « separator_width » / « separator_height » et écrites dans le `SizedBox` du séparateur (`(v).toDouble()`) ; la taille de la liste n'est plus touchée |
| ListView | L'Empty List Widget est ignoré sur une liste réordonnable ou positionnée (Scroll To Index, index visibles lus) : seule la ListView simple a le Builder qui le montre (vu dans un test jetable) | **Corrigé le 17/11** (`19f9614`) : l'Empty List Widget entoure toute liste générée (ListView simple, réordonnable ou positionnée) : le Builder le rend tant que la liste est vide |
| ListView | Primary allumé est laissé de côté quand le code de la liste contient une ScrollablePositionedList (un enfant positionné) : `primary: false,` n'est pas écrit et `primary: true,` non plus (`advanced_left_out` regarde tout le code) (lu dans le code) | **Corrigé le 17/11** (`19f9614`) : seule la liste elle-même compte (une ScrollablePositionedList avant tout ListView dans son code) : Primary et les Additional Properties ne vont plus dans une liste positionnée parmi ses éléments |
| GridView | Relevé en partageant les Additional Properties avec ListView : scrollDirection, shrinkWrap, primary et physics réglés sont écrits deux fois, par la branche GridView puis par `apply_advanced` (seule ListView déclare ses valeurs « déjà écrites ») : `scrollDirection: Axis.horizontal, shrinkWrap: false, primary: true, physics: …` en double (vu dans un test jetable) | **Corrigé le 16/11** (`66350c4`) : la GridView les écrit, les propriétés avancées n'ajoutent plus un champ qu'elle a écrit (`grid_view::writes_field`) ; Axis vertical et Primary false restent ajoutés par elles ; ListView n'a pas le doublon ; test `grid_and_list_scroll_fields_are_written_once` |
| GridView | Le même doublon avec une variable (⚙) sur Shrink Wrap ou Primary : `shrinkWrap: FFAppState().flag,` et `primary: FFAppState().flag,` dans GridView( puis à nouveau à la fin par `apply_advanced` (vu dans `grids_export_as_before`) | **Corrigé le 16/11** (`66350c4`) : écrits une fois, dans GridView( (même correction que la ligne précédente) |
| GridView | Une variable Integer sur Start Spacing ou End Spacing (⚙) est écrite telle quelle : `padding: EdgeInsets.fromLTRB(0, FFAppState().count, 0, 0)`, sans `.toDouble()`, comme ListView (lu dans le code ; la référence lie un Double) | **Corrigé le 16/11** (`1e0a67c`) : `(…).toDouble()` (`Gen::number`), comme les espacements du delegate ; test `a_grid_view_integer_start_end_spacing_is_a_double` |
| GridView | Avec Is Horizontal lié à une variable (⚙), Start / End Spacing suivent l'axe de l'interrupteur du panneau, pas celui de la variable (lu dans le code) | **Corrigé le 17/11** (`19f9614`) : avec Is Horizontal lié, le padding suit la variable : `(v) ? EdgeInsets.fromLTRB(début, 0, fin, 0) : EdgeInsets.fromLTRB(0, début, 0, fin)` |
| StaggeredView | Les ⚙ de Cross Axis Count, Cross Axis Spacing, Main Axis Spacing, Start Spacing et End Spacing sont affichées et enregistrées (`cross_axis_count`, `cross_axis_spacing`, `main_axis_spacing`, `start_spacing`, `end_spacing`), jamais exportées ; l'export lit une variable sous « spacing », que le panneau ne pose jamais (vu dans `grids_export_as_before`) | **Corrigé le 17/11** (`19f9614`) : l'export lit les clés du panneau (cross_axis_count, cross_axis_spacing, main_axis_spacing, start_spacing, end_spacing) ; une ancienne variable sur « spacing » reste celle du cross spacing |
| StaggeredView | Les Additional Flutter Properties sont affichées (éditeur `StaggeredView(`) et enregistrées, jamais écrites : `insert_additional` cherche « StaggeredView », absent du code (`MasonryGridView.count(`) (vu dans le test) | **Corrigé le 17/11** (`19f9614`) : les Additional Flutter Properties vont dans le dernier `MasonryGridView.count(` du code (celui du StaggeredView, après ses enfants) |
| PaginatedDataTable | « Number of Rows (Optional) » n'est jamais écrit comme `numRows` (que FlutterFlowDataTable accepte) : il ne sert que de nombre de lignes de `List.generate` d'une table dont les lignes ne viennent pas d'une liste, cas déjà en erreur (lu dans le code, vu dans `data_tables_export_as_before`) | **Corrigé le 17/11** (`96273e0`) : Number of Rows est écrit `numRows: N` (FlutterFlowDataTable.numRows), le paginateur compte ce nombre de lignes |
| PaginatedDataTable | ∞ sur Table Width, Table Height ou Min Width avec l'unité % (le choix PX \| % reste sur %) est écrit `MediaQuery.sizeOf(context).width * inf` (vu dans `an_infinite_size_in_percent_is_written_as_before`) | **Corrigé le 16/11** (`f45de4a`) : ∞ écrit `double.infinity` quelle que soit l'unité, comme sans le % ; test `an_infinite_size_in_percent_is_double_infinity` (l'ancien test qui gardait `* inf`) |
| PaginatedDataTable | Number of Columns lié à une variable sans aucune cellule : les en-têtes sont écrits un à un et la ligne a `cells: []` (vu dans `data_tables_export_as_before`) ; `project_issues` signale déjà en-têtes et cellules différents | **Corrigé le 17/11** (`96273e0`) : chaque ligne a autant de cellules que de colonnes : une colonne sans cellule a un `const SizedBox()` (le DataRow ne fait plus d'assertion) |
| DataTable | La ⚙ de Rows (clé « columns ») est affichée et enregistrée, jamais exportée : `List.generate` écrit le nombre du panneau (lu dans le code) | **Corrigé le 17/11** (`96273e0`) : la ⚙ de Rows est exportée : `List.generate((v).toInt(), …)` |
| DataTable | Sans aucune colonne (toutes supprimées dans le panneau) : `columns: []` et des lignes d'une cellule (vu dans `data_tables_export_as_before`) | **Corrigé le 17/11** (`96273e0`) : sans aucune colonne, la DataTable est écrite `const SizedBox()` (plus de DataTable sans colonne) |
| TabBar | Text Align et Text Overflow Replacement de Label Style et d'Unselected Label Style sont affichés et enregistrés, jamais exportés (vu dans `tab_bars_export_as_before`) | **Décidé le 17/11 (`2a12b95`)** : option (a), gardés comme l'original (affichés, enregistrés, non exportés) ; l'aide de leurs quatre props de l'agent (labelTextAlign, labelOverflow, unselectedLabelTextAlign, unselectedLabelOverflow) le dit : non exportés comme dans l'original, sans effet sur les onglets ; pas d'infobulle (les lignes de l'éditeur de style d'étiquette n'en ont pas) ; export inchangé ; test `label_align_and_overflow_say_they_are_not_exported_as_in_the_original` ; **conforme à l'original** (vérifié le 17/11) : onglets `Tab(text:)`, styles en TextStyle, sans alignement ni débordement possibles (round19/code/TabBar-button.dart) |
| TabBar | Letter Spacing des deux styles de libellé est écrit avec une décimale : 0,25 devient `letterSpacing: 0.2` (vu dans le test ; même code que le style d'un Text) | **Corrigé le 17/11** (`e3828c1`) : Letter Spacing est écrit tel quel (0.25), pour les deux styles de libellé et le style des autres widgets écrit par `Gen::text_style_code` |
| TabBar | Initial Tab Index lié à une variable n'est pas borné au dernier onglet (`initialIndex: (FFAppState().count).toInt()`), alors que la valeur du panneau l'est (lu dans le code, export vu dans le test) | **Corrigé le 17/11** (`e3828c1`) : la variable est bornée comme la valeur du panneau : `initialIndex: (v).toInt().clamp(0, <dernier onglet>)` |
| Tab | Un texte d'onglet lié à une variable (import FlutterFlow, agent) est exporté avec la variable, mais le panneau de l'onglet n'a aucune ⚙ : il montre et modifie le texte écrit, rien ne montre ni n'enlève la variable (vu dans le test et la signature T4 « bound_text »), comme RichTextSpan | **Corrigé le 17/11** (`e3828c1`) : le Text de l'onglet a sa ⚙ (sur « text ») dans le panneau de l'onglet, qui montre, change ou enlève la variable |
| PageView | Les ⚙ d'Initial Page Index, d'Inactive / Active Color, de Dot Width / Height, de Spacing, d'Expansion Factor et de Border Radius sont affichées et enregistrées, jamais exportées : la valeur du panneau est écrite (vu dans `navigation_widgets_export_as_before`) | **Corrigé le 17/11** (`7720ee8`) : chaque ⚙ est exportée : Initial Page Index borné au dernier page (`(v).toInt().clamp(0, n - 1)`), les couleurs, Dot Width / Height, Spacing, Border Radius, et Expansion Factor qui choisit l'effet à l'exécution (`(v) > 1 ? ExpandingDotsEffect(…) : SlideEffect(…)`) |
| PageView | Generate Dynamic Children est proposé (`inspector::dynamic_supported`) mais ignoré à l'export : la page modèle est écrite une fois, sans liste (vu dans le test) | **Corrigé le 17/11** (`7720ee8`) : les pages générées sont une page par élément (`Gen::dynamic_list`, le premier enfant comme modèle), les points comptent les éléments de la liste |
| PageView, Carousel | Une largeur ou une hauteur liée à une variable ajoute un `SizedBox(width: …, height: …)` extérieur en plus de celles du Container (vu dans le test) | **Corrigé le 17/11** (`fa0b456`, lot 1) : une taille liée à une variable n'est écrite qu'une fois : `widgets::own_bound_size` dit les axes que le widget écrit lui-même, le `SizedBox` commun de `Gen::node_inner` ne porte plus que les autres (test `a_bound_size_is_written_once`) |
| PageView, Carousel, Expandable | Les actions Control Page View, Control Carousel et Toggle Expandable (actions.rs) sont exportées comme un commentaire (`// Page View(action: Next, index: 0)  — needs its online service set up…`) (vu dans la référence T5) | **Corrigé le 17/11** (`7720ee8`) : Control Page View et Control Carousel écrivent `await <contrôleur>?.nextPage / previousPage(duration: 300 ms, curve: Curves.ease)` ou `animateToPage(index, duration: 500 ms)` ; Toggle Expandable écrit `_ffExpandableControllers['<id>']?.toggle();` (contrôleur de l'Expandable, voir la ligne suivante) ; un widget absent écrit un commentaire |
| Carousel | Les ⚙ de Wrap items in Center widget, Viewport fraction, Shrink factor, Enable auto play, Duration et Delay sont affichées et enregistrées, jamais exportées (vu dans le test) | **Corrigé le 17/11** (`7720ee8`) : chaque ⚙ est exportée : `disableCenter: !(v)`, `viewportFraction`, `enlargeCenterPage: (v) != 0` et `enlargeFactor`, `autoPlay: v` (ses réglages écrits avec la variable), Duration et Delay en `(v).toInt()` |
| Carousel | Replay (`carousel.replay`, écrit `pauseAutoPlayInFiniteScroll` inversé) n'a aucune ligne dans le panneau (lu dans le code) | **Corrigé le 17/11** (`7720ee8`) : « Replay after last item » (case, FFCarouselClass.internalPropertyEditors 0xccb064) est la dernière ligne d'Auto Play Properties |
| Expandable | Active View (éditeur seulement), Tap Header to Toggle, Tap Body to Expand / Collapse, Collapsed / Expanded Icon, Icon Size et une largeur ou une hauteur fixe ou en % sont affichés et enregistrés, jamais exportés (ExpansionTile) ; les ⚙ de Tap Body to Expand, des icônes et d'Icon Size non plus (vu dans le test) | **Corrigé le 17/11** (`7720ee8`) : l'Expandable est exporté comme l'original (round19/code/Expandable.dart) : `Container(width, height, color, child: ExpandableNotifier(controller: <ExpandableController(initialExpanded)>, child: ExpandablePanel(header, collapsed, expanded: Column(enfants), theme: ExpandableThemeData(tapHeaderToExpand, tapBodyToExpand, tapBodyToCollapse, headerAlignment, hasIcon, expandIcon, collapseIcon, iconSize, iconColor))))`, chaque réglage ou sa variable (paquet expandable 5.0.1) ; Active View reste du seul éditeur, comme dans l'original |
| Expandable | Les Additional Flutter Properties sont affichées et enregistrées, jamais écrites : `insert_additional` cherche « Expandable », absent du code (`ExpansionTile(`) (vu dans le test) | **Corrigé le 17/11** (`7720ee8`) : les Additional Flutter Properties vont dans l'`ExpandablePanel(` |
| Expandable | Une variable sur Initially Expanded (« initial ») ou Has Icon (« has_icon ») (import, agent) est exportée, mais ces lignes du panneau n'ont pas de ⚙ : rien ne montre ni n'enlève la variable (lu dans le code, export vu dans le test), comme RichTextSpan | **Corrigé le 17/11** (`7720ee8`) : Initially Expanded et Has Icon ont leur ⚙ dans le panneau (widget_specs::VARIABLE_SWITCHES) |
| StickyHeader | La ⚙ d'Allow Header Overlap est affichée et enregistrée, jamais exportée (vu dans le test) | **Corrigé le 17/11** (`7720ee8`) : la ⚙ est exportée : `overlapHeaders: <variable>` |
| ProgressBar | Progress Color et la Text Color du bloc de texte sont le même champ (`color`) et la même ⚙ : le panneau dessine deux boutons ⚙ du même identifiant, et la couleur choisie pour le texte change la barre ; le texte du milieu garde la couleur de son style (vu dans la signature T4 et la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Text Color du bloc de texte a son propre champ (spec `text_color`, ⚙ `text_color`) : plus de double bouton ⚙ du même identifiant ; le texte du milieu prend cette couleur (aperçu du canevas aussi), Progress Color reste `color`. |
| ProgressBar | Une variable sur Thickness (⚙ « height ») ajoute aussi un `SizedBox(width: null, height: …)` autour de la barre : l'enveloppe commune lit la même clé que la hauteur d'un widget (vu dans la référence T5) | **Corrigé le 17/11** (`fa0b456`, lot 1) : le SizedBox commun ne lit plus « height » pour une ProgressBar (c'est son épaisseur, qu'elle écrit elle-même) |
| ProgressBar | Les ⚙ de Thickness et de Diameter ne changent pas `barRadius` d'une barre linéaire, toujours la moitié de l'épaisseur écrite dans le panneau (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : `barRadius: Radius.circular((…).toDouble() / 2)` quand Thickness vient d'une variable (le Diameter ne concerne que la barre circulaire). |
| Timer, ProgressBar, Tooltip | Text Align et Text Overflow Replacement du bloc de texte sont affichés et enregistrés, jamais exportés (lu dans le code) | **Corrigé le 17/11** (`7d4d40d`) : Text Align et Text Overflow Replacement exportés : `textAlign:` / `overflow:` du Text central (ProgressBar), du message (Tooltip) et de FlutterFlowTimer (nouveaux paramètres de la classe d'aide). |
| Tooltip | Les ⚙ de Wait Duration et de Show Duration sont affichées et enregistrées, jamais exportées (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : ⚙ de Wait / Show Duration exportées : `Duration(milliseconds: (…).toInt())` (sans const). |
| Blur | Sans Should Apply Blur, l'export écrit `Builder(builder: (context) => child: [enfant][0],)` (vu dans la référence T5) | **Corrigé le 16/11** (`4caac6a`) : l'enfant est écrit tel quel, une seule expression (`[enfant][0],`, `const SizedBox()` sans enfant) ; test `a_blur_without_apply_blur_writes_its_child` |
| Blur | Sigma Y laissé vide suit le nombre de Sigma X, pas sa variable : `sigmaX: (FFAppState().value).toDouble(), sigmaY: 4.0` (vu dans la référence T5) ; aucune valeur n'a de ⚙ dans le panneau, et Border Radius / la couleur du fond n'y ont pas de ligne (champs `radius` et `fill`, réglables par l'agent ou l'import) | **Corrigé le 17/11** (`7d4d40d`) : Sigma Y vide suit aussi la variable de Sigma X ; Sigma X, Sigma Y et Should Apply Blur ont leur ⚙ (comme right/blur), Should Apply Blur lié devient `enabled:` du filtre ; avec Backdrop, lignes Border Radius ⚙ et Color ⚙. |
| Transform | Translate X / Y liés à une variable sont écrits dans un `const Offset((FFAppState().value).toDouble(), …)` (vu dans la référence T5) | **Corrigé le 16/11** (`54956bc`) : `Offset(…)` sans `const` dès qu'une valeur vient d'une variable, `const Offset(…)` sinon (inchangé) ; test `a_translate_from_a_variable_is_not_const` |
| Transform | Les ⚙ de Rotate (degree) et de Scale sont affichées et enregistrées, jamais exportées (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : ⚙ de Rotate exportée en radians (`… * 3.141592653589793 / 180`, tours `/ 360` animé) et de Scale (`(…).toDouble()`). |
| AspectRatio | Une variable sur le ratio (clé « aspect », agent ou import) est exportée, mais la ligne Value du panneau n'a pas de ⚙ : rien ne montre ni n'enlève la variable (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : La ligne Value a sa ⚙ (clé `aspect`) : la variable se voit et s'enlève. |
| Timer | L'action Timer (Start, Pause, Reset, Stop) est exportée comme un commentaire (`// Timer(action: Start, widget: …)  — needs its online service set up…`) et FlutterFlowTimer n'a pas de contrôleur (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : FlutterFlowTimer a un contrôleur (FlutterFlowTimerController, gardé par id dans `_ffTimerControllers`) ; l'action Timer appelle start / pause / reset / stop (Stop = pause + remise à zéro, comme l'aperçu). |
| ConditionalBuilder | Chaque condition est écrite `FFAppState().<nom>`, alors que le panneau propose aussi les variables d'état de la page, les constantes et les valeurs d'environnement : `][FFAppState().pageOpen ? 0 : 1]` (vu dans `specialised_b_widgets_export_as_before`) | **Corrigé le 16/11** (`8a806a8`) : le nom est cherché dans l'ordre du panneau (état de l'app, constantes, état de la page, `env.<nom>`) et écrit comme toute valeur de cette source (`variable_sources::dart`) : `pageOpen`, `FFDevEnvironmentValues().debugMode` ; un nom inconnu reste `FFAppState().<nom>` ; test `a_conditional_builder_condition_reads_its_variable_source` |
| ConditionalBuilder | Le panneau ajuste les enfants au nombre de branches à chaque dessin : sélectionner un builder qui a plus d'enfants que de conditions + 1 (agent, import) retire un enfant (vu dans la signature T4 « extra_branch ») | **Corrigé le 16/11** (`0dd87a6`, perte de données) : `fit_branches` n'ajoute que les branches manquantes et ne retire plus d'enfant (sauf la branche d'un Else If supprimé) ; ELSE est le dernier enfant (`else_branch`, comme le panneau le montrait après l'ajustement, signature « extra_branch » inchangée), les enfants en trop restent avant lui, ni montrés ni exportés ; l'export et Preview prennent ELSE au même endroit (référence T5 : trois ELSE de `[…][true ? 0 : 1]` dans rendez_vous et vocostar) ; tests `selecting_a_builder_keeps_its_extra_children`, `extra_children_stay_before_else` |
| MouseRegion | La ⚙ d'Opaque est affichée et enregistrée, jamais exportée (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : ⚙ d'Opaque exportée (`opaque: FFAppState().flag`). |
| Draggable | La ⚙ de Value est affichée et enregistrée, jamais exportée : `data: 'fixed'` (vu dans la référence T5) ; le feedback écrit une deuxième fois le code de l'enfant (lu dans le code) | **Corrigé le 17/11** (`7d4d40d`) : ⚙ de Value exportée dans le type du Draggable (`(…).toInt()`, `.toDouble()`, texte) ; quand le feedback est l'enfant, son code est écrit une fois (`Builder` + `final draggableChild`). |
| DragTarget | `onAcceptWithDetails: (details) {}` est toujours vide (aucun déclencheur ne lance d'actions au dépôt) et la cible est `DragTarget<String>` : un Draggable Integer, Double ou Boolean n'est jamais accepté (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Cible `DragTarget<Object>` (accepte tout type) et nouveau déclencheur « On Accept » (Trigger::OnAccept) dont les actions vont dans `onAcceptWithDetails`. |
| SwipeableStack | Card Padding est affiché et enregistré, jamais exporté ; les ⚙ de Card Display Count, Swipe Threshold, Max Angle et Back Card Offset sont affichées et enregistrées, jamais exportées (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Card Padding exporté (`cardPadding:`, nouveau paramètre de FFSwipeableStack) ; ⚙ de Card Display Count, Swipe Threshold, Max Angle et Back Card Offset exportées (Offset sans const quand lié). |
| FlippableCard | Les ⚙ de Flip on Tap et de la durée sont affichées et enregistrées, jamais exportées ; la largeur et la hauteur (100 × 100 sur une carte neuve, dessinées ainsi sur le canevas) ne sont pas exportées (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : ⚙ de Flip on Tap et de la durée exportées ; la largeur / hauteur de la carte est un SizedBox autour du FlipCard. |
| Form, SwipeableStack, FlippableCard | Les actions Validate Form, Swipeable Stack / Reset Swipeable Stack et Flippable Card sont exportées comme des commentaires (`// Validate Form(widget: …)  — needs its online service…`, puis `dynamic formValid;`) (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Form avec `key: _ffFormKeys[id] ??= GlobalKey<FormState>()` et Validate Form = `final formValid = …currentState?.validate() ?? false;` ; FFSwipeableStack a un contrôleur (swipe, undo, reset) ; FlipCard reçoit un FlipCardController (`toggleCard()`, export de flip_card_controller.dart). |
| Markdown | La ⚙ de Selectable est affichée et enregistrée, jamais exportée : `selectable: true` (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : ⚙ de Selectable exportée. |
| HtmlView, Barcode | Une variable sur le HTML (clé « text ») ou sur Show Text (« show_text ») (agent, import) est exportée, mais ces lignes du panneau n'ont pas de ⚙ : rien ne montre ni n'enlève la variable (vu dans la référence T5 et la signature T4 « bound »), comme AspectRatio | **Corrigé le 17/11** (`7d4d40d`) : HTML (HtmlView) a sa ⚙ (clé `text`) ; Show Text (Barcode) devient un interrupteur à ⚙ (VARIABLE_SWITCHES). |
| Barcode | Un Barcode neuf exporte son texte stocké `'123456789012'` alors que le panneau et le canevas montrent la Barcode Value par défaut `https://flutterflow.io/` ; la ⚙ de Barcode Value n'est exportée qu'une fois une valeur tapée (sinon le texte stocké) (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Un Barcode neuf exporte la Barcode Value affichée (`https://flutterflow.io/`) et sa ⚙ même sans valeur tapée ; seul le Data d'un ancien projet (texte stocké autre que celui d'un Barcode neuf) reste lu tant que Barcode Value n'est ni tapée ni liée. |
| Barcode, LottieAnimation, RiveAnimation | Les ⚙ de Width et Height sont affichées et enregistrées, jamais exportées ; une largeur ou une hauteur vidée dans le panneau est exportée `0.0` (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : ⚙ de Width / Height exportées (`(…).toDouble()`) ; une taille vidée est omise (au lieu de `0.0`), comme FlutterFlow omet une taille non donnée. |
| LottieAnimation, RiveAnimation | La ⚙ de Path est affichée et enregistrée, jamais exportée (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : ⚙ de Path exportée (Lottie et Rive). |
| RiveAnimation | Animation Type et Auto Animate (et sa ⚙) sont affichés et enregistrés, jamais exportés : `RiveAnimation` joue toujours ses animations (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Les animations d'un Rive sont ses contrôleurs (`controllers: _ffRiveControllers[id] ??= [...]`) : OneShotAnimation (Once) ou SimpleAnimation (Loop), `autoplay:` = Auto Animate ou sa ⚙. |
| LottieAnimation, RiveAnimation | Les actions Lottie Animation (Play, Pause, Stop) et Rive Animation (Play, Pause) sont exportées comme des commentaires (`// Lottie Animation(action: Play, widget: …)  — needs its online service set up…`) et aucun contrôleur n'est créé (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Lottie ciblé par une action : enveloppé dans FFLottieAnimation (contrôleur FFLottieController : play / pause / stop) ; action Rive : `isActive` des contrôleurs du Rive. |
| LottieAnimation | L'import FlutterFlow range la taille d'un Lottie dans la largeur / hauteur communes (`ff_import::dimensions`), que l'export n'écrit pas (il lit les lignes Width / Height, 200 × 200 par défaut) (lu dans le code) | **Corrigé le 17/11** (`7d4d40d`) : L'import range aussi la taille dans les lignes Width / Height (spec `w` / `h`, ∞ et % gardés). |
| VideoPlayer, YoutubePlayer, AudioPlayer, MediaDisplay | Pause on Forward Navigation (et sa ⚙), Load on Page Load (VideoPlayer), Play in Background (AudioPlayer) et Cached (MediaDisplay) sont affichés et enregistrés, jamais exportés (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Pause on Forward Navigation (+ ⚙) → `pauseOnNavigate` des classes d'aide vidéo, YouTube, audio (pause quand une page s'ouvre par-dessus) ; Load on Page Load éteint → `lazyLoad: true` (la vidéo se charge au bouton lecture) ; Play in Background → `playInBackground` ; Cached → CachedNetworkImage. |
| VideoPlayer, YoutubePlayer | Une variable sur Auto Play (VideoPlayer, clé « autoplay ») ou sur Show Full Screen Control (YoutubePlayer, « fullscreen ») (agent, import) est exportée, mais ces interrupteurs du panneau n'ont pas de ⚙ : rien ne montre ni n'enlève la variable (vu dans la référence T5), comme HtmlView | **Corrigé le 17/11** (`7d4d40d`) : Auto Play (VideoPlayer) et Show Full Screen Control (YoutubePlayer) ont leur ⚙ (VARIABLE_SWITCHES). |
| MediaDisplay | Une image est toujours `Image.network`, même pour un chemin d'asset (`Image.network('assets/images/photo.png', …)`), et une vidéo toujours `isAsset: false` (`VideoPlayerController.networkUrl` sur `assets/videos/loop.webm`) (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Un chemin d'asset donne `Image.asset` et une vidéo d'asset `isAsset: true`. |
| MediaDisplay | La taille d'une image ignore ∞ et % : une largeur de 50 % est exportée `width: 50.0`, une hauteur ∞ `height: 300.0` (le nombre stocké) ; la ⚙ de Media Path n'est exportée que pour une vidéo (une image liée montre la photo d'exemple) (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : La taille de l'image suit ∞ et % (`g.dimension`) ; la ⚙ de Media Path est exportée pour une image aussi. |
| MediaDisplay | Sans chemin, l'export montre la photo `picsum.photos/seed/7` (le `image_seed` stocké) alors que le canevas montre la photo du `label` stocké (une graine tirée au hasard pour chaque widget neuf) ; le canevas dessine toujours Box Fit Cover et le rayon stocké tant que Border Radius n'est pas réglé (lu dans le code) | **Corrigé le 17/11** (`7d4d40d`) : Sans chemin, l'export montre la photo du `label` stocké (celle du canevas ; graine image_seed pour un ancien widget sans label) ; le canevas dessine la Box Fit et le Border Radius des lignes (8 par défaut, comme l'export). |
| AudioPlayer | Text Align et Text Overflow Replacement du Title Text Style sont affichés et enregistrés, jamais exportés ; italique, souligné et barré sont exportés mais le panneau n'a pas de ligne Styling pour les voir ou les enlever (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Text Align / Overflow du titre exportés (`titleAlign`, `titleOverflow`) ; italique, souligné et barré (sans ligne Styling dans le panneau, comme l'original) ne sont plus exportés ni proposés à l'agent. |
| WebView | Bypass Domain Restrictions (et sa ⚙) est affiché et enregistré, jamais exporté (vu dans la référence T5) | **Décidé le 17/11 (`2849350`)** : le proxy CORS public tiers (api.codetabs.com) est retiré de l'export ; FFWebView charge l'adresse telle quelle, sur le web comme sur mobile (`controller.loadRequest(Uri.parse(widget.url))`), `bypass:` (et sa ⚙) restent écrits ; le commentaire de FFWebView et l'aide de la prop bypassDomainRestrictions de l'agent disent que sur le web, un site qui refuse d'être intégré ne peut pas être contourné sans un proxy à soi (le panneau n'a pas d'infobulle pour cette ligne) ; l'import de `kIsWeb`, qui ne servait qu'au proxy, est retiré ; test `bypass_goes_through_no_third_party_proxy`. ; **Corrigé le 17/11** (`6da9f17`) : la décision laissait le réglage inerte ; FFWebView refait SourceType.urlBypass de l'original (proxy CORS public de webviewx_plus sur le web, l'adresse elle-même sinon) ; test `bypass_comes_through_the_original_s_proxy_on_the_web` |
| PdfViewer | Use Proxy éteint n'est pas exporté : un proxy est toujours donné (sur le web, le fichier passe par le proxy) ; la ⚙ de Proxy URL est affichée et enregistrée, jamais exportée (vu dans la référence T5) | **Corrigé le 17/11** (`7d4d40d`) : Use Proxy éteint → `useProxy: false` ; la ⚙ de Proxy URL est exportée (`proxyUrl:`). |
| PdfViewer | Sans proxy personnalisé, l'export choisit le proxy FlutterFlow d'après le fuseau horaire de l'ordinateur qui exporte (`codegen::local_time_zone`), pas d'après les utilisateurs de l'app : deux ordinateurs exportent deux codes différents (le test de 6D masque ce proxy) (lu dans le code) | **Corrigé le 17/11** (`7d4d40d`) : Le proxy régional de FlutterFlow est choisi par l'app d'après le fuseau horaire de l'utilisateur (`DateTime.now().timeZoneOffset`, classe FFPdfViewer) ; l'export est le même partout (`codegen::proxy_region` / `local_time_zone` supprimés). |
| PlacePicker | Une icône liée à une variable String est écrite telle quelle : `Icon(FFAppState().name, color: …)` (vu dans `specialised_e_widgets_export_as_before`) | **Corrigé le 16/11** (`e3be816`) : une variable String garde l'icône choisie (`Gen::bound_icon`), `icon: null` si l'icône est effacée ; test `a_place_picker_icon_from_a_string_keeps_the_chosen_icon` |
| PlacePicker | Les ⚙ de Width et Height sont affichées et enregistrées, jamais exportées ; une largeur ou hauteur vidée est exportée `0.0` (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : la ⚙ de Width / Height est exportée `(…).toDouble()` dans FFButtonOptions ; une taille vidée prend la valeur de la ligne (200 / 40) au lieu de `0.0` (`place_picker::spec_dim`, partagé avec Chart). |
| PlacePicker | Le bouton ne choisit aucun lieu (`onPressed: () async {}`, aucun paquet de sélection de lieu) ; Text Align et Text Overflow Replacement sont affichés, jamais exportés ; italique, souligné et barré sont exportés sans ligne Styling dans le panneau (vu dans la référence T5) | **Décidé le 17/11 (`99baff5`)** : comme l'original (pas de ligne Styling), italique, souligné et barré ne sont plus exportés (ni fontStyle ni decoration dans le textStyle de FFButtonOptions) et ne sont plus des props du PlacePicker pour l'agent (24 props) ; un projet qui les a garde les valeurs enregistrées ; test `italic_underline_and_strikethrough_are_neither_exported_nor_props`. ; **Corrigé le 17/11** (`4921d04`) : `FFPlacePicker(iOSGoogleMapsApiKey:, androidGoogleMapsApiKey:, webGoogleMapsApiKey:, onSelect:, …)` comme l'original, API Places (New) de Google, le lieu choisi est la valeur du widget ; sans clé, avertissement ; test `the_button_picks_a_place_with_the_projects_keys` |
| GoogleMap | Les ⚙ des sources de marqueurs, du centre, du zoom et de Show Compass sont affichées et enregistrées, jamais exportées : le texte tapé est lu à la place (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : centre et zoom `(…).toDouble()`, Show Compass la variable ; une source de marqueurs liée donne la liste des LatLng (`ffLatLngOf`, liste ou non selon la variable déclarée, un type de données lu par son premier champ LatLng). |
| GoogleMap | Les marqueurs Document ne donnent aucun marqueur (`<LatLng>[]`) ; Marker Icon (Asset) et Update Page On Map Move ne sont pas exportés (vu dans la référence T5) | **Décidé le 17/11 (`fa7615f`) pour Marker Icon « Asset »** : ligne « Marker Image » juste après Marker Icon, visible avec Asset seulement (None ou une image du projet, comme l'Asset Image d'une Image) ; export `markerImage: 'assets/images/…'` sur FFGoogleMap, qui charge `gm.BitmapDescriptor.asset(const ImageConfiguration(size: Size.square(48)), image)` (taille estimée, celle de l'exemple du paquet) et garde le marqueur de la teinte tant qu'elle n'est pas chargée ; l'image est exportée et déclarée dans pubspec comme les autres assets ; prop markerImage pour l'agent ; références de panneau google_map réenregistrées (options : ligne ajoutée, décalage de 68 px ; nouvelle configuration marker_image) ; test `an_asset_marker_icon_exports_its_image`. ~~Les marqueurs Document restent Non corrigé (hors ligne) (Firestore).~~ ; **Corrigé le 17/11** (`4921d04`) : Marker Document(s) se règle par une variable comme l'original ; l'export lit le premier champ LatLng de la collection Firestore (firebase_core, cloud_firestore) ; `ffLatLngOf` lit un GeoPoint ; Update Page On Map Move exporté (`onCameraIdle`) ; tests `document_markers_read_their_collections_latlng_field`, `lat_lng_of_reads_a_firestore_geopoint` |
| GoogleMap | Le zoom est écrit depuis un f32 : un zoom tapé 11.3 devient `zoom: 11.300000190734863` (lu dans le code) | **Corrigé le 17/11** (`67456f8`) : le zoom est écrit avec les chiffres les plus courts de son f32 (`zoom: 11.3`). |
| StaticMap | Une variable sur Map Zoom, Map Rotation ou Map Tilt est écrite dans le texte de l'URL : `'…,9.341465,(FFAppState().count).toDouble(),(FFAppState().value).toDouble(),…'` (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : toute valeur liée est interpolée dans l'URL (`${FFAppState().count}`). |
| StaticMap | La taille exportée est les nombres stockés : en % (80 % → `80x30` px, `width: 80.0`), ∞ (la valeur d'avant) et la ⚙ ne sont pas lus ; une latitude vidée donne `…/-79.891704,,0,0,0/…` (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : la taille de l'Image vient de `Gen::dimension` (%, ∞, ⚙) et celle de l'URL est calculée à l'exécution (`${(…).clamp(1, 1280).toInt()}`) ; une latitude / longitude vidée prend la valeur de la ligne. |
| StaticMap | Les ⚙ de la clé, de la position, de la couleur et de l'URL du marqueur sont affichées et enregistrées, jamais exportées ; Cached n'est pas exporté ; aucune alerte sans clé d'API (le canevas seul le dit) (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : ces ⚙ sont interpolées dans l'URL (couleur en hex `toARGB32`, URL `Uri.encodeComponent`) ; Cached écrit `CachedNetworkImage` (et ajoute cached_network_image) ; sans clé (ni ⚙) un avertissement « Static Map has no Mapbox API Key: please enter a valid API Key. ». |
| LanguageSelector | Les ⚙ de Flag & Text Gap et de Hide Flags sont affichées et enregistrées, jamais exportées ; Text Align et Text Overflow Replacement ne sont pas exportés (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : la ⚙ du Gap est exportée, celle de Hide Flags testée à l'exécution (`if (!(…) && flag.isNotEmpty)`), Text Align / Overflow sur le `Text` de chaque langue ; une ⚙ sur Flag Size ou Gap retire le `const` (qui ne compilait pas avec la ⚙ de Flag Size). |
| Calendar | Les ⚙ de Initial Date, Booked Dates et Months Shown sont affichées et enregistrées, jamais exportées (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : Initial Date (une date telle quelle, sinon `DateTime.tryParse(….toString())`), Booked Dates (liste de dates ou de textes, une date, ou un texte séparé par virgules / lignes), Months Shown `(…).toInt()`. |
| Calendar | Une date réservée illisible est exportée `DateTime.parse('it\'s')`, qui lève une FormatException à l'affichage de la page (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : une date qui n'est pas AAAA-MM-JJ est écrite `DateTime.tryParse` et la liste filtrée (`.whereType<DateTime>()`) ; les dates simples restent `DateTime.parse`. |
| Calendar | Des actions On Change (agent, ancien projet ; le panneau ne propose que On Tap / Double Tap / Long Press) sont ignorées : `onChange` ne fait que garder les dates (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : avec un flux On Change, `onChange: (range) async { …garde les dates…; <actions> }` (`Gen::callback_body`). |
| Chart | Les ⚙ de Width, Height, Line Thickness, Legend Name, Prevent overshooting, Show Grid, des titres d'axe, de leurs Font Size, de Label Interval et de Reserved Size sont affichées et enregistrées, jamais exportées ; Font Family (titres et libellés) et le Text Align des libellés ne sont pas exportés (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : toutes ces ⚙ sont exportées (y compris celles des séries « @i » et le Font Size des libellés) ; Font Family choisie → `fontFamily` (police primaire ou secondaire du thème), Text Align des libellés → `textAlign`. |
| Chart | Une valeur tapée « inf », « infinity » ou « NaN » dans Data Source est lue comme un nombre (`f64` de Rust) et écrite telle quelle : `FlSpot(1, inf)`, `toY: NaN`, `value: inf` (lu dans le code, vérifié avec rustc) | **Corrigé le 16/11** (`918d819`) : ces valeurs sont sautées comme une entrée illisible (`chart::points`) ; test `a_chart_skips_values_that_are_not_finite` |
| Chart | Une Data Source liée à une variable qui n'est pas une liste (agent, project.json : le panneau ne propose que des listes de nombres) est écrite `(FFAppState().value).length` (vu dans la référence T5) | **Corrigé le 16/11** (`624d5e9`) : une variable dont on sait qu'elle n'est pas une liste laisse la série comme sans variable, avec ses points tapés (`chart::bound_list`) ; aucun problème ajouté (aucun n'existait) ; test `a_chart_data_source_from_a_variable_that_is_not_a_list_keeps_its_points` |
| Chart | Supprimer une série (⋮ › Delete) décale ses réglages (`spec` « clé@i ») mais pas ses variables (`bindings` « values@2 », « color@2 »…) : la liste ou la couleur d'une série passe à la série suivante, celle de la dernière reste orpheline (lu dans le code) | **Corrigé le 17/11** (`67456f8`) : `remove_series` décale réglages et variables ensemble et vide la dernière place. |
| Chart | Un ancien graphique (type gardé dans `hint`) : le panneau montre Chart Type « Line » et « [Line] Chart Data 1 » alors que l'export dessine le type du hint (Bar, Pie) ; choisir un type le corrige (vu dans les références T4 et T5) | **Corrigé le 17/11** (`67456f8`) : `widget_specs::raw` lit le type du hint pour Chart (Bar, Pie, sinon Line) ; panneau et export montrent le même type sans rien écrire au dessin. |
| Chart | Une largeur ou hauteur vidée est exportée `0.0` (graphique invisible), un Font Size de titre vidé `fontSize: 0.0`, un Label Interval vidé `interval: 0.0` (un intervalle nul, que les SideTitles de fl_chart refusent d'après sa source : non vérifié ici) (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : taille vidée → valeur de la ligne (370 / 230) ; Font Size vidé → celui du style (et `axisNameSize` du style + 12) ; Label Interval / Reserved Size vidés → non écrits (ceux de fl_chart). |
| Chart | Bar et Pie ne dessinent que la première série et ignorent les bornes et Enable Tooltip, que le panneau montre ; la légende liste quand même toutes les séries ; sa boîte fixe (100 × 50, 40 px utiles) déborde dès trois séries (estimé) ; les parts d'un Pie n'ont pas de libellé (`title: ''`) (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : Bar dessine une barre par série à chaque point (généré à l'exécution si une série lit une liste), Min Y / Max Y et `barTouchData` selon Enable Tooltip ; Pie (un seul jeu de données : la première série) `pieTouchData` selon Enable Tooltip, parts libellées de leur valeur, légende limitée aux séries dessinées ; la boîte de légende prend la taille de ses entrées (`Row(mainAxisSize: min)`). Un Pie n'a pas d'axes : les bornes ne s'y appliquent pas. |
| Chart | La classe FFChart est écrite dans flutter_flow_widgets.dart de tout projet, jamais utilisée (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : la classe est retirée de flutter_flow_widgets.dart. |
| MuxBroadcast | La boîte de remplacement prend toujours la hauteur stockée : une hauteur qui remplit (Fill) ou non fixée donne `height: 200.0` ; liée à une variable, un `SizedBox` extérieur la porte et la boîte garde 200 (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : la boîte prend `Gen::dimension` (Fill `double.infinity`, ⚙ `(…).toDouble()`, %) ; non fixée, 16:9 de la largeur comme le canevas (`AspectRatio`). Le `SizedBox` extérieur d'une hauteur liée → lot 1. Le `SizedBox` extérieur d'une taille liée n'est plus écrit (`5bf8b21`). |
| AdBanner | Ni la largeur ni la hauteur ne sont exportées : la boîte fait toujours 50 de haut (une bannière de 90 × 320 donne `FFEmbed(kind: 'Ad banner', url: '', height: 50.0)`) ; la note du panneau parle d'une boîte 320×50 alors que le canevas la dessine sur toute la largeur (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : `FFEmbed(…, width: …, height: …)` (champ `width` ajouté à FFEmbed) ; la note dit « the canvas and the export show a stand-in of the banner's size ». L'annonce elle-même (AdMob) reste hors ligne. ; **Corrigé le 17/11** (`d25a677`) : `FlutterFlowAdBanner` de l'original (google_mobile_ads 8.0.0), Show Test Ads, Ad Unit IDs, `ffAdMobInitialize()`, clés dans AndroidManifest.xml et Info.plist ; tests `ad_banner_exports_a_google_mobile_ads_banner`, `ad_banner_without_keys_or_units_has_an_error` |
| ChatPage, GenUIChat | Input hint et Bubble Color ne sont pas exportés (la boîte « Chat » / « AI chat » les remplace : service en ligne) (vu dans la référence T5) | ~~Non corrigé (hors ligne)~~ : le champ de saisie et les bulles appartiennent au chat de FlutterFlow (service en ligne) que la boîte de remplacement ne reproduit pas ; il n'y a ni champ ni bulle hors ligne pour les porter. ; **Corrigé le 17/11** (`d25a677`) : export `FFChat(hintText:, bubbleColor:, height:)` (bulles, champ avec l'indication, envoi sur l'appareil), même dessin au canevas ; test `a_chat_exports_its_hint_and_bubble_color` |
| ChatPreview | L'initiale de l'avatar est celle du nom stocké même quand le nom vient d'une variable (`CircleAvatar(child: Text('S'))` à côté de `Text(FFAppState().name…)`) ; l'heure est toujours `12:30` (vu dans la référence T5) | **Corrigé le 17/11 en partie** (`67456f8`) : l'initiale vient de la variable à l'exécution (`(…).toString().characters.take(1).toString()`). **L'heure corrigée le 17/11** (`d25a677`) : ligne Time avec sa ⚙ (12:30 tant qu'elle n'est pas réglée), une DateTime formatée par `ffChatTime`, le `formattedDate` de l'original. |
| ChatPreview | Le panneau n'a pas de ⚙ ni de ligne de couleur, alors que l'export lit les variables « text », « label », « fill » et la couleur stockée (seuls l'agent ou un project.json les posent) (lu dans le code, vu dans la référence T4) | **Corrigé le 17/11** (`67456f8`) : Name, Last message et Tile Color (nouvelle ligne) ont chacun leur ⚙ (`bindings::row_keyed`). ; **Corrigé le 17/11** (`d25a677`) : ligne Time avec sa ⚙, formatée par `ffChatTime` au canevas comme à l'export ; tests `a_preview_time_comes_from_its_setting`, `the_canvas_time_follows_the_original_format` |
| ShaderWrapper, ShaderFill | Un preset inconnu ou de l'autre type (agent, project.json, ancien projet : le panneau n'offre que ceux du type) est exporté comme Ripple (un ShaderFill : Gritty Gradient) avec les paramètres stockés (`RippleShaderWrap(params: ShaderParams(values: {'gradientAngle': …}))`), alors que l'original écrit `Container(child: …)` (MECHANICS.md, 0x47421c) ; le panneau montre « Unset » (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : un wrapper écrit `Container(child: …)` comme l'original ; un ShaderFill un `Container` de sa taille dans son LayoutBuilder. |
| ShaderWrapper, ShaderFill | En mode Shader Asset sans fichier, le panneau montre Shader Asset « Unset » et ses uniforms, l'export écrit le preset et ses paramètres (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : même sortie qu'un preset absent (rien n'est dessiné), comme le panneau le montre. |
| ShaderFill | La taille ne lit ni % ni sa ⚙ : 50 % est exporté `width: 50.0` ; une hauteur liée à une variable met un `SizedBox` autour et le ShaderFill garde `height: 200.0` ; le panneau n'a pas de lignes Width / Height (l'original en a, MECHANICS.md 0xc9bec0) (vu dans les références T4 et T5) | **Corrigé le 17/11** (`67456f8`) : la taille vient de `Gen::dimension` (%, ⚙), sinon les contraintes ; le panneau a Width / Height en tête (`Editor::Size`, 0xc9bec0). Le `SizedBox` extérieur d'une taille liée → lot 1. Le `SizedBox` extérieur d'une taille liée n'est plus écrit (`5bf8b21`). |
| ShaderWrapper, ShaderFill | Time et le range d'Explicit sont écrits avec deux décimales (7.125 → `time: 7.12`, 0.825 → `rangeEnd: 0.82`), le range de Tap Animation avec tous les chiffres du f32 stocké (`rangeStart: 0.20000000298023224`) (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : Time, les ranges et les durées de Tap Animation sont écrits avec les chiffres les plus courts de leur f32 (`7.125`, `0.825`, `0.2`, `0.5`). |
| ShaderWrapper, ShaderFill | Un fichier .frag manquant est signalé « Image unavailable (no file at …) » (vu dans `shader_issues_come_as_before`) | **Corrigé le 17/11** (`67456f8`) : « Shader unavailable (no file at …) » (diagnostics) et « Shader unavailable: … » (copie à l'export). |
| ChildSlot | Un ChildSlot dont le paramètre Child Widget a été supprimé est exporté `widget.oldFooter ?? const SizedBox.shrink()`, un champ que la classe du composant n'a plus ; l'erreur listée par le projet ne bloque pas l'export (elle n'est pas dans `diagnostics::export_groups`) (vu dans la référence T5) | **Corrigé le 16/11** (`122ee4e`) : seul `const SizedBox.shrink()` est écrit, ce que le slot montre sans valeur ; l'erreur listée reste ; test `a_child_slot_without_its_parameter_writes_its_fallback` |
| ComponentRef | Une instance d'un composant supprimé est exportée `MissingWidget()`, une classe qui n'existe pas ; l'erreur listée ne bloque pas l'export (vu dans la référence T5) | **Corrigé le 16/11** (`c47a8ba`) : `const SizedBox.shrink() /* Missing component <id> */`, comme un Custom Widget sans définition (commentaire en bloc : reste une expression dans un emplacement) ; l'erreur listée reste ; test `an_instance_of_a_deleted_component_writes_a_placeholder` |
| ComponentRef | Un paramètre Action d'une instance est toujours exporté `onBuy: null` : le panneau montre pourtant une ligne « onBuy [Action] » avec un champ et « Set from Variable » (vu dans les références T4 et T5) | **Corrigé le 17/11** (`67456f8`) : comme les paramètres Action d'un Custom Widget, le panneau propose le déclencheur (« Not connected », On Tap, On Long Press…) dont le flux devient le callback (`onBuy: (count) async {…}`, avec les arguments du paramètre) et n'est plus un geste autour de l'instance ; un paramètre déjà lié à une variable garde son éditeur. |
| ComponentRef | Les valeurs qu'un import range dans `custom_args` sont exportées (quand le panneau n'en donne pas) mais le panneau ne les montre pas : il affiche les défauts du composant (vu dans les références T4 et T5) | **Corrigé le 17/11** (`67456f8`) : le panneau montre la valeur importée (sans l'écrire) tant qu'il n'en donne pas. |
| ComponentRef | Le widget qui remplit un emplacement Child Widget est écrit à la marge, au milieu de la ligne de l'instance (`content: Text('Inside',` puis `  style: …` en colonne 0) (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : il est écrit à la profondeur de l'instance. |
| CustomWidget | Le Container d'Enforce Width and Height ne lit ni % ni la ⚙ : `Container(width: 50.0, height: 100.0, child:` autour d'un widget de `MediaQuery.sizeOf(context).width * 0.50` de large et d'une hauteur venue d'une variable (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : le Container prend `Gen::dimension` comme le widget. |
| CustomWidget | Un flux branché sur un callback autre que On Tap (On Long Press…) est aussi écrit dans le geste autour du widget (`InkWell(onLongPress: …)` et `onClear: () async {…}` avec les mêmes actions) (vu dans la référence T5) | **Corrigé le 17/11** (`67456f8`) : tout déclencheur branché sur un callback (`callback_triggers`) est retiré du geste. |
| CustomWidget | Une définition exclue de la compilation (« Exclude from compilation ») est exportée `const SizedBox.shrink()` sans aucun diagnostic (vu dans la référence T5 et `component_issues_come_as_before`) | **Corrigé le 17/11** (`67456f8`) : avertissement « Custom widget '<nom>' is excluded from compilation: the export leaves an empty space. ». |
| CustomWidget | Dessiner le panneau écrit une valeur vide pour chaque paramètre sans valeur (`custom::arguments_ui`, `entry().or_default()`) : sélectionner le widget modifie le projet (lu dans le code) | **Corrigé le 17/11** (`67456f8`) : `arguments_ui` n'écrit une valeur qu'une fois modifiée (vaut aussi pour les panneaux d'actions et de classes qui l'utilisent). |
| Types de données | Un champ nommé « été » ou vide faisait paniquer la génération | **Corrigé le 17/11** (`867aa66`) ; test `data_type_fields_of_any_name_generate` |
| Export (VocoStar) | Le Dart exporté ne compilait pas (55 erreurs) sans que FlowCraft le dise : arguments de composant typés écrits en texte, date d'un Text, icônes Font Awesome sans préfixe, import `api_calls.dart` sans appel | **Corrigé le 17/11** (`b205302`) ; liaisons vers des variables inexistantes et icône inconnue désormais erreurs bloquantes ; test `what_wrote_dart_that_doesnt_compile_is_fixed_or_said` |
| Code personnalisé | Du code qui n'est pas du Dart s'exportait « ok » (tasks) | **Corrigé le 17/11** (`752ec78`) : vérification lexicale avec la ligne, bloque l'export ; test `custom_code_that_isnt_dart_is_said` |
| Tests | Trois tests instables sous charge (dart_preview, supabase_schema_button, home_ai) | **Corrigé le 17/11** (`b323263`) : port libéré repris par un autre test, délai démarré trop tôt, attentes trop courtes |
| Actions | Les action blocks contenant des actions n'importaient rien ; le chat de groupe redéclarait `final groupChat` (export qui ne compilait pas) ; la catégorie « Firebase Cloud Function » créait une Custom Function | **Corrigé le 17/11** (`13133d4`, chantier D) |

## Phase 5 · Canevas exact (en parallèle de la phase 4, ≈ 6 à 8 semaines)

### Avancement (17/11/2026)

- ☑ **Banc T6** (`golden/canvas/`, lancé par `golden/canvas/run.sh`) : 41 cas exportés avec le code généré de l'app,
  références `flutter test` à 2×, polices Inter et Inter Tight de l'app (pas la police de test), comparés au canevas
  dessiné sans fenêtre. Premier passage sur le canevas actuel : **97,4 % des pixels, 73,2 % du contenu, 78,5 % de la
  mise en page**. Row et Stack sont déjà exacts, Container presque (98,5 % de mise en page) ; l'écart vient surtout du
  texte (41,7 %) et de deux règles de mise en page (Expanded dans une Column, Align dans une Column de largeur auto).
- ☑ **Essai du texte** (`docs/phase5/essai_texte.md`) : skia-safe (SkParagraph, le moteur de Flutter) donne des
  mesures **identiques au bit près** sur 45 cas ; egui se trompe de retour à la ligne dans 7 cas. Coût : +14 Mo.
- ☑ **Conception de la mise en page** (`docs/phase5/conception_mise_en_page.md`) : 27 écarts du canevas actuel avec
  Flutter, localisés ; portage des règles de Flutter en ≈ 25 boîtes de base construites par le registre ; ordre de
  migration en 8 étapes, chacune validée par T6 ; estimation 8 à 10 semaines avec des agents en parallèle.
- **Décisions de la personne (17/11)** : (1) « exact » = comme l'app Flutter en marche ; les aides de l'éditeur
  (cadres des widgets vides, copies des éléments de liste) sont affichées à part et ignorées par T6 ; (2) le téléphone
  imite iOS pour les modèles iPhone et Android pour les autres ; (3) moteur de texte : skia-safe (SkParagraph) ;
  (4) une page qui déborde montre son débordement comme l'app (rayures de Flutter) ; (5) le canevas applique
  l'héritage des styles de Material 3 que le code généré a (interligne 1,43, espacement 0,25…), l'export ne change pas.
- Constats du banc à traiter : les styles de thème générés héritent de `bodyMedium` de Material 3 (`height: 1.43`,
  `letterSpacing: 0.25`) que le canevas ignore ; Max Lines + Ellipsis et l'alignement du texte dans une Column étirée
  ignorés ; forme cercle du Container ignorée ; possible bug du code généré : une graisse imposée sur un style du thème
  reste Regular (famille `Inter_regular` à graisse unique) — **confirmé sur une app macOS et corrigé** (0150fb0 :
  `override` repasse par `GoogleFonts.getFont`) ; la permission réseau macOS manquait aussi à l'export (cdf9cda).
- ☑ **Étape 1, noyau** (`src/layout/`, da7814d) : contraintes, ≈ 20 boîtes de base, composition des widgets de Flutter,
  123 tests dont ≈ 90 repris de Flutter. Non branché.
- ☑ **Étape 2, texte** (`src/text_engine/`, 4c86728) : SkParagraph réglé comme Flutter derrière l'interface du noyau,
  81/81 cas identiques au bit près à Flutter 3.38.9 ; polices de google_fonts 6.3.3 téléchargées et vérifiées par
  SHA-256 (Inter embarquée) ; binaire release +16,5 Mo une fois branché (`docs/phase5/moteur_texte.md`).
- ☑ **Score « boîtes » du banc T6** (0c103cf) : chaque widget comparé à sa boîte dans Flutter à ±0,5 dp ; 54 cas sans
  texte pour la famille 1. Départ avec le canevas actuel : 79,9 % sans texte, 17,4 % avec texte.
- ☑ **Étape 3, famille 1 + Text** (7c404f0, 4cd14bc) : Container, Row, Column, Flex, Stack, Wrap, Spacer, Divider,
  VerticalDivider, Text construits par le registre (`WidgetSpec.build`), enveloppes communes, dessin, contraintes de
  page, aides de l'éditeur à part, pont avec l'ancien moteur, rayures de débordement, erreurs de contraintes en
  diagnostics, `--layout-dump`. Interrupteur « Exact Layout (beta) » coupé par défaut. **T6 interrupteur allumé :
  boîtes 100 % (371/371), pixels 100,0, contenu 99,9, mise en page 99,6** (vérifié à nouveau après fusion).
- ☑ **Étape 3, restes** (fusion 377ab41, conception § 3.14) : calques Skia (Transform, clips arrondi et ovale,
  opacité de groupe, ShaderMask), animations au repos (état après `pumpAndSettle`), AutoSizeText, GradientText, toutes
  les polices Google. 15 cas `paint` : boîtes 51,7 % → 100 %.
- ☑ **Étape 4, famille 2** (fusion 9c17690, § 3.15) : Icon, IconButton, ToggleIcon, Button, Card, RichText, Badge,
  Image, CircleImage, AspectRatio, Blur, Transform, Tooltip, MouseRegion, Draggable, DragTarget, Form. 57 cas : boîtes
  65,1 % → 100 %. `BoxTree::global_rect` (le `getRect` de Flutter) passe par `transform_to_root` de l'étape 3.
- ☑ **Étape 5, défilement** (fusion e78491d, § 3.16) : ListView, GridView, StaggeredView, PageView, Carousel, TabBar
  (`Prim::Viewport`), décalage et Scroll To ; les `Placed` sont découpés par les vues défilantes. 28 cas.
- ☑ **Étape 6, formulaires et tuiles** (fusion 584f175, § 3.17) : ListTile, SlidableListTile, CheckboxListTile,
  SwitchListTile, Checkbox, Switch, RadioButton, Slider, RatingBar, CountController, ChoiceChips, CheckboxGroup,
  TextField, DropDown, PinCode, CreditCardForm, Signature, chacun relisant le Dart de son `code()` ; primitives
  ListTile, InputDecorator et Chip. 32 cas. Un seul style hérité de Material 3 (`layout::style::Inherited`, les deux
  agents en avaient chacun écrit un).
- Après ces fusions (17/11, mabzawork) : 1068 tests, 40 avertissements, T5 et T4 OK, **T6 interrupteur allumé :
  boîtes 100 % (786/786) sur 227 cas**, pixels 99,6. Restent : Scroll To et molette dans l'éditeur, téléchargement
  d'une police non en cache qui bloque une image.
- ☑ **Étape 7, le reste des widgets** (fusion 5446386, § 3.18) : 37 widgets de plus (ProgressBar, Timer, Markdown,
  HtmlView, Barcode, Lottie, Rive, médias, cartes, Calendar, Chart, chats, shaders, ConditionalBuilder, FlippableCard,
  StickyHeader, Expandable, SwipeableStack, tables, ComponentRef, ChildSlot, CustomWidget…) ; le contenu qu'on ne peut
  pas porter (paquets, médias, code personnalisé) est dessiné par l'ancien canevas dans sa boîte exacte
  (`layout/reserved.rs`). **88 des 91 widgets ont leur `build`** ; restent RichTextSpan, Tab et SlidableActionWidget,
  construits par leur parent (`reserved::every_widget_has_its_lowering`). 29 cas T6 (famille « 7 (the rest) ») :
  **boîtes 100 % (857/857) sur 256 cas**, 1074 tests sous Linux. Restent : pixels du contenu réservé (59 à 90),
  pas de cas T6 pour vidéo, YouTube, WebView, cartes, PDF, Rive, shaders, audio (ils ne se dessinent pas sous
  `flutter test` : tests unitaires des boîtes seulement) ; contenu réservé d'un composant dessiné avec le runtime de
  la page ; cartes de derrière d'une SwipeableStack et face arrière d'une FlippableCard non transformées ; StickyHeader
  sans vue défilante au-dessus : erreur de l'app non montrée.
- ☑ **Étape 7, suite : contenu réservé** (chantier B, 18/11, conception § 3.18) : le contenu des widgets de paquets
  (Markdown, HTML, Barcode avec les vrais codes, Chart porté de fl_chart 1.0.0, Calendar, tables, Lottie, embeds…)
  est construit et dessiné par le nouveau moteur ; cartes de derrière d'une SwipeableStack et face arrière d'une
  FlippableCard au repos ; StickyHeader sans vue défilante : erreur hachurée et diagnostiquée ; contenu d'un composant
  avec le runtime de l'instance ; réseau factice au banc (images et Lottie réseau, AudioPlayer). Pixels de la famille 7 :
  90,1 → 98,5. Hors banc d'images (ni navigateur ni bibliothèque native sous `flutter test`) : vidéo, YouTube, WebView,
  Google Map, PDF, Rive, shaders ; leurs boîtes sont vérifiées par des tests unitaires.
- ☑ **Étape 8** (chantier A puis E, 18/11, § 3.19) : le canevas exact est le seul canevas (éditeur, aperçu, captures,
  vignettes, `--layout-dump`, T6) ; interrupteur « Exact Layout », ancien moteur de mise en page, pont et ancien dessin
  supprimés (≈ −6 000 lignes, `render.rs` 2 220 → 595 lignes) ; Scroll To et molette, polices Google téléchargées sans
  rien bloquer. Bugs corrigés au passage : diagnostics qui retéléchargeaient les images à chaque image (18 Go dans les
  tests), plantage en fort zoom (texture > 2048 px), tap du Slider, du RatingBar, du TabBar, du calendrier et de la
  pagination à la mauvaise place, Scroll To Index sans effet, PaginatedDataTable sans hauteur qui faisait planter l'app
  exportée (en Expanded comme l'original, format 4), image qui ne se charge pas montrée comme l'app, drapeaux et emoji
  en couleur (chantier F). **État au 18/11 (8613502, Mac) : 1150 tests, T4 109/109, T5 OK, T6 boîtes 100 %
  (976/976 sur 304 cas), pixels 99,7.**

But : le canevas dessine exactement comme Flutter, à froid, sans moteur Flutter.

- ☑ **Banc T6** : un petit projet Flutter (`app/golden/canvas/`) qui produit avec `flutter test` l'image de
  chaque widget et réglage testé, avec les mêmes polices ; un outil qui compare ces images au canevas Rust et
  donne un score par widget. Premier passage sur le canevas actuel = chiffres de départ.
- ☑ **Moteur de mise en page** : contraintes de Flutter (`BoxConstraints` : le parent donne les contraintes,
  l'enfant choisit sa taille, le parent le place), portées depuis le code source de Flutter : boîtes, Flex,
  Stack, Padding, Align, défilement.
- ☑ **Texte** : mise en page avec SkParagraph via `skia-safe` (vérifier d'abord que la version de Flutter
  visée l'utilise aussi avec Impeller) ; mêmes polices que l'export.
- ☑ Dessin final : rester sur egui en lui donnant les positions et les lignes de texte calculées, ou dessiner
  avec Skia dans une texture ; décider après un essai mesuré (mémoire, vitesse).
- ☑ Chaque famille migrée en phase 4 reçoit son `layout()` / `paint()` exact et doit atteindre 100 % en T6.
- ☑ Code personnalisé, paquets tiers non portés et données réelles : emplacement réservé clair.

## Phase 6 · Interface Dart pour l'IA (≈ 3 à 4 semaines)

But : l'IA écrit du Dart, l'éditeur reste 100 % visuel.

- ☑ **Définir le sous-ensemble Dart** (17/11, étape 1 sur 2 : le format seul, rien de branché dans l'application).
  Une page est une expression, pas une classe : `final homePage = Page(id:, name:, route:, …, root: Column(…));`, un
  composant `Component(id:, name:, root:)`. Un widget est exactement la vue JSON de l'agent (`ai_builder::compact_node`)
  sans le JSON : `Kind(id:, …)` avec les props du registre sous leurs noms Flutter (dans l'ordre du registre), puis les
  autres champs stockés sous leur nom (`padding`, `width_mode`…), puis `name`, `inspector`, `animations`, `flows`, puis
  `children: […]` ; seul ce qui diffère d'un widget neuf est écrit. Les valeurs sont le JSON écrit en littéraux Dart
  (texte JSON exact des nombres, `'…'` avec `\`, `'`, `$` échappés, cartes `{'clé': valeur}`). La page ne garde que ce
  qui diffère d'une page neuve (`app_bar`, `on_load`…, noms de project.json). Exemple et règles pour l'agent :
  `src/dsl/README.md` (`dsl::README`, son exemple est vérifié par un test).
  Décisions :
  - **Actions en cartes pour l'instant** (`flows: [{'actions': [{'NavigateTo': {'page': 5}}], 'trigger': 'OnTap'}]`),
    comme dans project.json ; les appels `actions.navigateTo(…)` viendront avec le banc T7 s'ils aident.
  - **Seules les pages et les composants passent en Dart** ; état de l'app, types de données, thème et réglages restent
    en JSON / MCP.
  - Un type qui a un prop du nom d'un champ du widget garde le nom pour le prop : les effets d'un RiveAnimation (prop
    `animations`) s'écrivent `widgetAnimations` (seul cas ; test `widget_arguments_never_collide`).
- ☑ **Écrivain** : `dsl::page_to_dart` / `dsl::component_to_dart` (`src/dsl/mod.rs`), sur `compact_node` : la vue Dart
  et la vue JSON sont les mêmes données. Mise en page fixe : 2 espaces, un argument par ligne au-delà de 100 colonnes,
  virgules finales.
- ☑ **Lecteur** : `dsl::page_from_dart(texte, &Project, page_remplacée) -> Result<(Page, avertissements), Vec<DslError>>`
  (et `component_from_dart`). **Pas de tree-sitter** : lexeur et analyseur à descente récursive écrits à la main
  (`src/dsl/parse.rs`, ≈ 600 lignes), pour des messages précis sur un petit sous-ensemble. Il reconstruit le JSON de
  l'agent puis le complète par le même chemin que project.json (`ai_builder::fix_node`, `ai_builder::complete_page`
  extrait de `load_agent_project_checked`) ; chaque widget est d'abord lu seul pour situer chaque problème sur son
  argument. Messages : `8:20: Text #56: unknown argument fontsize; did you mean fontSize?`, `8:7: unknown widget Txt;
  did you mean Text?`, `8:30: Text #56: fontSize can't be 'big': expected a number`, `10:5: found ] but Text( opened at
  8:7 isn't closed: add ) before it`, `8:12: Text #56: positional argument: every argument is named (text: …)`.
  Acceptés : guillemets doubles, `const` / `new`, `<Widget>[…]`, commentaires, virgule finale ou non, chaînes brutes et
  accolées, `24` pour un décimal, `child:` pour un seul enfant, `{'Hex': …}`. Refusés avec un message : variables et
  constantes Flutter (`Colors.red`, `MainAxisAlignment.center` → « maybe 'center' »), appels (`EdgeInsets.all(8)`),
  enveloppes Flutter qui sont des réglages ici (`Padding`, `Center`, `Expanded`, `SizedBox`… avec le réglage à
  écrire), interpolation, opérateurs, imports, positionnels. Un id répété (dans le fichier, ou pris par une autre page
  ou un autre composant) est remplacé, avec un avertissement situé ; `id: 0` ou pas d'id pour un widget neuf.
- ☑ **Aller-retour garanti** : `every_page_and_component_reads_back_the_same` — les 47 pages et 25 composants de
  `golden/projects/*.json` et de `kitchen_sink()` écrits en Dart puis relus donnent la même `Page` / le même
  `Component` (sans avertissement), et réécrits le même texte ; nombres f32 relus au bit près, chaînes avec tous les
  échappements. Plus 15 erreurs types testées avec leur texte exact (`mistakes_are_said_where_they_are`).
  **Tailles** (plus grande page de chaque projet, tokens ≈ caractères / 4,
  `cargo test dart_view_sizes -- --ignored --nocapture`) :

  | projet | page | widgets | get_page (JSON compact) | JSON indenté (project.json) | Dart | Dart sans indentation |
  |---|---|---|---|---|---|---|
  | kitchen_sink | HomePage | 151 | 6 284 | 16 605 | 12 187 | 5 585 |
  | ai_small | HomePage | 5 | 723 | 1 328 | 1 231 | 888 |
  | medica | DoctorsPage | 194 | 21 491 | 95 735 | 55 783 | 20 695 |
  | rendez_vous | HomePage | 77 | 6 909 | 27 660 | 20 619 | 6 691 |
  | tasks | TasksPage | 11 | 1 020 | 1 956 | 1 533 | 1 135 |
  | tiny | HomePage | 2 | 204 | 441 | 564 | 386 |
  | travel_app | SavedPage | 36 | 3 314 | 8 985 | 5 592 | 3 318 |
  | vocostar | UserPlayerMedia | 29 | 1 005 | 3 012 | 1 879 | 1 053 |

  Lecture : sans son indentation, le Dart a la taille du JSON compact de `get_page` sur les grandes pages (0,89 à
  1,05 fois ; plus sur les petites, car `get_page` n'a pas les champs de la page : 1,9 fois sur tiny) ; l'indentation
  le porte à 1,5 à 3 fois `get_page` (caractères / 4 compte chaque espace, un vrai tokeniseur regroupe les suites
  d'espaces : à mesurer au banc T7). Il est plus court que le project.json indenté que l'agent édite sans MCP sur 7
  projets sur 8 (de 7 à 42 % ; tiny, 2 widgets, est 28 % plus long à cause des champs de sa page). Le gain attendu du
  Dart est dans la justesse (l'agent écrit du Flutter), à vérifier en T7.
- ☑ **Espace de travail Dart** (17/11, étape 2) : au début de chaque tour, `write_project_file` écrit aussi
  `flowcraft/dsl/pages/<page>.dart`, `flowcraft/dsl/components/<composant>.dart` et `flowcraft/dsl/README.md`
  (`dsl::workspace::write_files`). Noms en snake_case ASCII (`TasksPage` → `tasks_page.dart`) ; un nom partagé ou sans
  lettre prend l'id (`home_page_12`). Écrit deux fois : les mêmes octets ; un fichier juste n'est pas réécrit ; les
  `.dart` de pages supprimées sont retirés. Pendant le tour, `dsl::workspace::refresh` tient à jour les fichiers que
  l'agent n'a pas touchés après un outil MCP ou un `--apply-dart` (celui qu'il modifie reste). Exemple (tasks) :
  `flowcraft/dsl/README.md`, `pages/tasks_page.dart`, `pages/page2.dart`, `components/component1.dart`.
- ☑ **Commandes de l'agent** (17/11) : `--check-dart <fichier ou dossier>` (essai à blanc) et `--apply-dart` (dans
  `main.rs`, comme `--check-project` ; `dsl::workspace::check`). Les fichiers sont lus dans l'ordre contre le
  project.json le plus proche au-dessus, chacun comme une commande (`PutPage` / `PutComponent`, nouvelles dans
  `commands.rs` ; page remplacée : celle de l'id déclaré, sinon du nom, sinon ajoutée ; elle garde son id), puis le
  rapport de `--check-project` sur le projet obtenu (`ai_builder::project_report`, problèmes connus à part).
  `--apply-dart` écrit project.json (format 2) : le guetteur, `apply_pending` et `merge_agent` l'amènent dans
  l'éditeur, **sans nouveau chemin** (donc fusion avec les changements de la personne, version « Before AI » du tour,
  une annulation). Une erreur dans un fichier (`fichier:ligne:colonne: …`), une erreur nouvelle du projet ou deux
  fichiers pour une page : code 1, rien d'écrit. Les fichiers appliqués sont réécrits comme FlowCraft les écrit
  (ids des nouveaux widgets) ; le fichier d'une nouvelle page prend le nom de la page. Sorties :
  ```
  $ --check-dart flowcraft/dsl
  ERROR: 1 problem in the Dart files, nothing was checked further:
  flowcraft/dsl/pages/tasks_page.dart:51:7: unknown widget Txt; did you mean Text?
  $ --apply-dart flowcraft/dsl
  flowcraft/dsl/pages/tasks_page.dart: page TasksPage (id 110), changed
  2 files unchanged
  OK: 2 pages, 19 widgets, 38 generated files
  Applied to flowcraft/project.json: FlowCraft brings it into the builder (merged with the person's changes).
  The files applied are rewritten as FlowCraft reads them: new widgets have their ids.
  ```
  Pas de commande « flowcraft » à part ni de contrôle de révision : la fusion à trois versions de la phase 2 suffit.
  Corrigé au passage : un processus hors éditeur (CLI, serveur MCP) comptait les ids depuis 1, un widget neuf pouvait
  reprendre l'id d'un widget existant (`model::bump_ids` au chargement ; `apply_pending` aussi après la fusion).
- ☑ **MCP** (17/11) : `get_page_dart(page)` (page ou composant, nom ou id → le texte du fichier) et
  `apply_page_dart(page, dart)` (lu, posé comme une seule commande, donc une écriture de project.json et une
  annulation ; une page inconnue est ajoutée ; au moindre problème rien ne change et chaque problème est dit avec
  ligne:colonne ; renvoie les avertissements et les diagnostics comme `get_diagnostics`). Tous les anciens outils
  restent (`get_schema`, `get_diagnostics`, `get_widget_code` existaient déjà) ; `validate` n'a pas été ajouté :
  `get_diagnostics` et `apply_page_dart` le font.
- ☑ **Contexte de l'agent** (17/11) : `AGENTS.md` / `CLAUDE.md` / `GEMINI.md` réécrits (`write_agent_files_for`) :
  pages et composants = fichiers Dart de `flowcraft/dsl/`, props aux noms Flutter (`get_schema`), ids gardés,
  `--check-dart` puis `--apply-dart` (ou `get_page_dart` / `apply_page_dart`), état de l'app / types de données /
  thème par MCP ou project.json, règles d'avant gardées. La partie de FlowCraft est entre deux lignes repères,
  réécrite à chaque message, les notes de la personne gardées (avant, un AGENTS.md à jour n'était jamais réécrit).
  `PROJECT_CONTEXT.md` et `generated_code/` **non faits** : `get_project` et lib/ (déjà dans le dossier) en tiennent
  lieu ; à décider après T7.
- ☑ **Moins de bruit** (17/11) : dans les vues de l'agent seulement (`get_page`, Dart), la racine d'une page est
  comparée à celle d'une page neuve (`storage::page_root_template` : modèle du type plus `model::new_page_root`, que
  `Page::new` utilise) ; relue du même modèle (`ai_builder::fix_page_root`). Plus de `height_mode: 'Fill', width_mode:
  'Fill'` sur chaque page. Format enregistré inchangé (T5 identique) ; aller-retour exact vérifié (JSON :
  `page_roots_read_back_the_same_against_a_new_pages_root`, Dart : `every_page_and_component_reads_back_the_same`).
- **Tailles en tokens** (`cargo test dart_view_sizes -- --ignored --nocapture`), plus grande page de chaque projet,
  « caractères / 4 · motif » où le motif est `[A-Z]?[a-z]+|[A-Z]+(?![a-z])|\d+|\s+|[^\sA-Za-z\d]` (une suite
  d'espaces = 1 token) :

  | projet | page | widgets | get_page (JSON compact) | JSON indenté (project.json) | Dart | Dart sans indentation |
  |---|---|---|---|---|---|---|
  | kitchen_sink | HomePage | 151 | 6 297 · 12 486 | 16 605 · 15 925 | 12 199 · 12 419 | 5 596 · 12 418 |
  | ai_small | HomePage | 5 | 712 · 1 413 | 1 328 · 1 841 | 1 219 · 1 908 | 878 · 1 907 |
  | medica | DoctorsPage | 194 | 21 481 · 46 000 | 95 735 · 60 440 | 55 771 · 48 454 | 20 684 · 48 453 |
  | rendez_vous | HomePage | 77 | 6 899 · 14 142 | 27 660 · 17 788 | 20 606 · 15 320 | 6 681 · 15 319 |
  | tasks | TasksPage | 11 | 1 010 · 2 076 | 1 956 · 2 632 | 1 521 · 2 484 | 1 125 · 2 483 |
  | tiny | HomePage | 2 | 204 · 434 | 441 · 565 | 564 · 893 | 386 · 892 |
  | travel_app | SavedPage | 36 | 3 304 · 7 098 | 8 985 · 9 009 | 5 579 · 7 584 | 3 308 · 7 583 |
  | vocostar | UserPlayerMedia | 29 | 1 016 · 1 981 | 3 012 · 2 607 | 1 892 · 2 250 | 1 064 · 2 249 |

  Lecture : compté par le motif, l'indentation ne coûte presque rien (une suite d'espaces = 1 token), le Dart vaut
  0,99 à 1,2 fois `get_page` (1,35 et 2,1 sur les deux plus petites pages, à cause des champs de la page) et moins que
  le project.json indenté sur 6 projets sur 8 (−6 à −22 %). Le motif compte plus que caractères / 4 pour le
  JSON compact (chaque `"`, `:`, `,` est un token) : l'écart réel sera mesuré en T7 avec le tokeniseur de l'agent.
  Espace de travail écrit à chaque tour (build release) : medica 14 fichiers, 1,1 Mo, 0,64 s ; vocostar 40 fichiers,
  0,22 s ; les autres moins de 0,1 s.
- ☑ **Banc T7, premier passage** (17/11, Claude Code, `claude-fable-5-1`, détail :
  `golden/agent_bench/results/2026-11-17-phase6.md`) : **34 / 40 (85 %)**, 16 demandes justes, 2 en partie, 2 échecs
  à la limite de 10 minutes ; 93 refus de FlowCraft dont 84 dans les deux échecs (médiane 0) ; 46 min, 21,7 M tokens
  en entrée, ≈ 34,6 $. Causes : formats des actions / liaisons / enfants dynamiques non décrits (l'agent les apprend
  par les erreurs de serde), pas d'essai à blanc par MCP (pages d'essai laissées dans le projet), pas d'opération de
  liste dans `UpdateAppState` ni de paramètres de composant en Dart. Outils : `--prepare-agent`, `--collect-agent`,
  `golden/agent_bench/run.py`. Pas de passage plus ancien pour comparer (phases 0 et 1 jamais lancées).
- ☑ `apply_page_dart` aussi strict que `--apply-dart` (une seule fonction, `dsl::workspace::put`) ; un projet qui ne
  s'exporte pas a quand même son tour d'AI Builder (`ai_builder::prepare_turn`).
- ☑ **Causes du premier passage T7 corrigées** (17/11) :
  - formats décrits à partir du code (`dsl::formats` : actions et déclencheurs, chaque variante d'`Action` et les
    118 actions du catalogue avec leurs paramètres, conditions, liaisons, enfants générés, champs de page,
    composants, variables ; un test par variante), servis par l'outil MCP `get_formats(topic)`, écrits dans
    `flowcraft/dsl/FORMATS.md`, résumés dans `dsl/README.md`, signalés dans AGENTS.md ; erreurs du lecteur dites au
    plus profond (`flows[0].actions[0]: ShowSnackBar: millis is missing (its fields: …); it is written …`), types et
    paramètres inconnus d'un appel du catalogue refusés ;
  - essai à blanc : `check_page_dart` (MCP) et `--check-dart` sur un fichier brouillon n'importe où ;
  - opérations de liste d'`UpdateAppState` (Add to List, Remove from List, Remove from Index, Insert at Index,
    Update Item at Index, Clear List ; champ `index` non écrit quand il est vide ; T2 : 0 erreur) ;
  - composants : `Component(params:, state:)`, `ComponentRef(component: 'Nom', arguments: {…})` ;
  - `project_diff` nomme les réglages du projet ; le tour dit à l'agent quand lib/ n'a pas pu être exporté.
- ☑ **Banc T7, deuxième passage** (17/11, même agent et modèle, binaire de `53293fd`, détail :
  `golden/agent_bench/results/2026-11-17-phase6b.md`) : **38 / 40 (95 %)**, plus d'échec ni de dépassement (5 et 18
  faits en 4 min, 10 juste), **12 refus de FlowCraft** (93 avant), 29 min (46 avant), 18,2 M tokens en entrée (21,7 M),
  coût égal (34,7 $ : plus d'écritures dans le cache, FORMATS.md lu dans 13 passages). Deux bugs trouvés et corrigés :
  arguments d'une action personnalisée perdus sans un mot (`56d429a`), message conseillant une liaison en texte JSON
  (`d356e00`). Restent : lire la valeur d'un widget dans une action, le format des animations, réordonner une liste
  sans action personnalisée.
- ☑ **Causes du deuxième passage T7** (fusion 58a37c6) : valeur d'un widget dans une action (`{{widget:57}}` ou le nom
  du widget dans le Dart, `_ffValues` à l'export, groupe « Widget State » dans le builder) ; Update App State interpole
  `{{nom}}` ; animations dans le Dart en format court (`animationOptions: {'OnPageLoad': {'looping': true}}`) ;
  une partie d'une grosse page par MCP (`get_page_dart(outline: true)`, `get_page_dart(widget)`,
  `apply_page_dart(widget)`) ; outils MCP JSON gardés mais dits « Deprecated ». Demandes T7 21 à 24 ajoutées, **pas
  encore passées** (le banc consomme le compte de la personne). Réordonner une liste sans action personnalisée : **corrigé le 17/11** (`764ee94`) avec l'expression de code `{{= …}}` (Code Expression de FlutterFlow, `src/code_expr.rs`) et la recette dans `get_formats('actions')` ; test `a_reorderable_list_moves_its_item_with_update_app_state`.
- Portes : T1 à T5, T7 (objectif : moins d'essais ratés et moins de tokens qu'en phase 1).

## Phase 7 · Nettoyage et vitesse (≈ 1 à 2 semaines)

- ☑ Cache de génération par fichier (empreinte de la page ou du composant) ; régénération partielle (`src/gen_cache.rs`,
  fusion 66642d6).
- ☑ **Toutes les actions exportées** (chantier D, 17-18/11) : les 94 actions de l'original écrivent du code (dont
  Cloud Function, Supabase Edge / RPC, Delete Data, envoi de la Signature, API en continu et leur annulation, Group
  Chat, Generate Current Page Link, et 51 actions qui n'écrivaient qu'un commentaire) ; test
  `every_catalogue_action_exports_code` ; noms de sortie par défaut relus dans le binaire de l'original ; versions
  exactes des paquets. Impossible hors ligne : le lien court de Generate Current Page Link (service payant hébergé par
  FlutterFlow), qui donne l'erreur de l'original.
- ☑ **Download Project YAMLs complet** (chantier C, 18/11) : tout le projet, relu à l'identique ; l'éditeur de YAML
  applique tout fichier modifié.
- ✗ Les fichiers d'aide Dart passent dans une bibliothèque `flowcraft_runtime` pour que les pages exportées
  restent courtes. **Décidé le 17/11 : non** ; l'export garde `lib/flutter_flow/` comme FlutterFlow (une bibliothèque
  à part changerait le Dart exporté et l'éloignerait de l'original).
- ☑ Les fichiers générés ne se modifient plus : une modification à la main est signalée comme une erreur
  (le code personnalisé va dans `lib/custom_code/`) (fusion 66642d6).
- ◐ Suppression des anciens outils MCP JSON et de la conversion de format la plus ancienne si plus utilisée.
  **Décidé le 19/11 : gardés** tant que le passage T7 des demandes 21 à 24 n'a pas montré que les outils Dart
  suffisent à l'agent ; ils sont dits « Deprecated ». Le banc T7 consomme le compte de la personne : il ne se lance
  qu'avec son accord.
- ☑ Mise à jour de MECHANICS.md (section « The rebuild as it stands… 18 November 2026 »), INVENTORY.md,
  RESTE_A_FAIRE.md (ne garde que l'impossible hors ligne et ce qui reste au canevas, traité par le chantier K) et
  mechanics.json (chantier I, fusion 98f1c37).

---

## Ordre et durée (estimations, à revoir à la fin de la phase 3)

```
Phase 0  ██                                             2–3 j
Phase 1    ████                                         ~1 sem
Phase 2        ████████                                 ~2 sem
Phase 3                ████████                         ~2 sem   ← décision
Phase 4                        ████████████████████████ 6–10 sem
Phase 5                        ████████████████████     6–8 sem (en parallèle)
Phase 6                                    ████████████ 3–4 sem (dès que les familles 1 et 2 sont migrées)
Phase 7                                                ████ 1–2 sem
```

Total estimé : 4 à 6 mois pour une personne aidée d'agents ; les phases 0 et 1 apportent un gain dès la
deuxième semaine.

## Risques et parades

| Risque | Parade |
|---|---|
| L'export change sans qu'on le voie | Porte T5 sur chaque modification ; la référence ne bouge que par décision écrite |
| Les anciens projets ne s'ouvrent plus | Numéro de format + conversions testées sur tous les projets de test |
| Le registre est mal conçu et coûte cher à corriger | Pilote Text complet en phase 3, avec décision avant d'étendre |
| Le texte Skia ne correspond pas à Flutter | Vérification en tout début de phase 5 sur le banc T6, avant de porter la mise en page |
| Le sous-ensemble Dart est trop limité pour l'IA | Banc T7 dès le début de la phase 6 ; élargir le sous-ensemble selon les échecs mesurés |
| La migration traîne et deux systèmes coexistent trop longtemps | Liste de suppression par widget ; chaque famille terminée retire l'ancien code |

## État au 19/11/2026

Tous les chantiers sont fusionnés dans `main` (e90d7c2) ; il ne reste ni branche ni worktree.

| chantier | ce qu'il a fait |
|---|---|
| H · props par type | Le struct `Props` commun est supprimé ; chaque widget porte les props de son type (`model::WidgetProps`). |
| J · vrais projets | medica et travel_app ouverts dans l'éditeur et comparés à l'app Flutter exportée ; **banc des pages** (`golden/pages/`, README) : chaque page des vrais projets dessinée par l'app et par le canevas, sur un iPhone et un Android ; règle des médias `media::local_path` (chemin absolu, puis relatif au fichier du projet, puis nom dans `<projet>.media/`). |
| K · reste du canevas | Effets Blur, Saturate, Shimmer, Tint, perspective, Swipeable Stack, incohérences trouvées par la documentation (RESTE_A_FAIRE.md §2). |
| L · Rive et flou | Dessin Rive complet en Rust (`src/rive_paint/`, Yoga de rive_common par `build.rs`), mesuré contre le runtime Dart sur 286 cas ; flou exact des calques et du Backdrop. |
| M · chasse aux bugs | Export, panneaux, agent, MCP, fichiers : une quarantaine de bugs, chacun avec sa cause, son correctif, son test, comparé à FlutterFlow (`docs/chasse_bugs/RAPPORT.md` §1–6) ; dialogues de fichiers sans fenêtre sous les tests (`src/file_dialog.rs`) ; dossier et IDE ouverts sur chaque système. |
| N · canevas et interactions | Balayage des 91 widgets (dépôt, sélection, réglages, annuler / rétablir, aperçu : `src/canvas_sweep.rs`, `src/preview_sweep.rs`) ; une vingtaine de bugs du canevas et de l'aperçu ; VocoStar refait depuis l'archive FlutterFlow, exporté qui compile et à 100 % des boîtes au banc des pages ; import des listes calculées, des appels d'API, de l'état des pages et des langues (7 langues, 226 traductions, `.arb` à l'export) (`docs/chasse_bugs/RAPPORT.md` §7). |

Portes sur `main` (e90d7c2) : `cargo build` 34 avertissements ; `cargo test` 1249 réussis, 0 échec ; T4 110/110 ;
T5 OK ; T6 boîtes 1018/1018 ; banc des pages : boîtes 100 % sur les 11 projets. Les références d'images (T6, banc des
pages) sont refaites sur le Mac, seule référence de pixels.

Reste, hors bugs (RESTE_A_FAIRE.md §2) : les actions que l'import FlutterFlow ne lit pas encore (115 dans VocoStar,
comptées dans le compte rendu de l'import : déclencheurs autres que les taps, branches conditionnelles, types
d'action non lus), les messages traduits d'autorisation, de connexion et d'envoi de fichiers, le jeton d'une
authentification personnalisée dans les appels d'API ; les captures de l'original à faire sur le Mac
(`docs/chasse_bugs/RAPPORT.md` §6) ; le passage T7 des demandes 21 à 24 (avec l'accord de la personne).

## Critères de fin

- Les 91 types de widgets passent par le registre ; plus de `Props` commun ni de table `spec`.
- T1 à T5 au vert ; T6 à 100 % pour les widgets intégrés ; T7 meilleur que le départ sur réussite, essais,
  temps et tokens.
- L'IA écrit les pages en Dart, l'éditeur les montre et les édite à la souris, et l'aller-retour est exact.
