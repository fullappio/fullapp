# Plan de parité complète avec FlutterFlow 7.2.41

Plan méthodique pour reprendre **toutes** les fonctions de l'original. Il part de ce que contient le programme lui-même : 43 879 fonctions, 96 classes de widgets, 94 classes d'actions et 87 modules (voir [INVENTORY.md](INVENTORY.md)). Chaque ligne a un état : ☐ à faire, ◐ en partie, ☑ fait et testé.

## Méthode appliquée à chaque élément

1. **Trouver le code de l'original** : le nom de sa classe ou de son générateur, ses textes et ses réglages.
2. **Décompiler** les fonctions utiles et noter les valeurs, formules et règles avec leurs adresses dans MECHANICS.md.
3. **Reconstruire** l'écran, le comportement dans l'aperçu et le code Flutter exporté, sans rien inventer ; ce qui reste estimé est marqué comme tel.
4. **Tester** : un test automatique par règle retrouvée, puis le passage complet des tests, la compilation du projet Flutter exporté (étape T2), la vérification de Craft Anything et une capture d'écran.
5. **Mettre à jour** INVENTORY.md, RESTE_A_FAIRE.md et ce plan.

## Tests à faire passer à chaque étape

- **T1** : tous les tests de la reconstruction (`cargo test`).
- **T2** : un projet Flutter exporté qui utilise **chaque action et chaque widget** est compilé et analysé avec le SDK Flutter local (`flutter pub get` puis `dart analyze`) : zéro erreur.
- **T3** : la vérification de Craft Anything (construction, démarrage, mécanismes).
- **T4** : la capture de l'éditeur comparée aux images des vidéos de l'original.

Dernier passage T2 : 0 erreur (`evidence/editor-chrome-deep20261112/t2-dart-analyze.txt`, 13 novembre 2026), avec Flex, Rich Text, Tab Bar, Paginated Data Table (lignes et colonnes générées), Slidable List Tile, un emplacement Child Widget, PageView et Carousel, Scroll To et Scroll To Index, listes réordonnables et « Start at End », Shader Wrapper et Shader Fill avec l'action « Shader Animation », un texte sélectionnable, un texte animé, des textes en dégradé et un texte à taille automatique ; il a aussi révélé et fait corriger deux erreurs d'export (fichier d'événements en double, champ d'état vide).

## Phase A · Actions (94 dans l'original)

☑ 86 actions présentes. Restent :

- ☐ **Cancel Streaming Response Subscription** (`CancelStreamingResponseSubscriptionActionClass`, 0x244ad50) : réponses API en flux continu : non intégré
- ☐ **Group Chat Action** (`ChatActionActionClass`, 0x244b020) : chat de groupe Firebase (service en ligne) : non intégré
- ☐ **Custom Cloud Function Call** (`CustomCloudFunctionCallActionClass`, 0x244c9a4) : appel de Cloud Function (service en ligne) : non intégré
- ☐ **Delete Data** (`DeleteDataActionClass`, 0x244e614) : suppression de média stocké en ligne : non intégré
- ☐ **Generate Current Page Link** (`GenerateCurrentPageLinkActionClass`, 0x244fc5c) : liens dynamiques (service en ligne) : non intégré
- ☐ **Supabase Edge Function Call** (`SupabaseEdgeFunctionCallActionClass`, 0x2454ddc) : Edge Functions Supabase (service en ligne) : non intégré
- ☐ **Supabase Rpc Call** (`SupabaseRpcCallActionClass`, 0x24551c4) : fonctions RPC Supabase (service en ligne) : non intégré
- ◐ **Upload Signature** (`UploadSignatureActionClass`, 0x2456614) : ajouté ; envoi vers le stockage en ligne non reproduit (export Flutter partiel)
- ☑ Les blocs d'actions exportés reçoivent les données d'un événement (`data: event.data`, 0x1134ec0) — testé par T2.

## Phase B · Widgets (96 classes dans l'original)

