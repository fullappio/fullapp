# Ce qui reste · 19 novembre 2026

Tout ce que l'inventaire du programme original contient ([INVENTORY.md](INVENTORY.md) : 94 actions, 87 modules) est
dans la reconstruction, sauf ce qui est listé ici. « Présent » ne veut pas dire « identique à 100 % » : ce qui a été
fait et vérifié est décrit dans [MECHANICS.md](MECHANICS.md) (sa première section donne l'état actuel : canevas exact,
export par le registre, formats de fichier, actions, agent) ; l'architecture et ses étapes restantes sont dans
[PLAN_MIGRATION.md](PLAN_MIGRATION.md). Rien de ce qui est fait ne reste dans cette liste.

## 1. Impossible hors ligne

Ces éléments dépendent du compte et des serveurs de FlutterFlow, ou d'un service en ligne ; ils ne sont pas
reconstruits.

| Élément de l'original | Pourquoi c'est impossible hors ligne |
|---|---|
| Connexion au compte FlutterFlow et limites des offres payantes (`auth_v2`, `restricted_feature_widgets`) | Le compte et l'offre sont tenus par les serveurs de FlutterFlow ; un projet local n'a pas de compte. |
| Communauté, marketplace et partage public d'un projet (`community`, `marketplace_page`, `marketplace`, `share`) | Les modèles et projets publiés sont sur les serveurs de FlutterFlow et appartiennent à leurs auteurs. FullApp garde une copie locale des fiches publiques et des sources des modèles gratuits, qu’elle met à jour elle-même (Templates › « Update marketplace », `fullapp --marketplace-update`). Dans FullApp, Templates → Marketplace ouvre les fiches et crée un projet depuis un modèle gratuit. Les écarts de conversion et les services de partage sont suivis dans le [plan de parité cloud](PLAN_PARITE_CLOUD.md). |
| Éditeur de contenu Firestore (`firestore_content_manager`) | Il modifie les données de la base Firestore hébergée du projet, en ligne, avec le compte. |
| Commentaires du projet et du canevas (`comments`, `annotations`) | Ils sont stockés en ligne et partagés entre les collaborateurs du compte. |
| Génération de pages, de composants et d'applications par l'IA FlutterFlow (`genie`, `page_generator`, `component_generator`) | Ce sont les modèles hébergés par FlutterFlow. La reconstruction passe par l'agent de code de la personne (AI Builder), qui travaille en local. |
| Liens courts de « Generate Current Page Link » (« Generate Short Link ») | Ils passent par FlutterFlow Dynamic Links, service payant du compte : le domaine du lien est attribué par les serveurs de FlutterFlow, qui fabriquent le lien court. L'action donne alors l'erreur de l'original ; sans l'option, le lien profond ordinaire de la page est exporté. |
| Verrou de « Refactor Project » entre plusieurs éditeurs | `acquireRefactorLock` est un service des serveurs de FlutterFlow (« … is refactoring this project ») ; un projet édité sur un seul ordinateur n'a personne à tenir à l'écart. |
| « Connect GitHub Repo » et la ligne « FlutterFlow CLI » du Developer Menu | Le bouton vérifie la fonction GitHub de l'offre et lit les dépôts GitHub du compte ; la CLI demande le jeton du compte. « Connect GitHub Repo » est grisé, la ligne CLI n'est pas montrée. |
| Appels aux services du projet depuis l'éditeur (Cloud Functions, Edge Functions, RPC Supabase, stockage, chats, réponses d'API en continu) | Ces services tournent en ligne, dans le Firebase ou le Supabase du projet. L'aperçu de l'éditeur les simule ; l'app exportée les appelle avec le code de l'original (`src/online_actions.rs`, `src/action_exports*.rs`). |

