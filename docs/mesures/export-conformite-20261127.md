# Export Dart conforme à FlutterFlow : colonne « d export » et échantillon — 27/11/2026

Branche `export-remaining`. Sources `marketplace-local` (629 modèles), médias en cache, Flutter 3.38.9.

```sh
./target/debug/fullapp --conformity marketplace-local --no-ui --jobs 6 --markdown conformite.md --json conformite.json
./target/debug/fullapp --marketplace-compile marketplace-local --work <dossier> --jobs 6 --only <les 30 identifiants> \
  --build-web E82Gz24QBwxVKlEW3rO5,lSQ2L1l9E8ow3EuOdIxX,5s1A72KUI8gYhMrWpwUg --json rapport.json
```

Tableaux complets hors git : `/home/mabza/marketplace-data/conformity/conformite-20261127-export.md` (et `.json`),
rapport de compilation `compilation-export-20261127.json`. La conformité est mesurée sans l'interface (`--no-ui`) : seules
les colonnes a et d le sont.

## Avant / après

| Mesure | Départ (`conformite-20261127-import.md`, main) | Après |
|---|---:|---:|
| Colonne d : lignes ✗ (propriétés / déclencheurs / actions / sources) | 174 (158 / 5 / 9 / 2) | 4 (3 / 0 / 0 / 1) |
| Colonne d : lignes « · » (métadonnée ou non mesurable, motif dans la note) | 1 413 | 1 348 |
| Échantillon de 30 modèles : erreurs `dart analyze` (modèles en erreur) | 51 (10) | 0 (0) |
| Échantillon : modèles qui compilent | 20 / 30 | 30 / 30 |
| Builds web (AI Receptionist, Kumquat, Cafeza) | — | 3 / 3 |
| `cargo test` (après rebase sur main) | — | 1 787 réussis, 0 échec |

L'échantillon : les 4 modèles des 8 erreurs relevées après l'import (EsimGlobalCardApp, AI Story Generator App, AI
Receptionist App, ai-chat-arena), puis 26 choisis pour couvrir CircleImage, PinCode, Calendar, Chart, Tooltip,
GoogleMap, le survol des boutons, VideoPlayer, Barcode, RadioButton, les tuiles à case et à interrupteur, Signature,
WebView, DropDown, CheckboxGroup, PlacePicker, Rive, AudioPlayer, Slidable, CountController, Expandable, TabBar…

Porte T5 (`golden/export.sh`) : le code généré des projets de `golden/projects` et des trois projets intégrés est
identique avant et après cette branche (0 fichier différent). La porte signale des écarts déjà présents sur main
(Timer `onEnded`, `auth_stub`, `widgets.dart` exporté…) : la référence `golden/code` n'a pas été remise à jour après les
fusions du 27/11 ; elle est à refaire sur le Mac.

## Les 4 lignes ✗ qui restent

- `DropDown.dropDown.fixPosition` : l'export standard écrit le `DropdownButtonFormField` de Flutter, dont le menu
  s'ouvre toujours sur le bouton ; « Fix Position » (le menu sous le bouton, `isOverButton: false` de FlutterFlow) n'y a
  pas d'équivalent. Il faudrait `dropdown_button2` (comme FlutterFlow) ou `DropdownMenu` : à décider.
- `CircleImage.image.cached` : mesuré sur une image dont le chemin est un champ d'une structure de l'App State
  (`users → avatar`) ; l'import ne lie pas ce chemin (variable avec opérations), l'image n'est donc pas un
  CachedNetworkImage.
- `LIST_MAP` (source) : ses trois emplois mesurés sont au fond d'expressions que l'export n'écrit pas encore (une liste
  d'enum filtrée par une fonction).
- `StaggeredView.emptyListWidget.center` : mesuré sur une ListView non générée (le widget « liste vide » n'y sert pas).

## Ce qui a changé

- Mesure : le code d'une page compte `lib/main.dart` (barre de navigation) ; une mesure qui ne touche que ce que lit
  l'éditeur de FlutterFlow (`mostRecentInputValue`, `uiBuilderValue`, `templateType`, `padding.type`), un Expanded hors
  d'une Row/Column, une action d'authentification dans un modèle sans authentification, ou la seule valeur des modèles
  retirée (le défaut de FlutterFlow) n'est plus « ✗ » mais « · » avec son motif ; une propriété non exportée à sa
  première place est mesurée dans les deux suivantes ; les perturbations gardent un sens (nombres écrits en texte,
  couleurs de l'ancienne palette, nombres entiers, « Infinity »). Les cas vérifiés un par un sont dans
  `conformity::NOT_IN_FLUTTERFLOW_CODE` avec leur raison.
- Import : Calendar, Tooltip, Barcode, Signature, VideoPlayer, MediaDisplay, WebView, AudioPlayer, CheckboxGroup,
  RadioButton, tuiles à case et à interrupteur, CountController, PlacePicker, VerticalDivider, Slidable écrivent ce que
  le panneau et l'export lisent ; animations : tous les effets (Slide, Scale, Shake, Blur, Rotate, Saturate, Tint, Tilt,
  Shimmer, Flip) et leurs options ; ListView réordonnable ; Gemini, agents IA et Edge Functions Supabase des modèles ;
  état d'une page lu par la clé de son champ ; champs d'une structure copiée ; bornes entières des données aléatoires ;
  champ d'une classe personnalisée passé à un widget personnalisé ; fichier de Download File.
- Export : survol, couleurs désactivées et ombres des boutons ; images réseau (adresse d'origine, CachedNetworkImage,
  Set Dark Mode, SVG d'après l'extension) ; fond sombre d'un Container ; DropDown recherchable et souligné ;
  Update Page On Text Change et son délai ; espacement des lettres exact ; bordure du graphique cachée ; tuiles
  (`contentPadding`, `shape`, densité) ; RadioButton ; PlacePicker ; widgets d'attente et de liste vide des requêtes ;
  On Selected d'un CheckboxGroup ; Call Method d'une classe personnalisée ; MediaDisplay lié (image ou vidéo selon le
  fichier) ; icône active de la barre flottante ; largeur d'un Drawer en % sans bruit de flottant.
- Erreurs Dart corrigées : `await` dans une fermeture non async, argument modifié (`++x`) déclaré `final`, champ d'état
  renommé, structure copiée, `itemColumn…` au lieu de l'élément de liste, import de `mask_text_input_formatter` dans les
  composants, `collection` pour le code personnalisé, `geocoding` 5, `currentUserDocument?[…]` dans un ternaire,
  sortie d'action relue sur une ligne identique, `randomString(8.0…)`, paramètre `Message` vide.

Références modifiées volontairement : `golden/widgets/form_options.dart` (le CheckboxGroup exécute ses actions On
Selected), `golden/widgets/list_views.dart` (`return (…)` du widget de liste vide), `golden/widgets/specialised_d.dart`
(MediaDisplay lié à une variable : image ou vidéo au moment de l'exécution).

À savoir : les images réseau d'un modèle cloné sont maintenant chargées depuis leur adresse d'origine, comme le fait
FlutterFlow, et non plus depuis le cache embarqué. Dans un Test Live web, une adresse morte ou un hôte sans CORS
s'affiche cassé (`.agents/feedback/2026-11-27-export-restes.md`).
