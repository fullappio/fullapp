# Plan : un code exporté propre et standard · 19 novembre 2026

Suite de `PLAN_MIGRATION.md`. La parité avec FlutterFlow est atteinte ; ce plan améliore le code que le logiciel
exporte, sans changer ce que l'utilisateur voit dans l'éditeur.

## Le but premier

**Quand l'IA crée une application dans FullApp, elle doit comprendre tout de suite quoi écrire.** Pour cela, tout ce
qu'elle lit et écrit est du Dart / Flutter standard, celui qu'elle connaît déjà, sans format maison à apprendre.

Ce but se joue à trois endroits, par ordre d'importance :

1. **Les pages que l'IA écrit** (`dsl/*.dart`) : c'est là qu'elle passe presque tout son temps (phase 0).
2. **Le code personnalisé qu'elle écrit** (custom actions, fonctions, widgets) : il appelle l'état et le thème, donc
   leurs noms doivent être standards (phases 3 à 5).
3. **Le code exporté**, repris ensuite par un développeur avec son assistant IA (phases 4 à 6).

Deux buts secondaires : une erreur est vue au moment où elle est faite, et le logiciel s'appelle **FullApp**
(fullapp.dev), sans aucun nom `FF…` ou `FlutterFlow…` dans une app exportée.

## Ce qui ne change pas

- L'éditeur : mêmes panneaux, mêmes widgets, mêmes réglages, même canevas.
- Les projets existants : ils s'ouvrent comme avant, y compris ceux importés de FlutterFlow.
- Le principe : l'IA écrit des pages, FullApp les relit dans le modèle, et l'aller-retour reste exact.
- La gestion d'état : **Provider**, comme aujourd'hui. Pas de BLoC ni de Riverpod.

## Décisions prises

| Sujet | Décision |
|---|---|
| Nom du produit | FullApp, hébergé sur fullapp.dev |
| Gestion d'état | Provider, un seul style |
| Noms dans le code exporté | Le nom standard de Flutter quand il existe ; le préfixe `Full` seulement pour ce qui est propre à FullApp |
| Moment du renommage | En dernier (phase 6), quand tout le reste est prêt et vérifié |

## Décisions à prendre (avec ma recommandation)

| Question | Recommandation | Pourquoi |
|---|---|---|
| Garde-t-on l'ancienne sortie « identique à FlutterFlow » ? | Oui pendant les phases 3 à 5, supprimée en phase 6 | Elle sert de filet de test tant que la nouvelle sortie n'est pas complète |
| Comment une custom action lit-elle l'état sans `context` ? | `AppState.instance`, seul accès hors `context` | Les custom actions existantes (VocoStar) lisent l'état depuis des minuteurs et des tâches de fond |
| Le code personnalisé importé de FlutterFlow est-il réécrit ? | Oui, automatiquement, à l'import et à l'ouverture d'un ancien projet | Sinon les noms `FF…` restent dans l'app exportée |
| Un seul `AppState` ou un état par sujet ? | Un seul | L'éditeur a un seul panneau App State ; découper changerait l'expérience |

## Règles pour tout le plan

1. **Une phase = un logiciel utilisable.** On peut s'arrêter après n'importe laquelle.
2. **Chaque changement du code exporté est écrit ici**, avec sa raison, avant de refaire les références T5.
3. **Les portes restent vertes** à la fin de chaque lot : `cargo test`, T4, T5, T6, banc des pages.
4. **Le canevas reste exact.** Si un widget exporté change (par exemple `FFButtonWidget` → `FilledButton`), le banc des
   pages doit rester à 100 % : l'app exportée et le canevas montrent toujours la même chose.
5. **Compilations et agents sur mabzawork** ; le Mac sert à voir le résultat.

---

## Phase 0 · L'IA écrit du Flutter standard (priorité)

**But :** l'IA écrit une page comme elle écrirait du Flutter ordinaire, et FullApp l'accepte.

**Pour l'utilisateur :** l'IA crée les pages plus vite, avec moins d'essais ratés et moins de tokens.

Aujourd'hui le format des pages ressemble à Flutter mais refuse la plupart de ses formes habituelles. L'IA doit lire
`src/dsl/README.md` (139 lignes) et `FORMATS.md` avant d'écrire, puis corriger ce qui est refusé.

| Ce que l'IA écrit naturellement | Aujourd'hui | Après |
|---|---|---|
| `MainAxisAlignment.spaceBetween` | Refusé : il faut `'spaceBetween'` | Accepté |
| `Colors.red`, `Color(0xFFFF5722)`, `Theme.of(context).colorScheme.primary` | Refusé : il faut `'#FF5722'` ou `'Primary'` | Accepté |
| `EdgeInsets.all(8)`, `EdgeInsets.symmetric(horizontal: 16)` | Refusé | Accepté |
| `Padding(…)`, `Center(…)`, `Expanded(…)`, `SizedBox(…)` autour d'un widget | Refusé : ce sont des réglages du widget | Accepté, et rangé dans les réglages du widget enfant |
| `Text('Bonjour')` (argument sans nom) | Refusé : il faut `text: 'Bonjour'` | Accepté |
| `TextStyle(fontSize: 24, fontWeight: FontWeight.bold)` | Refusé : props à plat | Accepté |
| `FilledButton(onPressed: …, child: Text('OK'))` | N'existe pas : il faut `Button(text: 'OK')` | Accepté, lu comme un Button |
| Une action : `onPressed: () => context.pushNamed('Home')` | Une carte : `flows: [{'actions': [{'NavigateTo': {'page': 5}}], 'trigger': 'OnTap'}]` | Forme d'appel standard pour les actions courantes (navigation, message, état, appel d'API) |

