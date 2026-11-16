# Ce qui manque pour que la reconstruction soit complète · 14 novembre 2026 (mis à jour)

## Ce qu'il reste à faire

0. **Parité des panneaux (passe du 14/11)** : les 16 pages du rail sont explorées et recopiées (rapport `evidence/original-screens20261114/panels/RAPPORT.md`) ; panneau de droite repris le même jour (`evidence/original-screens20261114/right/RAPPORT_DROITE.md`, écarts 1144 → 176) ; deuxième passe faite (⚙ des tables, TabBar, PlacePicker, Flex, axes du Chart, onglets de la page, rythme vertical, icônes de la palette) ; quatrième passe : alias de la palette (14/16 recherches identiques), sections manquantes de 12 widgets ajoutées et exportées ; cinquième passe : séries multiples du Chart (« Add Data », exportées et dessinées), Axis Bounds sur une ligne ; sixième passe : Rive lu dans le fichier .riv (artboards et animations), Box Fit en icônes, chemins multi-lignes, tailles par défaut des lecteurs, ChoiceChips / options ⚙, list tiles, fond de page ⚙ ; septième passe : Container, Button, Text, Row / Column, ToggleIcon, PlacePicker, RatingBar, Icon, IconButton, Slider, Card refaits sur l'original (⚙, PX | % ∞, éditeur de coins) ; huitième passe : Image / CircleImage (Blur Hash exporté), Checkbox, Switch, Chart (Data Source « Unset » + variables), Slider, list tiles, ProgressBar, CountController, GridView, TabBar ; ombres des titres d'axes du Chart ajoutées (non revérifiées sur une capture dépliée).
1. **À vérifier dans l'original** : la version de http imposée et celles de just_audio, local_auth,
   material_palette, scrollable_positioned_list, simple_gradient_text, flutter_slidable, geolocator,
   share_plus, permission_handler et supabase_flutter (absentes de la table des dépendances de
   l'original ; « View Code » ne s'ouvre pas et « Download Code » échoue sur le projet de test) ;
   l'octet d'opacité des accents 2 et 3 (affichés « 30 % ») ; la façon dont l'original connaît le
   continent pour le proxy PDF ; les listes d'options non ouvertes (formats du minuteur, styles du
   calendrier, clavier du PinCode) ; le contenu du style de survol des boutons une fois des couleurs
   choisies ; le marquage des dates réservées du calendrier.
2. **Différence encore assumée** : les classes d'aide de l'export pour Calendar, Google Map, Badge,
   Chart, Media Display, Static Map, Language Selector, Place Picker, Staggered View, Swipeable Stack,
   Expandable et le lecteur PDF (l'original utilise ses propres classes ou d'autres paquets) ; intl
   reste « any » (l'original indique 0.20.3, le Flutter local impose 0.20.2).
3. **Bloqué** : réponses d'API en continu et « Cancel Streaming Response » (le libellé du réglage
   n'existe pas dans l'original) ; la suite de « Refactor Project » après « Create Commit ».
4. **Impossible hors ligne** (compte et serveurs FlutterFlow) : 6 actions (Cloud Function, Supabase
   Edge Function et RPC, Delete Data, Generate Current Page Link, Group Chat) et l'envoi de « Upload
   Signature » ; 12 modules (compte et offres, communauté, marketplace, partage, éditeur Firestore,
   commentaires, IA FlutterFlow).
