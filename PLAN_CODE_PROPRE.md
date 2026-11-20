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
    pas notée à la main), 1 limite de temps, 40 refus FullApp, 4 166 s cumulées, 23,2 M / 182 k tokens, ≈ 39,1 $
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
  `flutter_pages_go_back_and_forth` : chaque page du corpus, écrite par FullApp et relue, est la même).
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
  (commit `4719fce`) : 23 / 24 appliquées et contrôle OK, aucune limite atteinte, 43 refus FullApp, 3 804 s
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
- ~~Non fait : l'« appel d'API » en forme d'appel, et les réglages de page écrits en `Scaffold(appBar: AppBar(…))`~~ :
  faits en phase 0 bis (plus bas).

### Phase 0 bis (19/11, branche `code-propre/phase-0-bis`)

Le critère de fin n'était pas atteint (réussite 24 → 23 / 24, refus 40 → 43). Ce qui a été fait :

- ☑ **Les 43 refus classés** ([détail](golden/agent_bench/results/2026-11-19-phase0bis.md), § 1) : 24 venaient de
  l'environnement (« Image unavailable » : les contrôles de l'agent cherchaient les médias `medica.media/…` depuis son
  dossier), 14 de permissions du banc (`| head -40`, que l'AI Builder permet et que le banc refusait), 1 d'une forme
  Flutter mal lue (`ListView(primary: …, inspector: …)` : l'`inspector` de l'agent était remplacé), 3 de noms devinés
  (`Button(textColor:)`, `colorScheme.secondaryBackground`), 1 d'une limite réelle (Login sans authentification).
  Au départ (40) : 28, 9, 0, 1, 2.
- ☑ **Environnement et banc corrigés** : le dossier de l'agent note le fichier du projet du builder
  (`fullapp/.project-file`), d'où le contrôle trouve ses médias ; les avertissements déjà là avant le tour sont
  dans `known-issues.txt` et ne sont plus listés (seulement comptés) ; fausse alerte « Visibility uses an unknown
  variable "fn:{…}" » corrigée (`app.rs`, les variables lues par la fonction) ; `--prepare-agent` range les erreurs du
  code personnalisé de la personne dans `known-issues.txt` comme le tour (`ai_builder::note_custom_code_errors`) ;
  `run.py` permet les commandes de lecture de l'AI Builder et compte à part refus FullApp, refus MCP et refus de
  permission. **Décision :** le départ est repassé dans le banc corrigé (binaire `fe3417d` reconstruit), sans quoi la
  comparaison mesurerait l'environnement.
- ☑ **Écrivain : les réglages de page en `Scaffold`** : `root: Scaffold(appBar: AppBar(title: Text('…'), …),
  backgroundColor: …, floatingActionButton: FloatingActionButton(…), resizeToAvoidBottomInset: false, body: …)`, la
  hauteur propre de la barre en `PreferredSize(preferredSize: Size.fromHeight(0), child: AppBar(…))`, la couleur des
  boutons en `iconTheme: IconThemeData(color: …)` (les deux lus aussi). Chaque page n'est écrite ainsi que si elle se
  relit exactement la même (vérifié à l'écriture, comme les callbacks) ; sinon `app_bar: {…}` reste. Sur les 11
  projets, toutes les pages qui ont une barre l'écrivent en Scaffold (vocostar 23 / 23).
- ☑ **L'appel d'API en forme d'appel** : `final users = await http.get(Uri.parse('https://…'))` (post, put, patch,
  delete, avec `headers: {…}` et `body: '…'` ; la variable est la sortie de l'action), et un appel de l'onglet API
  Calls `await GetUsersCall.call(userId: '42')`, comme le code exporté l'appelle. Lus et écrits ; le reste
  (streaming…) reste dans `flows`. `final x = …` n'est accepté que pour le résultat d'un appel d'API.
- ☑ **Formes et messages** : `Button(backgroundColor / foregroundColor / textColor)`, `IconButton(color)`,
  `Container / Card(color)`, `Switch(value)` → les props du builder ; toute couleur du thème du projet en
  `colorScheme.<nom en camelCase>` ; une couleur du thème `.withOpacity(…)` (sa valeur claire, avec un avertissement) ;
  `DropdownMenuItem(value: 1)` ; `ClipRRect` autour d'une barre de progression (avertissement) ; `Calendar(onChanged:)` ;
  le titre d'une AppBar lit `themeStyle` / `color` du Text et signale ce qu'il ne garde pas (taille, graisse : perdues
  sans rien dire avant) ; un code expression dans un texte dit qu'il n'est qu'une valeur d'action.
- ☑ **Instructions de l'IA** : AGENTS.md montre une page en Flutter (`Page(…, root: Scaffold(appBar: AppBar(…),
  body: …))`) au lieu de `Kind(id:, props..., children:)`, et ne demande plus de lire FORMATS.md avant toute action :
  les actions courantes sont des appels (dsl/README.md), FORMATS.md / get_formats seulement pour le reste, par sujet.
  dsl/README.md : l'exemple en Scaffold, l'appel d'API, les noms Flutter acceptés (116 lignes, 8 041 caractères) ;
  FORMATS.md (sujet `page`) décrit la page en Scaffold.
- ☑ **Pages écrites par un agent réel** (`golden/dsl_flutter/agent_pages.py`, 33 à 42 du corpus) : 10 demandes en
  français, une seule écriture sans contrôle. Premier coup : **3 / 10** avec le binaire et les instructions du départ,
  **7 / 10** à `abc60f7` ; les trois formes refusées sont lues depuis. Corpus : **37 / 42** acceptées telles quelles.
- ☑ **Mesure d'arrivée** (deux passages de chaque côté, notés à la main à l'aveugle par deux relecteurs) :

  | | réussite (/48) | refus FullApp | refus de permission | durée | tokens entrée / sortie | coût |
  |---|---|---|---|---|---|---|
  | départ corrigé (`fe3417d`, A · A2) | 44 · 44 | 1 · 4 | 1 · 3 | 2 519 s · 1 474 s | 13,3 M / 121 k · 14,7 M / 111 k | 27,1 $ · 23,7 $ |
  | arrivée (`4d32f25` · `4bd07ab`) | 45 · 47 | 2 · 2 | 3 · 3 | 1 473 s · 1 483 s | 13,5 M / 108 k · 13,6 M / 105 k | 22,6 $ · 21,9 $ |

  Les anciens passages, notés de même : départ 44 / 48, phase 0 47 / 48.

**Où en est le critère :** la réussite est meilleure (44 → 46 / 48 en moyenne, les deux passages d'arrivée au-dessus
des deux de départ) ; les tokens baissent un peu (−3 % en entrée, −8 % en sortie, −12 % en coût) ; le temps est égal
(1 474 s contre 1 478 s ; le −9 % du premier passage de la phase 0 venait surtout des retries sur les médias, présents
des deux côtés). **Le nombre d'essais n'est pas démontré meilleur** : une fois l'environnement corrigé, il ne reste
que 1 à 4 refus FullApp par passage des deux côtés (2,5 → 2 en moyenne), et 1 à 3 refus de permission du banc
(commandes composées). Ce qui l'empêche : les 24 demandes de T7 modifient surtout des pages existantes, que l'agent
lit dans la forme écrite par FullApp et réécrit dans la même forme ; elles ne font presque plus d'erreur à corriger,
et l'écart restant est du niveau du bruit (un passage à l'autre : 1 contre 4 au départ). Le gain du Flutter ordinaire
se mesure là où l'agent écrit de zéro : 3 → 7 / 10 pages acceptées du premier coup. Pour départager les essais sur
T7, il faudrait des demandes qui écrivent des pages neuves (comme 1, 7, 16, 18) et plusieurs passages.

- ☑ **Liaison sous une clé que le widget n'a pas** (relevée par un relecteur du banc T7, branche
  `code-propre/liaison-cle-inconnue`) : `bindings: {'title': …}` sur une ListTile (dont le titre se lie sous `'text'`)
  était acceptée et ne faisait rien. Les clés de chaque widget sont dans `widgets::binding_keys` (celles des props du
  registre, des lignes `spec` à ⚙, les communes, et celles que le panneau ou le code lit en plus) ; deux tests les
  gardent complètes (chaque ⚙ du panneau d'un widget neuf, chaque liaison que son code lit). Une autre clé est refusée
  avec un message situé qui donne la clé voulue (`did you mean 'text'? (title is bound under 'text')`, la plus proche)
  ou la liste des clés du widget : lecteur des pages (forme carte et forme Flutter), outils MCP (`insert_widget`,
  `replace_widget`, `add_page`, `set_props`), vue JSON (`ai_builder::fix_node`) et project.json de l'agent
  (`--check-project`). **Décision :** un ancien projet qui en a une s'ouvre et la garde (même relu par ces chemins, sous
  le même id) ; elle est un avertissement situé à son widget (pas une erreur : une erreur bloque l'aperçu), compté comme
  erreur par `--check-project` seulement s'il n'était pas là avant le tour. Les signatures de panneaux et l'aller-retour JSON
  des shaders liaient de telles clés (Time et Cache d'un ShaderWrapper, Use Proxy, Load on Page Load) : ils ne les
  lient plus (le panneau les ignorait) ; les listes de diagnostics des shaders et des widgets spécialisés gardent les
  leurs (Time, Cache, « Allow Interacting » de la GoogleMap), avec leur avertissement.

Cette phase ne touche pas au code exporté : elle peut commencer tout de suite, en parallèle de la phase 1.

**Terminé quand :** le banc T7 est meilleur qu'au départ sur la réussite, le nombre d'essais, le temps et les tokens,
et l'IA écrit une page correcte sans avoir lu `FORMATS.md`. État au 19/11 (phase 0 bis) : réussite et tokens
meilleurs, temps égal, essais non départagés (voir ci-dessus) ; une page correcte sans FORMATS.md : 7 / 10 du premier
coup sans aucun contrôle.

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
  (`.fullapp/flutter-sdk`, retiré quand rien n'est choisi) et `check_for_agent` le relit. Test sans SDK réel :
  `the_check_uses_the_sdk_chosen_for_local_run` (un faux SDK 3.0.0 dont `dart analyze` donne une erreur à lui).
- ☑ Sans SDK Flutter installé : le contrôle actuel (`custom::syntax_error`) reste, avec un message qui le dit
  (`code_check::NO_SDK_NOTE`, dans l'éditeur, l'infobulle de la barre du bas, et en note du rapport de l'agent).
- ☑ Mesures (plus bas). Outil de mesure : `fullapp --check-custom-code <projet.json|--custom-sample> <dossier>
  [--force]`.

**Terminé quand :** une faute de type dans une custom action de `custom_sample` est affichée sans lancer Run.
Fait : `code_check::tests::a_type_error_in_a_custom_action_is_found_without_run` (ignoré par défaut : il lance Flutter)
met `int count = message;` et `mesage` dans `uppercaseMessage`, trouve `invalid_assignment` et `undefined_identifier` à
leur ligne, dans les diagnostics, dans l'éditeur ouvert (« Line <n>: Undefined name 'mesage'. … ») et dans Local Run, qui
s'arrête aussitôt sur une erreur connue, et sinon vérifie d'abord et s'arrête avant toute commande Flutter. Sans SDK : `without_flutter_only_the_syntax_is_checked_and_it_says_so` et
`without_flutter_the_editor_says_so_and_shows_the_syntax_error`.

### Comment la vérification décide (décisions)

- **Dossier de travail** : hors du dossier de l'utilisateur, à côté des projets de l'éditeur
  (`~/Library/Application Support/FullApp/analysis/<paquet>-<empreinte du projet>` sur macOS,
  `~/.fullapp/analysis/…` ailleurs), un par projet (le fichier du projet le désigne, comme le dossier de
  Local Run), partagé par l'éditeur, Local Run et l'agent. Un dossier inutilisé depuis 30 jours est supprimé. Taille :
  0,3 Mo (custom_sample) à 1,4 Mo (vocostar) ; les paquets restent dans le cache pub partagé. **Raison :** dans le
  dossier de Local Run, une copie de `lib/` gênerait l'agent et l'IDE (recherches en double).
- **`dart analyze` plutôt que `flutter analyze`** : même analyseur, sans démarrer l'outil Flutter.
- **Seules les erreurs** sont gardées (pas les avertissements ni les infos) : celles de `lib/custom_code/`, et celles
  d'un autre fichier sur une ligne qui nomme une action, une fonction ou un widget personnalisé (le code personnalisé
  les provoque). Les autres erreurs du code généré sont celles du générateur, que T5 surveille.
- **Empreinte** : le code généré sauf `lib/pages/` et `lib/components/` (ils utilisent le code personnalisé, pas
  l'inverse), plus le SDK. Rien n'est relancé tant qu'elle ne change pas ; les erreurs de la dernière vérification
  sont relues dans le dossier (`.fullapp/check.json`). Conséquence voulue : changer une page ne relance pas la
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
(`golden/code_standard/`, comptes d'analyse dans `golden/analyze_standard/`), `flutter analyze` passe et le banc des
pages reste à 100 %.

- ☑ **Socle** (19/11) : réglage « Style du code », table `Names::STANDARD`, références du style standard, un seul point
  de branchement par lot (détail plus bas).
- ☑ **4a · Imports** : en style standard, chaque fichier n'importe que ce qu'il utilise ; `unused_import` 1 538 → 0.
- ☑ **4b · État** : `AppState` fourni par `MultiProvider`, `context.select` par valeur lue, `context.read` dans les
  actions, `AppState.instance` sans `BuildContext` ; plus aucun `context.watch<AppState>()` ni `AppState()`.
- ☑ **4c · Thème** : `ThemeData` clair et sombre (`AppTheme.light` / `.dark`) avec les couleurs et styles du projet en
  extensions (`AppColors`, `AppTextStyles`, `context.appColors.primary`) ; `colorScheme` et `textTheme` restent ceux
  de Material (décision plus bas).
- ☑ **4d · Traductions** : `AppLocalizations` fait par `flutter gen-l10n` depuis les `.arb` (`l10n.yaml`,
  `generate: true`), `AppLocalizations.of(context)!.nom` ; la langue choisie à l'exécution dans `AppLanguage`.
- ☑ **4e · Widgets qui ont un équivalent Flutter** (19/11, branche `code-propre/phase-4-widgets`) : le bouton est un
  `ElevatedButton` / `ElevatedButton.icon` avec son `ButtonStyle`, l'IconButton un `Material › InkWell`, le ToggleIcon un
  `IconButton`, le DropDown un `DropdownButtonFormField` ou un `DropdownMenu` ; rendu identique vérifié (plus bas).
- ☑ **4f · Widgets propres à FullApp** : un fichier par widget dans `lib/core/widgets/` (`full_timer.dart`…), importé
  seulement par les fichiers qui l'utilisent ; un widget que le projet n'utilise pas n'est plus exporté.
- ☑ **4g · Fonctions d'aide** : rangées par sujet dans `lib/core/` (`random.dart`, `dates.dart`, `json.dart`,
  `languages.dart`, `api.dart`, `navigation.dart`, `queries.dart`).
- ☑ **4h · Fichiers et classes** : `home_page.dart` / `HomePage`, dossier `lib/core/`, noms de la table standard.
- ☑ **4i · Règles de code des widgets** (19/11, branche `code-propre/phase-4-regles`) : `const` partout où Dart
  l'accepte, `StatelessWidget` pour les 42 pages et composants (sur 81) sans état, gros `build` découpés en widgets
  privés nommés ou méthodes `_buildX`, état limité à ce qui sert, minuteurs annulés dans `dispose`, `RadioGroup`
  (détail plus bas).

Précautions :

- **4e** est le lot le plus délicat : un bouton standard doit donner exactement le même rendu que l'ancien. Un widget
  dont le rendu ne peut pas être reproduit garde un widget `Full…`.
- **4h** : un composant nommé comme un widget Flutter (`Card`, `Header`…) garde le suffixe `Widget` pour éviter la
  collision.
- La navigation n'utilise pas `go_router` aujourd'hui ; elle est relevée au début de la phase et traitée comme un lot
  de plus si elle contient des noms maison.

**Terminé quand :** les 11 projets exportés en style standard compilent (`flutter build web` et `apk`),
s'affichent comme avant et passent `flutter analyze` avec `flutter_lints` sans aucun avertissement.

**Atteint (19/11, lot 4i)** : `flutter build web` OK sur les 11 projets (`tasks` sans la ligne fautive de son code
personnalisé) ; banc des pages 110 / 110 images identiques au style FlutterFlow ; aucun avertissement du générateur —
les 56 qui restent viennent du code personnalisé (VocoStar, `tasks`) ou des médias absents de `--generate` (liste
par cause dans « Lot 4i »). Non fait : `flutter build apk`.

### Le socle de la phase 4 (fait le 19/11, branche `code-propre/phase-4-socle`)

**Le réglage.** `export.code_style` dans les réglages du projet (`CodeStyle::SETTING`) : « FlutterFlow » (par défaut)
ou « Standard ». Un projet sans ce réglage (tous ceux d'avant) est en style FlutterFlow : les projets existants et T5
ne changent pas (test `a_project_without_the_setting_is_flutterflow_style`). Il se choisit dans Réglages › Environnement
› Flutter development setup (avec le dossier de Local Run et le mode de compilation) et dans la visionneuse du code,
à côté de « Download Code » (les deux endroits d'où l'on exporte) ; `--code-style standard|flutterflow` pour
`--generate` / `--export`. L'IA le lit dans `get_project` (MCP), avec les noms de l'état et du thème qu'il implique ;
les instructions `AGENTS.md` lisent déjà la table du projet. `Names::of(projet)` lit le réglage ; `Gen::names` le porte.

**Un seul point de branchement** (écrit en tête de `src/codegen/names.rs`) : (1) un nom → un champ de la table ;
(2) une forme de code différente → `g.standard()` dans un widget ou une action, `Names::of(projet).is_standard()`
ailleurs, la branche FlutterFlow restant telle quelle ; (3) un changement de fichiers entiers, le même partout → une
étape de `codegen::standard::finish`, qui ne tourne qu'en style standard. Un commentaire exporté qui cite l'original :
`«flutterflow:…»` / `«standard:…»` (texte d'un seul style) ou `«product»`.

**Les références.** `golden/export.sh` compare les deux styles (`--style flutterflow|standard` pour un seul) :
`golden/code/` et `golden/analyze/` (FlutterFlow, inchangées), `golden/code_standard/` et `golden/analyze_standard/`
(standard) ; `--update` refait les deux. `CODE_STYLE=standard golden/build_web.sh …` compile le style standard.

**Décisions prises en chemin (les plus simples) :**

- Fichiers et classes (4h) : `pages/home_page/home_page.dart`, `HomePage` ; `components/price_tag.dart`, `PriceTag`.
  Une page ou un composant nommé comme une classe de Flutter, de Dart ou de la table (`Card`, `Timer`, `Scaffold`,
  `AppState`…, liste `TAKEN_CLASS_NAMES`, avec `Header` et `Footer` cités par la décision) garde `Widget` :
  `CardWidget`, `card_widget.dart`.
- Dossier `lib/core/` ; ses fichiers : `util.dart`, `app_theme.dart`, `widgets.dart`, `button_tab_bar.dart`,
  `data_table.dart`, `styled_border.dart`, `focusable_action_detector.dart`, `expanded_image_view.dart`,
  `chat_manager.dart`, `list_scroll_direction.dart` ; les autres (`internationalization.dart`, `lat_lng.dart`,
  `variable_sources.dart`…) gardent leur nom. Les lots 4f et 4g les rangent ensuite (`lib/core/widgets/`, par sujet).
- Les widgets de `lib/flutter_flow/` prennent un nom `Full…` provisoire (`FullButton`, `FullIconButton`…) ; 4e remplace
  ceux qui ont un équivalent Flutter. Les aides perdent leur `ff` (`ffFormatDate` → `formatDate`) ; deux noms auraient
  heurté des noms existants : `ffAudioRecorder` → `appAudioRecorder` (paramètre `audioRecorder` des aides),
  `ffRecordedAudio` → `lastRecordedAudio` (variable locale `recordedAudio` des actions), `FFFlipEffect` →
  `FullFlipEffect` (`FlipEffect` de flutter_animate).
- Champs privés des State : `_ffValues` → `_values`, `_ffFocus` → `_focus`… (champ `private_prefix`). Le générateur
  écrit toujours `_ff…` ; l'étape `standard::finish` les renomme, dans le code seulement (jamais dans un texte).
- Clés persistées : `'<nom>'` au lieu de `'ff_<nom>'` ; la lecture cherche l'ancienne clé quand la nouvelle est
  absente (`prefs.get('counts') ?? prefs.get('ff_counts')`, idem pour le stockage sécurisé) : une app déjà installée
  garde son état. `ff_language` (langue choisie) était déjà relue ; la collection Firestore `ff_push_notifications`
  est une donnée du backend, pas un nom du code : gardée.
- `FF_BRIGHTNESS` → `APP_BRIGHTNESS` (champ `brightness_define`) : Local Run passe les deux `--dart-define` (il ne
  connaît pas le style du projet), chaque app lit le sien.
- Commentaires : plus aucun « FlutterFlow » en style standard (test `the_standard_export_has_no_flutterflow_name`),
  sauf la licence de `language_flags.dart` (« modified by FlutterFlow, Inc. ») : un avis de licence ne se retire pas.
- Le code personnalisé écrit avec les noms de FlutterFlow (tous les projets, dont VocoStar) est réécrit **à l'export**
  en style standard (`standard::custom_code`) : noms de la table, classes des pages et composants, chemins des imports,
  commentaire « Automatic FlutterFlow imports » → « Automatic FullApp imports » ; ses textes et ses commentaires ne
  changent pas. Sans cela VocoStar ne compilait pas en standard. La phase 5 fera la même réécriture dans le projet
  (à l'ouverture), avec le diagnostic des noms inconnus.
- Imports (4a), `standard::finish` : chaque fichier Dart du projet exporté (pages, composants, actions, code
  personnalisé compris) garde un import si le fichier utilise un nom qu'il donne : noms déclarés et ré-exportés par les
  fichiers du projet, membres de leurs extensions, listes `show`, noms de Dart et de Flutter (pour
  `material.dart`, la liste de ses 1 822 noms relevée dans le SDK 3.38.9, `src/codegen/material_names.rs`) et des
  paquets que `widgets.dart` ré-exporte en entier. Un import dont l'usage ne se sait pas (un autre paquet, un import
  conditionnel) est gardé ; un import dont tous les noms utilisés viennent aussi d'un autre import gardé est retiré.
- Restes voulus en style standard : `showFFColorPicker` et le paquet `flutterflow_colorpicker`, les dépôts
  `github.com/FlutterFlow/…` du pubspec, l'en-tête OneSignal (services extérieurs, voir « Ce qui garde le nom ») ;
  `'https://flutterflow.io/'`, donnée par défaut d'un code-barres de kitchen_sink (une valeur, pas un nom) ; les noms
  écrits par l'utilisateur dans ses commentaires.

**Mesures (Flutter 3.38.9, 11 projets, `golden/analyze*/`) :**

| | FlutterFlow | Standard |
|---|---:|---:|
| Erreurs (toutes dans le code de l'utilisateur de `tasks`) | 5 | 5 |
| Avertissements | 1 608 | 56 |
| dont `unused_import` | 1 538 | 0 |
| Infos | 1 175 | 1 069 |
| Lignes `import` des 81 pages et composants | 2 077 | 649 |
| Lignes de Dart générées (hors code personnalisé) | 48 722 | 47 191 |

Les 56 avertissements restants : `asset_does_not_exist` (15, médias absents de `--generate`), le code de l'utilisateur
de VocoStar (`undefined_hidden_name` 24, `dead_null_aware_expression` 6…) et de `tasks` (`dead_code`).
`flutter build web` en style standard : vocostar 78 s, medica 78 s, kitchen_sink 141 s, tous OK.

**Pour les lots suivants :** partir de la branche `code-propre/phase-4-socle`. Chaque lot change seulement les champs
de `Names::STANDARD` qui sont les siens et la branche standard de son code (`g.standard()`), refait
`golden/export.sh --update --style standard` (jamais la référence FlutterFlow) et vérifie que T5 FlutterFlow reste
identique. À la fusion de deux lots, `golden/code_standard/` et `golden/analyze_standard/` ne se fusionnent pas à la
main : on les refait.

- **4b-4d (état, thème, traductions)** : `src/codegen/app_state.rs`, `main_file.rs`, `theme.rs`,
  `src/localization.rs`, `color()` / `style()` (`src/codegen/expr.rs`), champs `app_state`, `theme`,
  `localizations*`, `*_delegate` ; `AppState.instance` pour le code sans `context` (et `standard::custom_code`, qui
  écrit aujourd'hui `AppState()` pour `FFAppState()`).
- **4e-4g (widgets et aides)** : `src/widgets/*.rs`, `src/widgets/support.rs`, `src/widgets/dart_helpers.rs`,
  `src/codegen/support.rs`, les `src/*.dart` des widgets ; champs des sections « widgets of lib/flutter_flow/ »,
  « helper functions » et les `*_file` ; `lib/core/widgets/<widget>.dart` en ajoutant une étape à `standard::finish`
  ou en changeant `support::files`. L'élagage des imports suit tout seul (il lit les noms des fichiers produits).
- **4i (règles de code des widgets)** : `src/codegen/page.rs` (fichiers des pages et composants), `tree.rs` (`Gen`),
  les `const` des widgets ; les champs privés `_values`… sont renommés par `standard::finish`, le générateur continue
  d'écrire `_ff…` (ou passe par `names.private_prefix`).

### Lots 4b, 4c et 4d : état, thème, traductions (faits le 19/11, branche `code-propre/phase-4-etat-theme`)

**Où ça se branche (décision).** Les trois lots sont des étapes de `standard::finish` (`src/codegen/standard_state.rs`,
`standard_theme.rs`, `standard_l10n.rs`), plus la forme des fichiers eux-mêmes (`app_state.rs`, `theme.rs`,
`main_file.rs`, `localization.rs`, `pubspec.rs`). Le générateur continue d'écrire `AppState().x`,
`AppTheme.of(context).x` et `AppLocalizations.of(context).getText(…)` partout (widgets, actions, liaisons) ; l'étape
les dit comme Flutter, mot à mot (jamais dans un texte ni un commentaire). **Raison :** le canevas lit le code des
widgets pour les dessiner (`layout::style::dart_color` / `dart_span`, `layout::forms::dart_shown`) : changer la forme à
l'écriture aurait demandé d'apprendre les deux formes au canevas, et aurait touché les fichiers des widgets (lots
4e-4g, menés en parallèle). Une étape de fin s'applique aussi au code de ces lots sans qu'ils aient à la connaître. Le
canevas ne change donc pas. L'en-tête de `names.rs` le dit.

**4b · État.**

- `lib/app_state.dart` : `class AppState extends ChangeNotifier`, constructeur privé, `static final AppState instance`
  (la seule instance), chaque setter appelle `notifyListeners()` ; `update(callback)` reste (code personnalisé).
  Persistance inchangée (clés sans `ff_`, l'ancienne clé relue).
- `main.dart` : `MultiProvider(providers: [ChangeNotifierProvider.value(value: AppState.instance)], child: MyApp())`.
- Le `build` d'une page **et d'un composant** commence par un `final x = context.select<AppState, T>((s) => s.x);` par
  valeur qu'il lit (type relu dans `app_state.dart`), puis lit `x` ; il n'est redessiné que quand l'une change. Une
  écriture dans le build (rappel propre à un widget) passe par `context.read<AppState>()`. Un nom déjà pris dans le
  fichier (un état de page, un paramètre `value`…) donne `appX` (`appValue`).
- Une action (suite d'actions d'une page, d'un composant ou d'un bloc d'actions) lit l'état une fois, au début, avant
  tout `await` : `final appState = context.read<AppState>();`, puis `appState.count = appState.count + 1;`. Pas de
  `use_build_context_synchronously` nouveau, et une action lancée par un minuteur garde l'état qu'elle a lu.
- Partout ailleurs (initialisation des champs, services, code personnalisé) : `AppState.instance`.
  `standard::custom_code` écrit `AppState.instance` pour `FFAppState()`.
- Limite connue : une valeur changée sur place sans nouvelle affectation (`AppState.instance.list.add(x)` dans du code
  personnalisé) ne redessine pas une page qui la sélectionne (même liste, égale à elle-même) ; le code généré affecte
  toujours une nouvelle liste (`list_update_dart`), et le code de VocoStar aussi.
- Les constantes (getters de `AppState`) sont sélectionnées comme les variables : une seule règle à lire.

**4c · Thème (décision : extensions, pas `colorScheme` / `textTheme`).** Le lot demandait `Theme.of(context)
.colorScheme.*` et `.textTheme.*` pour ce qui a un équivalent Material 3, *et* un rendu identique. Les deux ne vont pas
ensemble : les widgets Material lisent ce schéma et ce thème de texte là où l'app ne donne rien, et le canevas
reproduit les valeurs de `ThemeData()` à ces endroits — `CircularProgressIndicator()` (banc T6), la case à cocher
d'une DataTable (`M3_PRIMARY`), l'erreur d'un champ (`colorScheme.error`), le Markdown (`MarkdownStyleSheet.fromTheme`),
et surtout le `DefaultTextStyle` (bodyMedium 2021 : `letterSpacing 0.25`, `height 1.43`) dont héritent tous les styles
du thème, ou `labelLarge` dans un bouton. Mettre le Primary du projet dans `colorScheme.primary`, ou ses styles dans
`textTheme`, change ces rendus. **Décision :** `colorScheme` et `textTheme` restent ceux de Material ; les couleurs et
styles du projet sont des `ThemeExtension` standard, lues par un getter d'extension documenté :

- `lib/core/app_theme.dart` : `abstract final class AppTheme { static final ThemeData light = ThemeData(brightness:
  Brightness.light, extensions: [AppColors.light, AppTextStyles.light]); … dark }` (avec `scrollbarTheme` s'il est
  réglé) ; `main.dart` : `theme: AppTheme.light, darkTheme: AppTheme.dark`.
- `AppColors extends ThemeExtension<AppColors>` (un champ par couleur, `light` / `dark` en `const`, `copyWith`,
  `lerp`), `AppTextStyles` (un champ par style, `GoogleFonts.x(color: Primary Text du mode, fontSize, fontWeight)`
  comme avant), `extension AppThemeContext on BuildContext { AppColors get appColors; AppTextStyles get
  appTextStyles; }`. Code : `context.appColors.primary`, `context.appTextStyles.bodyMedium.override(color: …)`.
- `override` (extension de `TextStyle`) reste : elle recharge une police Google d'un autre poids, ce que `copyWith`
  seul ne fait pas (même rendu).
- Le code qui garde le thème dans une variable (`final theme = AppTheme.of(context);`, VocoStar ; une aide de
  `widgets.dart`) ou lit `bodyMediumFamily` passe par `AppThemeNames.of(context)`, ajouté au fichier du thème
  seulement quand du code s'en sert (VocoStar, kitchen_sink, online_actions, rendez_vous : l'aide des widgets, lot 4g).
- Passer les quatre couleurs de marque dans `colorScheme` reste possible quand le canevas lira le thème de l'app à
  ces endroits (avec 4e, quand les widgets donnent leurs couleurs eux-mêmes).
- Le rendu ne change pas : mêmes valeurs de couleurs, mêmes polices, tailles et poids ; seul l'accès change (le
  passage clair / sombre est animé par `MaterialApp`, comme les couleurs de Material).

**4d · Traductions.**

- `pubspec.yaml` : `flutter: generate: true` ; `l10n.yaml` : `arb-dir: lib/l10n`, `template-arb-file:
  app_<langue par défaut>.arb`, `output-class: AppLocalizations` (`use-escaping: true` seulement si un texte contient
  une accolade qui n'est pas une variable). `flutter pub get` et chaque compilation font
  `lib/l10n/app_localizations*.dart` (Flutter 3.38 : dans `lib/l10n/`, avec `// ignore_for_file: type=lint`, donc
  sans compte d'analyse en plus). La référence T5 ne contient pas ces fichiers produits.
- **Les clés deviennent des noms** (décision) : `txt_0312976fe9da5951` → `selectLocation`, les premiers mots du texte
  en lowerCamelCase (accents ôtés, 4 mots au plus, `text`/`2`… si rien ou en double ; un texte fait surtout de
  variables prend leurs noms). `AppLocalizations.of(context)!.txt_0312…` aurait été illisible. Le style FlutterFlow
  garde ses `.arb` tels quels.
- Une variable `{{user.name}}` devient le paramètre ICU `{userName}` (déclaré dans le `.arb` de référence, type
  `String`) : `AppLocalizations.of(context)!.hello(user.name.toString())`.
- Une langue régionale (`pt_BR`, `zh_Hant`) a besoin du `.arb` de sa langue (`pt`) : il est écrit avec les textes de la
  première langue régionale (gen-l10n refuse sinon ; vérifié sur les 191 langues de l'éditeur, toutes acceptées).
- **Ce que gen-l10n n'a pas** : la langue choisie pendant que l'app tourne (Set App Language, Language Selector), la
  langue gardée d'un lancement à l'autre, et le repli des textes de Flutter en anglais pour une langue qu'il ne
  traduit pas. Ils restent dans une petite classe documentée, `AppLanguage` (lib/core/internationalization.dart, 852
  lignes pour les 11 projets au lieu de 1 217) : `localeNotifier`, `supportedLocales` (dans l'ordre du projet),
  `resolveCode`, `initialize`, `setAppLanguage`, et les trois délégués `Fallback…`. Le catalogue JSON, `getText`,
  `getVariableText` (inutilisé) et les délégués d'origine disparaissent.
- `AppLocalizations.of(context).languageCode` (source de variable) → `AppLocalizations.of(context)!.localeName`.

**Mesures (Flutter 3.38.9, 11 projets, `golden/analyze_standard/`)** — style standard, avant (socle + 4a + 4h) →
après :

| | Avant | Après |
|---|---:|---:|
| Erreurs (toutes dans le code de l'utilisateur de `tasks`) | 5 | 5 |
| Avertissements | 56 | 56 |
| Infos | 1 069 | 310 |
| dont `overridden_fields` + `annotate_overrides` (l'ancien thème) | 704 | 0 |
| `context.watch<AppState>()` / `AppState()` | 55 / 352 | 0 / 0 |
| appels `getText(` / `AppTheme.of(` | 594 / 1 653 | 0 / 0 |
| Lignes de Dart générées (hors code personnalisé) | 47 191 | 48 956 |

Les lignes en plus viennent du thème (`app_theme.dart` : 1 199 → 3 109, `copyWith` et `lerp` qu'une `ThemeExtension`
demande) ; `internationalization.dart` 1 217 → 852. Infos en moins : le thème (704), `prefer_final_fields` (11),
`unnecessary_getters_setters` et `unnecessary_string_interpolations` de l'ancien code. Aucun compte en hausse.
`flutter build web` en style standard (`CODE_STYLE=standard golden/build_web.sh`) : vocostar 93 s, medica 75 s,
kitchen_sink 99 s, tous OK. T5 FlutterFlow identique à l'octet. Le banc des pages (références du Mac) n'a pas été
repassé : le canevas ne change pas (il lit le code avant l'étape de fin), et l'app ne change de rendu que par
l'animation clair / sombre.

Reste pour ces lots : l'aide `widgets.dart` qui garde le thème dans une variable (`AppThemeNames`, à reprendre avec
4g) ; passer les couleurs de marque dans `colorScheme` quand le canevas suivra (voir 4c) ; la réécriture du code
personnalisé dans le projet lui-même (phase 5 : `FFAppState()` → `AppState.instance` n'est fait qu'à l'export).
### Lots 4e, 4f, 4g : widgets et aides (faits le 19/11, branche `code-propre/phase-4-widgets`)

**Principe (4e).** Le style standard écrit, avec les widgets de Flutter, l'arbre exact que le widget maison
construisait, avec les mêmes valeurs : même rendu dans tous les états, sans rien recalculer. Quand cet arbre a besoin
d'un état que le widget maison tenait (une couleur de fond au survol, une roue de chargement), le widget maison reste,
sous son nom `Full…`.

| Widget de l'éditeur | Style standard | Gardé en `Full…` quand | Pourquoi |
|---|---|---|---|
| Button | `SizedBox(width, height)` › `ElevatedButton` (ou `.icon`), `style: ElevatedButton.styleFrom(…)` (`.copyWith(…)` pour le survol), le texte en enfant | la roue de chargement peut se voir : Show Loading Indicator (par défaut) et des actions qui attendent (`await`), ou ce réglage pris d'une variable → `FullButton` (même `ElevatedButton`, même `style`, la roue en plus) | Flutter n'a pas de bouton qui montre une roue pendant son action ; sans `await`, la roue n'apparaît jamais (elle disparaît avant l'image suivante) |
| IconButton | `Material(color, shape, clipBehavior: Clip.antiAlias)` › `InkWell(onTap)` › `SizedBox` › `Center` › l'icône | couleur de fond au survol, roue de chargement visible, fond pris d'une variable → `FullIconButton` | `IconButton` de Flutter dessine autrement : zone de tap de 48 × 48 (la taille change), son propre voile, pas de surlignage à l'appui (`highlightColor` transparent) ; aucun style ne le corrige. Les couleurs d'icône au survol / désactivé de l'ancien widget n'avaient aucun effet (l'icône a sa couleur) : laissées de côté |
| ToggleIcon | `IconButton(icon: valeur ? icôneOn : icôneOff)` | jamais | c'était déjà un `IconButton` |
| DropDown | `SizedBox(width)` › `DropdownButtonFormField<String>` avec son `InputDecoration` ; cherchable : `DropdownMenu<String>` | choix multiple ; indice, fond, bordure ou option de départ pris d'une variable ; étiquettes sur des options venues d'une variable → `FullDropDown` | Flutter n'a pas de liste déroulante à plusieurs choix ; une variable nulle valait gris / transparent / pas d'indice dans l'ancien widget |
| ChoiceChips | `FullChoiceChips` (avec `FullChipData`, `FullChipStyle`) | toujours | le groupe (choix unique ou multiple, « au moins un ») et son état n'existent pas dans Flutter (`ChoiceChip` est une puce seule) |
| RadioButton | `FullRadioButton` | toujours | il garde le choix et le style du texte choisi ; `RadioGroup` demanderait l'état à la page (lot 4i) |
| CheckboxGroup | `FullCheckboxGroup` | toujours | pas de groupe de cases dans Flutter |
| CountController | `FullCountController` | toujours | pas de compteur dans Flutter ; il garde la valeur |
| CreditCardForm, Timer, SwipeableStack, Calendar, DataTable (et sa source), lecteurs vidéo / audio / YouTube, WebView, Lottie, PDF, Chat, Google Map, Place Picker, AdBanner, Tooltip au focus, l'animation des widgets, Embed, ButtonTabBar, bordure stylée, indicateur de focus, image agrandie | `Full…` | toujours | propres à FullApp (4f) |

**Écart voulu, un seul :** un bouton désactivé par ses Disable Options n'a pas d'`onPressed`, donc il montre ses
couleurs « désactivé », comme le canevas (Preview in UI Builder) et FlutterFlow. L'ancien widget passait toujours une
fonction à son `ElevatedButton` (qui ne faisait rien) : il ne montrait jamais ces couleurs. C'était un défaut.

**Comment le rendu a été vérifié (sous Linux, mabzawork) :**

1. *Banc des pages, les deux styles l'un contre l'autre.* `cargo test pages_export -- --ignored` accepte maintenant
   `PAGES_CODE_STYLE=standard` (l'app exportée en style standard) et `PAGES_REFS=<dossier>` (les images et boîtes
   ailleurs que dans `golden/pages/refs`, qui restent celles du Mac). Chaque page des 11 projets, sur l'iPhone et le
   Pixel, est dessinée par `flutter test` dans l'app de chaque style ; puis images et relevés de boîtes sont comparés
   à l'octet : **110 images sur 110 identiques, 110 relevés de boîtes (et d'erreurs) identiques** (après 4e ;
   après 4f-4g : voir « Mesures »).
2. *Les états, widget par widget* (`golden/widget_parity/`, `flutter test`) : l'ancien widget et le code que le style
   standard écrit, dessinés côte à côte dans chaque état — repos, survol (souris), appui (120 ms après), focus
   (clavier), roue de chargement (actions en cours, puis finies), désactivé, menu ouvert, choix fait —, comparés pixel par
   pixel : **46 états sur 46 identiques**, pour le bouton (simple, icône + bordure + ombre + largeur, survol stylé, roue),
   l'IconButton (bordé, sans fond, désactivé), le ToggleIcon et le DropDown (simple, valeur de départ + étiquettes +
   débordement, désactivé, cherchable). Contrôle négatif : deux couleurs différentes sont bien vues différentes.

**Rangement (4f, 4g) : une étape de `standard::finish` (`split_support`).** Le générateur écrit toujours ses gros
fichiers (`widgets.dart`, `variable_sources.dart`, `inspector_runtime.dart`) ; en style standard, chaque déclaration
de haut niveau part dans son fichier d'après la table (`WIDGET_FILES`, `SUBJECT_FILES` de `src/codegen/standard.rs`,
qui nomment des champs de `Names`) : un widget `Full…` avec son contrôleur, ses options et ses aides dans
`lib/core/widgets/<full_nom>.dart`, une aide dans `lib/core/<sujet>.dart`. Une déclaration privée suit celles qui
l'utilisent. Le nouveau fichier reçoit les imports de son fichier d'origine (chemins relatifs rendus absolus ; les
listes `show` réduites aux noms utilisés ; un paquet des aides gardé seulement si le code en utilise un nom), puis
chaque fichier qui utilise un nom déplacé importe son nouveau fichier ; l'élagage des imports (4a) fait le reste. Un
fichier que rien n'importe n'est pas écrit (un widget que le projet n'utilise pas), un fichier d'origine vidé non plus
(`inspector_runtime.dart`, et `widgets.dart` quand il n'exporte plus aucun paquet). Les fichiers déjà séparés suivent
par leur champ `*_file` : `widgets/full_button_tab_bar.dart`, `widgets/full_data_table.dart`,
`widgets/full_styled_border.dart`, `widgets/full_focus_indicator.dart`, `widgets/full_expanded_image_view.dart`.
`widgets.dart` ne garde que les paquets que les pages utilisent (`export 'package:…'`).

Décisions prises en chemin (les plus simples) :

- Le bouton est toujours un `ElevatedButton` (pas `FilledButton`, `OutlinedButton` ni `TextButton`) : c'est lui que
  l'ancien widget construisait et que le canevas dessine ; les autres ont d'autres valeurs par défaut (ombre au survol
  et à l'appui, voile, marges) qui changeraient le rendu.
- Le Place Picker garde l'ancien bouton et ses options (`FullButtonOptions`, que son code reçoit), en widget privé
  de son fichier (`_PlacePickerButton`).
- `ChipData` / `ChipStyle` entrent dans la table (`chip_data`, `chip_style`) : `FullChipData`, `FullChipStyle`.
- Sujets des aides : `random.dart` (les `random…`), `dates.dart` (`formatDate`, `chatTime`), `json.dart` (`listItem`,
  `jsonField`), `languages.dart` (noms et drapeaux des langues), `api.dart` (`ApiClient`, `ApiResponse`),
  `navigation.dart` (`TransitionInfo`, `PageTransitionType`), `queries.dart` (requêtes du backend, cache, `BackendQuery`).
  Les aides d'un widget vont avec lui (`moveGoogleMap` dans `full_google_map.dart`, `adMobInitialize` dans
  `full_ad_banner.dart`, `runWidgetAnimation` dans `full_animated_widget.dart`). Restent à leur place : `util.dart`
  (aides générales), `lat_lng.dart` (cartes), `action_utils.dart`, `variable_sources.dart` (services des variables).
- Le canevas lit toujours la forme FlutterFlow d'un DropDown (`flutterflow_code`), quel que soit le style : le
  dessin ne dépend pas du style d'export.

**Mesures (Flutter 3.38.9, 11 projets, `golden/analyze_standard/`, mabzawork) :**

| Style standard | Avant 4e-4g | Après |
|---|---:|---:|
| Erreurs (toutes dans le code de l'utilisateur de `tasks`) | 5 | 5 |
| Avertissements | 56 | 56 |
| Infos | 1 069 | 1 025 |
| dont `deprecated_member_use` | 68 | 30 |
| dont `curly_braces_in_flow_control_structures` | 21 | 15 |
| Lignes de Dart générées (hors code personnalisé) | 47 207 | 36 896 |
| `widgets.dart` (11 projets) | 12 726 lignes | 102 lignes, seulement des `export` de paquets (absent dans 4 projets) |
| Boutons : `ElevatedButton` / `ElevatedButton.icon` / `FullButton` | 0 / 0 / 114 | 59 / 35 / 20 |
| IconButton : `Material › InkWell` / `FullIconButton` | 0 / 21 | 21 / 0 |
| DropDown : `DropdownButtonFormField` / `FullDropDown` | 0 / 6 | 5 / 1 (choix multiple) |

Les baisses viennent des widgets que le projet n'utilise pas, qui ne sont plus exportés (`Radio.groupValue` de
`FullRadioButton`, `withOpacity`…). `flutter build web` en style standard (`CODE_STYLE=standard golden/build_web.sh`) :
vocostar 84 s, medica 60 s, kitchen_sink 129 s, tous OK. Banc des pages FlutterFlow contre standard après 4f-4g :
110 images et 110 relevés de boîtes sur 110 identiques à l'octet. T5 FlutterFlow identique à l'octet, son analyse inchangée.

Reste (hors de ces lots) :

- Le code personnalisé qui appelait `FFButtonWidget(…, options: FFButtonOptions(…))` ou `FlutterFlowIconButton(…)` est
  renommé à l'export (`standard::custom_code`) mais `FullButton` n'a plus la même forme : il ne compilerait pas. Aucun
  des 11 projets ne le fait ; la phase 5 (réécriture du code personnalisé) doit le traduire en `ElevatedButton`.
- RadioButton : fait au lot 4i (`RadioGroup` dans `FullRadioButton`, voir plus bas).
- Les descriptions des widgets données à l'IA (`get_schema`) citent encore `FullButton` pour le bouton en style
  standard (jeton `«button»`) ; elles suivront la bascule (phase 6).

### Lot 4i : règles de code des widgets (fait le 19/11, branche `code-propre/phase-4-regles`)

**D'abord, la fusion des lots 4b-4d et 4e-4g vérifiée.** Le banc des pages ne compilait plus l'app standard depuis la
fusion (`runApp` sur plusieurs lignes, `l10n.yaml` pas copié : réparé dans `src/pages_bench.rs`). Une fois réparé :
107 images sur 110 identiques. Les 3 écarts (Pixel : kitchen_sink et rendez_vous HomePage, rendez_vous
ConfirmationPage) venaient de `AppTheme.light`, un `static final` du lot 4c : un `ThemeData` garde la plate-forme du
moment où il est fait, celle de l'iPhone passé en premier, et le Pixel dessinait des `Switch.adaptive` et des
transitions iOS. **Décision :** `static ThemeData get light => ThemeData(…)`, un thème neuf à chaque construction de
`MaterialApp`, comme le style FlutterFlow l'écrit dans `main.dart`. Ensuite 110 / 110. `golden/widget_parity/` : 46 /
46 états identiques après la fusion.

**Où ça se branche (décision).** Deux endroits, le canevas ne lisant ni l'un ni l'autre :

- `src/codegen/widget_rules.rs`, appelé par `page_file` / `component_file` en style standard (le fichier d'une page
  ou d'un composant, avant `standard::finish`) : état, `StatelessWidget`, découpage, `dispose` ;
- `src/codegen/standard_const.rs`, la dernière étape de `standard::finish` (tout le code sauf le code personnalisé) :
  `const`, `SizedBox`. Elle tourne sur le code tel que l'export l'écrit (après l'état, le thème et les traductions de
  Flutter) : `context.appColors.primary` ou `AppLocalizations.of(context)!.title` ne sont pas des constantes.

**`const` (`prefer_const_constructors` et voisines).** Un petit lecteur de jetons Dart (`src/codegen/dart_tokens.rs` :
identifiants, nombres, chaînes avec leurs interpolations, crochets appariés) ; l'étape met `const` devant
l'expression constante la plus haute (`const Padding(padding: EdgeInsets.all(8.0), child: Text('a'))`, un `const`
déjà dedans retiré), devant une liste, un ensemble ou une table donnés en argument (`children: const [Spacer()]`), et
`final x = <constante>;` devient `const` (pas une liste qu'on pourrait modifier, pas un champ d'instance). Est constant :
nombre, chaîne sans interpolation, `true` / `false` / `null`, valeur d'énumération, constante statique (`FontWeight.w600`,
`Icons.home`, `Colors.red`), constructeur constant dont tous les arguments le sont, littéral de constantes. La table
des constructeurs constants est relevée dans le SDK 3.38.9 et les paquets de l'export (`scripts/const_names.py` →
`src/codegen/const_names.rs`, 1 519 constructeurs, 827 constantes statiques, 272 énumérations) ; les classes du projet
(composants, widgets personnalisés, `lib/core/`) sont lues dans l'export lui-même et passent avant le SDK. Une
déclaration de constructeur garde les `const` de ses valeurs par défaut ; `a ? const A() : B()` reste un ternaire.
`flutter_lints` 6 n'active plus `prefer_const_constructors` : la mesure ajoute les règles `const` à l'analyse.

**`StatelessWidget`.** Le générateur donne à toute page les mêmes champs d'état (maps de focus, de contrôleurs de page
et de défilement, signatures, abonnements) et l'écoute des variable services. En standard : un champ que rien ne lit
part avec sa boucle de `dispose` ; l'écoute (`_variableChanged`) ne reste que si le code lit `variableServices` ou un
nœud de focus ; la clé du Scaffold seulement si une action ouvre un tiroir ; `initState`, `dispose`, rappel d'après
l'image vides retirés. Un State qui ne garde plus que `build` (et ses `_buildX`), sans `setState`, `mounted`, `this`,
devient un `StatelessWidget` : son `build` passe dans le widget, `widget.x` devient `x` (dans le code et les
interpolations, pas dans un texte ; si un nom `x` est déjà là, la page reste un StatefulWidget). **Décision :** après une
mise à jour de l'état de l'app, plus de `safeSetState(() {})` en standard : la page est redessinée par les valeurs
qu'elle sélectionne (`context.select`, lot 4b) — sauf si elle montre un Custom Widget, dont le code peut lire l'état
lui-même (`AppState.instance`) et ne voit le changement que si la page est redessinée. Résultat : 42 pages et
composants sur 81 sont des `StatelessWidget` ; les 39 autres ont un vrai état (valeurs de formulaire, variables de
page, actions au chargement, Custom Widget). `MyApp` devient un `StatelessWidget` à constructeur `const` avec une clé ;
`NavBarPage` prend `super.key`.

**Les gros `build` découpés.** **Seuil :** un `build` de plus de 60 lignes (`BUILD_LINES`) ; une partie fait au moins
10 lignes (`PART_LINES`). En standard, `Gen` marque le début du code de chaque widget (`/*@node <id>*/`,
`Gen::mark_nodes`, retiré ensuite) ; des enfants vers les parents, un widget trop long voit sortir ses plus gros
enfants jusqu'à tenir. Une partie qui ne lit pas l'état devient une classe privée du fichier, `class _VotreEspaceColumn
extends StatelessWidget` appelée `const _VotreEspaceColumn()` ; une partie qui lit l'état (champ du State, variable de
page, `setState`, `widget`) une méthode `Widget _buildPreferencesContainer(BuildContext context)` du State. Une partie qui
lit un nom du `build` autour (élément d'une liste générée, paramètre d'un builder) reste en place ; un `context` de
builder est passé tel quel à la méthode. **Noms :** celui du widget dans l'éditeur ; sinon les premiers mots (trois au
plus, sans accents) du premier texte ou bouton qu'elle contient, suivis du type (`_ParisFranceContainer`) ; sinon le
type (`_Container2`). Ne sont jamais des parties : un `Tab` (la TabBar mesure ses Tab), un morceau de RichText, un
en-tête de table (pas des Widget), un emplacement d'enfant de composant. L'étape de l'état sélectionne maintenant dans
chaque `build` du fichier (`context.select` dans les widgets privés et les `_buildX`). Mesure (81 pages et composants) :
`build` de plus de 60 lignes 55 → 12, médiane 96 → 35 lignes, 81 → 482 méthodes `build` / `_buildX` ; le plus long
(221 lignes) est la colonne de kitchen_sink faite d'une centaine de petits widgets, chacun sous le seuil.

**Contrôleurs libérés dans `dispose`.** Relevé sur les 11 projets : les nœuds de focus, contrôleurs de page, de
défilement, de table, d'Expandable, les signatures et les abonnements étaient déjà libérés. Les contrôleurs de minuteur,
de pile à balayer, de carte à retourner et de carrousel ne tiennent rien (pas de `dispose`) ; un `RiveAnimation` libère
lui-même ses contrôleurs. Seul manquait le minuteur d'une action périodique (`periodicTimers['x']`) : il est maintenant
annulé dans le `dispose` de la page qui le démarre, comme le faisait le modèle de page de FlutterFlow.

**RadioButton (décision : `RadioGroup` dans `FullRadioButton`).** La page garde le choix dans `_values` (par
`onChanged`), mais le widget garde aussi le sien, pour l'option de départ et le style du texte choisi. Écrire le groupe
dans la page donnerait une trentaine de lignes par RadioButton (bordure de focus, options d'une variable) pour le même
rendu. Les `Radio` sont maintenant dans un `RadioGroup<String>` (Flutter 3.35) qui tient le choix ; `Radio.groupValue` et
`Radio.onChanged`, dépréciés, disparaissent ; un bouton désactivé passe par `Radio.enabled`. `golden/widget_parity/`
compare l'ancien et le nouveau (`lib/radio_widgets.dart`) : 14 états identiques au pixel (repos, survol, appui, focus,
choix, changé, désélectionné, désactivé). **Écart voulu**, non comparé : au clavier, le `RadioGroup` donne le focus au
bouton choisi (l'ancien au premier bouton), la navigation au clavier de Flutter.

**Et `Container` → `SizedBox`** quand il ne donne qu'une taille (`sized_box_for_whitespace`, 36 → 0) : même boîte.

**Comment le rendu a été vérifié (mabzawork) :**

1. *Banc des pages, style standard contre style FlutterFlow* (`PAGES_CODE_STYLE=standard`, `PAGES_REFS`, comme au
   lot 4e), sur le code final du lot : **110 images sur 110 identiques à l'octet, 109 relevés de boîtes sur 110
   identiques**. Le 110ᵉ (medica DoctorDetailPage, iPhone) a les mêmes boîtes, les mêmes erreurs et les mêmes
   débordements ; seul le nombre de fois qu'un débordement de 4,7 px est compté passe de 2 à 3 : le banc
   (`_overflows`) compte un `RenderFlex` une fois par élément qui le porte, et le widget privé
   `_InformationsPresenteesARow` ajoute un élément au-dessus du même `Row` (même nœud 475, même position ; vérifié en
   affichant le créateur de chaque débordement). Rien ne change à l'écran.
2. *`golden/widget_parity/`* : 60 états sur 60 identiques au pixel (les 46 du lot 4e et les 14 du RadioButton).

**Mesures (Flutter 3.38.9, 11 projets, style standard) :**

| | Avant 4i (fusion 4b-4g, `51fc5a2`) | Après |
|---|---:|---:|
| Erreurs (toutes dans le code de l'utilisateur de `tasks`) | 5 | 5 |
| Avertissements (code de l'utilisateur et médias absents, voir plus bas) | 56 | 56 |
| Infos (`flutter_lints`) | 266 | 211 |
| `prefer_const_constructors` (règles `const` ajoutées à l'analyse) | 3 381 | 0 |
| `prefer_const_literals_to_create_immutables` | 133 | 0 |
| `prefer_const_declarations` | 9 | 3 (code de l'utilisateur) |
| `prefer_const_constructors_in_immutables` / `use_key_in_widget_constructors` | 2 / 11 | 0 / 0 |
| `sized_box_for_whitespace` | 36 | 0 |
| `StatelessWidget` / `StatefulWidget` (pages et composants) | 0 / 81 | 42 / 39 |
| `build` de plus de 60 lignes / médiane | 55 / 96 lignes | 12 / 35 lignes |
| Lignes de Dart générées (hors code personnalisé) | 38 665 | 39 619 |
| dont pages et composants | 20 527 | 21 511 |

Les lignes en plus viennent des classes des widgets privés (environ 7 lignes chacune : déclaration, constructeur,
`build`) ; l'état retiré des pages sans état en enlève une quinzaine par page.

**Compilation (`CODE_STYLE=standard golden/build_web.sh`, `flutter build web`, mabzawork, deux autres agents en
même temps) :** 10 projets sur 11 OK (ai_small 43 s, custom_sample 57 s, kitchen_sink 119 s, medica 42 s,
online_actions 74 s, rendez_vous 55 s, sample 42 s, tiny 60 s, travel_app 43 s, vocostar 63 s) ; `tasks` échoue sur la
ligne fautive de son code personnalisé (`è¨olpèok`, phase 1) et compile sans elle (44 s). 10 min 53 s en tout.
`flutter build apk` n'a pas été lancé (pas de SDK Android utilisé pour ce lot).

**Ce qui reste d'analyse en style standard, par cause.** *Avertissements (56), aucun du générateur :* médias absents
de `--generate` (`asset_does_not_exist` 15 : ai_small 1, medica 5, online_actions 1, vocostar 8) ; code personnalisé
de VocoStar (`undefined_hidden_name` 24, `dead_null_aware_expression` 6, `unnecessary_cast` 3,
`invalid_use_of_protected_member` 2, `invalid_use_of_visible_for_testing_member` 2, `invalid_null_aware_operator`,
`null_argument_to_non_null_type`, `unused_local_variable`) ; code personnalisé de `tasks` (`dead_code`). *Infos (211)
:* 38 dans le code personnalisé (`deprecated_member_use` 10, `curly_braces_in_flow_control_structures` 10,
`avoid_print` 6…) ; celles du générateur, qui ne sont pas des avertissements et restent pour un lot suivant :
`use_build_context_synchronously` 88 (une action qui lit `context` après un `await` : il faudrait `if (!context.mounted)
return;`, un changement de comportement à vérifier action par action), `unnecessary_brace_in_string_interps` 29 (URL
des appels d'API), `deprecated_member_use` 18 (`withOpacity`, `activeColor` du Switch, AdMob, calendrier),
`non_constant_identifier_names` 13 (noms de variables de VocoStar écrits tels quels), `curly_braces_in_flow_control_structures`
5 (`queries.dart`), `avoid_init_to_null` 5, et une dizaine d'autres à 1 à 3.

Reste (hors de ce lot) : les infos du générateur ci-dessus ; le banc des pages compte un débordement une fois par
élément qui porte le `RenderFlex` (un widget privé en ajoute un) : à compter par objet de rendu quand les références
du Mac seront refaites ; le nom d'une partie sans texte reste son type (`_Container2`).

### Table des noms : FlutterFlow → standard

La table complète de `src/codegen/names.rs` (139 champs), pour les phases 5 et 6. Les classes que les lots 4b à 4d
remplacent par celles de Flutter (`AppState` → `context.select`, `AppTheme` → `Theme.of`…) gardent ici leur nom
provisoire. Après 4e, `FullButton`, `FullIconButton` et `FullDropDown` ne servent plus que dans les cas où l'ancien
widget tenait un état (voir « Lots 4e, 4f, 4g ») ; `FullButtonOptions` seulement dans le Place Picker.

| Champ | FlutterFlow | Standard |
|---|---|---|
| `app_state` | `FFAppState` | `AppState` |
| `theme` | `FlutterFlowTheme` | `AppTheme` |
| `localizations` | `FFLocalizations` | `AppLocalizations` |
| `localizations_delegate` | `FFLocalizationsDelegate` | `AppLocalizationsDelegate` |
| `material_delegate` | `FFMaterialDelegate` | `FallbackMaterialLocalizationsDelegate` |
| `cupertino_delegate` | `FFCupertinoDelegate` | `FallbackCupertinoLocalizationsDelegate` |
| `widgets_delegate` | `FFWidgetsDelegate` | `FallbackWidgetsLocalizationsDelegate` |
| `app_constants` | `FFAppConstants` | `AppConstants` |
| `dev_environment` | `FFDevEnvironmentValues` | `EnvironmentValues` |
| `app_event` | `FFAppEvent` | `AppEvent` |
| `app_event_scope` | `FFAppEventScope` | `AppEventScope` |
| `app_event_service` | `FFAppEventService` | `AppEventService` |
| `variable_services_class` | `FFVariableServices` | `VariableServices` |
| `variable_services` | `ffVariableServices` | `variableServices` |
| `variable_route_observer` | `FFVariableRouteObserver` | `VariableRouteObserver` |
| `route_observer` | `ffRouteObserver` | `routeObserver` |
| `api` | `FFApi` | `ApiClient` |
| `api_response` | `FFApiResponse` | `ApiResponse` |
| `uploaded_file` | `FFUploadedFile` | `UploadedFile` |
| `place` | `FFPlace` | `Place` |
| `ai_agent` | `FFAiAgent` | `AiAgent` |
| `ai_agents` | `ffAiAgents` | `aiAgents` |
| `chat_manager` | `FFChatManager` | `ChatManager` |
| `enum_extensions` | `FFEnumExtensions` | `EnumExtensions` |
| `enum_list_extensions` | `FFEnumListExtensions` | `EnumListExtensions` |
| `map_without_nulls` | `FFMapWithoutNulls` | `MapWithoutNulls` |
| `scroll_direction` | `FFScrollDirection` | `ListScrollDirection` |
| `scroll_direction_getter` | `ffScrollDirection` | `listScrollDirection` |
| `scroll_direction_from_flutter` | `FFScrollDirectionFromFlutter` | `ListScrollDirectionOf` |
| `backend_query` | `FFBackendQuery` | `BackendQuery` |
| `table_source` | `FFTableSource` | `FullDataTableSource` |
| `flip_effect` | `FFFlipEffect` | `FullFlipEffect` |
| `button` | `FFButtonWidget` | `FullButton` |
| `button_options` | `FFButtonOptions` | `FullButtonOptions` |
| `icon_button` | `FlutterFlowIconButton` | `FullIconButton` |
| `timer` | `FlutterFlowTimer` | `FullTimer` |
| `timer_controller` | `FlutterFlowTimerController` | `FullTimerController` |
| `swipeable_stack` | `FFSwipeableStack` | `FullSwipeableStack` |
| `swipeable_stack_controller` | `FFSwipeableStackController` | `FullSwipeableStackController` |
| `data_table` | `FlutterFlowDataTable` | `FullDataTable` |
| `data_table_controller` | `FlutterFlowDataTableController` | `FullDataTableController` |
| `drop_down` | `FlutterFlowDropDown` | `FullDropDown` |
| `radio_button` | `FlutterFlowRadioButton` | `FullRadioButton` |
| `choice_chips` | `FlutterFlowChoiceChips` | `FullChoiceChips` |
| `count_controller` | `FlutterFlowCountController` | `FullCountController` |
| `button_tab_bar` | `FlutterFlowButtonTabBar` | `FullButtonTabBar` |
| `ad_banner` | `FlutterFlowAdBanner` | `FullAdBanner` |
| `expanded_image_view` | `FlutterFlowExpandedImageView` | `FullExpandedImageView` |
| `styled_border` | `FlutterFlowStyledBorder` | `FullStyledBorder` |
| `dash_style` | `FlutterFlowDashStyle` | `FullDashStyle` |
| `video_player` | `FFVideoPlayer` | `FullVideoPlayer` |
| `audio_player` | `FFAudioPlayer` | `FullAudioPlayer` |
| `youtube_player` | `FFYoutubePlayer` | `FullYoutubePlayer` |
| `web_view` | `FFWebView` | `FullWebView` |
| `calendar` | `FFCalendar` | `FullCalendar` |
| `google_map` | `FFGoogleMap` | `FullGoogleMap` |
| `place_picker` | `FFPlacePicker` | `FullPlacePicker` |
| `pdf_viewer` | `FFPdfViewer` | `FullPdfViewer` |
| `chat` | `FFChat` | `FullChat` |
| `embed` | `FFEmbed` | `FullEmbed` |
| `lottie_animation` | `FFLottieAnimation` | `FullLottieAnimation` |
| `lottie_controller` | `FFLottieController` | `FullLottieController` |
| `tooltip_on_focus` | `FFTooltipOnFocus` | `FullTooltipOnFocus` |
| `focus_indicator` | `FFFocusIndicator` | `FullFocusIndicator` |
| `animated_widget` | `FFAnimatedWidget` | `FullAnimatedWidget` |
| `credit_card_form` | `FFCreditCardForm` | `FullCreditCardForm` |
| `checkbox_group` | `FFCheckboxGroup` | `FullCheckboxGroup` |
| `chip_data` | `ChipData` | `FullChipData` |
| `chip_style` | `ChipStyle` | `FullChipStyle` |
| `lat_lng_of` | `ffLatLngOf` | `latLngOf` |
| `format_date` | `ffFormatDate` | `formatDate` |
| `random_int` | `ffRandomInt` | `randomInt` |
| `random_double` | `ffRandomDouble` | `randomDouble` |
| `random_string` | `ffRandomString` | `randomString` |
| `random_color` | `ffRandomColor` | `randomColor` |
| `random_name` | `ffRandomName` | `randomName` |
| `random_image` | `ffRandomImage` | `randomImage` |
| `random_date` | `ffRandomDate` | `randomDate` |
| `list_item` | `ffListItem` | `listItem` |
| `json_field` | `ffJsonField` | `jsonField` |
| `chat_time` | `ffChatTime` | `chatTime` |
| `language_name` | `ffLanguageName` | `languageName` |
| `language_flag` | `ffLanguageFlag` | `languageFlag` |
| `language_names` | `ffLanguageNames` | `languageNames` |
| `language_flags` | `ffLanguageFlags` | `languageFlags` |
| `place_of` | `ffPlaceOf` | `placeOf` |
| `places_error` | `ffPlacesError` | `placesError` |
| `move_google_map` | `ffMoveGoogleMap` | `moveGoogleMap` |
| `google_map_controllers` | `ffGoogleMapControllers` | `googleMapControllers` |
| `ad_mob_supported` | `ffAdMobSupported` | `adMobSupported` |
| `ad_mob_initialize` | `ffAdMobInitialize` | `adMobInitialize` |
| `animate_tab` | `ffAnimateTab` | `animateTab` |
| `tab_key` | `ffTabKey` | `tabKey` |
| `tab_keys` | `ffTabKeys` | `tabKeys` |
| `walkthrough_key` | `ffWalkthroughKey` | `walkthroughKey` |
| `walkthrough_keys` | `ffWalkthroughKeys` | `walkthroughKeys` |
| `walkthrough_controllers` | `ffWalkthroughControllers` | `walkthroughControllers` |
| `periodic_timers` | `ffPeriodicTimers` | `periodicTimers` |
| `run_widget_animation` | `ffRunWidgetAnimation` | `runWidgetAnimation` |
| `clear_query_cache` | `ffClearQueryCache` | `clearQueryCache` |
| `clear_query_cache_named` | `ffClearQueryCacheNamed` | `clearQueryCacheNamed` |
| `query_request_key` | `ffQueryRequestKey` | `queryRequestKey` |
| `query_path` | `ffQueryPath` | `queryPath` |
| `query_limit` | `ffQueryLimit` | `queryLimit` |
| `backend_stream` | `ffBackendStream` | `backendStream` |
| `backend_refreshes` | `ffBackendRefreshes` | `backendRefreshes` |
| `backend_configurations` | `ffBackendConfigurations` | `backendConfigurations` |
| `refresh_backend_request` | `ffRefreshBackendRequest` | `refreshBackendRequest` |
| `firestore_query` | `ffFirestoreQuery` | `firestoreQuery` |
| `supabase_query` | `ffSupabaseQuery` | `supabaseQuery` |
| `algolia_query` | `ffAlgoliaQuery` | `algoliaQuery` |
| `algolia_search` | `ffAlgoliaSearch` | `algoliaSearch` |
| `sqlite_read` | `ffSqliteRead` | `sqliteRead` |
| `listen_to_loaded_documents` | `ffListenToLoadedDocuments` | `listenToLoadedDocuments` |
| `document_references` | `ffDocumentReferences` | `documentReferences` |
| `upload_user_id` | `ffUploadUserId` | `uploadUserId` |
| `uploaded_file_urls` | `ffUploadedFileUrls` | `uploadedFileUrls` |
| `audio_recorder` | `ffAudioRecorder` | `appAudioRecorder` |
| `recorded_audio` | `ffRecordedAudio` | `lastRecordedAudio` |
| `radians_per_degree` | `ffRadiansPerDegree` | `radiansPerDegree` |
| `support_dir` | `flutter_flow` | `core` |
| `util_file` | `flutter_flow_util.dart` | `util.dart` |
| `theme_file` | `flutter_flow_theme.dart` | `app_theme.dart` |
| `widgets_file` | `flutter_flow_widgets.dart` | `widgets.dart` |
| `button_tab_bar_file` | `flutter_flow_button_tabbar.dart` | `widgets/full_button_tab_bar.dart` |
| `data_table_file` | `flutter_flow_data_table.dart` | `widgets/full_data_table.dart` |
| `styled_border_file` | `flutter_flow_styled_border.dart` | `widgets/full_styled_border.dart` |
| `focusable_action_detector_file` | `flutter_flow_focusable_action_detector.dart` | `widgets/full_focus_indicator.dart` |
| `expanded_image_view_file` | `flutter_flow_expanded_image_view.dart` | `widgets/full_expanded_image_view.dart` |
| `chat_manager_file` | `flutter_flow_chat_manager.dart` | `chat_manager.dart` |
| `builtin_enums_file` | `ff_builtin_enums.dart` | `list_scroll_direction.dart` |
| `page_suffix` | `Widget` | `(vide)` |
| `page_file_suffix` | `_widget` | `(vide)` |
| `component_suffix` | `Widget` | `(vide)` |
| `component_file_suffix` | `_widget` | `(vide)` |
| `private_prefix` | `_ff` | `_` |
| `persist_prefix` | `ff_` | `(vide)` |
| `brightness_define` | `FF_BRIGHTNESS` | `APP_BRIGHTNESS` |
| `product` | `FlutterFlow` | `FullApp` |

## Phase 5 · Le code personnalisé suit

**But :** les custom actions, fonctions et widgets existants fonctionnent avec la sortie propre, sans retouche à la
main.

**Pour l'utilisateur :** rien à faire. Ses anciens projets s'exportent en style standard.

- ☑ Réécriture automatique des anciens noms dans le code personnalisé, d'après la table de la phase 2
  (`FFAppState()` → `AppState.instance`, `FlutterFlowTheme.of(context)` → son équivalent, chemins d'import), et des
  formes des lots 4b à 4e (`src/codegen/custom_rewrite.rs`, détail plus bas).
- ☑ Elle lit le Dart mot par mot : rien n'est changé dans une chaîne de texte ou un commentaire.
- ☑ Elle s'applique à l'import d'un projet FlutterFlow et à l'ouverture d'un ancien projet (étape de format 5 → 6,
  `model::project_from_value`) ; ce qu'elle a changé est montré une fois, et Annuler remet l'ancien code.
- ☑ Un appel qu'elle ne sait pas traduire avec certitude n'est pas modifié : c'est un diagnostic situé (fichier,
  ligne, quoi écrire à la place), dans l'éditeur du code et pour l'IA (`get_diagnostics`, `--check-project`).
- ☑ Les modèles de code proposés à la création d'une custom action, d'une fonction ou d'un widget, et les
  instructions données à l'IA sur le code personnalisé, utilisent les noms standards.
- ☑ Tant que le style FlutterFlow existe, son export redit le code personnalisé avec les noms de FlutterFlow
  (réécriture inverse, exacte) : T5 FlutterFlow identique à l'octet.

**Terminé quand :** VocoStar, avec ses custom actions, est exporté en style standard, compile et tourne.

### Mesures et preuves (mabzawork, Flutter 3.38.9, deux autres agents compilaient en même temps)

- VocoStar (format 5) ouvert : **36 fichiers sur 37 réécrits, 284 changements** — `FFAppState()` → `AppState.instance`
  (107), `FFAppConstants` → `AppConstants` (20), `FlutterFlowTheme.of(…)` → `context.appColors` / `appTextStyles` /
  `AppThemeNames` (20), imports `/flutter_flow/` → `/core/` (137) ; **aucun nom restant** (aucun diagnostic) ; relu
  après enregistrement, le projet garde ses custom actions avec les nouveaux noms et ne réécrit plus rien
  (`an_older_project_opens_with_the_standard_names_once`). medica : DemoField (`FFAppState()`), aucun reste.
- T5 : **les deux styles identiques à l'octet** à leurs références, sans les refaire (la réécriture standard donne le
  même code que la réécriture à l'export ; la réécriture inverse redonne exactement l'ancien code), analyse sans
  erreur du générateur ni compte en hausse.
- `CODE_STYLE=standard golden/build_web.sh` : vocostar OK (101 s), custom_sample OK (53 s), tasks échoue seulement sur
  sa ligne fautive volontaire et compile sans elle (50 s).
- Vérification de la phase 3 (`--check-custom-code … --code-style standard|flutterflow --force`) : vocostar 0
  erreur (10,5 s à froid / 6,5 s), custom_sample 0, medica 0, tasks ses 5 erreurs de la ligne 8 seulement, dans les
  deux styles ; `a_type_error_in_a_custom_action_is_found_without_run` réussi.
- Bouton : un projet d'essai (tiny + un widget avec deux `FFButtonWidget`) — le bouton sans `await` devient un
  `ElevatedButton.icon` avec son style et compile (`flutter analyze` : 0 erreur, standard et FlutterFlow) ; celui
  dont la roue peut se voir reste et a son diagnostic (en standard il ne compile pas, comme avant la phase).

### Comment la réécriture décide (décisions, 19/11, branche `code-propre/phase-5-code-perso`)

**Où.** `codegen::custom_rewrite` : `to_standard` (FlutterFlow → standard, avec la liste de ce qui change),
`to_flutterflow` (l'inverse, pour l'export en style FlutterFlow), `leftovers` (les anciens noms restants et quoi
écrire). Le code personnalisé du projet est donc toujours en noms standards, quel que soit le style d'export.

- **Ouverture d'un ancien projet : format 6.** `PROJECT_FORMAT` passe à 6. L'étape a besoin du projet entier (couleurs
  et styles du thème, textes et leurs noms, classes des pages et composants) : elle tourne dans
  `model::project_from_value`, une fois le projet lu, au lieu de travailler sur le JSON comme les étapes 2 → 5. Elle
  ne touche que le Dart (pas les Cloud Functions ni les Edge Functions).
- **Import FlutterFlow** (`ff_import::project_from_at`, archive écrite par FullApp comprise) : la même réécriture à
  la fin de l'import ; le compte rendu (`Report::code_rewrites`) le dit (message de l'import, `--read-flutterflow`,
  `--flutterflow-to-project`).
- **Montré une fois, annulable.** Ce qui a changé (fichier par fichier : « `FFAppState()` → `AppState.instance` (12) »)
  et le code d'avant sont gardés dans le projet (`Project::code_rewrites`, écrit dans le fichier tant que l'éditeur ne
  l'a pas montré). `FlowApp::open_project` le retire, met le projet avec l'ancien code dans Annuler et ouvre une
  fenêtre (« Keep the new names » / « Undo ») ; le projet est enregistré sans. Une version enregistrée avant la
  réécriture (Versions) est un fichier de format 5 : restaurée, elle est réécrite et le dit de la même façon (sans le
  bouton Undo de la fenêtre : Edit › Undo annule la restauration, et l'ancien code reste dans la version).
- **Les formes (lots 4b à 4e), avec certitude seulement :**
  - `FFAppState()` → `AppState.instance` ; `FFAppState` seul (`context.watch<FFAppState>()`) → `AppState`.
  - `FlutterFlowTheme.of(ctx).x` → `ctx.appColors.x` (une couleur du thème) ou `ctx.appTextStyles.x` (un style) ;
    `.xFamily` et le thème gardé dans une variable (`final theme = FlutterFlowTheme.of(context);`) →
    `AppThemeNames.of(ctx)`, ce que l'export standard écrivait déjà (l'étape du thème l'ajoute au fichier du thème
    dès que du code le lit) ; un autre membre reste, avec un diagnostic.
  - `FFLocalizations.of(ctx).getText('clé')` d'un texte du projet sans variable → `AppLocalizations.of(ctx)!.nom`
    (le nom du lot 4d) ; `.languageCode` → `.localeName` ; `FFLocalizations.localeNotifier`… → `AppLanguage` ; le
    reste (un texte absent, des variables, le délégué) reste, avec un diagnostic.
  - `FFButtonWidget(…, options: FFButtonOptions(…))` → le `SizedBox` › `ElevatedButton` / `ElevatedButton.icon` du
    générateur (lot 4e), avec `ElevatedButton.styleFrom(…)` et `.copyWith(…)` pour le survol, **quand la roue ne peut
    pas se voir** (`showLoadingIndicator: false`, `onPressed` nul ou sans `await`). Sinon il reste, avec un
    diagnostic : le `FullButton` du style standard n'existe pas dans le style FlutterFlow, qui ne compilerait plus.
  - Les classes et aides de la table (`FFAppConstants` → `AppConstants`, `ffLatLngOf` → `latLngOf`,
    `FlutterFlowIconButton` → `FullIconButton`…), les classes des pages et composants (`HomePageWidget` →
    `HomePage`), les imports (`'/flutter_flow/flutter_flow_util.dart'` → `'/core/util.dart'`, `../../flutter_flow/`
    aussi, jamais un chemin de paquet ni `/backend/core/…`).
  - **Un nom que le code personnalisé déclare lui-même** (une fonction personnalisée `formatDate`) n'est jamais
    renommé, ni le nom FlutterFlow qui deviendrait le sien.
  - Le commentaire `// Automatic FlutterFlow imports` reste dans le projet (c'est un commentaire) ; l'export standard
    le dit « FullApp » comme avant.