86 types sont dans la reconstruction (Shader Wrapper et Shader Fill compris) ; AppBar, Drawer, End Drawer, FloatingActionButton et Scaffold sont des éléments de page ; PdfView et GenUIChatWidget correspondent à PdfViewer et GenUIChat.

- ☑ **Flex** (`FFFlexClass`) : ligne ou colonne selon « Is Horizontal » — fait, testé (T1, T2), voir MECHANICS.md. Défilement fait aussi (Scrollable, Primary, Scroll Physics, Intrinsic, avertissement des zones principales imbriquées), pour Column et Row également.
- ☑ Avertissement « … has a lot of nested widgets with dynamic children » (plus de 3 niveaux, 0x4adb58) sur Column, Row, Flex, Stack, Wrap, List View et Grid View — testé (T1).
- ☑ **Rich Text et RichTextSpan** (`FFRichTextClass`, `FFRichTextSpanClass`) : le Rich Text est fait de morceaux enfants (7 par défaut, gras, italique, souligné), section « Rich Text Content » avec « Add TextSpan », panneau du morceau avec « Back to RichText », export `RichText(textScaler…, text: TextSpan(children: […]))` avec On Tap par morceau — testé (T1, T2), voir MECHANICS.md. Faits aussi : « Selectable » sur Text (SelectionArea, 0x41c35c), « Enable Text Selection » dans App Details (0xf81834) et l'erreur « Text widget cannot have actions when selectable. » (0x4e4800). Rich Text sélectionnable fait aussi (0x46df44). La variante `WidgetSpan` est faite avec la bordure de focus.
- ☑ **Tab Bar, Tab et pages** (`FFTabBarClass`, `FFTabClass`, `FFPlaceholderWidgetClass`) : onglets et pages en alternance (3 par défaut), sélecteur « Active Tab » avec « + Add Tab », sections Label / Tab / General Properties, 3 styles (indicateur, boutons, boutons bascule), position haut ou bas, export `TabBar` ou `FlutterFlowButtonTabBar` avec On Tap par onglet — testé (T1, T2), voir MECHANICS.md. Règles de suppression, erreurs « TabBar has no tabs » et « Keep Tab State Alive » faits aussi. Reste : marges par défaut à confirmer.
- ☑ **Paginated Data Table et DataTableHeader** (`FFPaginatedDataTableClass`, `FFDataTableHeaderClass`) : en-têtes et cellules, réglages, couleurs ; export en `FlutterFlowDataTable` (data_table_2) comme l'original (0x464bc0, colonnes `DataColumn2` 0x4672c4) — testé (T1, T2). L'action « Data Table » (pages, tri, lignes par page) écrit le code de l'original (0x1146208) avec ses erreurs (0x11b99a0). Lignes générées depuis une liste faites aussi (`data: <liste>`, 0x464bc0). Colonnes générées faites aussi : « Number of Columns » depuis une variable, « UI Builder Number of Columns », « Dynamic Column Index » et l'export `List.generate` (0x3f7c00, 0xd6eb40, 0xb6b608, 0x464bc0). Faites aussi : les valeurs du tableau (lignes choisies, tri, lignes par page) dans « Widget State » (0x490ffc, 0x3ebac0) ; hauteurs par défaut estimées.
- ☑ **Slidable List Tile et SlidableActionWidget** : ListTile avec « Slidable » et des actions enfants (par défaut « Delete », Error, icône corbeille), « Slidable Properties » avec « Add Action », panneau de l'action (Text, Color, Icon), export `Slidable(endActionPane: ActionPane(… extentRatio: actions × 0.25 …))`, règles et erreur de l'original — testé (T1, T2). Reste : lancer l'action dans l'aperçu.
- ☑ **ChildSlot et paramètres « Child Widget »** : type de paramètre de composant « Child Widget », section « Child Widgets » de la palette, widget ChildSlot (« Preview Dimensions »), emplacements remplis dans chaque instance, export `widget.<nom> ?? const SizedBox.shrink()` et `<nom>: <contenu>`, règles et erreurs de l'original — testé (T1, T2). Reste : paramètres non nullables et enfant par défaut.
- ☑ **Pages de PageView et Carousel** : chaque page est un PlaceholderWidget contenant une Column (3 par défaut), « Cannot delete the only page » — testé (T1, T2). Réglages du PageView faits aussi (panneau, indicateur à points, export avec smooth_page_indicator). Réglages du Carousel faits aussi (panneau, défilement auto, export CarouselOptions).
- — **EasterEgg** (`FFEasterEggClass`, « FrostyFun ») : widget inerte, sans rendu ni export ni palette ; la fenêtre cachée liée (couleur « #ffdc ») est une promotion de la conférence FlutterFlow 2024 avec code promo en ligne ; non repris.
- ☑ **List View** : « Reorderable » avec « Drag Handle » (Default, Entire Item, Custom), « On Reorder » avec « Old Index » / « New Index », « Start at End », séparateur en composant, « Apply to Start & End », « Start Spacing » / « End Spacing », déclencheurs « On Scrolled To End / Start » et « On Scroll Direction Changed » avec leurs données, valeurs de défilement et des éléments visibles dans « Widget State », indication « Go to <nom>. », export en ScrollablePositionedList pour Scroll To Index — fait, testé (T1, T2), voir MECHANICS.md (0x45b400, 0x45cb04, 0x45d174, 0x4df278). Deux seuils restent estimés (fin de défilement, mise à jour du décalage).
- ◐ **Shader Wrapper et Shader Fill** (`FFShaderWrapperClass`, `FFShaderFillClass`) : dans « Base Elements », les 38 effets du paquet material_palette (19 sur un enfant, 19 en remplissage) avec leurs valeurs par défaut (Ripple, Gritty Gradient 200 × 200), le panneau de réglages et l'export comme l'original (0x47421c, 0x47175c) — testé (T1, T2). Les paramètres propres à chaque effet (valeurs, couleurs, curseurs) sont faits aussi (0xca3b2c, 0x472a30). Réglages de toucher « Tap Animation » faits aussi (0xc9da9c, 0x471d68). Shaders personnalisés « Shader Asset » faits aussi (0x473f74, 0x46ffd8, 0x47034c). Reste : la couleur de fond ; l'action « Shader Animation » (démarrer, arrêter, relancer, 0x113b7dc) est faite ; l'éditeur montre un aperçu simplifié au lieu du vrai shader.
- ☑ **Text** : « Selectable » et « Enable Text Selection » (SelectionArea, 0x41c35c, 0xf81834, erreur 0x4e4800), « Animate Changes » (AnimatedDefaultTextStyle, 600 ms, 0xe29fb8), « Gradient » (GradientText, modèle « Primary to Secondary », rayon 1.0, 0xe2a0f0), « Auto Size » avec « Min Font Size » (AutoSizeText, 0x24bbdb0) et « Text Overflow Replacement » (0x41d310) faits, testés (T1, T2). Hors périmètre : les réglages « (Legacy) » des anciens projets ; l'éditeur dessine encore un texte en dégradé dans sa couleur simple.
- ◐ **Focus Border et panneau « Annotations »** (`AnnotationsPanelWidget` 0x2781498) : « Focus Configuration » dans l'onglet Documentation (Show Border on Focus, largeur, couleur, rayon, style plein / pointillé / tirets, tirets, marge), autorisé sur les widgets avec actions sauf DropDown (0x13f6d94), export `FFFocusIndicator` et `FlutterFlowStyledBorder` (0x1fb460, 0x1fb7e4), erreurs (0x13f5db4), morceaux de Rich Text en `WidgetSpan` (0x46e2b4) — fait, testé (T1, T2). Wrap in Focus Traversal Group, Focus Traversal Order et Exclude Focus faits aussi (0x1faad4, 0x18b50c). Boutons faits aussi (0x41f93c). Icône mot de passe (0x4805f8), Radio Button avec « Add border to text » (0x46ca64) et « Project Settings › Add Warnings for Semantic Widgets » (0x13fa3c8) faits aussi. Reste : Tooltip (l'export AlignedTooltip d'abord).
- — **Text Editor** (`FFTextEditorClass`) : abandonné dans l'original (son générateur 0x47c4a4 n'affiche que « TextEditor deprecated », absent de la palette) ; non repris.
## Étapes validées