Le canevas montre une image de remplacement, dans la boîte exacte que l'app donnerait, pour ce que seule l'app en
marche peut afficher : la lecture d'une vidéo (le canevas dessine sa première image et les contrôles), une page
YouTube ou une WebView (il faudrait un moteur de navigateur dans l'éditeur), un PDF (pas de moteur PDF) et les tuiles
d'une Google Map (service en ligne avec clé) (`src/widgets/platform_paint.rs`).

## 2. Reste à faire (possible, pas encore fait)

Fait le 18/11 (branche `reste-canevas`) : les effets Blur, Saturate, Shimmer et Tint et la perspective des
retournements et de l'inclinaison avec sa profondeur (`src/layout/anim.rs`), la ligne « indicateur de progression » de
data_table_2, la carte glissée de la Swipeable Stack dans l'aperçu, le dessin d'un fichier Rive (`src/rive_paint.rs`,
portage du dessin du runtime Dart de rive 0.13.20), google_mobile_ads 8.0.0 pour l'action AdMob comme pour l'AdBanner,
« Apply Initial State » respecté par l'export, `scripts/inventory.py`.

Fait le 18/11 (branche `rive-complet`) : le dessin Rive est complet (`src/rive_paint/`) — images et maillages,
texte (HarfBuzz comme rive_common, modificateurs), artboards imbriqués avec leurs animations et machines à états,
contraintes (IK, distance, transformation, translation, échelle, rotation, suivi de chemin), mise en page (le Yoga de
rive_common) ; mesuré contre le runtime Dart sur 286 cas (MECHANICS.md, « Rive »). Le flou est exact quel que soit le
contenu de l'effet (icônes, images, dessin propre des widgets, graphiques : tout est dessiné par Skia dans le calque),
le widget Blur floute son enfant et, en mode Backdrop, ce qui est derrière lui ; les images décodées ne sont plus
gardées en double.

Reste (relevé le 19/11 sur VocoStar, import d'une archive FlutterFlow, `fullapp --import`) :

- **Actions de l'import FlutterFlow : fait le 24/11.** Le relevé de 115 du 19/11 est périmé : l'archive VocoStar
  lit **279 actions, 0 laissée de côté, 0 valeur non lue** (audit par déclencheur et par type ; tests
  `ff_import_actions` 8/8 et `ff_import` 26/26). L'éditeur et l'export gèrent les 94 actions.
- **Messages traduits non importés** : textes des demandes d'autorisation (caméra, micro…), messages prédéfinis de
  connexion et d'envoi de fichiers.
- **Authentification personnalisée dans les appels d'API** : VocoStar signe ses appels avec le jeton de son propre
  système de connexion ; l'import ne le relie pas, l'app exportée envoie un jeton vide.

## 3. À vérifier dans l'original (valeurs estimées)

- **Versions de paquets** absentes de la table des dépendances de l'original : la surcharge de http (^1.2.2),
  material_palette (^1.5.0), scrollable_positioned_list (^0.3.8), simple_gradient_text (^1.3.0), flutter_slidable
  (^3.1.1), geolocator (^14.1.2), share_plus (^10.0.2), permission_handler (^12.0.1), supabase_flutter (^2.0.0),
  smooth_page_indicator (1.1.0), flutter_app_badger (1.5.0).
- **Thème** : l'octet d'opacité des accents 2 et 3 (affichés « 30 % »).
- **Lecteur PDF** : la façon dont l'original choisit la région de son proxy (l'app exportée la déduit du fuseau horaire
  de l'appareil).
- **Listes d'options jamais ouvertes** : formats du minuteur, styles du calendrier, clavier et caractères du PinCode.
- **Boutons** : le contenu du style de survol (« Button Hover Style ») une fois des couleurs choisies.
- **Calendrier** : le marquage des dates réservées (barrées et grisées ici).
- **Valeurs par défaut lues dans des Doubles du binaire, illisibles statiquement** : part d'écran (0,5) et réduction
  (0,25) d'un élément de Carousel ; hauteurs, espacements, rayon et épaisseurs d'une PaginatedDataTable ; taille
  d'aperçu d'un emplacement Child Widget (100 × 100).
- **Chart** : les ombres des titres d'axes, ajoutées sans capture dépliée pour les revérifier.
- **Signature** : son dessin dans le canevas de l'original n'est pas capturé (le widget est sous la partie visible de la
  page de test).
- **Download APK** : grisé, comme sur la capture de l'original (round14/developer-menu.png) ; ce qu'il fait une fois
  actif n'est pas connu.
- **`mechanics.json`** : 78 valeurs y sont marquées estimées, surtout des réglages propres à la reconstruction
  (limites de l'aperçu, largeurs de fenêtres, délais, réglages par défaut de l'IA).
- **Comportement** : les valeurs de MECHANICS.md ne sont pas encore comparées à l'original en marche ; ses captures
  ne montrent pas le contenu Flutter dans l'arbre d'accessibilité, la comparaison se fait image par image, et tous
  les états de chaque écran ne sont pas capturés.

## 4. Différences volontaires (décidées, pas à faire)

- L'export écrit ses propres classes d'aide (`FFCalendar`, `FFGoogleMap`, `FFPdfViewer`, `FFPlacePicker`,
  `FFSwipeableStack`…, `src/widgets/dart_helpers.rs` et `support.rs`) là où l'original a les siennes (son
  `FlutterFlowPdfViewer` prend un `networkPath`…). La liste établie le 14/11 (MECHANICS.md, « Ten steps » § 1) est à
  revoir widget par widget contre le code de l'original (round19/code) : le Badge et l'Expandable sont depuis exportés
  comme l'original.
- intl reste « any » : l'original indique 0.20.3, le Flutter local (3.38.9) impose 0.20.2.
- Les fichiers d'aide restent dans `lib/flutter_flow/` comme chez FlutterFlow (pas de bibliothèque à part, décidé le
  17/11).
- Les trois rappels des réponses d'API en continu (On Message, On Error, On Close) sont des action blocks : une action
  de ce modèle ne contient pas d'autres listes d'actions.
- L'instance d'une classe personnalisée se saisit comme une valeur, faute de type de variable « classe
  personnalisée ».
- Le thème clair de l'éditeur recolore l'éditeur sombre avec les couleurs relevées sur les captures de l'original.
- L'élément caché de l'éditeur (le widget « FrostyFun » et la fenêtre promotionnelle de la conférence FlutterFlow 2024)
  n'est pas repris.
- La barre du haut garde les onglets **Build / Design / Screen** et le lien de route de l'hôte FullApp (absents de FlutterFlow) :
  ce sont les entrées des modules de FullApp. La barre du constructeur elle-même (menu projet, annuler/historique, recherche,
  Test/Run/Publish, code, partage, aperçu) suit l'original ; le menu Test, Run & Publish est comparé image par image dans
  `evidence/parite/barre-haut` (états 03 à 05 et 07).