- **Le code des deux styles : réécriture inverse à l'export FlutterFlow** (`sources::code_in_style`). Exacte pour
  toutes les formes que `to_standard` écrit (sauf le bouton : `ElevatedButton` est du Flutter dans les deux styles),
  vérifiée sur tout le code personnalisé des projets de test (`the_test_projects_go_there_and_back`) et par T5. Pas
  de fichier-pont : `AppState.instance` et `context.appColors` n'ont pas d'équivalent par `typedef` (Dart n'a pas de
  membre statique d'extension), et un fichier en plus aurait changé la référence FlutterFlow.
- **Diagnostics.** `leftovers` relève, dans le code seulement, chaque nom de FlutterFlow restant et chaque import
  `/flutter_flow/` : avertissement (n'empêche pas l'export) « lib/custom_code/widgets/demo_field.dart:12: `FFAppState`
  is FlutterFlow's name: write `AppState.instance` … », dans la liste des diagnostics (cliquable, phase 3), au-dessus
  du code dans l'éditeur (à la ligne, pendant la frappe) et pour l'IA. Relu seulement quand le code change (la barre
  du bas demande les diagnostics à chaque image).
- **Modèles et IA.** Les modèles d'une nouvelle action, fonction ou widget (`custom::new_original`, le code de
  « View Boilerplate », les imports d'une fonction) prennent la table standard quel que soit le style. L'IA lit les
  noms à écrire dans `get_project` (« Custom code … is standard Flutter whatever the style: … ») et dans
  `fullapp/README.md` (`custom_code[]`).
- **L'autre Dart que l'utilisateur édite** : la section `main()` de `lib/main.dart` déverrouillée dans le File
  Explorer suit la même règle (réécrite à l'ouverture, redite en noms FlutterFlow par l'export FlutterFlow, ses
  restes dans les diagnostics, l'instantané pris au déverrouillage en noms standards). Les autres fichiers du File
  Explorer (manifestes, Gradle, plist, Swift, Kotlin) ne sont pas du Dart de l'app.
- **Lignes des erreurs d'analyse** (phase 3) : en style standard, l'export retire les imports inutiles et en ajoute
  (lots 4a, 4f-4g), et la ligne d'une erreur ne tombait plus sur la bonne ligne de l'éditeur. `sources::line_origins`
  retrouve chaque ligne exportée dans le code du projet.

## Phase 6 · La bascule et le renommage

**But :** la sortie propre devient la seule, et le produit prend son nom.

**Pour l'utilisateur :** le logiciel s'appelle FullApp ; l'export n'a plus de choix de style.

- ☑ La sortie propre est la seule ; les références T5 sont refaites une fois, avec la décision écrite (19/11, branche
  `code-propre/phase-6-bascule` : voir « Phase 6, la bascule » ci-dessous).
- ☑ L'ancienne sortie et les fichiers `flutter_flow_*.dart` embarqués sont supprimés.
- ☑ Recherche finale : aucun `FF…`, `ff…`, `FlutterFlow…` ni `flutter_flow…` dans le code exporté des 11 projets, hors
  des exceptions justifiées (test `codegen::tests::the_exported_code_has_no_earlier_name`, à chaque `cargo test`).
- ☑ Le produit : nom du programme, titres de fenêtres, icône, dossier de réglages (avec reprise des réglages
  existants), noms des outils MCP, textes d'aide, `AGENTS.md` (19/11, branche `code-propre/phase-6-fullapp` : voir
  « Phase 6, partie produit » ci-dessous).
- ☑ Les instructions données à l'IA (`src/dsl/README.md`, FORMATS.md, get_formats, get_schema, `ai_builder`, modèles
  de custom code) ne parlent que de la sortie standard et de ses noms.