Chaque étape ci-dessous a passé T1 (tests), T2 (projet Flutter exporté : 0 erreur) et T3 (vérification de Craft Anything).

| Date | Étape | Adresses | T1 | T2 | T3 |
|---|---|---|---|---|---|
| 13/11/2026 | Paginated Data Table : lignes générées depuis une liste | 0x464bc0 | ☑ | ☑ | ☑ |
| 13/11/2026 | Paginated Data Table : colonnes générées (« Dynamic Column Index ») | 0x3f7c00, 0xd6eb40, 0xb6b608, 0x464bc0 | ☑ | ☑ | ☑ |
| 13/11/2026 | List View : réordonner, séparateurs, déclencheurs et valeurs de défilement | 0x45b400, 0x45d174, 0x3ead5c | ☑ | ☑ | ☑ |
| 13/11/2026 | Shader Wrapper et Shader Fill (38 effets, réglages, export) | 0x473dfc, 0x46fee4 | ☑ | ☑ | ☑ |
| 13/11/2026 | Paramètres propres à chaque effet de shader | 0xca3b2c, 0x472a30 | ☑ | ☑ | ☑ |
| 13/11/2026 | Action « Shader Animation » (démarrer, arrêter, relancer) | 0x113b7dc, 0x49ecb0, 0x470f4c | ☑ | ☑ | ☑ |
| 13/11/2026 | Texte sélectionnable et « Enable Text Selection » | 0x41c35c, 0xf81834, 0x4e4800 | ☑ | ☑ | ☑ |
| 13/11/2026 | Text « Animate Changes » | 0xe29fb8, 0x41ccc4 | ☑ | ☑ | ☑ |
| 13/11/2026 | Text « Gradient » et « Auto Size » | 0x41c35c, 0xe2a4e0, 0x24bb58c, 0x40c4a0 | ☑ | ☑ | ☑ |
| 13/11/2026 | Text « Text Overflow Replacement » | 0x41d310, 0x24bc0d8 | ☑ | ☑ | ☑ |
| 13/11/2026 | Rich Text sélectionnable (« Enable Text Selection ») | 0x46df44, 0x41d0a4 | ☑ | ☑ | ☑ |
| 13/11/2026 | Bordure de focus (« Focus Configuration ») et WidgetSpan du Rich Text | 0x13f6d94, 0x1fb460, 0x1fb7e4, 0x46e2b4 | ☑ | ☑ | ☑ |
| 13/11/2026 | Ordre de focus, groupe de parcours et « Exclude Focus » | 0x1faad4, 0x18b50c | ☑ | ☑ | ☑ |
| 13/11/2026 | Shaders : « Tap Animation » et plages des curseurs | 0xc9da9c, 0x471d68, 0xcb36a4 | ☑ | ☑ | ☑ |
| 13/11/2026 | Bordure de focus des boutons | 0x41f93c, 0x1fb460 | ☑ | ☑ | ☑ |
| 13/11/2026 | Shaders personnalisés (« Shader Asset », uniforms) | 0x473f74, 0x46ffd8, 0x47034c, 0xca03e0 | ☑ | ☑ | ☑ |
| 13/11/2026 | Actions de classe personnalisée (Call Method, Set Field, Call Static Method, Set Static Field) | 0x1143bb8, 0x11b802c, 0x244c680, 0x204f5d8 | ☑ | ☑ | ☑ |
| 13/11/2026 | Aperçu : glisser les tuiles glissantes et réordonner les listes | 0x45ab84, 0x45c05c | ☑ | ☑ | ☑ |
| 13/11/2026 | Menu d'exécution, pastille du canevas, logo vers le tableau de bord | 0x1d0d3a8, 0x2808cc0, 0x1cd1ad8 | ☑ | ☑ | ☑ |
| 13/11/2026 | Canvas Settings, Share Project, icônes de l'arbre, barre de titre macOS | 0x1e6f4e8, 0x1cb964c, 0x14aa1d4, 0x100009f10 | ☑ | ☑ | ☑ |
| 13/11/2026 | Focus : icône mot de passe, Radio Button, avertissements sémantiques | 0x4805f8, 0x46ca64, 0x13fa3c8 | ☑ | ☑ | ☑ |
| 13/11/2026 | Accueil des projets refait d'après la capture ; éditeur aligné (rail, arbre, canevas) | 0x215b4f8, 0x2149fac, 0x1c2eab0 | ☑ | ☑ | ☑ |
| 13/11/2026 | Réglages : liste, 32 en-têtes et App Details d'après les captures | 0xfc1d3c | ☑ | ☑ | ☑ |
| 13/11/2026 | Réglages : contenu des 31 pages d'après les captures (settings_ui.rs) | 0x3df9820, 0x3ca8c60, 0x3f13900 | ☑ | ☑ | ☑ |
| 13/11/2026 | Modules Bouton, Texte et Conteneur réglage par réglage ; aperçu du texte et Widget Styling | captures right/button, text, container | ☑ | ☑ | ☑ |
| 13/11/2026 | Module Icône, sélecteur d'icônes (Material, Font Awesome, Custom), en-tête et ordre des sections | captures right/icon | ☑ | ☑ | ☑ |
| 13/11/2026 | Libellés du panneau de droite vérifiés contre les textes de l'original (220 / 242) | labels_vs_original.md | ☑ | ☑ | ☑ |
| 13/11/2026 | Modules Row, Column, ListView (Empty List Widget), Champ de texte, ChoiceChips, AppBar d'après capture | captures right/row … appbar | ☑ | ☑ | ☑ |
| 13/11/2026 | Menu « + » et boîtes New Page / New Component d'après capture | captures dialogs | ☑ | ☑ | ☑ |
| 13/11/2026 | ~70 widgets ajoutés à une page de test de « My App », capturés et comparés (OCR) ; 25 refaits d'après capture | panel_gaps.md (603/1298) | ☑ | ☑ | ☑ |
| 13/11/2026 | Les 6 étapes : 29 widgets spécialisés d'après capture (réglages, export, aperçu) ; VerticalDivider et StickyHeader capturés | panel_gaps.md (933/1285) | ☑ | ☑ | ☑ |
| 14/11/2026 | Les treize étapes : Tab Bar, Disable Options, SwitchListTile, aimantation et poignées, thème clair, Tooltip, drapeaux, paramètres Required, Custom Class, com.mycompany, accueil, Platform, Button | round13/ | ☑ | ☑ | ☑ |
| 14/11/2026 | Les dix-sept étapes : shaders et dégradé dans l'éditeur, défilement par widget, barres du thème, menu développeur, Slidable, couleurs des thèmes, 60 appareils, tailles par défaut, Font Awesome 11, Google Maps et PDF exportés | round14/ | ☑ | ☑ | ☑ |
| 14/11/2026 | Les quinze étapes : Shader Wrapper sur l'image de l'enfant, focus clavier, calendrier, composant de barre de navigation, marqueurs, proxy PDF, action blocks, YAML du thème, Signature et import Coolors corrigés, versions des paquets de l'original | round16/ | ☑ | ☑ | ☑ |
| 14/11/2026 | Les vingt étapes : réglages de la barre de navigation et composant comme l'original, composant dessiné dans le canevas, proxy CORS du web, lecteur audio et infobulle sur les paquets de l'original, langues, réglages et propriétés dans l'archive YAML | round17/ | ☑ | ☑ | ☑ |
| 14/11/2026 | Les cinq étapes : code généré par l'original pour la Signature et le Tab Bar, avertissement « Download code? », propriétés de widgets dans l'archive YAML, type LatLng et marqueurs tirés d'une liste | round18/ | ☑ | ☑ | ☑ |
| 14/11/2026 | Les dix étapes et les valeurs non vérifiées : code généré par l'original pour 51 widgets comparé et corrigé, seuils de défilement 50 / 120, proxy PDF par continent, grille de l'accueil 1056, Tab Bar en boutons, onglet Action Blocks et boîte « New action block », marqueurs depuis une variable, actions dans l'archive YAML, Button / AppBar / Data Table comme l'original, typographie et accents du thème, paliers du zoom, animation par défaut, versions exactes des paquets (109 → 82 valeurs estimées) | round19/, round20/ | ☑ | ☑ | ☑ |
| 14/11/2026 | Panneaux gauche et droit sur les 16 pages du rail : chaque bouton, survol, clic droit, double-clic et menu exploré dans l'original, recopié (palette détachable, menus de l'explorateur et des widgets, recherche, storyboard, Firestore, Data Schema, App Values, API, médias, tests, agents, événements, thème, réglages), 106 preuves côte à côte ; panneau de droite à reprendre élément par élément | panels/ | ☑ | ☑ | ◐ |
| 14/11/2026 | Panneau de droite : 72 widgets, la page et 4 onglets capturés en entier dans l'original et comparés libellé par libellé ; en-tête fixe, plus de « Dimensions » inventée, tailles PX/%/∞, ⓘ de sections, Expansion, sous-sections, 19 widgets refaits, onglets Actions/Backend/Animations/Documentation ; écarts 1144 → 235 | right/ | ☑ | ☑ | ◐ |


