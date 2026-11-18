# Props par type (fin de la phase 4) : mémoire et format 5

Point 3 de la fin de la phase 4 (`PLAN_MIGRATION.md`, « supprimer le `Props` commun en mémoire »), fait après la
fusion de `fusion-ab` (ancien dessin du canevas supprimé). Trois étapes :

- **A, en mémoire** (`65a85f9`) : les groupes de `Props` propres à certains types (`form`, `chips`, `data_table`,
  `tab_bar`, `list_tile`, `shader`, `button`, `text_field`, `list_view`, `page_view`, `container`) sont des
  `model::Own<T>` : absents (8 o) tant que le widget garde leurs défauts, alloués à la première écriture. Lecture par
  `Deref` vers les défauts du groupe, écriture par `DerefMut` : les accès existants (`p.form.check_color`) ne changent
  pas ; enregistrés et comparés comme le groupe entier, comme avant (fichiers, export, vue de l'agent identiques).
- **B, les champs de chaque type et le format 5** (`f370307`, renuméroté à la fusion de `main` qui avait pris le
  format 4 pour la PaginatedDataTable) : le registre dit les champs stockés de chaque type, un widget ne garde que ceux-là.
- **C, le `Props` commun supprimé** (branche `props-par-type`, ci-dessous « Props par type en mémoire ») : un widget
  garde ses champs communs, puis seulement les valeurs de son type qui diffèrent de leur défaut, lues et écrites par des
  accès typés (`n.props.text()`, `n.props.text_mut()`). Format inchangé (format 5).

(Avant C, les champs plats `text`, `hint`, `options`… restaient dans `Props`, vides hors de leurs types.)

## Les champs d'un type (`widgets::own_fields`)

- communs à tous (`widgets::COMMON_FIELDS`) : `bindings`, `widget_theme`, `width(_mode)`, `height(_mode)`, `padding`,
  `flex`, `flexible`, `visible`, `visible_if`, `responsive_visibility`, `opacity`, `show_in_builder` ; entrées de spec
  communes (`COMMON_SPEC`) : `align_self`, `width_unit`, `height_unit` ;
- ceux de ses props du registre (`PropSpec::fields`), ses lignes de spec (`WidgetSpec::rows`), et ce qu'un widget neuf
  du type pose ;
- `WidgetSpec::stored` : les champs que son code lit sans prop du registre, trouvés par les tests ci-dessous :
  Chart `hint` (type d'un ancien graphique), LottieAnimation et RiveAnimation `label` (chemin d'un ancien projet),
  CountController `limit`, `min`, `max` (anciennes limites), Image et CircleImage `image_seed` (photo d'exemple sans
  chemin), et les champs que les conversions faites à l'ouverture (`extra::upgrade_*`) lisent : RichText `options`,
  `color`, `style`, TabBar et PaginatedDataTable `options`, SlidableListTile `icon`, `color`.

## Étape de format 5

`PROJECT_FORMAT = 5`. À la lecture d'un fichier de format 1 à 4 (`model::upgrade_keeping_trees`, après l'étape 4 des
tables) : `storage::strip_foreign_props` sur chaque widget, un champ d'un autre type prend la valeur d'un widget neuf
de son type, une entrée de spec d'un autre type part. À l'écriture (`storage::compact_own_with`) et dans la vue de
l'agent (`agent_props`), même règle : un widget n'écrit et ne montre que ses champs. Aucun défaut ne change
(`golden/templates/` identique).

Tests (`src/widgets/stored_tests.rs`) :
- `a_kind_reads_only_its_own_fields` : sur des widgets de chaque type (neuf et ceux des projets de test), chaque champ
  et entrée de spec qui n'est pas au type, mis aux valeurs des fichiers de test ou à une valeur faite de la sienne,
  ne change ni le code exporté, ni les diagnostics, ni les props du registre, ni la mise en page (boîtes et peinture du
  moteur exact) ; `painted_parts_read_their_kinds_fields` pour ce que `paint_part` lit au dessin ;
  `module_reads` (ignoré) : lecture statique des modules, revue à la main ;
