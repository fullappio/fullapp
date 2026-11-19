# Chasse aux bugs — rapport

Branche `chasse-bugs` (commits « Chasse aux bugs, 1 » à « 7 »). Chaque bug : **où**, **cause**, **correctif**, **test**.
Quand FlutterFlow a un comportement observable, il est cité : **FF** (source : captures du Mac, FlutterFlow Studio
7.2.41, dans `shots/chasse-bugs/ff/` (C1–C12) et `shots/chasse-bugs/ff2/` (D1–D4), hors git ; ou décompilation dans
`evidence/`). Captures de FlowCraft : `shots/chasse-bugs/flowcraft/`.

## 1. Bugs trouvés et corrigés

### Export Flutter (le code ne compilait pas, avait des avertissements, ou plantait à l'exécution)

| # | Où | Cause | Correctif | Test |
|---|---|---|---|---|
| E1 | `src/actions.rs` `cond_dart_one` | Une condition sans valeur s'écrivait `null == true` (avertissement) ou `null > 3` (ne compilait pas). | Constante du résultat de l'aperçu. Ensuite rendue bloquante comme FF (E13). | `a_check_with_no_value_exports_the_previews_result_as_dart_that_compiles` |
| E2 | `src/codegen/action_code.rs` `unread_outputs_allowed` | Sortie d'action jamais relue → `unused_local_variable` (online_actions : 28). FF a la même variable locale (C4, `var confirmDialogResponse`) mais n'affiche pas l'analyseur sur le code généré (C12). La demande est « 0 avertissement ». | `// ignore: unused_local_variable` au-dessus des locales non relues. | T5 online_actions, rendez_vous ; `flutter analyze` |
| E3 | `src/codegen/support.rs` | `import 'package:flutter/foundation.dart' show kIsWeb;` écrit deux fois (PDF et bannière de pub). | Imports dédoublonnés. | T5 kitchen_sink |
| E4 | `src/codegen/page.rs` `nullable` | Paramètre de composant JSON écrit `dynamic?`. **FF** : `final dynamic` (C5). | `nullable()` ne met pas `?` à `dynamic`. | T5 vocostar |
| E5 | `src/codegen/action_code.rs` | Ancien Navigate To vers une page supprimée → `HomePageWidget` (ne compile pas sans HomePage). | Commentaire, puis erreur bloquante comme FF (E13). | T5 tiny |
| E6 | `src/codegen/tree.rs`, `src/widgets/list_view.rs` | Élément d'enfant généré inutilisé → avertissement. | Commentaire ignore. | T5 |
| E7 | `src/widgets/child_slot.rs` | ChildSlot hors composant → `widget. ?? …` (ne compilait pas). | `const SizedBox.shrink()` hors composant ; sur une page c'est une erreur (FF : impossible à construire, C7). | `set_props_takes_flutter_names` (child_slot), T4 child_slot |
| E8 | `src/diagnostics.rs` `package_name_error`, `src/model.rs` `package_for` | Nom de paquet refusé par pub (vide, `My-App`, `class`, `provider`…) → `pub get` échoue. **FF** : le `name:` du pubspec vient du nom de projet en snake_case avec coupure CamelCase (C9 : « FlowCraft chasse bugs » → `flow_craft_chasse_bugs`). | Erreur bloquante située ; `package_for` suit FF. | test du nom de paquet (diagnostics) |
| E9 | `src/platform_scaffold.rs`, `assets/platform_scaffold/` | « Download Code » n'écrivait que quelques fichiers de plateforme : `flutter build apk` → « deleted Android v1 embedding », pas d'index.html web, pas de projet Xcode. FF livre les dossiers complets. | Échafaudage de `flutter create` (Flutter 3.38.9) posé là où il manque, aux noms du projet, plateformes activées seulement. | `the_scaffold_*`, `local_run_exports_and_builds_the_app` (APK + web construits) |
| E10 | `src/file_editor.rs`, `platform_scaffold::android_string` | Un nom d'app contenant `${…}` cassait la fusion des manifestes Android. **FF** : `@string/app_name` + `escapeForAndroidStringResource` (pool). | Libellé en ressource `res/values/strings.xml`, échappé. | `an_app_name_is_escaped_as_an_android_string` ; APK construit, vérifié avec aapt2 |
| E11 | `src/action_exports_files.rs` PUSH_UTIL | App avec notifications push sans Firebase configuré → page blanche (exception avant `runApp`). | `if (Firebase.apps.isEmpty) return;` | `push_tokens_wait_for_a_firebase_app` ; online_actions vérifié dans le navigateur |
| E12 | `src/file_editor.rs` `with_google_maps`, `src/platform_scaffold.rs` `web_index` | **Google Map** : les clés de Settings › Google Maps n'allaient nulle part. Sur le web, google_maps_flutter_web lit `google.maps.MapTypeId` dans l'API JS non chargée → « Null check operator used on a null value » (kitchen_sink). Sans clé, Android et iOS s'arrêtent aussi. **FF** : `ANDROID_MANIFEST_GOOGLE_MAPS_API_KEY_SENTINEL`, `IOS_APP_DELEGATE_GOOGLE_MAPS_API_KEY_*`, `GOOGLE_MAPS_WEB_CONFIG_SENTINEL` (pool 0x39ef8…0x39f28, 0xb2298). | Meta-data `com.google.android.geo.API_KEY`, `import GoogleMaps` + `GMSServices.provideAPIKey`, `<script src="…maps/api/js?key=…">`, sans doublon à la réexportation. | `the_platform_files_carry_what_the_maps_the_pdf_viewer_and_the_web_settings_need` ; kitchen_sink rechargé : la carte s'affiche (seul l'avertissement « NoApiKeys » reste, attendu sans clé) |
| E13 | `src/diagnostics.rs` `generation_failures` | Condition vide et Navigate To vers une page absente s'exportaient. **FF** : erreurs « Conditional execution for action is improperly set. », « Conditional action must have a True or False action. », « Navigate action for Button set to page that doesn't exist. ». Test Mode bloqué, génération en échec (C3, C6). | Erreurs bloquantes situées, messages de FF. | T5 tiny (refusé avec ces messages), tests `widgets::*` |
| E14 | `src/codegen/pubspec.rs`, `widgets::shader::package_shaders` | **Shader Fill / Shader Wrap** : material_palette 1.6.0 (dernière version) déclare ses shaders sous `lib/shaders/` mais les charge depuis `packages/material_palette/shaders/` → 404, exception à l'exécution (kitchen_sink). Défaut du paquet, que FF exporte aussi. | Le pubspec de l'app déclare `packages/material_palette/shaders/<fichier>` pour chaque préréglage utilisé ; Flutter prend alors le fichier `lib/` du paquet sous ce nom. | `the_presets_shaders_are_declared_where_the_package_loads_them` ; kitchen_sink rechargé : les deux shaders en 200, plus d'exception |
| E15 | `src/widgets/container.rs` | **Border Style** du Container : seul le trait plein s'exportait, et Dashdotted manquait. **FF** : Solid, Dotted, Dashed, Dashdotted → `FlutterFlowStyledBorder(… style: FlutterFlowDashStyle.dashed, dashLength: 6.0, dashGap: 4.0)` (ff2/D2, pas de dashLength pour Dotted ; Border Sides en `showTop`…). | Même code ; le helper (le nôtre, `src/flutter_flow_styled_border.dart`) gère les côtés partiels. | `set_props_takes_flutter_names` (container) |
| E16 | `src/platform_scaffold.rs` `web_index` | Réglages Web Deployment sans effet (titre, SEO Title, description, image de partage, couleur de barre d'état, favicon, indexation, en-têtes), pas de pdf.js pour le PDF Viewer web. **FF** : `/web/index.html` avec `OPEN_GRAPH_TAGS`, `ROBOTS_HEADER`, `FAVICON_TAG`, `CUSTOM_HEADERS`, `WEB_STATUS_BAR_COLOR`, `PDF_VIEWER_WEB_CONFIG` (pool 0xb2290…0xb23a0). | web/index.html écrit par l'export (gabarit `flutter create` + ces balises). | même test que E12 |

### Messages et validation (comparés à FlutterFlow)

| # | Où | Cause | Correctif | Test |
|---|---|---|---|---|
| M1 | `src/inspector.rs` `variable_name_error`, `src/values.rs`, `src/commands.rs` | Un nom vide, réservé (`class`) ou en double passait l'export et l'app ne compilait pas. **FF** (C8, variableNameValidator 0x3d058c) valide à la saisie : caractères filtrés, « Cannot use "class" as it is a reserved keyword in Dart or already used by an existing library. », « Name "x" already in use. », « Name must be at least 2 characters long. », Create/Done refusé. | Même validateur, mêmes messages, au champ, dans MCP et à l'export. | `odd_inputs_are_refused_with_a_reason` (mcp), tests file_editor |
| M2 | `src/commands.rs` SetDataType, `src/app.rs` | Un type de données sans champ s'exportait. **FF** : erreur « Data Type "X" currently has no fields. » (C8). | Erreur. | mcp |
| M3 | `src/model.rs` `project_name_error`, `src/general_settings.rs` | Nom de projet non validé. **FF** (C9) : « Project name has to start with a letter. », « …reserved keyword in Dart. », etc. | Mêmes règles et messages. | test du nom de paquet |
| M4 | `src/right.rs` `number_box` | « inf », « NaN », « 1e40 » donnaient l'infini, puis un projet illisible. **FF** (C2) : chiffres et un point seulement (`1e40` → 140). | Même filtre. | `a_number_field_takes_what_flutterflows_takes` |
| M5 | `src/inspector.rs` `node_errors`, `src/app.rs` `project_issues` | Messages sans le widget. **FF** (C10) : « Collection not set in backend query for <widget> », « API call not found », « Dynamic children variable … for <widget> ». La page n'est pas citée. | Messages de FF, nommant le widget. | tests `widgets::*` |
| M6 | `src/ai_builder.rs`, `src/main.rs` | `--check-project` sur un fichier absent disait « isn't valid JSON » ; `--build-dart-preview` et `--export-yamls` lisaient du JSON brut (format compact faux, panique). | « can't read … » ; lecture par `project_from_json`, plus de `expect`. | tests ai_builder |
| M7 | `src/dsl/mod.rs` | Un nombre trop grand donnait l'infini en silence. | « {n} is too big: numbers go up to 3.4e38 ». | test DSL |

### Éditeur, enregistrement, robustesse

| # | Où | Cause | Correctif | Test |
|---|---|---|---|---|
| R1 | `src/model.rs` `project_from_full_value` | Un nombre non fini était enregistré `null` et le projet ne se rouvrait plus. | Ces `null` sont repérés (ligne et colonne serde) et lus 0. | test infini (model) |
| R2 | `src/storage.rs` `taken_whole`, `fill_missing` | Une couleur d'une autre sorte que celle du widget neuf (hexadécimale au lieu d'une couleur du thème, une trentaine de réglages) s'enregistrait `{"Hex":…,"Theme":""}`, et le projet ne se rouvrait plus. **FF** (C1) garde `#123456` à la réouverture. | Valeurs d'enum prises d'un bloc ; les fichiers déjà abîmés se rouvrent. | `a_colour_of_another_kind_than_the_new_widgets_saves_and_opens`, `every_setting_reads_back_and_survives_saving` |
| R3 | `src/project_settings.rs` `import_shared` | Import de pages partagées : noms « Home (shared) » refusés, Navigate To vers les ids de l'autre projet, `unwrap` possible. **FF** n'a pas cette fonction (C11 : Copy Page, Duplicate → `HomePageCopy`). | Noms uniques valides, références suivies, sans panique. | test import_shared |
| R4 | `src/inspector.rs` `remap_references` | **Coller / dupliquer** : les actions de la copie visaient les widgets de l'original (Validate Form validait le premier Form). **FF** (ff2/D1) remappe vers la copie quand la cible est copiée avec le bouton, et garde la cible d'un bouton copié seul. | Paramètres widget des actions (y compris dans les conditions, boucles, branches) remappés dans la copie. | `a_pasted_copy_refers_to_its_own_widgets` |
| R5 | `src/widgets/conditional_builder.rs` | Le nombre de branches n'était pas enregistré, et le panneau modifiait le projet à l'ouverture. | Champ stocké. | `every_setting_reads_back_and_survives_saving` |
| R6 | `src/ff_import.rs` | Archive FF abîmée : décompression sans limite (mémoire). | 256 Mo au plus par fichier. | fuzz ZIP / import FF |
| R7 | `src/mcp.rs` | Page donnée par un nombre refusée, id négatif mal dit, une panique d'outil arrêtait le serveur, `insert_widget`/`move_widget` acceptaient un enfant que le parent refuse, `add_page` un nom pris. | Corrigés, `call_guarded`. | `odd_inputs_are_refused_with_a_reason` |
| R8 | `src/file_dialog.rs` (22 appels) | Un test qui cliquait « Download screenshot » ouvrait un dialogue natif : sur macOS rfd panique hors du fil principal (test des onglets de gauche, signalé sur le Mac). | Tous les dialogues passent par `file_dialog::FileDialog` ; sous les tests rien ne s'ouvre et la réponse est programmable (`answer`, `asked`). Le code de test n'appelle plus rfd du tout, donc macOS et Linux suivent le même chemin. | `a_test_s_dialog_opens_nothing_and_answers_what_it_was_told`, `every_left_tab_survives_odd_input` |
| R10 | `src/open_with.rs`, `src/app.rs`, `src/localrun.rs` | « Open in VS Code », « Finder » / « Open Project Folder », « Open in <IDE> » et l'IDE personnalisé appelaient `open` / `open -a` de macOS : sous Linux (où l'éditeur est aussi lancé) rien ne s'ouvrait, et VS Code était dit absent même installé ; la liste des IDE ne cherchait que dans /Applications. | Commande choisie par système : macOS `open` / `open -a` ; Linux `xdg-open` et la commande de l'IDE trouvée dans le PATH (`code`, `cursor`, `idea`, `studio`, `zed`, `subl`…, ou le nom tapé) ; Windows `explorer` et la commande du PATH (PATHEXT). IDE absent : « VS Code isn't installed on this computer: no `code`, … command in the PATH. » ; Xcode : « only available on macOS ». Restent sur `open -a` : Xcode et le Simulateur iOS (macOS seulement, boutons inactifs ailleurs). | `the_folder_opens_with_each_systems_file_manager`, `an_ide_opens_with_each_systems_command`, `installed_ides_are_found_in_the_path_outside_macos`, `which_finds_an_executable_in_the_path` |
| R9 | `src/fuzz_tests.rs`, `src/panel_monkey_tests.rs` | Le crochet de panique global de ces tests rendait muettes les paniques des autres tests ; tests trop lourds pour la machine (575 s, ~650 Mo). | `QuietPanics` par fil ; tailles réduites (variables d'env. pour plus). | — |

## 2. Réglages sans effet sur le code : classés

- **Comme FF, effet dans l'éditeur seulement** (l'aide le dit) : disablePreview ×5, activePage ×3, activeView, shownBranch,
  editBack, previewAnimations, uiBuilderView, emptyListViewInBuilder, builderColumns, PlaceholderWidget.color, ratioPreset.
