# Banc des pages · les vrais projets, page par page

T6 (`golden/canvas/`) compare le canevas à Flutter widget par widget, sur des cas isolés. Ce banc fait la même
comparaison sur **chaque page des vrais projets**, telle que l'app exportée la montre sur un téléphone : les boîtes de
chaque nœud, l'image, les erreurs de l'app (débordements, mises en page qui échouent, images absentes) contre celles
du canevas. Il est né des défauts vus sur medica et travel_app (18/11/2026) ; il les garde corrigés.

## Ce qui est comparé

- **Projets** : `golden/project/*.json`, puis les trois projets intégrés de T5 : `sample` (le modèle « My App »,
  Travel App), `kitchen_sink` (`--all`) et `custom_sample`. 11 projets, 55 pages.
- **Appareils** : iPhone 18 Pro (402 × 874, Flutter en `TargetPlatform.iOS`) et Pixel 9 (411 × 923, Android). Le
  `MediaQuery.padding` de l'app est celui que le canevas montre (`screen::system_insets` : 54 / 20 sur l'iPhone, le
  préréglage 54 / 24 du Pixel 9). Rapport de pixels 1 (les références restent petites ; le banc juge d'abord les
  boîtes).
- **L'app** : le code du générateur (`codegen::all_files`, comme `--generate`), lancé comme son `main()` le lance
  (`pagesBenchApp()`, ajoutée à `main.dart` : les étapes de `main()` avant `runApp`, chacune pouvant échouer sans
  arrêter l'app, puis le `MyApp` du projet avec son thème, ses routes, sa barre de navigation). La page est ouverte par
  sa route à la place de la première (`pushNamedAndRemoveUntil` : pas de page où revenir, comme sur le canevas).
- **Le canevas** : le moteur exact, comme l'aperçu (mode Exact) : `layout::dump::page_on` pour les boîtes,
  `canvas_t6::tests::render_on` pour l'image (sans cadre ni barre d'état, zone sûre comprise), et ses erreurs de
  contraintes et ses bandes de débordement (`ScreenOut::errors`, `ScreenOut::overflows`).

## La copie du banc

Le banc exporte une copie de chaque projet (`src/pages_bench.rs`, `keyed` puis `repaired`) :

- chaque nœud des pages et des composants a son id pour Testing Key (`KeyedSubtree(key: ValueKey('<id>'))`, sans
  effet sur la mise en page) ; le paquet s'appelle `pages_bench` ;
- **ce qui bloque l'export** (`diagnostics::export_groups`, golden/code/<projet>/EXPORT_RESULT.txt) est retiré de la
  façon la plus simple : requête backend sans source, champ de widget ou Generate Dynamic Children refusés, liaison à
  une variable qui n'existe pas, icône inconnue (vidée), ligne de code personnalisé illisible (commentée). medica,
  travel_app, rendez_vous, ai_small, tasks et vocostar ne s'exportent pas tels quels : sans cela il n'y aurait pas
  d'app à comparer ;
- **ce que le canevas ne dessine pas comme l'app, par conception** : une vue de plate-forme que `flutter test` ne
  dessine pas (VideoPlayer, YouTube, WebView, Google Map, PdfViewer, Rive, shaders, Mux) ou un Custom Widget devient
  un Container de sa taille ; un Custom Function (valeur ou condition de visibilité) est retiré : le code Dart du
  projet ne tourne que dans Dart Preview et l'app (`variable_sources` : « never faked in egui ») ;
- un paramètre DateTime que personne ne donne (`widget.x ?? DateTime.now()`) est délié : l'heure courante change d'un
  passage à l'autre (le canevas montre maintenant cette heure, comme l'app).