5. **Pas encore mesuré** : 82 valeurs de mechanics.json restent estimées (surtout des réglages propres
   à la reconstruction : limites de l'aperçu, largeurs de fenêtres, délais, réglages par défaut de
   l'IA) ; le comportement des valeurs face à l'original en marche.

Vérifié le 14/11/2026 (dix étapes) : seuils de défilement 50 / 120, marges du Tab Bar en boutons,
largeur de la grille de l'accueil (1056), onglet « Action Blocks » et boîte « New action block »,
Button, AppBar et Data Table d'après le code de l'original, typographie et accents du thème,
paliers du zoom, durée d'animation par défaut, 12 versions exactes de paquets.

## En bref

- **Fait (comparaison écran par écran)** : accueil des projets, éditeur (barres, rail, arbre, canevas), les 14 onglets de gauche, les 32 pages de réglages, le panneau Thème (sous-panneaux, 10 thèmes prédéfinis), le menu des 60 appareils et le panneau de droite (en-tête avec ses trois boutons, onglets, Widget Styling, Visibilité, Expansion, Padding, Alignement, ordre des sections).
- **Phase C (modules réglage par réglage)** : faite pour les widgets de la page de test « ModulesTest » de « My App » : les panneaux de ~75 widgets sont capturés et refaits, y compris les 29 widgets spécialisés (PinCode, Calendar, CheckboxGroup, CreditCardForm, lecteurs audio / vidéo / YouTube, WebView, PDF, cartes, PlacePicker, Barcode, Chart, Expandable, Rive, Lottie, SwipeableStack, Draggable, MouseRegion, FlippableCard, Transform, StickyHeader, VerticalDivider…). La comparaison automatique retrouve 933 des 1285 libellés lus dans l'original (le reste est surtout du bruit de lecture).
- **Limites assumées** : le calendrier est une grille maison.
- **Non capturé** : SlidableListTile (la recherche d'ajout de l'original ne le propose pas).
- **À savoir** : la page de test « ModulesTest » de « My App » contient maintenant ~75 widgets ; l'original y signale des erreurs de génération (clés de cartes, chemins de médias) puisque ce sont des widgets de test non configurés.
- **Fait le 14/11/2026 (première passe, vérifiée dans l'original)** : style des libellés du Tab Bar, « Disable Options » des Switch et Checkbox, vrai panneau du SwitchListTile, aimantation, poignées de redimensionnement et barres d'écran du canevas, thème clair de l'éditeur (« Light Mode »), pointe du Tooltip, drapeaux du sélecteur de langue, paramètres « Required », type « Custom Class », nom de package « com.mycompany.<nom> », grille de l'accueil, couleur de sélection du canevas, section « Platform », « Button Disable Options » et « Button Hover Style ».
- **Fait le 14/11/2026 (deuxième passe)** : effets « Shader Fill » exécutés dans le canevas avec leur vrai GLSL, texte en dégradé dessiné, défilement propre à chaque zone défilante dans l'aperçu, barres de défilement du thème (aperçu et export), menu développeur de l'original (Open in VS Code, Refactor Project → « Create Commit », Download Project YAMLs), option « Slidable » du ListTile avec « Open Slidable », couleurs « Accents », « Status » et sombres des 10 thèmes prédéfinis relevées, tailles des 60 appareils relevées, tailles par défaut du PageView, du Carousel et de la Signature, Font Awesome 11 (version de l'original), Google Maps et lecteur PDF exportés avec leurs vrais paquets (styles de carte de l'original).
- **Fait le 14/11/2026 (troisième passe)** : effets « Shader Wrapper » appliqués à l'image de leur enfant, focus clavier dans l'aperçu, numéros de semaine et dates réservées du calendrier, composant de barre de navigation personnalisé (paramètres « Action », contrat et messages de l'original, création et export), marqueurs LatLng de Google Maps, proxy par défaut du lecteur PDF, « Show Tooltip on Focus » exporté, action blocks avec leurs propres paramètres, fichiers de thème dans « Download Project YAMLs », Signature et import Coolors corrigés d'après l'original, versions exactes des paquets relevées dans l'original, refus « Change undone » d'une colonne défilante impossible.
- **Estimé faute de capture** : version de http imposée en « dependency_overrides », versions de just_audio et local_auth, nom et mise en page du composant de barre de navigation créé, mise en page de l'éditeur d'action block, marquage des dates réservées, façon dont l'original connaît le continent pour le proxy PDF. (Vérifiés depuis : seuils de défilement 50 / 120, largeur de la grille 1056, marges du Tab Bar en boutons.)
- **Différences assumées** : l'onglet Font Awesome liste les icônes Solid et Regular, sans les logos de marques ; les drapeaux ne viennent que des codes de langue qui portent un pays ; le thème clair recolore l'éditeur sombre ; les marqueurs Google Maps tirés de documents ou de types de données ne sont pas exportés ; « Download Project YAMLs » n'écrit pas encore tous les réglages ni les propriétés de chaque widget ; après « Create Commit », la suite de « Refactor Project » n'est pas connue.
- **Vérifié absent de l'original** : un « widget par défaut » pour un emplacement Child Widget.
- **Bloqué** : réponses d'API en continu et « Cancel Streaming Response » (le nom du réglage est introuvable dans l'original).
- **Impossible hors ligne** : compte et offres, partage public, communauté, commentaires, Firestore hébergé, IA FlutterFlow, Cloud Functions, Supabase distant, liens dynamiques, chat de groupe, stockage en ligne.
- **Pas encore mesuré** : le comportement des valeurs de MECHANICS.md face à l'original en marche (la vérification le signale).


Depuis la première version de cette liste : les événements d'application sont maintenant complets (Trigger App Event exporté, Add et Cancel Local App Event Handler ajoutés), les signatures gardent leur contrôleur à l'export, et Clear Query Cache est ajouté. Le Rich Text a été refait comme dans l'original : il est composé de morceaux (« TextSpan ») qu'on ajoute, stylise et rend cliquables un par un ; l'ancienne version (un morceau sur deux mis en valeur) était une invention et a été retirée.

Le Tab Bar a aussi été refait comme dans l'original : des onglets et leurs pages (« TabBar Page »), le sélecteur « Active Tab » avec « + Add Tab », trois styles (indicateur, boutons, boutons bascule), la barre en haut ou en bas ; l'ancienne version (une liste de libellés) a été retirée et les anciens projets sont convertis. Ses règles de suppression, ses erreurs et « Keep Tab State Alive » sont faits aussi ; sa marge par défaut (0) et son export sont vérifiés sur le code de l'original ; restent estimées les marges des styles « boutons » (8 à gauche et à droite).

Le Paginated Data Table a ses vrais en-têtes (« Edit Header 1, 2, 3 ») et cellules (« Edit Column 1, 2, 3 »), ses couleurs par défaut et tous ses réglages ; ses hauteurs et épaisseurs par défaut restent estimées. L'export utilise maintenant, comme l'original, le tableau de FlutterFlow (FlutterFlowDataTable sur le paquet data_table_2) ; l'action « Data Table » change de page (y compris la dernière ou celle d'une ligne donnée), trie et règle les lignes par page comme dans l'original ; ses valeurs (lignes choisies, colonne triée, ordre, lignes par page) sont proposées dans « Widget State » ; ses lignes peuvent être générées depuis une liste, et ses colonnes depuis une variable (« Number of Columns », avec « Dynamic Column Index »), comme dans l'original.

Le Slidable List Tile a maintenant de vraies actions (par défaut « Delete », rouge, icône corbeille) qu'on ajoute avec « Add Action », avec les règles et l'export de l'original ; dans l'aperçu, on fait glisser la tuile pour montrer ses actions et toucher une action la lance.

Les composants ont maintenant les paramètres « Child Widget » : on les place dans le composant depuis la section « Child Widgets » de la palette, et chaque instance du composant reçoit un emplacement qu'on remplit avec un widget. Le « widget par défaut » d'un emplacement n'existe pas dans l'original (vérifié) ; la taille d'aperçu par défaut (100 × 100) est estimée.

Les pages d'un PageView et d'un Carousel sont maintenant, comme dans l'original, des emplacements contenant une Column (trois par défaut), et la dernière page ne peut pas être supprimée. L'élément caché de l'éditeur est vérifié et volontairement non repris : un widget « FrostyFun » qui ne fait rien, et une fenêtre promotionnelle de la conférence FlutterFlow 2024 (ouverte en tapant la couleur « #ffdc ») avec un code promo en ligne. Tous les sous-éléments des widgets sont maintenant vérifiés. Le PageView a désormais les réglages de l'original (sens, glissement, maintien de l'état, page de départ, marge, indicateur à points avec ses couleurs, tailles et alignement) et le même code exporté ; ses tailles et marges par défaut sont estimées. Le Carousel aussi : page de départ, boucle, centrage, part de l'écran par élément, réduction des éléments voisins, défilement automatique (durée, délai, reprise) et le même code exporté ; sa part d'écran (0,5) et sa réduction (0,25) par défaut sont estimées. Les Column, Row et Flex peuvent maintenant défiler comme dans l'original (« Scrollable », « Primary », « Scroll Physics », largeur ou hauteur intrinsèque), avec l'avertissement quand deux zones défilantes principales sont imbriquées ; le contrôleur de défilement des actions de défilement et les barres de défilement du thème sont faits aussi.

Le plan complet, étape par étape, est dans [PLAN_PARITE.md](PLAN_PARITE.md). Le projet Flutter exporté avec toutes les actions est compilé et analysé à chaque étape : dernière analyse, 0 erreur.

Liste établie à partir de l'inventaire des fonctions du programme original
([INVENTORY.md](INVENTORY.md) : 90 types d'actions, 87 modules) et des
comparaisons avec ses captures et vidéos. Tout ce qui n'est pas listé ici est
présent dans la reconstruction, ce qui ne prouve pas un comportement identique à 100 %.

## 1. Actions encore absentes (7 sur 94)

L'original compte en fait 94 actions (quatre n'avaient pas été comptées). « Scroll To » a été refait comme dans l'original (zone visée, pourcentage ou pixels, décalage, durée, courbe). « Scroll To Index » est ajouté : il fait défiler une liste générée jusqu'à un élément (alignement au début ou au milieu, avec ou sans animation), et la liste visée est exportée comme dans l'original en « ScrollablePositionedList » ; ses erreurs sont reprises. Les listes ont aussi maintenant, comme dans l'original, « Reorderable » (avec poignée par défaut, sur tout l'élément ou un composant, et l'action « On Reorder ») et « Start at End » (ouvrir la liste déjà en bas), avec leurs erreurs ; les listes ont aussi le séparateur en composant et l'espacement au début et à la fin ; les déclencheurs « On Scrolled To End », « On Scrolled To Start » et « On Scroll Direction Changed » sont faits (le seuil de fin de défilement est estimé) ; les actions « On Reorder » reçoivent l'ancien et le nouveau rang (« Old Index », « New Index »), et « On Scrolled To End / Start » la position et la longueur de défilement ; « On Scroll Direction Changed » reçoit aussi la direction (« Scroll Direction ») ; les valeurs de défilement et des éléments visibles (premier, dernier, liste des éléments visibles, position, longueur, direction) sont proposées dans « Widget State » ; dans l'aperçu, on peut maintenant glisser un élément pour le déplacer (« On Reorder » reçoit les mêmes rangs que dans l'app) et faire glisser une tuile pour montrer ses actions.

Les actions de classe personnalisée (« Call Method », « Set Field », « Call Static Method », « Set Static Field ») sont faites : les classes sont lues dans le code Dart personnalisé ; l'instance se saisit comme une valeur, faute de type de variable « classe personnalisée ».

Faisables hors ligne :
- **Cancel Streaming Response Subscription** : arrêter une réponse d'API reçue en continu (les appels d'API en continu ne sont pas reproduits non plus).