- **Effet selon le contexte** (preuve dans golden/widgets) : séparateurs, poignées et liste vide de ListView ; Draggable ;
  marqueurs de GoogleMap ; ombres de Chart ; MediaDisplay ; sortIconColor ; drapeaux du LanguageSelector.
- **Comme FF, ignorés aussi par FF** (ff2/D3, D4 : `grep textAlign|overflow` sur le code téléchargé) : Text Align et Text
  Overflow Replacement de RadioButton, CheckboxGroup, PinCode, CreditCardForm, des styles Label/Hint du TextField et
  des labels de TabBar. Seul le Text Align du style principal du TextField est écrit, et notre export l'écrit aussi.
- **C'étaient des bugs, corrigés** : Container Border Style (E15) ; les réglages web de E16 ; les clés Google Maps (E12).

## 3. Vérifié sans bug

- Export brut (`--export`, après fusion de main), `pub get`, `flutter analyze` (0 erreur, 0 avertissement ; des infos de
  dépréciation seulement), `flutter build web` : sample (« My App »), kitchen_sink (`--all`), custom_sample,
  online_actions, medica, modèles de projet (Blank, Shop, Task List, Travel App), page_templates, widget_templates.
  Refusés avec un message clair, comme dans leur référence T5 : ai_small, rendez_vous, travel_app (requête sans
  collection), tasks (code personnalisé invalide), tiny (E13), vocostar (paramètre et icône inexistants).