- ce que `flutter test` n'a pas : l'écran de démarrage (App Assets) et les vues de page de Firebase Analytics sont
  retirés, `logFirebaseEvent` ne journalise qu'avec une app Firebase, la feuille de style du Markdown est localisée
  (`ThemeData.localize`, sinon l'assertion de flutter_markdown sur `bodyMedium.fontSize`).

La liste de ce qui a été changé est imprimée à l'export et à la fin de `pages.md`.

Les images des projets viennent du dépôt : `golden/project/<projet>.media/`, désignées dans le projet par un chemin
relatif au fichier du projet (`medica.media/doctor_lea_….jpg`), que l'application résout partout (`media::local_path`,
voir `golden/project/README.md`). Seul le logo de vocostar manque vraiment (un chemin d'import FlutterFlow sans
fichier) : l'app montre l'erreur de Flutter (`Unable to load asset: "…"`), le canevas la même. Le réseau est factice des deux côtés : toute adresse sert
`image/standin.png` (600 × 400 ; `media::set_test_network_fallback`, `_BenchHttpOverrides`), une adresse sans hôte
est refusée comme dart:io la refuse. Polices : Inter et Inter Tight de toutes les graisses (les fichiers de
google_fonts 6.3.3, ceux du canevas), Twemoji pour les emoji, la police de test pour le reste (comme T6).

## Lancer

```sh
golden/page/run.sh              # exporte les apps (target/pages/<projet>/), refait les références, compare
golden/page/run.sh --check      # pareil sans --update-goldens : flutter test doit redonner les mêmes références
golden/page/run.sh --compare    # compare seulement
PAGES_ONLY=medica,travel_app golden/page/run.sh --compare
PAGES_BASELINE=update golden/page/run.sh --compare   # réécrit baseline.tsv (tous les projets)
```

Étapes : `cargo test -p fullapp-build gate::pages_bench::tests::pages_export -- --ignored` (les apps : `lib/`, `pubspec.yaml`, les images,
`test_font/`, `lib/pages_bench.dart` la liste des pages, des nœuds et des appareils, `test/pages_test.dart` copié
d'ici) ; dans chaque app `flutter pub get --offline` et `flutter test --update-goldens` (écrit
`ref/<projet>/<appareil>/<page>.png` et `.json`) ; `cargo test -p fullapp-build gate::pages_bench::tests::pages_bench -- --ignored
--nocapture` (le canevas et les tableaux). Sorties dans `target/pages/out/` : `canvas/`, `diff/` (app | canevas |
différences, comme T6), `boxes/`, `pages.md`. Les apps de `target/pages/` (≈ 1,2 Go avec leurs `.dart_tool`) sont
supprimées par `script/menage.sh` ; `run.sh` les refait (`pub get --offline`).

## Les références