Liées à un service en ligne :
- **Custom Cloud Function Call**, **Supabase Edge Function Call**, **Supabase Rpc Call** : ils appellent un serveur.
- **Delete Data** : il supprime un média du stockage en ligne.
- **Generate Current Page Link** : il passe par les liens dynamiques hébergés.
- **Group Chat Action** : il utilise le chat de groupe Firebase.

## 2. Action présente mais incomplète à l'export Flutter (1)

- **Upload Signature** : l'image est préparée (et « Signature is empty. » s'affiche si elle est vide), mais l'envoi vers le stockage en ligne n'est pas reproduit.

À noter aussi : la donnée d'un événement est transmise aux blocs d'actions avec son type exact ; les blocs d'actions ont maintenant leurs propres paramètres (nom, description, paramètres, actions) et sont exportés comme des fonctions.

## 3. Modules qui dépendent des services en ligne de FlutterFlow (12)

Ils ne sont pas reconstruits, car ils demandent un compte et les serveurs FlutterFlow :
- la connexion au compte et les limites des offres payantes ;
- la communauté, la marketplace et le partage de projet ;
- l'éditeur de contenu Firestore ;
- les commentaires du projet et du canevas ;
- la génération de pages, de composants et d'applications par l'IA FlutterFlow.

## 4. Éléments de l'éditeur dont le rôle n'est pas encore décodé

