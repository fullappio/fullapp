# Décision C : SlidableListTile = ListTile dans un Slidable (option A, format 3)

Ligne du tableau « Bugs trouvés pendant la migration » (PLAN_MIGRATION.md) : la ligne « SlidableListTile · Une
ListTile rendue Slidable garde ses props, mais l'export ne lit que le style du thème `style` … » (« À décider »,
lot 3). La personne a choisi l'option A.

| Widget | Bug | Issue |
|---|---|---|
| SlidableListTile | Une ListTile rendue Slidable garde ses props, mais l'export ne lit que le style du thème `style` (Body Medium pour une ListTile : le titre passe de Title Large à bodyMedium) ; les looks du titre et du sous-titre, l'icône de tête, la taille et la couleur de l'icône de fin, Content Padding, les coins et Dense sont ignorés, et le panneau ne les montre plus (vu dans le test) | **Corrigé le 17/11** (`2fcc64a`) : option A, comme l'original (FFSlidableListTileClass 0xee7280 est une ListTile avec Slidable, ListTileCodeGen 0x45ab84) : la SlidableListTile garde son type mais a les props, le panneau (Style Properties, Title, Subtitle, Leading / Trailing Icon Properties, puis Slidable Properties) et le code de la ListTile, écrit dans le Slidable ; l'interrupteur Slidable garde tout le réglage. Format 3 : les tuiles des fichiers de format 1 et 2 s'ouvrent montrant ce qu'elles montraient (`style` / `subtitle_style` deviennent les styles de thème des looks ; ce qu'elles ne montraient ni n'exportaient redevient celui d'une tuile neuve). Aucun modèle changé. L'agent lit et écrit les noms de la ListTile (titleStyle / subtitleStyle au lieu de titleThemeStyle / subtitleThemeStyle) |

## Modèle choisi et pourquoi

- Dans l'original, la SlidableListTile n'a pas de proto à elle : FFSlidableListTileClass.defaultProto (0xee7280) est un
  proto ListTile avec Slidable allumé et des enfants SlidableActionWidget, et un seul générateur (ListTileCodeGen
  0x45ab84) écrit `Material(ListTile(…))`, enveloppé de `Slidable(endActionPane: …)` quand Slidable est allumé. Mais la
  classe existe (nom « SlidableListTile », icône NewFFIcons 0xe932, son defaultProto).
- Donc `Kind::SlidableListTile` reste (la classe : icône, règle « no Slidable Actions », refus d'enfants, paquet
  flutter_slidable, canevas et aperçu qui glissent) et l'interrupteur Slidable reste le changement de type ; mais son
  `SPEC` prend `list_tile::PROPS`, `list_tile::PANEL` et `list_tile::LIST_TILE_SECTIONS`, et son code écrit
  `list_tile::tile_call` (la ListTile, partagée avec `list_tile_code`) dans le Slidable. Un drapeau `slidable` sur la
  ListTile aurait demandé de convertir le type de chaque tuile enregistrée et de retoucher toutes les règles par type
  pour le même résultat.
- Le modèle (`widgets::template`) de la SlidableListTile ne change pas : pas d'icône de fin, Border Radius 0, couleur
  d'icône non posée (le defaultProto de l'original ne donne pas d'icône de fin) ; `style` et `subtitle_style` ne sont
  plus lus mais gardent leur valeur pour que les fichiers de format 2 restent exacts. `golden/templates/` est
  identique.

## Étape de format (2 → 3)

