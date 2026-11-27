# Visibilité responsive — 10 novembre 2026

Complément Deep : le helper de l’application originale a depuis été récupéré
à l’adresse de données 0x3d498c0. L’export utilise désormais son API exacte :
`context:` nommé, quatre booléens optionnels valant `true`, constantes communes
`kBreakpointSmall/Medium/Large` et fonction `isMobileWidth`. Le détail des
références, trois fonctions natives décompilées et limites du générateur Dart
figurent en tête de [MECHANICS.md](MECHANICS.md). Les seuils numériques par
défaut restent issus de la documentation ci-dessous.

Ce passage corrige des fonctions absentes constatées dans le modèle, l’inspecteur,
le moteur de rendu et le générateur Dart. Il s’appuie sur la documentation officielle :

- https://docs.flutterflow.io/concepts/layouts/responsive/ : catégories Mobile,
  Tablet, Tablet (landscape), Desktop ; points de rupture modifiables depuis Theme.
  La capture de documentation montre les maxima inclusifs 599 / 899 / 1199 px.
  Le code utilise donc les seuils exclusifs 600 / 900 / 1200 pixels logiques.
- https://docs.flutterflow.io/resources/ui/widgets/widget-commonalities/ :
  Responsive Visibility et Show in UI Builder, ce dernier limité au canevas.

Ces règles proviennent de la documentation actuelle, consultée le 10 novembre 2026.
Elles ne sont pas présentées comme une décompilation du Dart de l’application installée.

## Changements

Les quatre sélecteurs de visibilité sont enregistrés sur chaque widget. Les seuils
se règlent dans Theme > Breakpoints. Les anciens projets retrouvent automatiquement
la visibilité sur tous les écrans et les seuils documentés. Les valeurs invalides
sont normalisées ; la limite défensive à 99999 px est un choix local de reconstruction.

Le canevas, les aperçus, les miniatures, les composants et le storyboard utilisent
la largeur logique de leur écran. La largeur d’un parent, le zoom et l’animation
de transition ne changent pas cette catégorie. Les widgets masqués restent
sélectionnables dans l’arbre. Les contrôles compacts ont été vérifiés à 1100×700
et 1600×1000 ; la première version verticale cachait un réglage de widget personnalisé,
ce qui a été détecté et corrigé par le test existant de clic sur ce réglage.

Show in UI Builder agit séparément de la condition d’exécution. Les conditions
peuvent aussi utiliser un booléen de l’état de page ou une constante scalaire.
L’aperçu résout maintenant les constantes de visibilité. Le générateur résout
les booléens de page dans la portée de page, sans les transformer en état global.

L’export Dart évalue MediaQuery.sizeOf(context).width et emporte les seuils du projet.
Les enfants masqués sont filtrés avant l’ajout des espacements pour les collections
(Row, Column, ListView, GridView, etc.). Le masquage de la racine ou d’un enfant unique
emploie Visibility. Les valeurs de conception Show in UI Builder ne sont pas exportées.

## Validation et limites

- Compilation Rust réussie : 0 erreur, 17 avertissements préexistants.
- 88 tests actifs réussis, 1 test historique du presse-papiers ignoré.
  Nouveaux contrôles : limites exactes, seuils personnalisés, anciens projets,
  clic réel egui sur un sélecteur, sérialisation, rendu réel à quatre largeurs et
  trois zooms avec parent étroit, espacement, visibilité de conception/constantes,
  génération Dart des pages et composants.
- 14 rendus de l’interface réelle : shots/responsive-review/. Rendu CPU egui,
  chargé dans Chrome ; il ne s’agit pas de captures de fenêtre native interactives.
- Export de contrôle réellement compilé en Flutter web release :
  target/responsive-web/build/web. Analyse Dart : aucune erreur ni avertissement,
  3 informations de dépréciation préexistantes. Cache PUB_CACHE local et CI=true
  nécessaires pour éviter les écritures de télémétrie hors du dossier autorisé.
- Chrome 156 : capture réelle à 402, 820, 1000 et 1280 px, dans
  shots/responsive-web-browser/. Chaque capture a été inspectée : seul le contenu
  de sa catégorie est affiché, avec un espacement constant. Preuve Craft
  ev_2f8ad181ae22c3b51812daa5b57ccf20cab61439904938481ef4169c285560fb.
  Chargement initial sans erreur script ni requête échouée :
  ev_48ff2861522ac3c6abd2e9a18fe61b25c0644416f2f506a647d9983f85efe83c.
- web_page_screenshot_take a redimensionné la fenêtre à 756 px et montre donc
  Tablet content ; ne pas utiliser cette image comme preuve du rendu à 402 px.
  Les quatre captures web_site_capture conservent les dimensions demandées.
- Le parcours web_walkthrough_record a été refusé par la politique d’approbation
  never. Aucun clic navigateur n’est affirmé ; les clics d’inspecteur sont testés
  dans egui et le changement de largeur est établi par les captures du vrai export.
- rebuild_check réussit : compilation, démarrage/affichage natif à 1548×953,
  inventaire de 228 valeurs (183 sourcées, 45 estimées). Capture de démarrage inspectée.

La parité complète n’est pas établie. Les services cloud, la collaboration,
la publication, les liaisons avancées et d’autres fonctions restent partiels.
Les valeurs responsive pour dimensions/typographie/padding et la visibilité
responsive distincte des barres de navigation ne sont pas implémentées par ce passage.