- ☑ Le banc IA (T7) est repassé pour comparer avant et après : réussite, essais, temps, tokens (8 demandes de pages
  neuves ajoutées).

**Terminé quand :** la recherche finale ne trouve rien et toutes les portes sont vertes.

### Phase 6, partie produit (faite le 19/11, branche `code-propre/phase-6-fullapp`, mabzawork)

Le logiciel s'appelle **FullApp** (fullapp.dev). Le nom, le site et les dossiers sont dans `src/brand.rs`.

- **Ce que voit la personne** : titre de la fenêtre (`FullApp`), fenêtre de l'agent (`FullApp AI Agent`), aperçu Dart,
  accueil (page Resources : « Learn FullApp », Documentation → fullapp.dev/docs, Community → fullapp.dev/community,
  Desktop apps → fullapp.dev ; « Online at fullapp.dev »), les textes où « FlutterFlow Studio » désignait notre
  logiciel (modèles, widgets intégrés, réglages, déploiement, inspecteur, courbes d'animation, code personnalisé),
  messages d'erreur (« saved by a newer version of FullApp »), le nom des appels d'outils dans le chat
  (`FullApp · Add Page`). La marque en haut à gauche de l'éditeur et l'icône par défaut d'un projet étaient la marque
  de FlutterFlow (`\u{e9ba}` de sa police) : c'est maintenant celle de FullApp (`brand::paint_mark`).
- **Icône** : l'ancienne montrait le « F » de FlutterFlow (et l'initiale de l'ancien nom) : remplacée. Nouvelle
  marque : un écran fait de blocs, le premier sur toute la largeur (« Full »), deux tuiles dessous (« App »).
  `assets/icon/*.svg` → PNG 16 à 1024, `fullapp.icns`, `fullapp.ico`, les quatre icônes du Dock (`assets/dock/`, clair,
  sombre, bêta) par `cargo test write_the_icons -- --ignored` ; `assets/icon/fullapp.desktop` pour Linux ; icône et
  `app_id` `fullapp` de la fenêtre sous Linux et Windows. Le dépôt n'a pas de bundle macOS, de DMG ni d'installeur :
  le jour où il y en aura, ils prennent `fullapp.icns` / `fullapp.ico` et le nom `FullApp`.
- **Le programme** : paquet et binaire `fullapp` (Cargo.toml, `default-run`) ; golden/*.sh, run.py, agent_pages.py,
  README des bancs, AGENTS.md, MECHANICS.md, AUDIT.md (commandes) ; variables d'environnement `FULLAPP_*` (bancs et
  tests).
- **Les données** (`src/brand.rs`) :

  | Quoi | Où |
  |---|---|
  | projets sur Mac, SDK Flutter téléchargés, vérifications | `~/Library/Application Support/FullApp/` |
  | projets hors Mac | `~/.fullapp/` |
  | polices, assets FlutterFlow | `~/Library/Caches/fullapp/` |
  | code de Local Run et de l'agent | `~/FullApp Projects/<paquet>/` |
  | réglages eframe (`app.ron`) | `Application Support/FullApp`, `~/.local/share/fullapp`, `%APPDATA%\FullApp` |
  | clé des réglages de la fenêtre de l'agent | `fullapp.agent_window_decorations` |
  | dans un dossier de code | `fullapp/` (projet de l'agent, `dsl/`, `skills/`) et `.fullapp/` (`generated.json`, `owner`…) |
  | archive exportée | clé `fullappFormat` |

  La reprise des données de l'ancien nom au lancement, la lecture des fichiers écrits par les versions d'avant
  (anciennes instructions de l'agent, anciens marqueurs des fichiers natifs, ancienne clé d'archive, ancien dossier
  d'agent) et les alias (binaire, serveur MCP) ont été retirés le 20/11 : voir « Plus aucune trace de l'ancien nom ».
  FullApp ne range aucune clé dans le trousseau (il y lit seulement celle de Claude Code). Une partie de AGENTS.md /
  CLAUDE.md / GEMINI.md écrite par FullApp est retrouvée par ses lignes repères et réécrite, les notes de la personne
  gardées. Tests : `brand::tests`, `ai_builder::tests::instructions_follow_fullapp_and_keep_the_persons_notes`.
- **L'IA** : serveur MCP `fullapp` (celui de FlutterFlow s'appelle `flutterflow_ai`) ; règle par défaut
  `mcp(fullapp/*)`. Les noms des outils sont ceux des opérations de l'original.
- **Le code exporté** : `Names::STANDARD.product` est `FullApp` ; les marqueurs des fichiers natifs disent
  `FULLAPP FILE SETTINGS` ; la base SQLite copiée sur l'appareil s'appelle `app.db` (copie en lecture seule de
  `assets/database.db`, rien n'est perdu). Références T5 refaites pour ces deux raisons seulement.
- **Aucun fichier du dépôt ne dit l'ancien nom** : `brand::tests::no_file_says_the_earlier_name` lit chaque fichier
  suivi par git, sans exception, et refuse aussi « FlutterFlow Studio » pour notre logiciel dans `src/` ;
  `brand::tests::what_is_written_for_the_person_and_the_agent_has_no_earlier_name` vérifie qu'un dossier de tour
  d'agent (code exporté compris) et les références T5 ne le disent pas non plus.
- **Ce que fait la personne sur le Mac** : refaire les captures qui montrent le nom ou la marque : l'audit
  (`./target/debug/fullapp --audit shots/audit` : marque en haut à gauche de l'éditeur, accueil, page Resources,
  icône par défaut des projets, titre de fenêtre), `--screenshot`, les captures du banc des panneaux qui montrent la
  barre du haut, et vérifier l'icône du Dock (clair, sombre). Les références T6 (`golden/canvas/`) et du banc des pages
  (`golden/pages/`) ne montrent pas le nom du produit (sauf le code-barres `barcode/code128_text` de T6, voir « Plus
  aucune trace de l'ancien nom »).
- **Décisions laissées simples** : les liens « Docs » des réglages restent vers docs.flutterflow.io (ils documentent
  les mêmes fonctions ; fullapp.dev n'a pas encore ces pages) ; la valeur par défaut d'un Barcode restait
  `https://flutterflow.io/` (celle de l'original ; un ancien projet sans valeur garde son rendu ; changée par la bascule :
  `https://fullapp.dev` pour un nouveau, format 7) ; le style d'export
  « FlutterFlow » garde son nom (il désigne la sortie de l'original, supprimée par la bascule de cette phase).

### Plus aucune trace de l'ancien nom (20/11, mabzawork ; la branche porte l'ancien nom, elle n'est pas dans le dépôt)

Le titre ne dit pas l'ancien nom : sinon cette section serait elle-même une trace. Aucun fichier suivi par git ne le
dit plus, sous aucune forme (casse ignorée, mots collés ou séparés par une espace, `_` ou `-`) ;
`brand::tests::no_file_says_the_earlier_name` le vérifie à chaque `cargo test`, sans liste d'exceptions (le motif y
est assemblé de deux morceaux pour que le test ne se signale pas lui-même). FlutterFlow garde son nom là où il désigne
l'original (import, comparaisons, nom `flutterflow_ai` de son serveur MCP).

- **Code de compatibilité retiré en entier** (la personne convertit elle-même ses données sur ses deux machines avant
  la fusion) : reprise des données au lancement (`brand::migrate_user_data`, dossiers, liens, chemins et clé de
  `app.ron`), renommage des dossiers de code (`brand::migrate_folder`), binaire alias (`src/bin_earlier_name.rs` et son
  `[[bin]]`), anciennes instructions de l'agent (texte d'avant les fichiers Dart, anciennes lignes repères, ancienne
  aide `flutter analyze` après chaque modification), anciens marqueurs des fichiers natifs (permissions, gestionnaires
  du Podfile, AdMob, `FILE SETTINGS`), ancienne clé d'archive, ancien dossier d'agent lu par `--check-dart`, alias
  `flutterflow_ai` du serveur MCP (`mcp::OLD_SERVER`, `ai_builder::mcp_alias`). Le message de chaque tour disait encore
  « the flutterflow_ai tools » : il dit « the fullapp MCP tools ». `brand.rs` n'a plus que les dossiers d'aujourd'hui ;
  le cache des polices passe par `brand::cache_dir`.
- **Données de test** : codes-barres `FullApp-128` (T6, cas `barcode/code128_text`) et `FULLAPP-42` (état
  `R-edit-barcode` du banc des panneaux) ; projet FlutterFlow de test « FullApp chasse bugs » → `full_app_chasse_bugs` ;
  règles d'IA de `rendez_vous` (`golden/projects/` et `golden/format3/`, changées pareil) : `mcp(fullapp/*)` et la
  commande `fullapp`. Aucune référence T5 ni T4 ne change (les règles d'IA ne sont pas exportées).
- **Documentation et historique** : l'ancien nom remplacé par FullApp partout, y compris dans les noms d'alors
  (variable `FULLAPP_EXACT_CANVAS`, binaire `fullapp`, dossiers `fullapp/`, `.fullapp/`, chemins des projets
  enregistrés par le banc T7) : ces noms d'alors n'existent plus.
- **Test rendu indépendant de la machine** : `what_is_written_for_the_person_and_the_agent_has_no_earlier_name` ne
  regarde plus le chemin du programme ni du dossier du tour (sur mabzawork le dossier du worktree portait
  l'ancien nom, ce qui faisait échouer le test au départ, `b27b94d`, sans rapport avec FullApp).

**Hors du dépôt, à faire par la personne** : renommer le sous-dossier de `shots/chasse-bugs/` qui porte l'ancien nom (les
captures de FullApp) en `shots/chasse-bugs/fullapp/` (cité par `docs/chasse_bugs/RAPPORT.md`).

**Images du Mac à refaire** (pas refaites sous Linux, le Mac est la seule référence des pixels) :

- T6 : `golden/canvas/refs/barcode/code128_text.png` et `code128_text.boxes.json` (le texte du code-barres dessiné
  sous les barres : `scripts/t6_nouveaux_cas.sh 'barcode/code128_text'` sur le Mac, puis `T6_ONLY=barcode
  golden/canvas/run.sh --compare`). Jusque-là, ce cas de T6 diffère de sa référence.
- Banc des panneaux : la capture de l'état `R-edit-barcode` (`--audit … --panel-parity-only`, dans `shots/`) qui
  montre la valeur tapée `FULLAPP-42`.
- Aucune image du banc des pages (`golden/pages/`) ni de `golden/widget_parity/` ne montre le nom.

**Portes** (Linux, mabzawork) : `cargo test` 1325 réussis / 0 échec / 28 ignorés (T4 compris ; départ `b27b94d` : 2
échecs dus au chemin du worktree, voir plus haut) ; T5 identique à l'octet, analyse sans erreur du générateur ni
compte en hausse. Le banc des pages, T6 et `golden/widget_parity` n'ont pas été lancés (seuls des noms et des textes
changent) ; voir les images à refaire. Recherche finale
(`git ls-files -z | xargs -0 grep -il -E 'flow[ _-]?craft'`) : aucun fichier.

### Phase 6, la bascule (faite le 19/11, branche `code-propre/phase-6-bascule`, mabzawork)

**Un seul style.** `CodeStyle` et le réglage « Style du code » n'existent plus : ni dans Réglages › Environnement, ni
dans la visionneuse du code, ni en ligne de commande (`--code-style` est refusé avec un message qui le dit), ni pour
l'IA (`get_project` dit « Exported code: standard Flutter »). Le générateur, Local Run, l'aperçu Dart compilé, la
vérification du code personnalisé, le banc des pages et les scripts (`golden/export.sh`, `golden/build_web.sh`,
`golden/analyze.sh`) n'ont plus qu'une sortie. **Format 7** (`model::upgrade`) : la valeur `export.code_style` d'un
ancien projet est lue puis retirée ; test `widgets::barcode::tests::an_older_barcode_keeps_its_value_and_the_code_style_is_dropped`.

**L'ancienne sortie est retirée de `src/` :**

- les branches FlutterFlow du générateur (`g.standard()`, `is_standard()` : 35 endroits) : thème `FlutterFlowTheme`
  à une classe par mode, `context.watch<…>()` des pages, `MyApp` à état, catalogue JSON des traductions
  (`LOCALIZATION`) et `.arb` à clés `txt_…`, `FFButtonWidget` / `FlutterFlowIconButton` / `ToggleIcon` /
  `FlutterFlowDropDown` écrits pour chaque widget (`button::options` retiré), `safeSetState` après chaque mise à jour
  de l'état ;
- la réécriture inverse vers les noms FlutterFlow (`custom_rewrite::to_flutterflow`, `flutterflow_words`) et
  `sources::code_in_style` (devenu `exported_custom_code`) ;
- les jetons `«flutterflow:…»` / `«standard:…»` de `Names::apply` ;
- les fichiers Dart embarqués portent le nom de leur fichier exporté : `src/full_button_tab_bar.dart`,
  `full_data_table.dart`, `full_focus_indicator.dart`, `full_styled_border.dart`, `list_scroll_direction.dart`
  (étaient `flutter_flow_*.dart`, `ff_builtin_enums.dart`) ; `WIDGETS_BODY` est écrit directement dans sa forme exportée
  (le bouton à roue `«button»`, le RadioButton dans un `RadioGroup`) : l'ancien `ToggleIcon`, l'ancien RadioButton et
  les remplacements faits à chaque export disparaissent ; l'ancien bouton n'est plus que celui du Place Picker
  (`PLACE_PICKER_BUTTON`) ;
- Local Run ne passe plus que `--dart-define=APP_BRIGHTNESS`.

`Names::FLUTTERFLOW` reste, **en lecture seule** (en-tête de `src/codegen/names.rs`) : la réécriture du code
personnalisé des anciens projets et des projets FlutterFlow (`custom_rewrite`, `standard::custom_code`), l'import
FlutterFlow, la clé `ff_<nom>` relue des apps déjà installées (plus bas), et le test des noms.

**Les références T5 (décision).** `golden/code_standard/` et `golden/analyze_standard/` sont devenues `golden/code/`
et `golden/analyze/` (l'ancienne sortie FlutterFlow est supprimée), puis refaites une fois pour cette phase.
**Raison :** une seule sortie, une seule référence ; la garder sous l'ancien nom `_standard` aurait laissé croire qu'il
en existe une autre. Avant de la refaire, la bascule seule a été vérifiée **identique à l'octet** à l'ancienne
référence standard sur les 11 projets, sauf le Barcode neuf de `kitchen_sink` (`https://fullapp.dev`, plus bas). Les
changements de la référence viennent ensuite des corrections d'analyse ci-dessous et du commentaire des anciennes clés (46 fichiers, +312 / −254 lignes).

**Zéro relevé d'analyse venant du générateur.** Corrigé à la source (le générateur ou une étape de `standard::finish`) :

| Relevé (lot 4i) | Avant | Après | Correction |
|---|---:|---:|---|
| `use_build_context_synchronously` | 88 | 0 | `if (!context.mounted) return;` après un `await`, avant chaque usage de `context` (étape `standard_mounted`, plus bas) |
| `unnecessary_brace_in_string_interps` | 29 | 0 | `'Bearer $token'` (étape `standard_lints`) |
| `deprecated_member_use` | 18 | 0 | `WidgetStateProperty` (était `MaterialStateProperty`), `activeThumbColor` du Switch, `withAlpha(64)` / `withAlpha(115)` (= `withOpacity(0.25 / 0.45)` à l'octet), `SemanticsService.sendAnnouncement(View.of(context), …)`, `publishableKey` de Supabase (`supabase_flutter: ^2.16.0`), `getLargeAnchoredAdaptiveBannerAdSizeWithOrientation` d'AdMob, icônes Font Awesome renommées (`src/fa_renamed.rs`, 715 alias du paquet 11.0.0, `scripts/fa_renamed.py`) |
| `non_constant_identifier_names` | 13 | 0 | `vAppBoard` (était `v_appBoard`, nom donné par l'import FlutterFlow aux variables d'une Code Expression) |
| `curly_braces_in_flow_control_structures` | 5 | 0 | accolades dans `queries.dart` |
| `avoid_init_to_null` | 5 | 0 | `dynamic chat;` |
| `unnecessary_string_interpolations` | 3 | 0 | une fonction qui rend un `String` est écrite telle quelle ; `actionResult.toString()` pour une sortie d'action seule dans un texte |
| `prefer_interpolation_to_compose_strings` | 3 | 0 | lien de la page en interpolation, flux SSE |
| `no_leading_underscores_for_local_identifiers` | 3 | 0 | `localAuth`, `greetingResponse` |
| `unnecessary_getters_setters`, `prefer_initializing_formals` | 2 | 0 | un champ de structure sans valeur par défaut est public (`DateTime? date;`, `this.date`) |
| `type_literal_in_constant_pattern` | 2 | 0 | `if (T == TaskStatus)` dans `deserializeEnum` |
| `avoid_unnecessary_containers`, `unnecessary_import`, `empty_catches`, `avoid_print` | 5 | 0 | Expandable sans `Container` vide, `util.dart` sans `widgets.dart`, `catch (_)`, `debugPrint` |

Comptes de `golden/analyze/` (Flutter 3.38.9, 11 projets) : **erreurs 5 → 5, avertissements 56 → 56, infos 211 → 35**.
Ce qui reste, par cause : *erreurs* (5) : la ligne fautive voulue du code personnalisé de `tasks` (`è¨olpèok`) ;
*avertissements* (56) : médias absents de `--generate` (`asset_does_not_exist` 15 : ai_small 1, medica 5,
online_actions 1, vocostar 8), code personnalisé de VocoStar (40 : `undefined_hidden_name` 24,
`dead_null_aware_expression` 6, `unnecessary_cast` 3, `invalid_use_of_protected_member` 2,
`invalid_use_of_visible_for_testing_member` 2, `invalid_null_aware_operator`, `null_argument_to_non_null_type`,
`unused_local_variable`), code personnalisé de `tasks` (`dead_code`) ; *infos* (35) : toutes dans le code personnalisé
de VocoStar (`curly_braces_in_flow_control_structures` 10, `deprecated_member_use` 10, `avoid_print` 6,
`no_leading_underscores_for_local_identifiers` 4, `use_super_parameters` 2, et 3 autres). Aucune ne vient du
générateur (relevé fichier par fichier : tout hors de `lib/custom_code/` est à zéro, sauf les médias).

**La garde `context.mounted` (décisions).** `src/codegen/standard_mounted.rs` lit le Dart en jetons, corps de fonction
`async` par corps : il suit les instructions dans l'ordre, sait quand un `await` a pu tourner depuis le début ou la
dernière garde, et met la garde avant la première instruction qui relit `context` (dans la condition d'un `if`, l'en-tête
d'une boucle, un bloc). Les branches d'un `if` partent de ce qui a tourné avant lui ; le `catch` / `finally` d'un `try`
de son `try` ; une boucle dont le corps attend attend avant de recommencer ; une closure `async` passée après un `await`
reçoit sa garde au début. La garde rend ce que la fonction rend (`return;`, `return null;` pour `Future<T?>`, rien
d'écrit pour une fonction qui rend une autre valeur) ; dans un `finally`, qui ne peut pas rendre, l'instruction est
gardée (`if (context.mounted) …;`) ; dans une méthode de State sans paramètre `context` (`initState`), la garde est
`if (!mounted) return;`, celle que la règle demande là. Un commentaire collé à l'instruction (`// ignore: …`) reste
dessus. **Comportement vérifié dans Flutter** (`golden/widget_parity/test/mounted_guard_test.dart`) : une action dont
la page est fermée pendant son `await` lève sans la garde « Looking up a deactivated widget's ancestor is unsafe » ;
avec la garde elle s'arrête là, sans erreur. Le code personnalisé n'est pas touché.

**Recherche finale.** `codegen::tests::the_exported_code_has_no_earlier_name` génère les 11 projets (`all_files`, chemins
compris) et cherche `FF[A-Z][a-z]…`, `ff[A-Z_]…`, `_ff…`, `flutter_flow` / `flutterflow` et l'ancien nom du produit,
sans tenir compte de la casse pour les deux derniers. **Résultat : vide**, hors de ces exceptions, chacune nommée dans le
test avec sa raison :

| Exception | Où | Pourquoi |
|---|---|---|
| `flutterflow_colorpicker`, `showFFColorPicker` | pubspec, `widgets.dart`, actions | un paquet de pub.dev et sa fonction |
| `github.com/FlutterFlow/…` | pubspec (kitchen_sink, rendez_vous) | dépôts des paquets que FlutterFlow maintient (lecteur audio, scanner) |
| `flutterflowcors.cloudfunctions.net` | lecteur PDF | proxys CORS, service extérieur |
| `FlutterFlow \| Partner Integration` | `functions/onesignal.js` | en-tête que OneSignal demande |
| « modified by FlutterFlow, Inc. » | `lib/core/languages.dart` | avis de licence |
| `prefs.get('ff_<nom>')`, `_secureStorage.read(key: 'ff_<nom>')`, `'ff_language'` | `app_state.dart`, `internationalization.dart` | clés sous lesquelles une app déjà installée (exportée avant, ou par FlutterFlow : VocoStar) a enregistré ses valeurs ; relues seulement si la nouvelle est absente, avec un commentaire dans le code exporté (données des utilisateurs de l'app) |
| `ff_push_notifications` | notifications push | collection Firestore du backend (données) |
| `assets/files/ff_c_j_u_…json` | vocostar | nom d'un média de la personne |
| `data: 'https://flutterflow.io/'` | ai_small | valeur du Barcode d'un projet d'avant (donnée de la personne, format 7) |
| commentaires de `lib/custom_code/` | vocostar | texte écrit par la personne |

**Barcode (décision).** Un nouveau Barcode prend `https://fullapp.dev` ; un Barcode d'un projet de format 6 ou moins
qui montrait l'ancienne valeur par défaut la garde, écrite dans son propre réglage (`barcode::upgrade_to_format_7`) :
son rendu ne change pas. Références T4 du panneau Barcode (`golden/panels/barcode/*.txt`) : le texte de la valeur
remplacé à la main (seule ligne qui change).

**Textes pour l'IA.** `get_project` ne parle plus de style ; les descriptions de `get_schema` disent ce qui est exporté
(`ElevatedButton` dans un `SizedBox`, `Material › InkWell`, `DropdownButtonFormField`, `IconButton`) au lieu de
`FullButton` / `FullIconButton` / `FullDropDown`, qui ne servent plus que dans leurs cas ; les instructions du code
personnalisé (`ai_builder`, « standard Flutter, as the exported app is ») et le modèle d'une nouvelle action ;
FORMATS.md ne nomme plus la Code Expression « de FlutterFlow ». `dsl/README.md` ne parlait déjà que de Flutter.

**Tests.** Les ~240 tests qui comparaient du code au style FlutterFlow comparent la sortie standard : noms de la table,
`appState.x` dans les actions (lot 4b), formes des widgets du lot 4e. Ceux qui vérifient le code d'un widget tel que
`Gen` l'écrit utilisent `codegen::widgets_page_file` / `widgets_component_file` (la page sans les règles du lot 4i :
sans parties sorties ni `StatelessWidget`) ; les références `golden/widgets/` sont refaites
(`UPDATE_WIDGET_GOLDEN=1`, relu : noms, widgets du lot 4e, dépréciations). Les tests de `ff_import` et de
`custom_rewrite` gardent leurs entrées en noms FlutterFlow (ce qu'ils lisent).

**Comment le rendu a été vérifié (mabzawork, Linux) :**

1. *Banc des pages, l'app d'avant la bascule contre celle d'après* : avant toute modification (`cd13ce4`), le banc a
   été passé en style standard (`PAGES_CODE_STYLE=standard`) et ses images et relevés de boîtes gardés à part
   (`PAGES_REFS`, `flutter test --update-goldens`) ; puis repassé sur l'état final, même chose. **110 images et 110
   relevés de boîtes (et d'erreurs) identiques à l'octet** sur les 11 projets, iPhone et Pixel : ni la bascule, ni la
   garde `mounted`, ni les corrections d'analyse (Switch, couleurs du calendrier en `withAlpha`, Expandable sans
   `Container`, structures…) ne changent ce que l'app dessine.
2. *Le canevas* : le même banc dessine aussi chaque page avec le canevas, qui lisait jusqu'ici le code des widgets avec
   les noms FlutterFlow (le style par défaut des projets) et les lit maintenant avec les noms standards. **110 images et
   110 relevés de boîtes du canevas identiques à l'octet**, et le tableau des scores (`pages.md`) identique : le canevas
   ne change pas.
3. *`golden/widget_parity/`* : 60 états sur 60 identiques au pixel (inchangé), plus le contrôle négatif et les deux
   tests de la garde `mounted` (63 tests).

**Compilation** (`golden/build_web.sh`, `flutter build web` en release, mabzawork, le banc T7 tournait en même temps) :
10 projets sur 11 OK (ai_small 43 s, custom_sample 61 s, kitchen_sink 80 s, medica 41 s, online_actions 105 s,
rendez_vous 59 s, sample 54 s, tiny 51 s, travel_app 40 s, vocostar 81 s) ; `tasks` échoue seulement sur la ligne
fautive voulue de son code personnalisé (`è¨olpèok`) et compile sans elle (42 s). 11 min 22 s en tout. Vérification du
code personnalisé (phase 3) : `a_type_error_in_a_custom_action_is_found_without_run` réussi (7,9 s) ;
`--check-custom-code … --force` : vocostar 0 erreur (6,1 s), medica 0, custom_sample 0, tasks ses 5 erreurs de la
ligne 8. `flutter build apk` n'a pas été lancé (pas de SDK Android sur mabzawork).

**Banc T7** ([détail](golden/agent_bench/results/2026-11-19-phase6-bascule.md)). 8 demandes de pages neuves ajoutées
(25 à 32 : profil, réservation, statistiques, contact, FAQ, écrans d'accueil, abonnement, paramètres). Deux passages
complets de l'état final (F1, F2), et deux passages du départ de la bascule (`cd13ce4`) sur les 8 nouvelles (B1, B2) ;
notés à la main (2/1/0) par deux relecteurs à l'aveugle. `run.py` corrigé : il n'autorisait plus les outils du serveur
MCP depuis qu'il s'appelle `fullapp`.

| | réussite | refus FullApp | refus de permission | appels | durée | tokens entrée / sortie | coût |
|---|---|---|---|---|---|---|---|
| 1–24, arrivée phase 0 bis (C · D) | 45 · 47 / 48 | 2 · 2 | 3 · 3 | 337 · 328 | 1 473 · 1 483 s | 13,46 · 13,60 M / 108 · 105 k | 22,6 · 21,9 $ |
| 1–24, bascule (F1 · F2) | **47 · 47 / 48** | 2 · 0 | 2 · 0 | 304 · 345 | 1 443 · 1 544 s | 13,68 · 14,81 M / 104 · 111 k | 21,5 · 23,3 $ |
| 25–32, départ (B1 · B2) | 15 · 16 / 16 | 4 · 4 | 1 · 2 | 151 · 123 | 648 · 674 s | 5,69 · 5,51 M / 49 · 53 k | 9,6 · 9,4 $ |
| 25–32, bascule (F1 · F2) | **16 · 16 / 16** | 4 · 1 | 1 · 0 | 133 · 109 | 708 · 559 s | 6,09 · 5,26 M / 53 · 43 k | 10,4 · 8,6 $ |

En moyenne, sur les 24 premières : réussite 46 → 47 / 48, refus 2 → 1, refus de permission 3 → 1, durée +1 %, tokens
d'entrée +5 %, de sortie +1 %, coût égal. Sur les pages neuves : réussite 15,5 → 16 / 16, refus 4 → 2,5, appels −12 %,
durée −4 %, tokens d'entrée +1 %, de sortie −6 %, coût égal. La bascule ne touche pas ce que l'agent lit pour écrire
les pages (format, outils, instructions : ceux de la phase 0 bis) ; le banc ne montre pas de recul, et les écarts
restent du niveau du bruit d'un passage à l'autre. Les refus des pages neuves viennent d'arguments devinés sur le kind
du builder (`CircleImage(image:)`, `Expandable(borderRadius:)`, `ListTile(leadingIconColor:)`) et de « Log Out » sans
authentification, chacun corrigé au premier essai suivant. Relevé par un relecteur (départ, n° 26) : une liaison écrite
sous une clé que le widget n'a pas (`'title'` sur une ListTile) est acceptée sans un mot ; à refuser au lecteur.

**Pour l'agent suivant (écrire directement la forme standard ; fait : voir « Phase 6c » ci-dessous).** Ce que le générateur écrit encore dans l'ancienne forme,
que les étapes de `standard::finish` traduisent : `AppState().x` (étape `standard_state` → `context.select` /
`appState.x` / `AppState.instance`), `AppTheme.of(context).x` (`standard_theme` → `context.appColors` /
`appTextStyles`), `AppLocalizations.of(context).getText('txt_…', …)` (`standard_l10n`), les champs privés `_ffValues`,
`_ffFocus`… (`rename_private_fields`, préfixe `Names::FLUTTERFLOW.private_prefix` : 34 noms, surtout
`widgets/*.rs`, `variable_sources.rs`, `actions.rs`, `codegen/page.rs`, `widget_rules.rs`, et `src/*.dart`), les imports
de toutes les pages (élagués par `prune_imports`), les gros fichiers `widgets.dart` / `variable_sources.dart`
(`split_support`), et sans `const` (`standard_const`). Le canevas lit ces formes dans le code des widgets :
`layout::style::dart_color` / `dart_span` (préfixe `«theme».of(context).`), `layout::forms::Dart::parse` sur
`code(&Gen::new(project), n)` (checkbox, switch, radio, choice_chips, count_controller, credit_card_form, signature,
pin_code, rating_bar, static_map, embed) et `drop_down::full_code` pour tout DropDown ; il ne lit ni `standard::finish`
ni `widget_rules`. Les deux nouvelles étapes de cette phase (`standard_mounted`, `standard_lints`) travaillent sur le
texte final et ne gêneront pas ce chantier. Les tests qui veulent le code d'un widget sans les règles du lot 4i
passent par `widgets_page_file`.

### Phase 6c · Le générateur écrit la forme finale (faite le 19/11, branche `code-propre/phase-6-generateur`, mabzawork)

**But.** Depuis la bascule il n'y a plus qu'un style, mais le générateur écrivait encore la forme intermédiaire de la
phase 4 (`AppState().x`, `AppTheme.of(context).x`, `getText('txt_…', …)`, `_ffValues`) que des étapes de
`standard::finish` traduisaient mot à mot. Il écrit maintenant directement ce qui est exporté. **Refonte interne : le
code exporté n'a pas changé d'un octet** (T5 identique à chaque commit, référence jamais refaite).

**Ce qui est écrit directement** (un commit chacun, portes vertes à chacun) :

| Forme | Avant : écrite puis traduite par | Maintenant |
|---|---|---|
| Champs privés des State | `_ffValues`, `_ffFocus`… renommés par `rename_private_fields` | `_values`, `_focus`… écrits tels quels (45 fichiers de `src/`, Dart embarqué compris) ; **l'étape est supprimée** |
| Thème | `AppTheme.of(context).primary` → `standard_theme` | `context.appColors.primary`, `context.appTextStyles.bodyMedium` (`codegen::theme_color`, `codegen::style`) ; l'aide du chat écrit `AppThemeNames.of(context)` |
| État de l'app | `AppState().x` partout → `flow_reads_state_once` (dans `Gen::actions`, sur le texte du flot), `select_in_build`, `instance_elsewhere` | selon l'endroit où va le code (`codegen::state_access`) : `appState.x` dans un flot d'actions, avec `final appState = context.read<AppState>();` en tête quand il l'a lu ; `AppState.instance.x` ailleurs ; dans un build, voir la décision plus bas |
| Traductions | `AppLocalizations.of(context).getText('txt_…', fallback: …, variables: {…})`, `AppLocalizations.localeNotifier`… → `standard_l10n` | `AppLocalizations.of(context)!.nom`, ou `.nom(args)` (l'appel construit par `dart::Call`), `.localeName` ; la langue `AppLanguage.x` |

**Le canevas lit la forme exportée.** `layout::style::dart_color` lit `context.appColors.<nom>`, `dart_span`
`context.appTextStyles.<nom>.override(…)`, `layout::forms::dart_shown` `AppLocalizations.of(context)!.<nom>` : le texte
du projet de ce nom (`localization::text_named`), passé par les mêmes fonctions qu'avant (`custom::string_dart`, puis
`preview_text`). Le code d'un widget seul (`Gen::new`, hors d'une page : ce que le canevas lit) dit l'état
`AppState.instance.x` (avant `AppState().x`) ; aucun lecteur du canevas ne regarde cette forme. Vérifié : sorties du
canevas (images et boîtes de T6, images et boîtes du banc des pages, tableaux) **identiques à l'octet** à leur relevé
de départ, à chaque commit. Effet de bord voulu : « Copy Widget Code » et l'outil MCP du code d'un widget donnent du
Flutter exporté.

**Décisions prises en chemin :**

- **L'accès à l'état suit le fil d'exécution** (`state_access::with_access`, un `thread_local`) : `Gen::actions` met
  « flot » pendant un flot d'une page, d'un composant ou d'un bloc d'actions ; l'assemblage d'une page ou d'un composant
  met « build » ; sinon « instance ». Raison : l'état est lu par des fonctions loin de `Gen` (liaisons
  `variable_sources::dart`, `custom::value_dart`, conditions `actions::cond_dart_one`, `expr::dart_str`, Google Map…),
  qui ne le reçoivent pas ; une page s'écrit sur un seul fil (`gen_cache` parallélise par fichier).
- **Dans un build, une marque résolue à l'assemblage** : le générateur écrit `/*@state count*/` (un commentaire, comme
  `/*@node <id>*/` pour les découpes du lot 4i) et `standard_state::select_in_builds`, appelée par `page_file` /
  `component_file` après les règles du lot 4i, déclare `final count = context.select<AppState, int>((s) =>
  s.count);` en tête de chaque méthode `build` / `_buildX` qui lit la valeur et met `count` à la place (`$count` dans
  une interpolation) ; hors d'un build, `AppState.instance.count`. Raison : le nom du local (`appValue` quand le fichier
  dit déjà `value`) et la méthode qui le déclare ne se savent qu'une fois le fichier fini (le lot 4i découpe les
  `build`). Ce n'est plus une traduction d'une forme FlutterFlow : la marque n'existe qu'entre l'écriture de la page
  et son assemblage (test : aucune marque dans l'export). Les types viennent du modèle (`state_access::state_types`),
  plus de la relecture de `app_state.dart`.
- **Ordre des sélections d'un texte traduit** : les arguments suivent l'ordre des paramètres de gen-l10n
  (alphabétique), mais un build sélectionne les valeurs dans l'ordre où le texte les nomme, comme avant (cet ordre
  venait de l'ancien `fallback`) : marque `/*@order a b*/` devant l'appel, retirée à l'assemblage. Sans elle, trois
  pages de medica déclaraient leurs `context.select` dans un autre ordre.
- **Noms déjà pris** : calculés sur le fichier fini. Avant, sur la forme intermédiaire, qui disait aussi `fallback` et
  `variables` (arguments de `getText`) : une variable d'état nommée `fallback` ou `variables` dans une page traduite ne
  devient plus `appFallback`. Aucun cas dans les 11 projets.
- **Thème** : une couleur du thème est toujours `context.appColors.x`, un style `context.appTextStyles.x` (le
  générateur sait ce qu'il écrit ; l'étape regardait si le nom était une couleur ou un style du projet). Une référence
  à une couleur supprimée du projet devenait `AppThemeNames.of(context).x`, elle devient `context.appColors.x` : aucune
  des deux ne compile, aucun cas dans les 11 projets.
- Le paramètre `Names` est retiré de `color`, `style`, `dart_str` et des fonctions qui ne s'en servaient plus que
  pour le thème ou l'état.
- Les références `golden/widgets/` (code des widgets avant `standard::finish`, tests T1) sont refaites à chaque
  étape et vérifiées : nouvelle référence = ancienne passée par la traduction de l'étape (perl pour `_ff` et le thème,
  revue du diff pour l'état : seulement des locaux et leurs `context.select`).

**Ce qui reste dans `standard::finish`, et pourquoi :**

| Passe | Ce qu'elle fait | Pourquoi elle reste |
|---|---|---|
| `standard_state::finish` | importe Provider dans un fichier qui lit l'état par son `context` | un import, aucune expression |
| `standard_theme::finish` | dit le thème du code personnalisé (`lib/custom_code/`) ; ajoute `AppThemeNames` au fichier du thème quand du code le dit | le code de la personne, pas le texte du générateur ; une déclaration ajoutée |
| `standard_l10n::finish` | dit les textes du code personnalisé ; importe ce que fait gen-l10n | idem |
| `split_support`, `prune_imports`, `drop_unused` | un fichier par widget `Full…`, aides par sujet, imports utilisés | rangent des fichiers entiers (déclarations déplacées, imports), aucune expression |
| `standard_mounted` | `if (!context.mounted) return;` après un `await` | analyse de flot sur la fonction finie (branches, boucles, `try`, closures), Dart embarqué et actions en ligne compris ; ajoute une instruction à du code déjà standard, ne traduit aucune forme |
| `standard_lints` | `${x}` → `$x`, `'${x}'` → `x.toString()`, `= null;` retiré | 26 endroits dans les 11 projets (URL, en-têtes et corps des appels d'API, trois actions, quatre champs `dynamic`), relevés par une sonde ; la règle vaut pour toute interpolation que le générateur écrit, Dart embarqué compris ; la répartir dans chaque endroit qui écrit une interpolation risquait d'en oublier un que les 11 projets n'exercent pas. Le code avant elle est déjà du Flutter standard |
| `standard_const` | `const` partout où Dart l'accepte | décider qu'une expression est constante demande l'expression entière et les classes de l'export (constructeurs `const` des composants, de `lib/core/`) ; le générateur écrit une grande part de son code en lignes de texte (enfants, rappels, Dart embarqué) : le faire dans `Gen` reviendrait à faire tourner le même lecteur de jetons à chaque appel. Ajoute un mot-clé, ne traduit aucune forme |

Hors de `standard::finish`, restent aussi : les règles du lot 4i (`widget_rules`, sur le fichier de la page : champs
inutiles retirés, `StatelessWidget` avec `widget.x` → `x`, découpe des gros `build`), qui demandent la classe finie, et
les trois retouches du texte d'un widget décrites en tête de `src/dart.rs` (`widget_callbacks`, `apply_advanced`,
`insert_additional`), d'avant ce plan.

**Mesures (mabzawork, Linux, un banc T7 tournait en même temps) :**

| | Avant (`64f8dc9`) | Après |
|---|---:|---:|
| `cargo test` | 1312 réussis / 0 échec / 28 ignorés | 1313 / 0 / 28 (+ `the_generator_writes_the_exported_forms`) |
| T5 (11 projets) | référence | identique à l'octet, analyse inchangée (5 / 56 / 35) |
| Canevas : T6 (318 cas) et banc des pages (110 images et relevés) | relevé de départ | identique à l'octet |
| `golden/widget_parity` | 63 tests, 60 états identiques | 63 tests, 60 états identiques |
| Génération des 11 projets sans cache (`cargo test generation_timing -- --ignored`) | 3,0 s | 2,7 s |
| dont `standard::finish` | 628 ms | 452 ms (−28 %) |
| Lignes de `src/codegen/standard*.rs` | 2 508 | 2 470 (+ `state_access.rs`, 124) |
| `format!` de `src/codegen/` (hors `tests.rs`) | 495 | 497 |
| Diff de `src/` hors tests et widgets | | +550 / −400 lignes (37 fichiers) |

Le temps de vocostar (2,1 s sur 2,7) vient des widgets, pas des étapes : `localization::sources` relu pour chaque texte
traduit ; à regarder à part. Les `format!` : l'appel d'un texte traduit passe par `dart::Call` ; les lignes d'état
(`appState.x`, `final appState = …`, `context.select<…>`) et de thème restent des `format!` d'une expression, comme les
autres valeurs de `expr.rs`.

**Défauts laissés ouverts, corrigés** (19/11, branche `code-propre/phase-6c-finitions` ; 11 projets non touchés, T5 identique) :

- **Nom pris** : `fallback`/`variables` compilaient ; le trou était deux valeurs `node` et `appNode` d'un build → deux `final appNode`. Le local prend un nom libre (`appNom`, puis `appNom2`…, pas un autre local, un type des sélections ni un `$nom`) ; projet minimal exporté, `flutter analyze` sans problème.
- **Couleur ou style du thème absent** : erreur sur le widget dont le code l'écrit (ou la page), bloque l'export, vue par `get_diagnostics` (`diagnostics::theme_reference_errors`, relevé par un sérialiseur serde muet, gardé par l'empreinte : `of_project` de medica inchangé, 15 ms).
- **Canevas** : `layout::forms::dart_shown` montre la valeur des variables d'une option, d'une indication ou d'un choix initial, traduits ou littéraux, comme un Text lié (`render::resolve_text`).

---

## Ce qui garde le nom FlutterFlow, volontairement

| Quoi | Pourquoi |
|---|---|
| L'import des projets FlutterFlow (`ff_import.rs`, noms de leur format) et l'archive « Download Project YAMLs » | Il lit leurs fichiers ; ces noms sont les leurs |
| `Names::FLUTTERFLOW`, en lecture seule (`codegen/names.rs`), et `codegen/custom_rewrite.rs` | La réécriture du code personnalisé des anciens projets et des projets FlutterFlow lit leurs noms |
| Le paquet `flutterflow_colorpicker` (et `showFFColorPicker`), les dépôts `github.com/FlutterFlow/…`, les adresses `flutterflowcors`, l'en-tête OneSignal | Services, paquets et dépôts extérieurs ; à remplacer séparément, pas à renommer |
| Les clés `ff_<nom>` et `ff_language` relues dans `app_state.dart` / `internationalization.dart` exportés | Une app déjà installée (exportée avant, ou VocoStar publiée par FlutterFlow) garde ce qu'elle a enregistré ; commentaire dans le code exporté |
| La collection Firestore `ff_push_notifications` | Donnée du backend |
| `FFFFFF` | C'est une couleur |
| L'avis de licence de `language_flags.dart` / `languages.dart` (« modified by FlutterFlow, Inc. ») | Un avis de licence ne se retire pas |
| Les données de la personne : un média nommé `ff_…`, la valeur `https://flutterflow.io/` du Barcode d'un ancien projet, ses commentaires dans son code personnalisé | Ce n'est pas un nom du code exporté |
| Les commentaires de `src/` qui citent l'original comme source d'une mesure ou d'un comportement | Ils documentent d'où vient une valeur |
| Les textes sur les services en ligne de FlutterFlow (compte, serveurs, Dynamic Links, GitHub App, Marketplace, Designer, IA en ligne, « Installed by FlutterFlow Studio ») | Ils désignent le logiciel et les services d'origine, pas notre produit |
| Les liens « Docs » vers docs.flutterflow.io | Voir « Phase 6, partie produit » |
| `flutterflow_ai`, ancien nom du serveur MCP | Alias jusqu'à la prochaine version |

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
  atteinte, refus FullApp stables (40 → 43) ; `cargo test` 1253 réussis, 0 échec ; T5 identique à l'octet ; T4
  (empreintes des panneaux, dans `cargo test`) vert. Reste de la phase : la note à la main (2/1/0) des passages T7, et
  la condition « T7 meilleur sur la réussite et les essais » n'est pas démontrée (un passage par version, refus
  stables).