- `the_props_step_changes_nothing_the_app_shows` : chaque fichier de `golden/projects`, `golden/format2`,
  `golden/format3` et `golden/format4` lu avec et sans l'étape donne le même export (tous les fichiers) et, widget
  par widget, les mêmes champs communs, code, diagnostics, props du registre et mise en page ; réenregistré, il se
  relit à l'identique et deux enregistrements donnent les mêmes octets ;
- `format_3_and_4_files_open_as_the_files_they_were_saved_from` (témoins enregistrés par la version précédente) ;
- `old_fields_read_when_opening_survive_the_format_step` : un projet de format 1 aux onglets, spans, colonnes et action
  de tuile rangés dans les anciens champs les retrouve à l'ouverture ;
- `widgets_read_hold_only_their_kinds_fields` : après lecture, aucun widget ne garde un champ d'un autre type ni n'a
  un groupe qui n'est pas le sien alloué.

## Mesures (`cargo test widget_weight -- --ignored --nocapture`, `format_2_sizes`)

`size_of::<Props>()` : 4 024 o → 864 o ; `size_of::<Node>()` : 5 096 o → 1 936 o.

| projet | widgets | mémoire par widget avant → après | fichier par widget avant → après | fichier enregistré avant → après |
|---|---|---|---|---|
| ai_small | 12 | 6 980 → 2 401 o | 616 → 457 o | 18 → 16 Ko |
| medica | 1 155 | 6 139 → 2 050 o | 1 777 → 715 o | 2 356 → 977 Ko |
| rendez_vous | 135 | 6 226 → 2 082 o | 1 153 → 348 o | 197 → 73 Ko |
| tasks | 19 | 6 893 → 2 340 o | 699 → 225 o | 28 → 17 Ko |
| tiny | 3 | 10 354 → 4 193 o | 684 → 684 o | 12 → 12 Ko |
| travel_app | 86 | 6 355 → 2 130 o | 1 019 → 339 o | 120 → 51 Ko |
| vocostar | 484 | 6 701 → 2 384 o | 438 → 437 o | 298 → 297 Ko |

(Avant : `main` 4e6f0fd, format 3 ; le kitchen_sink et online_actions ont changé entre-temps par d'autres chantiers.)
Le reste d'un widget en mémoire est surtout hors de `Props` (`Node` : inspecteur, flux d'actions, animations).

## Props par type en mémoire (étape C : le `Props` commun supprimé)

### Décision

Le `struct Props` commun (84 champs : ceux de tous les types, 864 o par widget) est remplacé par
`model::WidgetProps` (`src/model/props.rs`), en deux parties :

- **les champs communs** à tous les widgets (`widgets::COMMON_FIELDS` : liaisons, style partagé, taille, marge, flex,
  visibilité, opacité, `show_in_builder`) et la table `spec` restent des champs ordinaires : `n.props.width`,
  `n.props.spec` ;