`ref/<projet>/<appareil>/<page>.json` : les boîtes (format de T6 : la première boîte de rendu sous le
`KeyedSubtree` du nœud, en dp depuis le haut gauche de l'écran), les nœuds que l'app ne construit pas (`absent` :
masqués, onglet non montré, élément d'une liste paresseuse hors de l'écran) ou construit plusieurs fois (`repeated` :
enfants générés), les erreurs de l'app (première ligne, sans les codes de hachage des objets de rendu) et ses
débordements une fois la page posée (`overflows` : lus sur les `RenderFlex` à la fin, une erreur passagère d'avant
le chargement d'une image n'est pas sur l'écran). Ne sont mesurés que les nœuds dont la clé est dans le code et qui
sont construits (`canvas_t6::tests::unbuilt`), ceux d'un composant placé une seule fois sur la page compris.

## Les scores et la porte

Le score de chaque page et appareil est gardé dans `baseline.tsv` (boîtes justes / boîtes mesurées, ou `app_error`) ;
le détail (pixels, erreurs, pires boîtes) est dans `target/pages/out/pages.md` après chaque passage.

- **Boxes** : boîtes du canevas à ±0,5 dp de celles de l'app (comme T6), sur les nœuds mesurés.
- **Pixels / Content / Layout** : les mesures d'image de T6.
- **App errors** : pages dont la mise en page **échoue dans l'app** (une assertion de mise en page : `BoxConstraints
  forces an infinite width`, `non-zero flex but incoming height constraints are unbounded`, `viewport was given
  unbounded width`…). Flutter s'arrête alors au milieu : ses boîtes ne disent rien, la page n'est pas comptée dans les
  boîtes ; le canevas doit signaler **la même erreur** (c'est voulu : il montre ce que l'app montre, avec l'erreur
  hachurée).

Le test échoue (`pages_bench`) si : une page a moins de boîtes justes que `baseline.tsv` (ou une page n'y est pas) ;
les débordements de l'app et du canevas diffèrent ; une erreur de mise en page de l'app n'est pas celle du canevas,
ou le canevas en signale une que l'app n'a pas (hors nœuds que l'app n'a pas encore construits) ; un nœud que l'app ne
construit pas est à l'écran sur le canevas ; une page n'a pas de référence.

## Chiffres (18/11/2026, Linux)

Boîtes justes sur toutes les pages comptées ; les 8 pages dont la mise en page échoue dans l'app (4 pages × 2
appareils) ont la même erreur sur le canevas ; débordements identiques partout. `golden/page/run.sh --check` repasse
(les références reviennent à l'identique). Les pixels sous 96 : pages dont l'app échoue (Flutter s'arrête, page
vide), et les boîtes d'erreur (`ErrorWidget`) de Lottie de vocostar dont le texte suit le dossier courant du test.

| Project | Device | Pages | App errors | Boxes | Pixels | Content | Layout |
|---|---|---:|---:|---:|---:|---:|---:|
| ai_small | iphone_18_pro | 2 | 0 | 100.0 (12/12) | 99.6 | 97.6 | 98.6 |
| ai_small | pixel_9 | 2 | 0 | 100.0 (12/12) | 99.6 | 97.8 | 98.7 |
| medica | iphone_18_pro | 9 | 1 | 100.0 (746/746) | 98.3 | 82.5 | 90.3 |
| medica | pixel_9 | 9 | 1 | 100.0 (747/747) | 98.3 | 82.8 | 90.9 |
| online_actions | iphone_18_pro | 3 | 0 | 100.0 (26/26) | 99.2 | 96.6 | 95.6 |
| online_actions | pixel_9 | 3 | 0 | 100.0 (26/26) | 99.3 | 96.8 | 95.7 |
| rendez_vous | iphone_18_pro | 4 | 1 | 100.0 (33/33) | 83.1 | 74.2 | 96.8 |
| rendez_vous | pixel_9 | 4 | 1 | 100.0 (34/34) | 83.4 | 74.1 | 93.3 |
| tasks | iphone_18_pro | 2 | 0 | 100.0 (17/17) | 99.4 | 97.9 | 95.9 |
| tasks | pixel_9 | 2 | 0 | 100.0 (17/17) | 99.4 | 98.1 | 96.2 |
| tiny | iphone_18_pro | 2 | 0 | 100.0 (2/2) | 99.4 | 95.0 | 98.1 |
| tiny | pixel_9 | 2 | 0 | 100.0 (2/2) | 99.4 | 95.0 | 98.1 |
| travel_app | iphone_18_pro | 4 | 0 | 100.0 (84/84) | 97.7 | 95.5 | 93.7 |
| travel_app | pixel_9 | 4 | 0 | 100.0 (84/84) | 97.9 | 95.6 | 94.0 |
| vocostar | iphone_18_pro | 23 | 1 | 100.0 (561/561) | 96.4 | 94.6 | 93.5 |
| vocostar | pixel_9 | 23 | 1 | 100.0 (561/561) | 96.5 | 94.7 | 93.4 |
| sample | iphone_18_pro | 4 | 0 | 100.0 (86/86) | 98.7 | 97.5 | 90.6 |
| sample | pixel_9 | 4 | 0 | 100.0 (86/86) | 98.8 | 97.5 | 90.4 |
| kitchen_sink | iphone_18_pro | 1 | 1 | 100.0 (0/0) | 14.3 | 12.3 | 89.8 |
| kitchen_sink | pixel_9 | 1 | 1 | 100.0 (0/0) | 14.0 | 11.7 | 90.0 |
| custom_sample | iphone_18_pro | 1 | 0 | 100.0 (4/4) | 99.2 | 96.3 | 98.3 |
| custom_sample | pixel_9 | 1 | 0 | 100.0 (4/4) | 99.2 | 96.3 | 98.3 |
| **all** | | 110 | 8 | 100.0 (3144/3144) | 95.1 | 90.4 | 93.5 |

## Ce que le banc a trouvé (18/11/2026)

Corrigé :

1. **Poignée de redimensionnement hors de l'appareil** (medica, Button sélectionné hors de l'écran) : la pastille
   #C8E5E2 du widget sélectionné était dessinée sans découpe, dans le vide du canevas, là où le Button est posé (à
   x = 525 dp sur un écran de 402). Les poignées ne sont plus dessinées ni actives hors de l'écran (`canvas.rs`,
   `widget_resize_handles`). Le cadre de sélection invisible est voulu : le Button est hors de l'écran dans l'app aussi.
2. **Image sans chemin** (travel_app, cartes « Harbor town », « Alpine lodge ») : l'export écrit la photo d'exemple
   `Image.network('https://picsum.photos/seed/<seed>/600')`, le canevas ne dessinait rien. Il charge maintenant la
   même adresse (`widgets::image::sample_photo`).
3. **Icon sans icône** : l'export écrivait `Icon(Icons., …)`, qui ne compile pas ; c'est `Icon(null, …)` (un carré vide,
   comme le canevas).
4. **Barre de navigation par défaut** (le modèle « My App ») : l'app a la `BottomNavigationBar` de Material, 56 dp ;
   le canevas dessinait 60 (Nav Bar Height, que l'export ne lit pas pour ce style).
5. **Image du projet absente** (medica, vocostar) : le texte de l'erreur est celui de l'app, `Unable to load asset:
   "<chemin exporté>".` sur deux lignes (la largeur de la boîte d'erreur en dépend : 756 px de débordement dans l'app,
   528 sur le canevas).
6. **Lottie.network d'un chemin relatif** (vocostar) : l'erreur est celle de dart:io (`No host specified in URI
   file:///…`), pas celle d'un asset manquant.
7. **Première erreur d'une contrainte infinie** : le canevas signale maintenant `BoxConstraints forces an infinite
   width.` (la première erreur de Flutter, une seule fois) avant ses conséquences.
8. **Paramètre DateTime non donné** : le canevas montrait un texte vide, l'app `DateTime.now()` ; il montre l'heure.

Voulu (l'app elle-même déborde ou échoue, le canevas montre la même chose) : medica HomePage (Row plus large que
l'écran avec un FFButtonWidget de largeur infinie : `BoxConstraints forces an infinite width`, hachure rouge et bande
de débordement), rendez_vous HomePage (`Vertical viewport was given unbounded width`), vocostar onboard01 (`non-zero
flex but incoming height constraints are unbounded`), kitchen_sink (Expanded dans une colonne d'une ListView), les
débordements de l'en-tête de vocostar (logo absent).

## À refaire sur le Mac

Les images `ref/**/*.png` sont faites sous Linux : à refaire sur le Mac (`golden/page/run.sh`). Les `.json` (boîtes,
erreurs, `missing_pictures`) ne dépendent plus de la machine : les médias des projets sont dans le dépôt (jusqu’au
18/11, 7 images n'existaient que sur le Mac, sous des chemins absolus ou dans un ancien dossier d'export). Il ne reste
que le bruit des décimales de texte (≤ 0,005 dp) et, dans l'image seulement, le chemin du dossier courant de l'erreur
Lottie de vocostar (UserUpload, onboard05 : `Uri.base` est le dossier de l'app de test).