## Phase C · Contenu de chaque module, réglage par réglage

Un module « présent » n'a pas forcément tous ses réglages. Ordre : les plus gros d'abord. Pour chacun : lister ses éditeurs de propriétés et ses textes, comparer champ par champ, compléter, tester.

| Groupe | Module | Fonctions | Présence | Revue détaillée |
|---|---|---|---|---|
| Modules principaux | app_settings_page | 5992 | ☑ | ☐ |
| Modules principaux | workspace_page | 5781 | ☑ | ☐ |
| Modules principaux | project_page | 2834 | ☑ | ☐ |
| Modules principaux | dashboard_page | 1689 | ☑ | ☐ |
| Éditeur (workspace) | project_tests | 1339 | ☑ | ☐ |
| Modules principaux | api_config_page | 1336 | ☑ | ☐ |
| Réglages du projet | custom_code | 1205 | ☑ | ☐ |
| Modules principaux | theme_settings_page | 1184 | ☑ | ☐ |
| Éditeur (workspace) | widget_properties | 935 | ☑ | ☐ |
| Modules principaux | branch | 894 | ☑ | ☐ |
| Réglages du projet | general | 697 | ☑ | ☐ |
| Modules principaux | debug | 662 | ☑ | ☐ |
| Fonctions du projet | runner | 571 | ☑ | ☐ |
| Modules principaux | flutter_render_page | 546 | ☑ | ☐ |
| Réglages du projet | firebase | 539 | ☑ | ☐ |
| Éditeur (workspace) | page_selection_panel | 511 | ☑ | ☐ |
| Réglages du projet | collaboration | 458 | ☑ | ☐ |
| Éditeur (workspace) | actions_editor | 407 | ☑ | ☐ |
| Réglages du projet | dynamic_links | 392 | ☑ | ☐ |
| Réglages du projet | dependencies | 387 | ☑ | ☐ |
| Modules principaux | data_schema_page | 350 | ☑ | ☐ |
| Modules principaux | agent_builder | 340 | ☑ | ☐ |
| Éditeur (workspace) | actions_panel | 340 | ☑ | ☐ |
| Éditeur (workspace) | storyboard_v2 | 330 | ☑ | ☐ |
| Réglages du projet | media_assets | 297 | ☑ | ☐ |
| Réglages du projet | supabase | 269 | ☑ | ☐ |
| Éditeur (workspace) | workspace_options_bar | 238 | ☑ | ☐ |
| Modules principaux | database_page | 233 | ☑ | ☐ |
| Réglages du projet | codemagic | 229 | ☑ | ☐ |
| Réglages du projet | web | 221 | ☑ | ☐ |
| Éditeur (workspace) | insert_dialog | 221 | ☑ | ☐ |
| Fonctions du projet | comments | 193 | — en ligne | ☐ |
| Éditeur (workspace) | widget_palette_panel | 191 | ☑ | ☐ |
| Modules principaux | firestore_content_manager | 183 | — en ligne | ☐ |
| Éditeur (workspace) | project_walkthroughs | 165 | ☑ | ☐ |
| Modules principaux | preview | 162 | ☑ | ☐ |
| Réglages du projet | project_publishing | 159 | ☑ | ☐ |
| Éditeur (workspace) | animations_panel | 157 | ☑ | ☐ |
| Réglages du projet | app_values | 151 | ☑ | ☐ |
| Réglages du projet | sqlite | 150 | ☑ | ☐ |
| Modules principaux | app_events | 146 | ☑ | ☐ |
| Fonctions du projet | marketplace | 144 | — en ligne | ☐ |
| Réglages du projet | push_notifications | 138 | ☑ | ☐ |
| Modules principaux | view_code | 137 | ☑ | ☐ |
| Éditeur (workspace) | overlay_widget | 135 | ☑ | ☐ |
| Modules principaux | auth_v2 | 131 | — en ligne | ☐ |
| Éditeur (workspace) | state_management | 126 | ☑ | ☐ |
| Modules principaux | search_page | 123 | ☑ | ☐ |
| Modules principaux | restricted_feature_widgets | 116 | — en ligne | ☐ |
| Éditeur (workspace) | annotations | 115 | — en ligne | ☐ |
| Éditeur (workspace) | option_menus | 113 | ☑ | ☐ |
| Éditeur (workspace) | canvas_settings | 101 | ☑ | ☐ |
| Fonctions du projet | page_generator | 85 | — en ligne | ☐ |
| Fonctions du projet | component_generator | 82 | — en ligne | ☐ |
| Réglages du projet | postgres | 74 | ☑ | ☐ |
| Réglages du projet | skills | 66 | ☑ | ☐ |
| Réglages du projet | github | 58 | ☑ | ☐ |
| Éditeur (workspace) | canvas_selector_widgets | 55 | ☑ | ☐ |
| Fonctions du projet | onboarding | 40 | ☑ | ☐ |
| Réglages du projet | deployment | 39 | ☑ | ☐ |
| Réglages du projet | gemini | 37 | ☑ | ☐ |
| Éditeur (workspace) | new_widget_class_dialog | 37 | ☑ | ☐ |
| Réglages du projet | auth | 36 | ☑ | ☐ |
| Modules principaux | run | 35 | ☑ | ☐ |
| Réglages du projet | revenue_cat | 33 | ☑ | ☐ |
| Fonctions du projet | versions | 32 | ☑ | ☐ |
| Réglages du projet | stripe | 31 | ☑ | ☐ |
| Réglages du projet | algolia | 29 | ☑ | ☐ |
| Réglages du projet | braintree | 26 | ☑ | ☐ |
| Modules principaux | marketplace_page | 25 | — en ligne | ☐ |
| Réglages du projet | razorpay | 25 | ☑ | ☐ |
| Fonctions du projet | genie | 25 | — en ligne | ☐ |
| Réglages du projet | admob | 24 | ☑ | ☐ |
| Réglages du projet | one_signal | 21 | ☑ | ☐ |
| Modules principaux | firebase_analytics | 17 | ☑ | ☐ |
| Réglages du projet | mux_broadcast | 17 | ☑ | ☐ |
| Modules principaux | share | 12 | — en ligne | ☐ |
| Modules principaux | snapshot | 11 | ☑ | ☐ |
| Fonctions du projet | collaboration | 11 | ☑ | ☐ |
| Modules principaux | screenshot_util | 10 | ☑ | ☐ |
| Réglages du projet | google_maps | 10 | ☑ | ☐ |
| Modules principaux | common | 8 | ☑ | ☐ |
| Modules principaux | training_example_screenshot | 6 | — | ☐ |
| Modules principaux | community | 4 | — en ligne | ☐ |
| Modules principaux | firebase_performance_monitoring | 4 | ☑ | ☐ |
| Modules principaux | firebase_crashlytics | 3 | ☑ | ☐ |
| Modules principaux | local_screenshot | 1 | ☑ | ☐ |