- ☐ Mesure de départ : le banc IA (T7, `golden/agent_bench/`) sur l'état actuel — réussite, essais, temps, tokens.
- ☐ Le lecteur (`src/dsl/parse.rs`) accepte les formes de la table et les range dans le modèle.
- ☐ L'écrivain (`dsl::page_to_dart`) montre les pages à l'IA dans ces mêmes formes : ce qu'elle lit est ce qu'elle
  peut écrire.
- ☐ L'aller-retour reste exact (`every_page_and_component_reads_back_the_same`).
- ☐ Ce que le modèle ne peut pas représenter (boucle, calcul, logique libre dans une page) est refusé avec un message
  qui dit où le mettre : une custom action, une fonction ou un widget personnalisé.
- ☐ Les instructions données à l'IA sont raccourcies : seules les différences avec Flutter y restent.
- ☐ Les ids des widgets restent, mais l'IA n'a plus à les écrire pour un widget nouveau (déjà le cas).

Cette phase ne touche pas au code exporté : elle peut commencer tout de suite, en parallèle de la phase 1.

**Terminé quand :** le banc T7 est meilleur qu'au départ sur la réussite, le nombre d'essais, le temps et les tokens,
et l'IA écrit une page correcte sans avoir lu `FORMATS.md`.

## Phase 1 · Filet de sécurité

**But :** savoir à tout moment si le code exporté compile, avant de le modifier.

**Pour l'utilisateur :** rien de visible. Moins d'exports cassés.

- ☑ `golden/export.sh` lance `flutter analyze` sur le code exporté des 11 projets de référence
  (`golden/analyze.sh`, environ 1 min).
- ☑ Le nombre d'erreurs et d'avertissements de départ est noté ici, projet par projet (plus bas).
- ☑ Une erreur d'analyse fait échouer la porte T5 ; les avertissements sont comptés et ne doivent pas augmenter
  (`golden/analyze/<projet>.txt`, par gravité et par règle).
- ☑ Le code exporté reçoit les règles officielles `flutter_lints` (dans `pubspec.yaml` et `analysis_options.yaml`), et
  la ligne `unused_import: ignore` est retirée. Les avertissements obtenus sont la liste de ce qu'il reste à nettoyer
  en phase 4 (tableau plus bas).
