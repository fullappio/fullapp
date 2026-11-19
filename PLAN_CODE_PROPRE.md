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

- ☑ Mesure de départ (19/11, commit `fe3417d`) :
  - corpus `golden/dsl_flutter/` (32 pages écrites comme un modèle écrit spontanément du Flutter, test
    `cargo test flutter_corpus -- --nocapture`) : **0 / 32 acceptées**, 163 problèmes relevés (au moins : la lecture
    s'arrêtait à la première erreur bloquante) ;
  - banc T7 (24 demandes, `claude-fable-5-1`) : 24 / 24 appliquées et contrôle OK (réussite relevée automatiquement,
    pas notée à la main), 1 limite de temps, 40 refus FlowCraft, 4 166 s cumulées, 23,2 M / 182 k tokens, ≈ 39,1 $
    ([détail](golden/agent_bench/results/2026-11-19-phase0.md)).
- ☑ Le lecteur accepte les formes de la table et les range dans le modèle (`src/dsl/flutter.rs`, appelé entre
  `parse.rs` et le lecteur habituel) : constantes d'énumération, `Colors.*` (palette Material entière), `Color(0x…)`,
  `Color.fromARGB`, `.withOpacity`, `Theme.of(context).colorScheme.*` / `.textTheme.*`, `EdgeInsets.*`,
  `BorderRadius.*`, `BoxDecoration`, `TextStyle`, `InputDecoration`, `X.styleFrom`, les enveloppes (Padding, Center,
  Align, Expanded, Flexible, SizedBox, Opacity, Visibility, SafeArea, SingleChildScrollView, GestureDetector / InkWell,
  ClipRRect) rangées dans les réglages de l'enfant, les arguments positionnels (`Text('…')`, `Icon(Icons.x)`), les
  widgets Material (Filled/Elevated/Outlined/TextButton → Button, IconButton, CircleAvatar, Image.network/asset,
  DropdownButton → DropDown, ExpansionTile → Expandable, ActionChip → petit Button, progress indicators,
  `Scaffold` + `AppBar` → réglages de la page), et les callbacks dont le corps est une suite d'appels reconnus
  (navigation go_router et Navigator, retour, SnackBar, état de l'app `=`, `+=`, `++`, `.add`…, custom action
  `actions.x(…)`, `launchUrl`, `Clipboard`, `Future.delayed`, `showDialog(AlertDialog)`), traduits en actions du
  modèle ; `onChanged: (value) => …x = value` lit la valeur du widget. Les anciennes formes restent lues.
- ☑ L'écrivain montre les pages dans ces formes (`flutter::show_args`) : `Color(0xFF…)`, `MainAxisAlignment.x`,
  `FontWeight.w600`, `EdgeInsets…`, `Icons.x`, `Text('…', …)`, les flows simples en callbacks — chaque callback n'est
  écrit que s'il se relit en exactement le même flow (vérifié à l'écriture), sinon `flows: […]` reste.
- ☑ L'aller-retour reste exact (`every_page_and_component_reads_back_the_same` sur kitchen_sink et golden/projects ;
  `flutter_pages_go_back_and_forth` : chaque page du corpus, écrite par FlowCraft et relue, est la même).
- ☑ Ce que le modèle ne peut pas représenter est refusé avec un message situé qui dit quoi écrire : calcul, condition,
  `.map(…).toList()` (enfants générés), `MediaQuery` (pourcentage), `controller:` (nom du widget), `setState` et
  variables locales (état de la page, Update Page State), `if` dans une action (Conditional ou custom action), page
  ou variable inconnue (avec la plus proche).
- ☑ Les instructions données à l'IA sont raccourcies (`src/dsl/README.md` : 139 → 109 lignes, 8 722 → 7 412
  caractères), seules les différences avec Flutter y restent ; le sujet `actions` de get_formats commence par les
  callbacks.
- ☑ Les ids des widgets restent ; un widget nouveau n'en a pas (inchangé).
- ☑ Mesure d'arrivée : corpus **27 / 32 acceptées telles quelles** (les 5 autres sont celles qui contiennent
  volontairement une forme non représentable ; chacune est refusée en un message qui suffit à corriger) ; banc T7
  (commit `4719fce`) : 23 / 24 appliquées et contrôle OK, aucune limite atteinte, 43 refus FlowCraft, 3 804 s
  (−9 %), 21,5 M (−8 %) / 192 k tokens, ≈ 37,7 $ ; la demande ratée (16, `Image.asset` sous le nom de l'app
  exportée) est corrigée (`eb9c80a`) et réussit repassée seule.

Décisions prises pendant la phase (le plan ne les tranchait pas) :

- **Un widget nouveau est celui de Flutter.** La vue Dart compare chaque widget à `dsl::dart_template` et le lecteur
  le complète depuis le même gabarit : un Container sans couleur et à la taille de son enfant, une Image à coins
  carrés, un IconButton sans fond, une ListTile / un TextField sans texte d'exemple. Le reste est le gabarit du
  builder (son thème). La vue JSON (get_page) et les fichiers de projet ne changent pas.
- **Ce que le builder n'a pas mais sait montrer autrement est lu avec un avertissement situé**, jamais en silence :
  les `actions` d'une AppBar deviennent une Row en haut du corps, une ListTile avec image ou widget une Row, un
  FloatingActionButton qui agit un bouton dans une Stack, une Card bordée un Container, une marge un Container sans
  couleur autour, `SafeArea` intérieure la zone sûre de la page.
- **Les réglages communs restent sur le widget** à l'écriture (`padding: EdgeInsets.all(8.0)`, `flex: 1`,
  `spec: {'align_self': '0,0'}`) au lieu d'enveloppes : plus court, et le lecteur accepte les deux.
- **Les couleurs du thème s'écrivent par leur nom** (`'Primary'`), plus court que `Theme.of(context)…`, qui reste lu.
- **Les boutons gardent le kind du registre** (`Button(text: …)`) à l'écriture ; FilledButton & co. sont lus.
- Non fait : l'« appel d'API » en forme d'appel (il reste dans `flows`, action `Do`), et les réglages de page
  (`app_bar: {…}`) ne sont pas réécrits en `Scaffold(appBar: AppBar(…))` : lus, mais écrits sous leur nom de
  project.json.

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

- ☐ Une table unique dans `src/codegen/names.rs` : état, thème, traductions, widgets, fonctions, fichiers, dossiers.
- ☐ Le générateur, les widgets et les actions lisent cette table au lieu d'écrire le nom.
- ☐ Les fichiers Dart embarqués (`src/*.dart`) prennent leurs noms dans la même table.
- ☐ Les deux `thread_local` de `src/codegen/page.rs` (page et composant en cours) passent dans `Gen`.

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

- **Phase 0 faite (19/11/2026, branche `code-propre/phase-0-dsl-flutter`)** : corpus Flutter 0 → 27 / 32 accepté
  tel quel, les 5 autres refusés avec la forme à écrire ; T7 : temps −9 %, tokens d'entrée −8 %, plus de limite
  atteinte, refus FlowCraft stables (40 → 43) ; `cargo test` 1253 réussis, 0 échec ; T5 identique à l'octet ; T4
  (empreintes des panneaux, dans `cargo test`) vert. Reste de la phase : la note à la main (2/1/0) des passages T7, et
  la condition « T7 meilleur sur la réussite et les essais » n'est pas démontrée (un passage par version, refus
  stables).
- Phases 1 à 6 : pas commencées.