## Phase D · Éditeur

- ☑ Bouton au logo, bouton ↗ et réglages du canevas : logo vers le tableau de bord (0x1cd1ad8), ↗ = « Share Project » (0x1cb964c, partage public en ligne grisé), menu « Canvas Settings » (0x1e6f4e8 : taille du texte, débordements, couleur, sections repliées ; aimantation et barres de redimensionnement grisées) — fait, testé.
- ☑ Menu du bouton violet d'exécution (`RunModeMenuState` 0x1d0d3a8) : « Test, Run & Publish », légendes, Test / Run / Publish, Local Run, avis web avec « Go to Settings », « Project Run Versions » avec dates, liens et copie, info-bulle — fait.
- ☑ Session Test Mode (`test_mode_page`) : pastille « Pauses in ∞ », sélecteur d'appareil, hot restart/reload, clair/sombre, zoom, « End session » avec confirmation ; rendu de l'app dans le cadre et build Flutter web local — fait.
- ☑ Panneaux Test Mode : Widget Tree (recherche, surlignage, menu contextuel UI Builder / Agent), Inspect Mode (clic → sélection dans le builder), Debug Info (App State / Page State / widgets), erreurs et logs avec « Fix with AI », infos de session, réglages (sync auto, débordements, cadre, UI système, zone sûre, clavier, sombre), QR de session mobile — fait.
- ☑ Synchro Test Mode : « Sync changes automatically » reconstruit le build web 1,5 s après une édition ; Hot Reload rafraîchit le build, Hot Restart réinitialise aussi l'appareil ; « Resume session » après Inspect — fait.
- ☑ Liens de session : serveur local sur l'interface réseau, lien local/LAN dans les versions, QR réel, en-têtes Host limités à loopback/LAN — fait.
- ☑ Bouton Version Control en haut à droite (icône branche) : ouvre l'historique des versions du projet — fait.
- ☑ Run Mode : le triangle lance le build local et l'ouvre dans le navigateur par défaut ; « Project Run Versions » garde la date, le lien local/LAN et la copie — fait.
- ☑ Preview App (œil) : en-tête « Preview App », sélecteur d'appareil, clair/sombre, Restart, Exit et pastille des bascules rapides — fait.
- ☑ Icônes de l'arbre des widgets (0x14aa1d4 : verrou, vues séparées / empilées, vue repliée / dépliée ; « Add a child to this widget » 0x1c28bc4) et icône « Set from variable » (0x2540948) — fait.
- ☑ Barre de titre macOS dans la barre du haut : boutons de fenêtre centrés dans la bande de 48 points (0x100009f10), barre du haut déplaçable, double-clic (0x100006f64) — fait.
- ☑ Pastille du bas du canevas (`PreviewQuickToggles` 0x2808cc0) : cadre, interface système, zone sûre, clavier, clair/sombre avec leurs icônes et bulles — fait, testé.

## Phase E · Écrans comparés aux images de l'original

- ☐ Vidéos restantes : épinglage des panneaux, vue côte à côte, retour à l'ancien éditeur, exécution et déploiement, code, tableau de bord.
- ◐ Captures en direct : accueil, Templates, Resources, éditeur et les 14 onglets de gauche capturés et comparés (evidence/original-screens20261113) ; accueil refait (97 % de mise en page), éditeur aligné. Réglages : les 32 pages alignées sur les captures (cadre, cartes, interrupteurs, champs, contenu). Panneau Thème refait d'après les captures (sections, sous-panneaux, 10 préréglages). Panneau de droite : onglets, Visibilité, Expansion, Padding, Alignement d'après les captures ; menu des appareils (60). Restent : sections propres à chaque widget, dialogues.

## Phase F · Services en ligne (hors ligne impossible)

Compte, offres payantes, communauté, marketplace, partage, commentaires, contenu Firestore hébergé, génération par l'IA FlutterFlow, Cloud Functions, Supabase distant, liens dynamiques, chat de groupe, stockage en ligne. Ils restent listés et ne sont pas simulés.