- ☑ Zéro erreur du générateur sur les 11 projets (déjà le cas au départ : les seules erreurs sont celles du code de
  l'utilisateur de `tasks`).
- ☑ Compilation réelle une fois (`golden/build_web.sh`, `flutter build web`) : une erreur qu'analyze ne voyait pas,
  corrigée (VocoStar, icônes non constantes ; voir plus bas). Les 11 projets compilent, sauf `tasks` à cause de la
  ligne fautive de son code personnalisé ; sans elle, il compile aussi.

**Terminé quand :** les 11 projets passent `flutter analyze` sans erreur sur mabzawork.

### Comment la porte analyse (décisions)

- `golden/analyze.sh <dossier>` est appelé par `golden/export.sh` après la comparaison du texte (sauf
  `--no-analyze`) ; `--update` refait aussi les comptes. Il analyse le code de `--generate` (celui de la référence
  T5), copié à part : `flutter pub get --offline` (pub.dev seulement s'il manque un paquet dans le cache partagé), puis
  `flutter analyze`. Durée : environ 1 min pour les 11 projets sur mabzawork.
- Les comptes sont rangés par gravité et par règle dans `golden/analyze/<projet>.txt`, avec la version de Flutter.
  Un compte qui augmente fait échouer la porte ; un compte qui baisse est signalé (refaire la référence). Avec une
  autre version de Flutter que celle de la référence, les hausses sont seulement affichées : une nouvelle version
  ajoute des dépréciations sans que le générateur ait changé.
- Une erreur hors de `lib/custom_code/` fait toujours échouer la porte. **Décision :** les erreurs du code écrit par
  l'utilisateur sont comptées comme le reste (elles ne doivent pas augmenter) mais n'arrêtent pas la porte. Le seul
  cas est `tasks`, dont une custom action contient `è¨olpèok` tapé par erreur : l'export le refuse déjà
  (`EXPORT_RESULT.txt`), et le générateur ne peut pas réparer le code de l'utilisateur.
- Le code de `--generate` n'a pas les médias du projet : `asset_does_not_exist` (ai_small, medica, online_actions,
  vocostar) vient de là, pas d'un défaut de l'export.

### Changement du code exporté : les règles officielles (`flutter_lints`)

**Décision :** `pubspec.yaml` exporté reçoit toujours `dev_dependencies: flutter_lints: ^6.0.0` (la ligne que
`flutter create` de Flutter 3.38.9 écrit ; une version donnée dans Settings › dev dependencies passe avant) et
`analysis_options.yaml` devient `include: package:flutter_lints/flutter.yaml`, sans `unused_import: ignore`.
**Raison :** le code exporté est repris par un développeur et son assistant IA ; les règles officielles sont celles
qu'ils attendent, et ce qu'elles relèvent est la liste de travail de la phase 4. L'ancien fichier imitait l'original,
qui cachait les imports inutiles (chaque page importe toutes les autres). Ce ne sont que des avertissements et des
infos : aucune erreur nouvelle, l'app compile comme avant. Références T5 refaites (`golden/export.sh --update`) et
celles des paquets des widgets (`golden/widgets/*_pubspec.yaml`) ; vérifié avec Local Run
(`local_run_exports_and_builds_the_app` : export, `pub get`, `build web` et `build apk --debug`, 79 s) et l'aperçu Dart
compilé (`--build-dart-preview` sur custom_sample, 36 s).

### État de départ (avant toute correction, `analysis_options.yaml` d'origine, Flutter 3.38.9)

| Projet | Erreurs | Avertissements | Infos |
|---|---|---|---|
| ai_small | 0 | 1 | 8 |
| custom_sample | 0 | 0 | 7 |
| kitchen_sink | 0 | 0 | 12 |
| medica | 0 | 5 | 20 |
| online_actions | 0 | 1 | 8 |
| rendez_vous | 0 | 0 | 13 |
| sample | 0 | 0 | 10 |
| tasks | 5 (code de l'utilisateur) | 1 | 8 |
| tiny | 0 | 0 | 8 |
| travel_app | 0 | 0 | 10 |
| vocostar | 0 | 62 | 71 |
| **Total** | **5** | **70** | **175** |

Règles : infos `deprecated_member_use` et `unnecessary_import` partout ; avertissements `asset_does_not_exist`
(médias absents, voir plus haut), `dead_code` (tasks) et, dans vocostar seulement, `undefined_hidden_name` (33),
`dead_null_aware_expression` (6), `duplicate_import` (5), `unnecessary_cast` (3),
`invalid_use_of_protected_member` (2), `invalid_use_of_visible_for_testing_member` (2), `invalid_null_aware_operator`,
`null_argument_to_non_null_type`, `unused_local_variable`.

### Avec `flutter_lints` : la liste de travail de la phase 4

Comptes de `golden/analyze/` après l'ajout des règles officielles (Flutter 3.38.9). Les erreurs de `tasks` sont
celles du code de l'utilisateur (voir plus haut) ; le générateur n'en produit aucune. `asset_does_not_exist` vient
des médias absents de `--generate`, pas de l'export. Le reste est à nettoyer en phase 4 : `unused_import` (lot 4a),
`overridden_fields` / `annotate_overrides` (les 32 de `flutter_flow_theme.dart`, lot 4c), `deprecated_member_use`
(`withOpacity`, `Radio.groupValue`…), `use_build_context_synchronously` (actions après un `await`), etc.

| Règle | Gravité | ai_small | custom_sample | kitchen_sink | medica | online_actions | rendez_vous | sample | tasks | tiny | travel_app | vocostar | Total |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `illegal_character` | erreur | · | · | · | · | · | · | · | 3 | · | · | · | 3 |
| `expected_token` | erreur | · | · | · | · | · | · | · | 1 | · | · | · | 1 |
| `undefined_identifier` | erreur | · | · | · | · | · | · | · | 1 | · | · | · | 1 |
| `unused_import` | avert. | 18 | 9 | 13 | 106 | 39 | 31 | 51 | 32 | 20 | 51 | 1168 | 1538 |
| `undefined_hidden_name` | avert. | · | · | · | · | · | · | · | · | · | · | 33 | 33 |
| `asset_does_not_exist` | avert. | 1 | · | · | 5 | 1 | · | · | · | · | · | 8 | 15 |
| `dead_null_aware_expression` | avert. | · | · | · | · | · | · | · | · | · | · | 6 | 6 |
| `duplicate_import` | avert. | · | · | · | · | · | · | · | · | · | · | 5 | 5 |
| `unnecessary_cast` | avert. | · | · | · | · | · | · | · | · | · | · | 3 | 3 |
| `invalid_use_of_protected_member` | avert. | · | · | · | · | · | · | · | · | · | · | 2 | 2 |
| `invalid_use_of_visible_for_testing_member` | avert. | · | · | · | · | · | · | · | · | · | · | 2 | 2 |
| `dead_code` | avert. | · | · | · | · | · | · | · | 1 | · | · | · | 1 |
| `invalid_null_aware_operator` | avert. | · | · | · | · | · | · | · | · | · | · | 1 | 1 |
| `null_argument_to_non_null_type` | avert. | · | · | · | · | · | · | · | · | · | · | 1 | 1 |
| `unused_local_variable` | avert. | · | · | · | · | · | · | · | · | · | · | 1 | 1 |
| `annotate_overrides` | info | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 352 |
| `overridden_fields` | info | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 32 | 352 |
| `unnecessary_import` | info | 4 | 3 | 4 | 16 | 3 | 6 | 6 | 4 | 4 | 6 | 51 | 107 |
| `use_build_context_synchronously` | info | · | 2 | 27 | · | 58 | · | · | 1 | · | · | · | 88 |
| `deprecated_member_use` | info | 4 | 4 | 8 | 4 | 5 | 7 | 4 | 4 | 4 | 4 | 20 | 68 |
| `sized_box_for_whitespace` | info | · | 1 | 3 | 6 | · | 4 | 1 | · | · | 1 | 20 | 36 |
| `unnecessary_getters_setters` | info | · | · | 2 | 14 | 1 | 1 | 2 | 1 | 2 | 2 | 8 | 33 |
| `unnecessary_brace_in_string_interps` | info | · | 1 | 2 | · | 3 | · | · | · | · | · | 24 | 30 |
| `curly_braces_in_flow_control_structures` | info | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 11 | 21 |
| `unnecessary_string_interpolations` | info | · | 2 | · | 13 | 1 | · | · | · | · | · | · | 16 |
| `non_constant_identifier_names` | info | · | · | · | · | · | · | · | · | · | · | 13 | 13 |
| `prefer_final_fields` | info | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 11 |
| `use_key_in_widget_constructors` | info | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 11 |
| `avoid_print` | info | · | · | 1 | · | · | · | · | · | · | · | 6 | 7 |
| `no_leading_underscores_for_local_identifiers` | info | · | · | 2 | · | 1 | · | · | · | · | · | 4 | 7 |
| `avoid_init_to_null` | info | · | · | · | · | 2 | · | · | · | · | · | 3 | 5 |
| `prefer_interpolation_to_compose_strings` | info | · | · | 1 | · | 2 | · | · | · | · | · | 1 | 4 |
| `use_super_parameters` | info | · | · | · | · | · | · | 1 | · | · | · | 3 | 4 |
| `avoid_unnecessary_containers` | info | · | · | 1 | · | · | 1 | · | · | · | · | · | 2 |
| `library_private_types_in_public_api` | info | · | · | · | · | · | · | 1 | · | · | · | 1 | 2 |
| `prefer_const_constructors_in_immutables` | info | · | · | · | · | · | · | 1 | · | · | · | 1 | 2 |
| `type_literal_in_constant_pattern` | info | · | · | 1 | · | · | · | · | 1 | · | · | · | 2 |
| `empty_catches` | info | · | · | 1 | · | · | · | · | · | · | · | · | 1 |
| `unrelated_type_equality_checks` | info | · | · | · | · | · | · | · | · | · | · | 1 | 1 |
| **Erreurs** | | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | **5** |
| **Avertissements** | | 19 | 9 | 13 | 111 | 40 | 31 | 51 | 33 | 20 | 51 | 1230 | **1608** |
| **Infos** | | 75 | 80 | 120 | 120 | 143 | 86 | 83 | 78 | 77 | 80 | 233 | **1175** |

### Compilation réelle (`golden/build_web.sh`, `flutter build web` en release, Flutter 3.38.9)

Mesuré sur mabzawork le 19/11, avec deux autres agents qui compilaient en même temps (les durées varient donc d'une
fois à l'autre). « export » : l'app de `--export` (avec ses médias) ; « generate » : export refusé, code de
`--generate`, médias absents remplacés par des fichiers vides.

| Projet | Avant la correction | Après | Durée | App |
|---|---|---|---|---|
| ai_small | OK | OK | 61 s | generate |
| custom_sample | OK | OK | 42 s | export |
| kitchen_sink | OK | OK | 81 s | export |
| medica | OK | OK | 58 s | export |
| online_actions | OK | OK | 151 s | export |
| rendez_vous | OK | OK | 72 s | generate |
| sample | OK | OK | 54 s | export |
| tasks | échec : code de l'utilisateur (`è¨olpèok`) | idem ; OK sans cette ligne (82 s) | 37 s | generate |
| tiny | OK | OK | 48 s | generate |
| travel_app | OK | OK | 46 s | generate |
| vocostar | **échec** : `IconData` non constant | OK | 82 s | export |

Total : environ 10 min pour les 11 projets.

**Changement du code exporté (2ᵉ) :** une icône d'une police du projet s'écrit `const IconData(0xe801, fontFamily:
'MyFlutterApp')` au lieu de `IconData(…)`. **Raison :** une compilation en release (`flutter build web`, `apk`)
réduit les polices d'icônes et s'arrête sur tout `IconData` non constant ; `flutter analyze` ne le voit pas, Local
Run (debug) et l'aperçu Dart (`--no-tree-shake-icons`) non plus. Référence T5 de vocostar refaite (2 lignes).

## Phase 2 · Regrouper les noms (sans rien changer au code exporté)

**But :** chaque nom du code exporté est écrit à un seul endroit du générateur, pour pouvoir le changer d'un coup.

**Pour l'utilisateur :** rien de visible.

Aujourd'hui `FFAppState` est écrit en dur environ 380 fois dans 74 fichiers, `FlutterFlowTheme` autant, et une
centaine d'autres noms (`FFButtonWidget`, `ffLatLngOf`, `flutter_flow_util`…) sont dispersés de la même façon.

- ☑ Une table unique dans `src/codegen/names.rs` : `struct Names`, un jeu de noms par style d'export ;
  `Names::FLUTTERFLOW` porte les noms actuels (133 champs : classes de l'app, widgets de `lib/flutter_flow/`, fonctions
  et variables d'aide, fichiers et dossier de support, suffixes des classes et fichiers de pages et composants).
- ☑ Le générateur, les widgets et les actions lisent cette table au lieu d'écrire le nom (`src/codegen/`,
  `src/widgets/`, `actions.rs`, `action_exports*.rs`, `online_actions.rs`, `localization.rs`, `inspector_export.rs`,
  `variable_sources.rs`, `schema.rs`, `custom.rs`, `sources.rs`…). `color`, `style`, `dart_str` et
  `focus_border_props` reçoivent les noms.
- ☑ Les fichiers Dart embarqués (`src/*.dart`) et les aides Dart tenues en texte (`widgets::dart_helpers`, corps de
  `flutter_flow_widgets.dart`, `LOCALIZATION`, requêtes…) disent leurs noms par des jetons `«champ»`, remplacés par
  `Names::apply` à l'écriture du fichier (530 jetons dans 54 fichiers).
- ☑ Les deux `thread_local` de `src/codegen/page.rs` (page et composant en cours) passent dans `Gen` (`Gen::page`,
  `Gen::component`, `Gen::root()`), avec les deux autres qui portaient un contexte de génération
  (`actions::IN_ACTION_BLOCK` → `Gen::in_action_block`, `actions::OUTPUT_NAMES` → `Gen::output_names`) ;
  `actions::dart_lines` reçoit le `Gen`. Un générateur fils (`Gen::child`, corps des callbacks) garde ce contexte.
- ☑ Les textes qui décrivent le code exporté lisent la même table : descriptions et aides des widgets données à l'IA
  (`widgets::schema`, outil MCP `get_schema`), instructions `AGENTS.md` de l'agent, modèles de custom code
  (`custom::original_template`, `FUNCTION_IMPORTS`), import montré dans le panneau de droite.
- ☑ Test `codegen::names::tests::no_exported_name_is_written_outside_the_table` : aucun nom de la table n'est écrit
  dans une chaîne de `src/` (hors tests et commentaires) ni dans `src/*.dart` hors de la table, sauf les exceptions
  justifiées de sa liste ; `every_token_names_a_field` : chaque jeton nomme un champ.

Décisions prises en chemin (les plus simples) :

- **Le style se lit dans le projet** : `Names::of(projet)` (toujours `FLUTTERFLOW` aujourd'hui) ; `Gen::names` le
  porte pour l'arbre des widgets. Le réglage « Style du code » de la phase 4 n'aura qu'à changer `Names::of`.
- **Deux façons de dire un nom** : dans un `format!`, un argument nommé (`{app_state}`, `app_state = n.app_state`) ;
  dans un texte Dart fixe, un jeton `«app_state»` passé par `Names::apply` *avant* d'y mettre des données de
  l'utilisateur (jamais après, pour ne rien remplacer dans ses textes).
- **Hors de la table, volontairement** (test et exceptions) :
  - l'import FlutterFlow (`ff_import.rs`) et l'archive « Download Project YAMLs » (`project_yaml.rs`), qui suivent le
    format de FlutterFlow ; les modèles de custom code d'un projet importé gardent les noms de FlutterFlow ;
  - l'ancien texte d'`AGENTS.md` (`ai_builder::agents_before_dart`), reconnu à son texte exact ;
  - les paquets et services extérieurs : `flutterflow_colorpicker` et sa fonction `showFFColorPicker`, les dépôts
    `github.com/FlutterFlow/…` du pubspec, l'en-tête OneSignal `FlutterFlow | Partner Integration` ;
  - le nom du produit « FlutterFlow » dans des commentaires exportés (`// Automatic FlutterFlow imports` des custom
    actions, « FlutterFlow's proxy »…) : avec le renommage du produit (phase 6) ;
  - les champs privés `_ff…` des classes State (30 noms : `_ffValues`, `_ffFocus`…), les clés `'ff_<nom>'` des
    valeurs persistées (les renommer perdrait l'état enregistré des apps) et `FF_BRIGHTNESS` (contrat avec Local
    Run) : hors du relevé `FF[A-Z]… / ff[A-Z]…`, à décider en phase 4 ;
  - les noms des fichiers sources `src/flutter_flow_*.dart` du dépôt (leur nom exporté vient de la table), les
    uniformes GLSL `ffViewport`… du canevas (jamais exportés), la police `FFIcons` de l'éditeur.

Mesures : avant, 765 chaînes hors tests citaient un nom `FF…`/`ff…`/`FlutterFlow…`/`flutter_flow…` (dont 125 le nom
du produit) ; après, les seules sont la table, les exceptions ci-dessus et le nom du produit. T5 identique à l'octet ;
`cargo test` : voir « Avancement ».

**Terminé quand :** T5 est identique à l'octet près et plus aucun nom exporté n'est écrit en dur hors de la table.

## Phase 3 · Vérifier le code écrit à la main

**But :** une faute dans une custom action, une fonction ou un widget personnalisé est signalée à l'enregistrement.

**Pour l'utilisateur :** la faute s'affiche avec sa ligne, en quelques secondes, au lieu d'un échec après la
compilation. L'IA la voit aussi et la corrige avant de rendre la main.

- ☑ À l'enregistrement d'un code personnalisé : `dart analyze` est lancé sur ce code, puis se ferme (aucune mémoire
  occupée en permanence). `src/code_check.rs` : le Dart du projet (`codegen::all_files` : `lib/`, `pubspec.yaml`,
  `analysis_options.yaml`) est écrit dans un dossier de travail du projet, gardé d'une fois à l'autre (seuls les
  fichiers changés sont réécrits, ceux que le générateur n'écrit plus sont retirés) ; `flutter pub get --offline`
  seulement si `pubspec.yaml` a changé (pub.dev si un paquet manque au cache), puis `dart analyze --format=machine`.
  Hors du fil de l'interface (`Checker`, un fil par vérification) ; une nouvelle sauvegarde annule la vérification en
  cours (tout le groupe de processus est arrêté : l'analyseur lance son propre serveur). Rien n'est relancé si
  l'empreinte n'a pas changé (voir plus bas).
- ☑ Les erreurs rejoignent la liste commune (`diagnostics.rs`), avec le fichier et la ligne : nouveau champ
  `Diagnostic::file` (chemin dans l'app, ligne du code dans l'éditeur), message
  « lib/custom_code/actions/x.dart:12:5: Undefined name 'y'. (undefined_identifier) ». L'éditeur de code personnalisé
  les montre à leur ligne : numéro en rouge (infobulle), code souligné, liste « Line 12: … » au-dessus du code ; l'erreur
  de `syntax_error` du texte tapé s'y affiche de la même façon. L'indicateur d'analyseur de la barre du bas (états de
  l'original, qui disait toujours « Analyzer ready ») suit la vérification, et son bouton la relance ; de même le
  bouton « Restart Dart Code Analyzer » de l'éditeur.
- ☑ Local Run s'arrête tout de suite s'il reste une erreur connue (avant toute commande Flutter, avec les erreurs et
  « The custom code doesn't compile: fix it first… ») ; sinon il lance la vérification avant l'export, sautée si le
  code n'a pas changé depuis la dernière (« Custom code unchanged since its last check »).
- ☑ L'outil MCP `get_diagnostics` renvoie ces erreurs à l'IA : `ai_builder::check_report` (aussi `--check-project`, la
  vérification de fin de tour) lance la vérification, bloquante (l'agent attend quelques secondes ; sautée si rien n'a
  changé). Au début d'un tour, la vérification tourne dans le fil de l'agent avant qu'il démarre : les erreurs déjà là
  vont dans `known-issues.txt` et ne comptent pas comme les siennes. Le code personnalisé que l'agent a écrit, une fois
  appliqué dans l'éditeur, est vérifié comme s'il avait été enregistré.
- ☑ Cliquer une erreur d'analyse du code personnalisé (liste des erreurs de la barre du bas, la seule liste cliquable
  des diagnostics) ouvre l'éditeur de ce code, curseur au début de la ligne et ligne affichée, comme les autres
  diagnostics ouvrent leur widget (`file_editor::open_at`, `EditorState::goto_line`, appliqué par
  `custom_editor::code` à sa prochaine image, onglet du code). Une erreur que le code personnalisé provoque dans un
  autre fichier (une page) n'ouvre rien. Test : `clicking_an_analyzer_error_opens_the_custom_code_at_its_line`.
- ☑ La vérification prend le SDK de Local Run quand l'utilisateur en a choisi un, et seulement sinon celui trouvé sur
  la machine : `LocalRun::chosen_sdk` (le dossier personnalisé de Setup tant que les SDK ne sont pas redétectés, sinon
  celui de la liste, où le dossier personnalisé passe désormais en premier, avant la version attendue) sert à
  l'éditeur, à Local Run et à l'agent (`ai_builder::agent_flutter`). L'agent vérifie dans d'autres processus
  (`--check-project`, `get_diagnostics`) : au début de chaque tour, le choix est noté dans son dossier
  (`.flowcraft/flutter-sdk`, retiré quand rien n'est choisi) et `check_for_agent` le relit. Test sans SDK réel :
  `the_check_uses_the_sdk_chosen_for_local_run` (un faux SDK 3.0.0 dont `dart analyze` donne une erreur à lui).
- ☑ Sans SDK Flutter installé : le contrôle actuel (`custom::syntax_error`) reste, avec un message qui le dit
  (`code_check::NO_SDK_NOTE`, dans l'éditeur, l'infobulle de la barre du bas, et en note du rapport de l'agent).
- ☑ Mesures (plus bas). Outil de mesure : `flowcraft-studio --check-custom-code <projet.json|--custom-sample> <dossier>
  [--force]`.

**Terminé quand :** une faute de type dans une custom action de `custom_sample` est affichée sans lancer Run.
Fait : `code_check::tests::a_type_error_in_a_custom_action_is_found_without_run` (ignoré par défaut : il lance Flutter)
met `int count = message;` et `mesage` dans `uppercaseMessage`, trouve `invalid_assignment` et `undefined_identifier` à
leur ligne, dans les diagnostics, dans l'éditeur ouvert (« Line <n>: Undefined name 'mesage'. … ») et dans Local Run, qui
s'arrête aussitôt sur une erreur connue, et sinon vérifie d'abord et s'arrête avant toute commande Flutter. Sans SDK : `without_flutter_only_the_syntax_is_checked_and_it_says_so` et
`without_flutter_the_editor_says_so_and_shows_the_syntax_error`.

### Comment la vérification décide (décisions)

- **Dossier de travail** : hors du dossier de l'utilisateur, à côté des projets de l'éditeur
  (`~/Library/Application Support/FlowCraft Studio/analysis/<paquet>-<empreinte du projet>` sur macOS,
  `~/.flowcraft-studio/analysis/…` ailleurs), un par projet (le fichier du projet le désigne, comme le dossier de
  Local Run), partagé par l'éditeur, Local Run et l'agent. Un dossier inutilisé depuis 30 jours est supprimé. Taille :
  0,3 Mo (custom_sample) à 1,4 Mo (vocostar) ; les paquets restent dans le cache pub partagé. **Raison :** dans le
  dossier de Local Run, une copie de `lib/` gênerait l'agent et l'IDE (recherches en double).
- **`dart analyze` plutôt que `flutter analyze`** : même analyseur, sans démarrer l'outil Flutter.
- **Seules les erreurs** sont gardées (pas les avertissements ni les infos) : celles de `lib/custom_code/`, et celles
  d'un autre fichier sur une ligne qui nomme une action, une fonction ou un widget personnalisé (le code personnalisé
  les provoque). Les autres erreurs du code généré sont celles du générateur, que T5 surveille.
- **Empreinte** : le code généré sauf `lib/pages/` et `lib/components/` (ils utilisent le code personnalisé, pas
  l'inverse), plus le SDK. Rien n'est relancé tant qu'elle ne change pas ; les erreurs de la dernière vérification
  sont relues dans le dossier (`.flowcraft/check.json`). Conséquence voulue : changer une page ne relance pas la
  vérification.
- **Les erreurs suivent le code** : elles sont rangées par code personnalisé (son texte) ; un code modifié n'a plus
  d'erreur connue jusqu'à sa prochaine vérification (quelques secondes après l'enregistrement).
- **L'export n'est pas refusé** pour ces erreurs (`blocks_export: false`), comme décidé en phase 1 pour le code de
  l'utilisateur : c'est Local Run qui s'arrête. `syntax_error` continue de bloquer l'export, comme avant.
- **Tests** : `cargo test` ne lance jamais Flutter (`code_check::sdk` ne cherche pas de SDK sous `cfg(test)`) ; seul le
  test ignoré le fait.

### Mesures (mabzawork, Flutter 3.38.9, deux autres agents compilaient en même temps)

`--check-custom-code`, mesuré avec `/usr/bin/time -v` (mémoire : le plus gros processus, l'analyseur).

| Vérification | custom_sample | vocostar |
|---|---|---|
| À froid : aucun cache de l'analyseur (`~/.dartServer` vide), dossier neuf | 8,4 s, 613 Mo | 13,6 s, 733 Mo |
| Dossier neuf (avec `pub get`), cache de l'analyseur présent | 1,9 s, 190 Mo | 4,3 s, 222 Mo |
| À chaud : dossier gardé, code changé (`--force`) | 0,8 s, 194 Mo | 1,4 s, 222 Mo |
| Rien n'a changé (empreinte) : pas relancée | 0,01 s | 0,3 s (le code est généré pour l'empreinte) |

Le cache de l'analyseur (`~/.dartServer`, 62 Mo, partagé avec les IDE) n'est rempli qu'une fois ; ensuite une
vérification prend une à quelques secondes. La mémoire est rendue à la fin de chaque vérification. `tasks` : les 5
erreurs de sa ligne fautive (`è¨olpèok`), en 1,8 s, comme la porte T5 les compte.

## Phase 4 · La sortie propre, lot par lot

**But :** un code court, rangé et standard, d'abord derrière un réglage d'export (« Style du code : standard »).

**Pour l'utilisateur :** un nouveau choix à l'export. L'ancienne sortie reste disponible jusqu'à la phase 6.

| Lot | Aujourd'hui | Après |
|---|---|---|
| 4a · Imports | Chaque page importe toutes les pages et tous les composants | Seulement ce qu'elle utilise |
| 4b · État | `FFAppState`, objet global, `context.watch` qui redessine toute la page | `AppState` fourni par `MultiProvider` ; `context.select` par variable ; `AppState.instance` pour le code sans `context` |
| 4c · Thème | `FlutterFlowTheme.of(context).primary` | `Theme.of(context).colorScheme.primary` et `textTheme` ; les couleurs en plus dans une `ThemeExtension` nommée `AppColors` |
| 4d · Traductions | `FFLocalizations`, table dans un fichier de 51 Ko | `AppLocalizations`, lu depuis les `.arb` déjà exportés |
| 4e · Widgets qui ont un équivalent Flutter | `FFButtonWidget` + `FFButtonOptions`, `FlutterFlowIconButton`… | `FilledButton`, `IconButton`… avec leur style |
| 4f · Widgets propres à FullApp | `FlutterFlowTimer`, `FFSwipeableStack`, `FlutterFlowDataTable`… | `FullTimer`, `FullSwipeableStack`, `FullDataTable`… dans `lib/core/widgets/`, un fichier par widget |
| 4g · Fonctions d'aide | `ffLatLngOf`, `ffFormatDate`, `ffRandomInt`… dans un seul gros fichier | `latLngOf`, `formatDate`, `randomInt`… rangées par sujet dans `lib/core/` |
| 4h · Fichiers et classes | `home_page_widget.dart`, `HomePageWidget`, dossier `lib/flutter_flow/` | `home_page.dart`, `HomePage`, dossier `lib/core/` |
| 4i · Règles de code des widgets | Chaque page est un `StatefulWidget` en un seul bloc, presque sans `const` | `const` partout où c'est possible, `StatelessWidget` quand la page n'a pas d'état local, grosses pages découpées en petits widgets, contrôleurs libérés dans `dispose` |

Les 91 widgets de l'éditeur sont tous conservés, avec leurs réglages et leur rendu : seul le Dart écrit pour eux à
l'export change. Les widgets personnalisés de l'utilisateur sont gardés tels quels (phase 5 pour leurs noms).

Pour chaque lot : la décision est écrite ici, la référence de la sortie propre est enregistrée à côté de l'ancienne
(`golden/code_propre/`), `flutter analyze` passe et le banc des pages reste à 100 %.

Précautions :

- **4e** est le lot le plus délicat : un bouton standard doit donner exactement le même rendu que l'ancien. Un widget
  dont le rendu ne peut pas être reproduit garde un widget `Full…`.
- **4h** : un composant nommé comme un widget Flutter (`Card`, `Header`…) garde le suffixe `Widget` pour éviter la
  collision.
- La navigation n'utilise pas `go_router` aujourd'hui ; elle est relevée au début de la phase et traitée comme un lot
  de plus si elle contient des noms maison.

**Terminé quand :** les 11 projets exportés en style standard compilent (`flutter build web` et `apk`),
s'affichent comme avant et passent `flutter analyze` avec `flutter_lints` sans aucun avertissement.

## Phase 5 · Le code personnalisé suit

**But :** les custom actions, fonctions et widgets existants fonctionnent avec la sortie propre, sans retouche à la
main.

**Pour l'utilisateur :** rien à faire. Ses anciens projets s'exportent en style standard.

- ☐ Réécriture automatique des anciens noms dans le code personnalisé, d'après la table de la phase 2
  (`FFAppState()` → `AppState.instance`, `FlutterFlowTheme.of(context)` → son équivalent, chemins d'import).
- ☐ Elle lit le Dart mot par mot : rien n'est changé dans une chaîne de texte ou un commentaire.
- ☐ Elle s'applique à l'import d'un projet FlutterFlow et à l'ouverture d'un ancien projet (étape de format, comme
  les autres conversions de `model::upgrade`).
- ☐ Un nom que la table ne connaît pas est signalé par un diagnostic, pas modifié.
- ☐ Les modèles de code proposés à la création d'une custom action utilisent les nouveaux noms.

**Terminé quand :** VocoStar, avec ses custom actions, est exporté en style standard, compile et tourne.

## Phase 6 · La bascule et le renommage

**But :** la sortie propre devient la seule, et le produit prend son nom.

**Pour l'utilisateur :** le logiciel s'appelle FullApp ; l'export n'a plus de choix de style.

- ☐ La sortie propre est celle par défaut ; les références T5 sont refaites une fois, avec la décision écrite.
- ☐ L'ancienne sortie et les fichiers `flutter_flow_*.dart` embarqués sont supprimés.
- ☐ Recherche finale : aucun `FF…`, `ff…`, `FlutterFlow…` ni `flutter_flow…` dans le code exporté des 11 projets.
- ☐ Le produit : nom du programme, titres de fenêtres, icône, dossier de réglages (avec reprise des réglages
  existants), noms des outils MCP, textes d'aide, `AGENTS.md`.
- ☐ Les instructions données à l'IA (`src/dsl/README.md`, modèles de custom code) citent les nouveaux noms.
- ☐ Le banc IA (T7) est repassé pour comparer avant et après : réussite, essais, temps, tokens.

**Terminé quand :** la recherche finale ne trouve rien et toutes les portes sont vertes.

---

## Ce qui garde le nom FlutterFlow, volontairement

| Quoi | Pourquoi |
|---|---|
| L'import des projets FlutterFlow (`ff_import.rs`, noms de leur format) | Il lit leurs fichiers ; ces noms sont les leurs |
| Le paquet `flutterflow_colorpicker` et les adresses `flutterflowcors` | Services et paquets extérieurs ; à remplacer séparément, pas à renommer |
| `FFFFFF` | C'est une couleur |
| Les commentaires qui citent l'original comme source d'une mesure | Ils documentent d'où vient une valeur |

## Ordre et risques

Ordre : 0 d'abord (elle sert le but premier), puis 1 → 2 → 3 → 4 → 5 → 6. Les phases 0 à 3 sont utiles même si l'on
s'arrête là, et ne changent pas le code exporté. Les phases 4 à 6 le changent.

| Risque | Parade |
|---|---|
| Un widget standard ne donne pas le même rendu | Banc des pages à 100 % obligatoire ; sinon le widget garde un `Full…` |
| La réécriture abîme un code personnalisé | Lecture mot par mot, test sur VocoStar, diagnostic pour tout nom inconnu |
| Les références de test changent toutes en même temps | Une seule mise à jour, en phase 6 ; avant, les deux sorties ont chacune leur référence |
| Un ancien projet ne s'ouvre plus | Chaque conversion passe par `model::upgrade`, avec son test |

## Avancement

- **Phase 1 · Filet de sécurité : terminée** (branche `code-propre/phase-1-analyse`). `golden/export.sh` lance
  `flutter analyze` sur les 11 projets (`golden/analyze.sh`) ; le code exporté a les règles `flutter_lints`. Départ :
  5 erreurs (toutes dans le code de l'utilisateur de `tasks`), 70 avertissements, 175 infos. Avec `flutter_lints` :
  0 erreur du générateur, 1 608 avertissements (dont 1 538 `unused_import`) et 1 175 infos, la liste de la phase 4.
  `flutter build web` passe sur les 11 projets (sauf la ligne fautive de `tasks`) après une correction (`const
  IconData`).
- **Phase 2 · terminée** (19/11, branche `code-propre/phase-2-noms`, mabzawork) : table `codegen::Names`, branchée
  dans tout le générateur, le Dart embarqué et les textes pour l'IA ; contexte de génération dans `Gen`. Portes :
  T5 identique (11 projets + 3 intégrés), `cargo test` 1252 réussis / 0 échec / 24 ignorés (dont T4,
  `panel_fingerprint`, et les deux tests de la table). Reste pour la phase 4 : les champs privés `_ff…`, les clés
  `ff_…` persistées et le nom du produit dans les commentaires exportés (voir la phase 2).
- **Phase 3 · Vérifier le code écrit à la main : terminée** (branche `code-propre/phase-3-code-perso`). Le code
  personnalisé est vérifié par `dart analyze` à l'enregistrement, hors du fil de l'interface, dans un dossier gardé,
  avec une empreinte ; les erreurs vont dans les diagnostics, l'éditeur (à leur ligne), Local Run (qui s'arrête) et le
  rapport de l'agent (`get_diagnostics`, `--check-project`). Sans Flutter, `syntax_error` reste et le dit. À chaud :
  0,8 s (custom_sample) et 1,4 s (vocostar), environ 200 Mo pendant la vérification seulement.
  Finitions (19/11, branche `code-propre/phase-3-finitions`, mabzawork) : une erreur d'analyse cliquée dans la barre
  du bas ouvre l'éditeur du code personnalisé à sa ligne ; la vérification (éditeur, Local Run, agent) prend le SDK
  choisi pour Local Run, et seulement sinon celui de la machine. Portes : `cargo test` 1259 réussis / 0 échec /
  25 ignorés ; T5 identique, analyse sans erreur du générateur ni compte en hausse ;
  `a_type_error_in_a_custom_action_is_found_without_run` réussi (à froid 1,7 s, à chaud 0,7 s).
