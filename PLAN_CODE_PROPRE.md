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

- ☐ `golden/export.sh` lance `flutter analyze` sur le code exporté des 11 projets de référence.
- ☐ Le nombre d'erreurs et d'avertissements de départ est noté ici, projet par projet.
- ☐ Une erreur d'analyse fait échouer la porte T5 ; les avertissements sont comptés et ne doivent pas augmenter.
- ☐ Le code exporté reçoit les règles officielles `flutter_lints` (dans `pubspec.yaml` et `analysis_options.yaml`), et
  la ligne `unused_import: ignore` est retirée. Les avertissements obtenus sont la liste de ce qu'il reste à nettoyer
  en phase 4.

**Terminé quand :** les 11 projets passent `flutter analyze` sans erreur sur mabzawork.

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

- ☐ À l'enregistrement d'un code personnalisé : `dart analyze` est lancé sur ce code, puis se ferme (aucune mémoire
  occupée en permanence).
- ☐ Les erreurs rejoignent la liste commune (`diagnostics.rs`), avec le fichier et la ligne.
- ☐ Local Run s'arrête tout de suite s'il reste une erreur ; il saute la vérification si le code n'a pas changé.
- ☐ L'outil MCP `get_diagnostics` renvoie ces erreurs à l'IA.
- ☐ Sans SDK Flutter installé : le contrôle actuel (`custom::syntax_error`) reste, avec un message qui le dit.

**Terminé quand :** une faute de type dans une custom action de `custom_sample` est affichée sans lancer Run.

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

- **Phase 2 · terminée** (19/11, branche `code-propre/phase-2-noms`, mabzawork) : table `codegen::Names`, branchée
  dans tout le générateur, le Dart embarqué et les textes pour l'IA ; contexte de génération dans `Gen`. Portes :
  T5 identique (11 projets + 3 intégrés), `cargo test` 1252 réussis / 0 échec / 24 ignorés (dont T4,
  `panel_fingerprint`, et les deux tests de la table). Reste pour la phase 4 : les champs privés `_ff…`, les clés
  `ff_…` persistées et le nom du produit dans les commentaires exportés (voir la phase 2).