`PROJECT_FORMAT = 3` ; `model::upgrade_keeping_trees` appelle `slidable_list_tile::upgrade_to_format_3` sur chaque
widget des fichiers de format 1 ou 2 (JSON tel qu'enregistré, compact ou complet ; `storage::each_widget`), avant le
remplissage depuis les modèles. Pour chaque SlidableListTile :
- look du titre = `TextLook::new(style, "Primary Text")`, look du sous-titre = `TextLook::new(subtitle_style,
  "Secondary Text")` (Title Large / Label Medium quand le fichier les omettait) ;
- ce que l'ancienne tuile ne montrait ni n'exportait redevient celui d'une tuile neuve : Dense non, Content Padding et
  coins non posés, pas d'icône de tête, taille d'icône 24, couleur d'icône non posée, et leurs variables (`color`,
  `dense`, `leading_icon`, `trailing_icon`, les coins, les variables des looks) retirées ; la ⚙ « color » de l'ancien
  panneau (jamais exportée) l'est donc aussi ;
- `style` / `subtitle_style` remis à ceux du modèle (plus enregistrés) ;
- une tuile sans enfant (action intégrée d'avant) garde son icône et sa couleur pour `extra::upgrade_slidable_tiles`,
  qui en fait une action à l'ouverture.

Conséquence voulue (décision A) : leur export gagne `contentPadding` (12, 0, 12, 0), `dense: false`, la couleur du
look du titre et du sous-titre, la couleur et la taille de l'icône de fin. Une ListTile rendue slidable en format 2
garde le titre bodyMedium avec lequel elle était exportée (on le change dans la section Title) ; les réglages de
ListTile qu'elle gardait cachés sont remis à ceux d'une tuile neuve (ils n'étaient ni montrés ni exportés).

Limite connue (hors de ce lot) : `--export` / `--generate` en ligne de commande ne lancent pas les conversions
d'ouverture d'`app.rs` (`upgrade_slidable_tiles`…) ; une tuile sans enfant d'un très vieux fichier y garde l'icône de
son action comme icône de fin, maintenant avec la couleur de l'action. Dans l'éditeur, elle devient une action comme
avant.

Tests : `old_slidable_tiles_open_as_list_tiles_showing_the_same` (golden/format2/slidable_tiles.json, enregistré en
format 2 par le build d'avant : tuile neuve, stylée, à variables avec la ⚙ « color », ListTile rendue slidable, tuile à
réglages cachés, tuile sans enfant, ListTile, tuile dans un composant ; ouvert, enregistré, rouvert égal, même octets ;
export), `a_format_1_slidable_tile_converts_the_same`, `a_newer_format_is_refused_with_a_message` (format 4 refusé),
`every_test_project_reads_back_the_same_from_format_2` (tous les projets de golden/), `templates_are_the_ones_saved_files_rely_on`.
Les deux tests de conversion échouent sans l'étape (vérifié).

## Export, panneau, agent

- Export : `golden/widgets/list_tiles.dart` (six SlidableListTile seulement) et T5 (kitchen_sink, une tuile : 2 lignes
  changées, 2 ajoutées) ; explications ligne à ligne dans le message de `2fcc64a`.
- Panneau : 7 références `golden/panels/slidable_list_tile/*` ré-enregistrées (le panneau de la ListTile plus Slidable
  Properties) ; `list_tile/*` identiques. Configuration « styled » réglée dans les looks.
- Agent : les props d'une SlidableListTile sont celles de la ListTile (`titleStyle`, `subtitleStyle`, `contentPadding`,
  `cornerRadii`, `dense`, `leadingIcon`, `trailingIconSize`, `trailingIconColor`…) ; `titleThemeStyle` /
  `subtitleThemeStyle` sont refusés. Schéma et aide viennent du registre.

## Portes

`cargo build` 41 avertissements ; `cargo test` 896 réussis, 0 échec ; T5 OK (après `--update` expliqué) ;
`panel_fingerprint` 109 réussis. T2 : projet de tuiles (les tuiles converties du fichier de format 2, une tuile
stylée avec icônes, padding, coins, Dense et une action à On Tap, une tuile à variables) exporté : `flutter analyze`
0 erreur.

## Reste pour PLAN_MIGRATION.md (à reporter par le coordinateur)

La ligne du tableau ci-dessus ; la description de la phase 4 (« SlidableListTile : `title`, `titleThemeStyle` … ») et
les notes de format (format 3) sont à mettre à jour.