- Ouverts dans le navigateur, sans erreur : sample, kitchen_sink (après E12 et E14), custom_sample, online_actions
  (après E11 ; l'échec d'initialisation Firebase sans configuration est capté et dit), widget_templates, Local Run web
  (Travel App). Construits mais pas ouverts : page_templates, modèles Blank, Shop, Task List.
- medica : la page d'accueil reste vide. Ce n'est pas l'export mais le contenu du projet : une Row reçoit le composant
  PatientHelp, dont le bouton a `width: double.infinity` ; Flutter refuse cette largeur infinie et ne peint pas la
  Row. FlutterFlow écrit le même code pour ce montage.
- Local Run réel (test ignoré sans SDK) : export, `flutter build web` et `flutter build apk --debug`.
- Dart Preview démarré sur online_actions ; Developer Menu (`developer_menu_items_open_what_they_say`).
- Copier / coller / dupliquer / supprimer / annuler / rétablir sur chaque type de widget (refus de suppression
  identiques à FF pour DataTableHeader, SlidableActionWidget, PlaceholderWidget) et sur les pages ; noms de copie de
  page comme FF (HomePageCopy, HomePageCopy2).
- Agent IA, MCP, DSL : fuzz à graine fixe sans panique ; T7 jamais lancé avec un vrai agent.
- Chaque `#[ignore]` a une raison.