- **Phase 0 bis (19/11/2026, branche `code-propre/phase-0-bis`, mabzawork)** : les 43 refus classés (24 environnement,
  14 permissions du banc, 5 réels), environnement et banc corrigés, pages écrites en `Scaffold(appBar: AppBar(…))`,
  appel d'API en forme d'appel, instructions Flutter d'abord, 10 pages écrites par un agent ajoutées au corpus (premier
  coup 3 → 7 / 10 ; corpus 37 / 42). T7 dans le banc corrigé, deux passages de chaque côté, noté à la main : réussite
  44 · 44 → 45 · 47 / 48, refus FullApp 1 · 4 → 2 · 2, durée égale (1 474 → 1 473 / 1 483 s), tokens d'entrée
  −3 %, coût −12 %. Le nombre d'essais n'est pas départagé (bruit du même ordre). Portes : `cargo test` 1278 réussis,
  0 échec ; T5 identique à l'octet dans les deux styles, analyse sans erreur du générateur.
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
- **Phase 4 · socle, 4a et 4h : faits** (19/11, branche `code-propre/phase-4-socle`, mabzawork) : réglage « Style du
  code », `Names::STANDARD` (137 champs), `codegen::standard` (imports, champs privés, code personnalisé), références
  `golden/code_standard/` et `golden/analyze_standard/`. En style standard : 0 erreur du générateur, 56
  avertissements (1 608 en FlutterFlow), `unused_import` 0 ; `flutter build web` OK sur vocostar, medica,
  kitchen_sink. Portes : voir le dernier message de la branche. Restent 4b à 4g et 4i.