- **les valeurs propres aux types** (69 champs : `text`, `style`, `color`, `options`, `max`… et les groupes `button`,
  `form`, `tab_bar`…) sont des valeurs typées rangées par nom dans un petit magasin (`Vec<Field>`, une variante
  d'enum par champ, portant son type) qui ne garde que celles qui diffèrent de leur défaut. Chaque champ a deux accès
  typés générés : `p.text() -> &String` (ou par copie pour un nombre, un booléen, une énumération : `p.max() -> f32`),
  absent → son défaut ; `p.text_mut() -> &mut String`, qui le range au premier accès. Un groupe (`button`, `form`…)
  est rangé derrière une `Box`, comme `Own<T>` le faisait (le type `Own` est supprimé).

Le registre range ces valeurs par type : `widgets::own_fields(kind)` (props du registre, lignes de spec, `stored`,
widget neuf) dit lesquelles un type garde ; un widget lu d'un fichier ou de la vue de l'agent ne garde que celles-là
(format 5, étape B), et le test `widgets_read_hold_only_their_kinds_fields` vérifie désormais toutes les valeurs que
le magasin garde (`WidgetProps::stored_names`), plus seulement les groupes.

Variantes écartées :
- **une enum de structs par type** (91 structs) : un même champ sert à plusieurs types (`text` du Text, du Button, de
  l'onglet, du code-barres ; le style de texte du Text rangé dans le groupe `button`, partagé par la TabBar, le
  Timer…) ; chaque lecture commune (`Gen::text_style_code`, `right::text_block`, le canevas) aurait demandé un `match`
  sur le type, et la lecture d'un fichier un aiguillage par type. Les tests de l'étape B montrent déjà qu'aucun type ne
  lit les champs d'un autre ; la frontière est tenue par le registre et ces tests, pas par 91 structs ;
- **des `serde_json::Value` par nom Flutter** : chaque lecture aurait converti la valeur à chaque accès et perdu le
  type à la compilation.

Le catalogue des champs (`widget_props!` dans `src/model/props.rs` : nom, nom de l'accès en écriture, type, défaut,
règle serde) est la seule liste à tenir : ajouter une valeur propre à un type, c'est une ligne du catalogue et ses
props dans le registre. La macro en tire la struct, l'enum du magasin, les accès, `Default`, `PartialEq`, `Debug`,
`Serialize`, `Deserialize`.

### Fichiers et vue de l'agent : rien ne change

Une `WidgetProps` s'écrit exactement comme l'ancien `Props` : tous les champs, dans l'ordre de l'ancienne struct
(`bindings` et `spec` seulement s'ils ne sont pas vides), un champ absent du magasin écrit à son défaut ; `storage`
garde ensuite, comme avant, les seuls champs du type qui diffèrent d'un widget neuf. La lecture garde les règles de
l'ancienne struct dérivée : champs requis (« missing field `text` »), champ en double refusé, champ inconnu laissé
de côté (et signalé par `serde_ignored` pour `SetProps`), message « expected struct Props ». Le `Debug` (comparaisons
des tests, `widgets::node_diff`) est celui de l'ancienne struct. Aucun défaut ne change (`golden/templates/` identique),
pas d'étape de format.

### Migration

Faite par familles, chaque commit compilé et testé (1149 tests) : d'abord les accès typés posés sur l'ancien `Props`
(encore adossés à ses champs), puis les lectures et écritures de chaque famille réécrites (`n.props.text` →
`n.props.text()`, `n.props.text = x` → `*n.props.text_mut() = x`, `&mut n.props.text` → `n.props.text_mut()`), repérées
par le compilateur (champs rendus privés le temps de relever leurs emplacements) ; enfin le magasin remplace les champs
et `Props` disparaît.

Seule contrainte nouvelle : deux valeurs du type ne s'empruntent plus en écriture en même temps (l'ancien `Props`
séparait les champs). Les panneaux qui en modifient plusieurs à la fois (Text Style, Blur, ChoiceChips, GridView,
CountController, DataTable, TabBar, ProgressBar, Timer, RatingBar…) les éditent en copies, écrites seulement si elles
ont changé : une valeur que le panneau n'a pas touchée n'est pas rangée.

### Tests (`src/model/props.rs`)

- `props_write_every_field_in_order_and_read_back` : pour un widget neuf de chaque type et chaque widget des projets
  de test, l'ordre des champs écrits est celui de l'ancienne struct et la relecture redonne les mêmes props (et le même
  `Debug`) ;
- `widgets_store_only_values_that_differ_from_their_defaults` : lu, un widget range exactement ses valeurs propres qui
  diffèrent de leur défaut ;
- `absent_values_read_as_their_defaults`, `reading_keeps_the_rules_of_the_old_struct`.

### Mesures (`cargo test widget_weight -- --ignored --nocapture`)

`size_of::<Props>()` 864 o → `size_of::<WidgetProps>()` 248 o (dont l'opacité commune, 104 o) ; `size_of::<Node>()` :
1 936 o → 1 320 o. Fichiers enregistrés identiques (octet pour octet).

| projet | widgets | mémoire par widget avant → après |
|---|---|---|
| kitchen_sink | 153 | 2 652 → 2 076 o |
| ai_small | 12 | 2 401 → 1 758 o |
| medica | 1 155 | 2 050 → 1 476 o |
| online_actions | 33 | 3 560 → 2 968 o |
| rendez_vous | 135 | 2 082 → 1 487 o |
| tasks | 19 | 2 340 → 1 713 o |
| tiny | 3 | 4 193 → 3 152 o |
| travel_app | 86 | 2 130 → 1 520 o |
| vocostar | 484 | 2 384 → 1 750 o |

(Avant : `75c4ab3`, après : cette branche ; même calcul que ci-dessus, copie de l'arbre comptée par l'allocateur.)

## Inventaire de départ (avant l'étape)

`cargo test props_inventory -- --ignored --nocapture` : pour chaque type, le nombre de champs stockés de ses props du
registre (`PropSpec::fields`), ses lignes de spec (`WidgetSpec::rows`), puis les champs que les projets de test et un
widget neuf du type posent (différents de `Props::default`) sans qu'une prop du registre les couvre, en trois groupes :

- **communs** : les enveloppes de `Gen::node` et la taille, à tous les widgets (`bindings`, `width(_mode)`,
  `height(_mode)`, `padding`, `flex`, `flexible`, `visible`, `visible_if`, `responsive_visibility`, `opacity`,
  `align`, `widget_theme`, `show_in_builder`) ;
- **restes d'autres types** : réglages d'un PageView, d'une TabBar ou de puces portés par n'importe quel widget. Les
  fichiers de format 1 écrivaient tout `Props` avec les défauts de l'époque ; le format 2 compare au défaut d'aujourd'hui
  et réécrit donc ces restes sur presque chaque widget (`page_view.dot_width`… sur un Text de medica). Ni l'export, ni le
  canevas, ni le panneau d'un Text ne les lisent ;
- **à attribuer** : le reste, à classer un par un avant l'étape (lu par le code du widget → il devient une prop du
  registre ou un champ propre déclaré ; jamais lu → reste, enlevé par l'étape).

| widget | props du registre (champs) | lignes de spec | champs communs posés | restes d'autres types | à attribuer |
|---|---|---|---|---|---|
| Text | 21 | 0 | align.x, align.y, bindings, flex, flexible, padding | chips, page_view, tab_bar | cross_axis, icon |
| Divider | 7 | 0 | align.x, align.y | chips, page_view, tab_bar | cross_axis, icon |
| VerticalDivider | 7 | 0 | height_mode, width | page_view, tab_bar |  |
| Spacer | 1 | 0 | align.x, align.y | chips, page_view, tab_bar | cross_axis, icon |
| Wrap | 8 | 0 | align.x, align.y | page_view, tab_bar | cross_axis, icon |
| Stack | 1 | 0 | flex, height, height_mode, padding, width_mode | chips, page_view, tab_bar | cross_axis, icon, spec |
| Container | 26 | 0 | flex, flexible, height, height_mode, padding, responsive_visibility.desktop, responsive_visibility.mobile, responsive_visibility.tablet, responsive_visibility.tablet_landscape, visible_if, width, width_mode | chips, page_view, tab_bar | cross_axis, icon, spec |
| Row | 9 | 0 | align.x, align.y, height_mode, padding, responsive_visibility.tablet, width_mode | chips, page_view, tab_bar | icon |
| Column | 10 | 0 | align.x, align.y, flex, flexible, height_mode, padding, width_mode | chips, page_view, tab_bar | icon |
| Flex | 9 | 0 |  |  |  |
| Icon | 3 | 0 | align.x, align.y, flex, padding | chips, page_view, tab_bar | cross_axis |
| IconButton | 16 | 0 | align.x, align.y, padding | chips, page_view, tab_bar | cross_axis |
| ToggleIcon | 7 | 0 |  |  |  |
| Badge | 21 | 0 |  | chips, page_view, tab_bar |  |
| Image | 13 | 0 | height, height_mode, padding, width, width_mode | chips, page_view, tab_bar | image_seed, spec |
| CircleImage | 9 | 0 | align.x, align.y, height, height_mode, padding, visible_if, width_mode | chips, page_view, tab_bar | cross_axis, icon, image_seed |
| Button | 36 | 0 | align.x, align.y, bindings, flex, height, height_mode, visible_if, width, width_mode | chips, page_view, tab_bar | cross_axis, spec |
| Card | 4 | 0 | height_mode, padding, width_mode | chips, page_view, tab_bar |  |
| RichText | 10 | 0 |  |  |  |
| RichTextSpan | 7 | 0 |  |  |  |
| Checkbox | 11 | 0 |  |  |  |
| CheckboxListTile | 18 | 0 | responsive_visibility.desktop, responsive_visibility.mobile, width_mode | page_view, tab_bar |  |
| Switch | 9 | 0 |  | page_view, tab_bar |  |
| SwitchListTile | 18 | 0 | width_mode | page_view, tab_bar |  |
| DropDown | 38 | 15 | height, height_mode, width, width_mode | page_view, tab_bar | border_width, cross_axis, fill, spec |
| RadioButton | 31 | 15 |  |  |  |
| ChoiceChips | 12 | 0 | height_mode, width_mode | page_view, tab_bar | color, cross_axis |
| CheckboxGroup | 26 | 10 |  | page_view, tab_bar |  |
| TextField | 45 | 12 | height_mode, padding, width_mode | chips, page_view, tab_bar | cross_axis, max_lines |
| Slider | 11 | 0 | width_mode |  |  |
| RatingBar | 9 | 0 |  | chips, page_view, tab_bar |  |
| CountController | 30 | 0 |  | page_view, tab_bar | max |
| PinCode | 45 | 30 |  |  | border_color, border_width, radius |
| CreditCardForm | 25 | 11 | width_mode | page_view, tab_bar | fill, gradient_to.Theme |
| Signature | 4 | 0 | height, height_mode, width_mode | page_view, tab_bar | border_color, radius |
| ListTile | 13 | 0 | width_mode | chips, page_view, tab_bar |  |
| SlidableListTile | 13 | 0 | width_mode |  | style |
| SlidableActionWidget | 3 | 0 |  |  |  |
| ListView | 20 | 0 | align.x, align.y, flex, height_mode, padding, width_mode | chips, page_view, tab_bar | cross_axis, icon, spec |
| GridView | 6 | 0 | flex, padding | page_view, tab_bar |  |
| StaggeredView | 7 | 0 | flex, width_mode |  |  |
| PaginatedDataTable | 35 | 0 | width_mode | page_view, tab_bar | columns, fill, radius |
| DataTableHeader | 3 | 0 |  | page_view, tab_bar |  |
| DataTable | 2 | 0 | width_mode |  | fill, radius |
| TabBar | 44 | 0 | flex | page_view |  |
| Tab | 6 | 0 |  | page_view | tab_bar.custom_unselected_style, tab_bar.padding |
| PageView | 19 | 0 | flex, flexible, height, height_mode, width_mode | tab_bar | spec |
| Carousel | 11 | 0 | height, height_mode, width_mode | tab_bar | aspect, page_view.dot_width, page_view.expansion_factor, page_view.indicator_padding, page_view.indicator_x, page_view.radius, page_view.update_on_swipe, spacing |
| Expandable | 13 | 12 | flex, width_mode | page_view, tab_bar | spec |
| StickyHeader | 1 | 1 | width_mode |  |  |
| ProgressBar | 24 | 0 | width_mode |  |  |
| Timer | 18 | 0 |  | page_view, tab_bar |  |
| Tooltip | 26 | 9 |  | page_view, tab_bar |  |
| AspectRatio | 2 | 0 | width_mode |  |  |
| Blur | 6 | 0 |  | page_view, tab_bar |  |
| Transform | 7 | 7 |  |  | max, value |
| Form | 1 | 0 | width_mode | page_view, tab_bar |  |
| ConditionalBuilder | 3 | 0 | flex, flexible, padding, width_mode | page_view, tab_bar |  |
| MouseRegion | 2 | 2 |  |  |  |
| Draggable | 4 | 4 |  |  |  |
| DragTarget | 2 | 0 | height_mode, width_mode |  |  |
| SwipeableStack | 10 | 9 | flex, height, height_mode, width_mode |  |  |
| FlippableCard | 4 | 4 | height_mode, width_mode |  |  |
| Markdown | 2 | 0 | flex, width_mode |  |  |
| HtmlView | 1 | 0 | width_mode | page_view, tab_bar |  |
| Barcode | 11 | 9 | height, height_mode, width, width_mode | chips, page_view, tab_bar | color, text |
| LottieAnimation | 10 | 8 | height, height_mode, padding, width, width_mode | page_view, tab_bar | color, label, spec |
| RiveAnimation | 12 | 9 | height, height_mode, width, width_mode |  | color |
| VideoPlayer | 10 | 10 |  |  | label, radius |
| AudioPlayer | 24 | 13 | width_mode | page_view, tab_bar | fill, label, radius, text |
| YoutubePlayer | 6 | 6 |  |  | label, radius |
| MediaDisplay | 12 | 12 | height, height_mode, width, width_mode |  | image_seed, label, radius |
| WebView | 6 | 6 | height, height_mode |  | label |
| PdfViewer | 6 | 6 | height, height_mode |  | label |
| GoogleMap | 26 | 26 | flex, height, height_mode, width_mode |  | color, value |
| StaticMap | 12 | 12 | height, height_mode, width, width_mode |  | color, value |
| PlacePicker | 26 | 12 | height, height_mode, width, width_mode |  | fill, radius |
| LanguageSelector | 22 | 8 | height, height_mode, width, width_mode |  | border_color, fill, options, radius |
| Calendar | 23 | 23 | height_mode, width_mode | page_view, tab_bar | color, cross_axis, fill, radius, spec |
| Chart | 75 | 62 | height, height_mode, width, width_mode | page_view, tab_bar | color, fill, hint, options, radius, spec |
| MuxBroadcast | 0 | 0 | height, height_mode, width_mode |  | radius |
| AdBanner | 2 | 0 | height, height_mode, width_mode |  |  |
| ChatPage | 2 | 0 | height, height_mode, width_mode | page_view, tab_bar |  |
| GenUIChat | 2 | 0 | height, height_mode, width_mode | page_view, tab_bar |  |
| ChatPreview | 4 | 0 | width_mode | page_view, tab_bar |  |
| ShaderWrapper | 20 | 0 |  |  |  |
| ShaderFill | 20 | 0 | height, height_mode, width, width_mode |  |  |
| ComponentRef | 2 | 0 | align.x, align.y | page_view, tab_bar | cross_axis, icon |
| CustomWidget | 3 | 0 | align.x, align.y, flex, height, height_mode, width, width_mode | page_view, tab_bar | cross_axis, icon |
| ChildSlot | 1 | 0 | height_mode, width_mode |  |  |
| PlaceholderWidget | 1 | 0 | height_mode, width_mode | page_view, tab_bar |  |

Premières lectures de la colonne « à attribuer » (à confirmer dans le code au moment de l'étape) :
- `icon`, `cross_axis` sur Text, Divider, Spacer, Wrap, Container, ListView, ComponentRef… : défauts d'anciens
  fichiers (l'icône neuve est « star »), restes probables ;
- `spec` sur Stack, Container, Image, Button, ListView, PageView, Expandable… : entrées de spec rangées par des props du
  registre sous une autre clé (`radii`, `outer_padding`, `*_unit`…) : à relier à leur prop ;
- `image_seed` (Image, CircleImage, MediaDisplay) : la photo d'exemple, lue par l'export et le canevas : champ propre ;
- `label`, `radius`, `fill`, `color`, `value`, `options`, `text`, `hint` sur les widgets spécialisés (cartes, médias,
  graphique, calendrier) : posés par `Node::new` ou l'import ; lus par le canevas ou non, à vérifier type par type ;
- `max_lines` (TextField), `max` (CountController, Transform), `columns`, `fill`, `radius` (tableaux), `style`
  (SlidableListTile, depuis le format 3), `border_*`/`radius` (PinCode, Signature) : lus par leur code, à déclarer.


Ces premières lectures ont été tranchées par les tests de l'étape (ci-dessus) : ce que le code d'un type lit est à lui
(par une prop du registre, une ligne de spec, un widget neuf ou `stored`) ; le reste n'était lu par rien et part.