## 4. Restes connus, hors de notre code

- PDF Viewer web de kitchen_sink : le proxy CORS de FlutterFlow (`europe-west1-flutterflowcors…/corsEMEA`) répond 500
  pour `http://www.pdf995.com/samples/pdf.pdf`. Service externe, et l'option « Use Proxy » de FF fait de même.
- Mapbox sans clé (CORS) dans kitchen_sink : il faut une clé, comme chez FF.

## 5. Portes (après `git merge main`)

- `cargo build` : 34 avertissements (pas de nouveau).
- `cargo test` complet : 1217 passés, 0 échec, 24 ignorés (chacun avec sa raison).
- T5 (`golden/export.sh`) : OK, après `--update` pour E12 (clés Maps dans le manifeste et l'AppDelegate de kitchen_sink
  et online_actions), E14 (shaders du pubspec de kitchen_sink) et E16 (`web/index.html` de chaque projet web).
- T4 (`cargo test panel_fingerprint`) : 109/109. `golden/panels/child_slot/{plain,named,sized,bound}.linux.txt` :
  bouton d'aperçu grisé, E7 ; à refaire sur macOS.
- T6 (`golden/canvas/run.sh --compare`) : toutes les boîtes à 100 % (1018/1018 avec les cas ajoutés par main) ;
  `golden/canvas/refs/` non touché.