- **Phase 4 · 4b, 4c et 4d : faits** (19/11, branche `code-propre/phase-4-etat-theme`, mabzawork) : état par
  `MultiProvider` / `context.select` / `AppState.instance`, thème en `ThemeData` + `ThemeExtension` (`AppColors`,
  `AppTextStyles` ; `colorScheme` et `textTheme` gardés de Material pour ne pas changer le rendu), traductions par
  `flutter gen-l10n` avec des clés nommées et `AppLanguage`. Trois étapes de `standard::finish`, le canevas inchangé.
  Style standard : 0 erreur du générateur, 56 avertissements (inchangé), infos 1 069 → 310 ; plus aucun
  `context.watch<AppState>()`, `AppState()`, `getText(` ni `AppTheme.of(` ; `flutter build web` OK sur vocostar, medica,
  kitchen_sink ; T5 FlutterFlow identique ; `cargo test` 1279 réussis / 0 échec / 25 ignorés. Restent 4e à 4g et 4i.
- **Phase 4 · 4e, 4f, 4g : faits** (19/11, branche `code-propre/phase-4-widgets`, mabzawork) : en style standard, le
  bouton est un `ElevatedButton` (94 sur 114 ; `FullButton` pour les 20 dont la roue de chargement peut se voir),
  l'IconButton un `Material › InkWell` (21 sur 21), le ToggleIcon un `IconButton`, le DropDown un
  `DropdownButtonFormField` / `DropdownMenu` (5 sur 6) ; un fichier par widget `Full…` dans `lib/core/widgets/`, les
  aides par sujet dans `lib/core/`. Rendu : banc des pages des deux styles identique à l'octet (110 / 110), 46 états
  identiques au pixel (`golden/widget_parity/`). Analyse standard : 5 / 56 / 1 069 → 5 / 56 / 1 025 ; T5 FlutterFlow
  identique ; `cargo test` 1274 réussis / 0 échec / 25 ignorés (T4 compris). Restent 4b à 4d et 4i (et ce que dit « Lots 4e, 4f, 4g › Reste »).