- Dans le « Developer Menu » : ce que fait **Refactor Project** après « Create Commit » (Open in VS Code et Download Project YAMLs sont faits).

## 5. Valeurs encore estimées

- Les versions de local_auth et just_audio (les autres paquets ont les versions exactes relevées dans l'original ; flutter_barcode_scanner est la copie Git de FlutterFlow).
- La Signature est dessinée comme son export (une boîte de la couleur de fond) : l'original n'a pas de « Sign here » ; son dessin dans le canevas de l'original n'est pas capturé (le widget est sous la partie visible de la page de test).

## 6. Ce qui empêche de vérifier 100 % de la parité

- Les captures de FlutterFlow en marche fonctionnent depuis le 13/11/2026 (seule la fenêtre de l'original est gardée) ; son arbre d'accessibilité ne montre pas le contenu Flutter, donc la comparaison se fait sur les images, écran par écran.
- Les écrans au-delà de l'éditeur principal sont comparés aux captures en direct de l'original (round13 à round16) ; tous les états de chaque écran ne le sont pas.
- Les services authentifiés (compte, Firebase hébergé, publication) ne peuvent pas être testés hors ligne.

Shader Wrapper et Shader Fill sont dans la palette (« Base Elements ») avec les 38 effets de l'original, leurs réglages et leur export (paquet material_palette) ; chaque effet a ses paramètres (valeurs et couleurs par défaut, curseurs) et les exporte comme l'original ; les shaders personnalisés sont faits ; les effets sont rendus dans l'éditeur avec leur vrai GLSL, y compris sur l'image de l'enfant d'un Shader Wrapper ; la couleur de fond n'a pas de réglage dans l'original (les réglages de toucher « Tap Animation » sont faits) ; l'action « Shader Animation » (démarrer, arrêter, relancer un shader) est faite comme dans l'original.

Les textes peuvent être rendus sélectionnables (réglage « Selectable » d'un Text, ou « Enable Text Selection » pour toute l'app dans App Details), avec l'erreur de l'original quand un texte sélectionnable a des actions ; le Rich Text devient sélectionnable avec « Enable Text Selection » comme dans l'original ; la bordure de focus clavier (« Focus Configuration » dans l'onglet Documentation) est faite pour les widgets avec actions, avec la variante WidgetSpan du Rich Text ; l'ordre de focus, le groupe de parcours et l'exclusion du focus sont faits aussi, ainsi que les boutons et le parcours au clavier dans l'aperçu. Les réponses d'API en continu (et l'action « Cancel Streaming Response ») attendent : le libellé du réglage dans l'éditeur d'API n'est pas dans le programme de l'original.

Le Text a maintenant « Animate Changes » (changements de style animés, 600 ms par défaut) comme l'original ; son dégradé de couleur (GradientText, dessiné aussi dans l'éditeur) et sa taille automatique (AutoSizeText) sont faits aussi ; « Text Overflow Replacement » est fait aussi.