- Contrôles Flutter : voir la section 3.

## 6. Captures de l'original encore utiles (à faire sur le Mac)

1. **Shader Fill** (préréglage Ripple ou Gritty Gradient) dans une app téléchargée de FF, lancée en web : voir si FF a
   le même 404 de material_palette (E14) ou s'il le contourne.
2. **Google Map** dans une app web téléchargée de FF, avec et sans clé web : `web/index.html` exact (position du
   `<script>`) et comportement sans clé.
3. Le `web/index.html` complet d'une app téléchargée de FF avec Page Title, Site Description, Custom Headers et
   indexation désactivée (ordre exact des balises ; le gabarit n'est pas dans le binaire, seules les balises le sont).
4. Container avec Border Style Solid sur deux côtés seulement et un rayon (`FlutterFlowStyledBorder` ou `Border`).
5. Vérifier sur macOS que `panel_monkey_tests::every_left_tab_survives_odd_input` passe (R8).
6. Dans FF, un composant dont un bouton est en pleine largeur, posé dans une Row : avertissement dans l'éditeur ? page
   vide à l'exécution comme medica ?

## 7. Canevas, aperçu et vrais projets (branche `chasse-bugs-canevas`, chantier N, 18-19/11)

Balayage des 91 widgets (`src/canvas_sweep.rs` : dépôt sur chaque parent, sélection, réglages, annuler / rétablir ;
`src/preview_sweep.rs` : chaque widget dans l'aperçu) et banc des pages sur les 11 projets. Chaque correction a son
test ; le détail est dans le message du commit cité.

| Où | Bug | Correctif (commit) |
|---|---|---|
| Panneaux ConditionalBuilder, ChoiceChips | Dessiner le panneau d'un widget neuf modifiait le projet (étape d'annulation fantôme). | N'écrit qu'une fois modifié (`700be1e`) |
| Icon, Text | Une taille de 100000 faisait paniquer egui (glyphe plus large que l'atlas). | Taille dessinée bornée (`700be1e`) |
| PageView, FlippableCard | Remplis dans une Column non bornée, pages placées à NaN. | Positions finies ; boîtes NaN retirées sans changer la peinture (`700be1e`, `f123ed9`) |
| Dépôt | Un dépôt sur un Container déjà plein était surligné puis refusé. | Va au premier ancêtre qui accepte le widget (`700be1e`) |
| Arbre | Déplacer, envelopper, retirer ou ⌥↑↓ un onglet, une page de PageView, un emplacement de composant ou une cellule cassait la structure. | Opérations refusées ou faites sur le bon niveau (`700be1e`) |
| Aperçu | Le tap allait au parent (Button dans un Container cliquable, PageView, Carousel). | Le widget le plus profond reçoit le tap (`440a46c`) |
| Aperçu | Une page qui navigue vers elle-même au chargement figeait l'éditeur (tiny.json › Page2). | La suite de la file attend l'image suivante (`440a46c`) |
| Aperçu | Transition de navigation sur fond noir. | La page quittée reste dessinée dessous, comme Flutter (`c67d1ad`) |
| Composants | Un cycle indirect (A contient B qui montre A) était accepté : l'app exportée se construisait sans fin. | Refusé au dépôt, au collage et dans le panneau (`fdcec5d`) |
| Calendar | Months Shown 100000 construisait 100000 mois (20 Go). | Au plus trois ans dessinés, l'export garde la valeur (`f123ed9`) |
| Enregistrement d'un projet importé | Le format 5 perdait les listes générées et les valeurs UI Builder des champs liés. | Ces marques sont gardées (`2b24cb1`) |
| Image importée sans chemin | Remplacée par la photo d'exemple dans le builder. | Rien n'est dessiné, comme FlutterFlow (`2b24cb1`) |
| Expandable | La place de l'icône était réservée sans la dessiner. | Chevron dessiné (`f367221`) |
| Polices d'icônes | Perdues quand le projet change de dossier ou de machine. | Lues par `media::local_path` (`f367221`) |
| Export d'un composant | Entier ou Booléen passé à un paramètre texte ; visibilité sur un paramètre Booléen ; google_sign_in 7 incompatible. | `.toString()`, `(widget.job ?? false)`, `^6.2.1` : VocoStar compile (`80897a8`) |
| Tests | `a_bound_span_shows_its_variables` instable : ids écrits à la main rencontrés par le compteur global. | En test, le compteur part de 2³² (`80897a8`) |
| Chemins Lottie / Rive | Un chemin « assets/… » de FlutterFlow était réécrit selon le disque. | Gardé tel quel (`0f44cd6`) |
| Banc des pages | La copie du projet gardait des actions que FlutterFlow ne sait pas générer (tiny). | Retirées de la copie (`f331633`) |
| Import FlutterFlow (VocoStar) | Listes calculées, appels d'API, état des pages et des composants, actions des instances, langues et traductions ignorés ; une variable renommée lue sous son ancien nom ; une liste vide montrait son modèle ; lire un champ d'une liste de structures plantait l'app. | Importés et exportés ; variable lue par sa clé ; liste vide sans enfants ; `operator []` des structures (`1672add`, `840ae9b`, `a71ae5d`, `47d758c`) |
| Menus, radios, cases, puces d'un projet traduit | Montraient la clé `txt_…` ou rien ; un menu montrait sa valeur au lieu de son libellé. | Texte dans la langue affichée, libellé du choix (`840ae9b`, `47d758c`) |

Résultat : 1249 tests, T6 1018/1018 boîtes, banc des pages 100 % des boîtes sur les 11 projets (VocoStar 540/540).
Ce qui reste de l'import est dans RESTE_A_FAIRE.md §2.