- **Phase 4 · 4i fait, phase 4 terminée** (19/11, branche `code-propre/phase-4-regles`, mabzawork) : fusion 4b-4g
  vérifiée et réparée (banc des pages du style standard, thème en getters) ; `const` partout où Dart l'accepte
  (`prefer_const_constructors` 3 381 → 0), 42 pages et composants en `StatelessWidget`, gros `build` découpés
  (plus de 60 lignes : 55 → 12), état limité à ce qui sert, minuteur d'action périodique annulé dans `dispose`,
  `RadioGroup`. Style standard : 5 erreurs (code de l'utilisateur de `tasks`), 56 avertissements (tous du code de
  l'utilisateur ou des médias absents), infos 266 → 211.
  Rendu : banc des pages standard contre FlutterFlow 110 / 110 images identiques (109 relevés identiques, le 110ᵉ ne
  diffère que par un débordement compté une fois de plus, voir 4i), 60 / 60 états de `golden/widget_parity/` ;
  `flutter build web` OK sur les 11 projets (`tasks` sans sa ligne fautive). T5 FlutterFlow identique à l'octet, son
  analyse inchangée ; `cargo test` 1288 réussis / 0 échec / 25 ignorés (T4 compris). Restent les infos du générateur
  (`use_build_context_synchronously` 88…, voir « Lot 4i »), `flutter build apk` non lancé, puis les phases 5 et 6.
- **Phase 5 · Le code personnalisé suit : terminée** (19/11, branche `code-propre/phase-5-code-perso`, mabzawork) : le
  code personnalisé (et `main()` déverrouillé) est réécrit en noms et formes standards à l'ouverture d'un ancien
  projet (format 6) et à l'import FlutterFlow, montré une fois avec Annuler ; ce qui n'est pas certain reste et devient
  un diagnostic situé ; l'export FlutterFlow redit les noms de FlutterFlow (exact) ; modèles et instructions de l'IA
  en noms standards. VocoStar : 36 fichiers, 284 changements, aucun reste ; `flutter build web` standard OK sur
  vocostar et custom_sample (tasks : sa seule ligne fautive). Portes : `cargo test` 1289 réussis / 0 échec /
  25 ignorés ; T5 identique dans les deux styles sans refaire de référence ; vérification de la phase 3 sans erreur.
- **Phase 6 · partie produit : faite** (19/11, branche `code-propre/phase-6-fullapp`, mabzawork) : le logiciel
  s'appelle FullApp (fullapp.dev) partout où la personne et l'agent le lisent ; paquet et binaire `fullapp` (un
  alias du binaire sous l'ancien nom, retiré le 20/11) ; nouvelle icône ; données de l'ancien nom reprises au lancement
  (reprise retirée le 20/11 : la personne convertit elle-même ses données) ; serveur MCP `fullapp` (alias
  `flutterflow_ai`, retiré le 20/11). Portes : `cargo test` 1292
  réussis / 0 échec / 27 ignorés (T4 compris) ; T5 dans les deux styles OK, analyse sans erreur du générateur ni compte
  en hausse ; références T5 refaites pour deux raisons seulement (marqueurs `FULLAPP FILE SETTINGS`, `app.db`).
  Vérifié à la main alors : l'alias du binaire sur un ancien dossier d'agent (`--check-dart`, `--mcp-server` qui le
  renommait en `fullapp/`). À refaire sur le Mac : les captures qui montrent le
  nom ou la marque (voir « Phase 6, partie produit »). Restent de la phase 6 : la bascule de la sortie, la recherche
  finale dans le code exporté et le banc T7.
- **Phase 6 · la bascule : faite** (19/11, branche `code-propre/phase-6-bascule`, mabzawork) : un seul style d'export
  (réglage, option `--code-style` et textes pour l'IA retirés ; format 7 qui lit et retire l'ancienne valeur) ;
  l'ancienne sortie retirée de `src/` (branches FlutterFlow, réécriture inverse, jetons de style, fichiers
  `flutter_flow_*.dart` renommés, Dart embarqué écrit dans sa forme exportée) ; `Names::FLUTTERFLOW` en lecture seule ;
  une seule référence T5 (`golden/code/`, `golden/analyze/`), refaite une fois. Analyse : 5 / 56 / 211 → 5 / 56 / 35,
  **aucun relevé du générateur** (`use_build_context_synchronously` 88 → 0 par la garde `context.mounted`, vérifiée
  dans Flutter) ; ce qui reste vient du code personnalisé (VocoStar, `tasks`) ou des médias absents de `--generate`.
  Recherche finale vide hors exceptions justifiées, à chaque `cargo test`. Barcode neuf : `https://fullapp.dev`.
  Rendu : banc des pages avant / après la bascule 110 / 110 images et relevés identiques à l'octet (app et canevas),
  `golden/widget_parity/` 63 / 63 ; `flutter build web` 10 / 11 (`tasks` : sa ligne fautive, OK sans elle).
  Portes : `cargo test` 1312 réussis / 0 échec / 27 ignorés (T4 compris) ; T5 OK, analyse sans erreur du générateur ni
  compte en hausse ; vérification de la phase 3 réussie. T7 (8 demandes de pages neuves ajoutées, deux passages notés à l'aveugle) : 47 · 47 / 48 sur les 24 premières (phase 0 bis :
  45 · 47), 16 · 16 / 16 sur les pages neuves (départ de la bascule : 15 · 16), refus et appels un peu en baisse,
  temps et tokens égaux à quelques pour cent.
  **À faire sur le Mac** : `golden/pages/run.sh --check` (les références du Mac ont été faites avec la sortie
  FlutterFlow ; sous Linux les deux sorties dessinent pareil, à confirmer avec les polices du Mac, sinon refaire avec
  `golden/pages/run.sh` puis `PAGES_BASELINE=update`) ; T6 (`golden/canvas/`, le canevas n'a pas changé sous Linux :
  110 / 110) ; T4 du panneau Barcode (`cargo test panel_fingerprint_barcode`, valeur affichée remplacée à la main) ;
  les captures de l'audit qui montraient le choix « Style du code » (visionneuse du code, Réglages › Environnement ›
  Flutter development setup) ; `flutter build apk` des 11 projets ; Local Run en mode sombre / clair (un seul
  `--dart-define=APP_BRIGHTNESS`).

- **Phase 6c · Le générateur écrit la forme finale : faite** (19/11, branche `code-propre/phase-6-generateur`,
  mabzawork) : champs privés, thème, état de l'app et traductions écrits directement dans leur forme exportée ; les
  traductions mot à mot de `standard::finish` (`rename_private_fields`, et pour le code généré `standard_theme`,
  `standard_l10n`, `flow_reads_state_once` / `select_in_build` / `instance_elsewhere`) sont retirées ; les valeurs
  qu'un build lit sont marquées et sélectionnées à l'assemblage de la page ; le canevas lit la forme exportée. Restent,
  avec leur raison (voir « Phase 6c ») : rangement des fichiers et imports, code personnalisé, garde `context.mounted`,
  petites formes des lints, `const`. Portes : `cargo test` 1313 réussis / 0 échec / 28 ignorés ; T5 identique à
  l'octet sans référence refaite, analyse inchangée ; canevas (T6, banc des pages) identique à l'octet au relevé de
  départ ; `golden/widget_parity` 63 / 63. Génération des 11 projets 3,0 → 2,7 s, `standard::finish` 628 → 452 ms.
