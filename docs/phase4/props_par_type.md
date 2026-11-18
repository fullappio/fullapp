# Props par type (phase 4, fin) : inventaire et étape de format 4

Préparation du point 3 de la fin de la phase 4 (`PLAN_MIGRATION.md`, « Étape suivante, séparée : supprimer le `Props`
commun en mémoire ») : à faire **après** la fusion de `fusion-ab` (suppression de `render.rs`, `extra.rs`,
`layout/legacy/`, gros lecteurs de `Props`). Ce document ne change rien au code ; les deux mesures qu'il cite sont des
tests ignorés de `src/baseline.rs`.

## Mesures de départ (18/11, `main` 4e6f0fd + phase4-fin)

`cargo test widget_weight -- --ignored --nocapture` (mémoire : octets alloués en copiant les arbres de widgets, plus
le `Node` des racines ; fichier : arbres compacts du format 3, JSON indenté) :

`size_of::<Node>()` = 5 096 o, dont `size_of::<Props>()` = 4 024 o, réservés dans chaque widget quel que soit son type.
Groupes de `Props` (en ligne) : form 800 o, chips 528, data_table 352, tab_bar 328, list_tile 288, shader 256,
button 232, text_field 144, list_view 128, page_view 120, opacity 104, container 72, carousel 28 : 3,4 Ko sur 4 Ko.

| projet | widgets | mémoire par widget | fichier par widget |
|---|---|---|---|
| kitchen_sink | 153 | 6 700 o | 454 o |
| ai_small | 12 | 6 980 o | 616 o |
| medica | 1 155 | 6 139 o | 1 777 o |
| online_actions | 33 | 7 901 o | 822 o |
| rendez_vous | 135 | 6 226 o | 1 153 o |
| tasks | 19 | 6 893 o | 699 o |
| tiny | 3 | 10 354 o | 684 o |
| travel_app | 86 | 6 355 o | 1 019 o |
| vocostar | 484 | 6 701 o | 438 o |

## Inventaire des champs par type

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

## Conception

### En mémoire

`Props` garde seulement ce qui est commun à tous les widgets (les champs « communs » ci-dessus, lus par les
enveloppes de `Gen::node`, le canevas et le panneau commun). Tout le reste devient la part propre au type, que le
registre décrit :

- `WidgetSpec::stored` : les champs et groupes stockés du type (dérivés de `PropSpec::fields` et `rows`, plus les champs
  propres déclarés, comme `image_seed`). Un test vérifie que chaque champ couvert par une prop du type y est.
- Chaque groupe (`form`, `chips`, `data_table`, `tab_bar`, `list_tile`, `shader`, `button`, `text_field`, `list_view`,
  `page_view`, `container`, `carousel`, `scroll`) devient un `Own<T>` : absent (`None`, 8 o) tant que le widget garde le
  défaut, alloué au premier changement. La lecture passe par `Deref` vers le défaut (`p.form.check_color` ne change
  pas), l'écriture par `DerefMut` (`p.form.check_color = …`, `&mut p.form` vers un éditeur). Les milliers d'accès
  existants restent donc tels quels ; seuls les types des champs et `Props::default` changent.
- Un widget n'a jamais de groupe qui n'appartient pas à son type : la lecture d'un fichier les enlève (étape 4), et
  `commands` / l'agent ne peuvent écrire que les props du type (déjà le cas par le registre).

Gain attendu : `Props` en ligne passe d'environ 4 Ko à moins de 700 o (13 groupes × 8 o au lieu de 3,4 Ko), un Text de
≈ 6,5 Ko à ≈ 1,5 Ko en mémoire. Les champs plats propres à quelques types (`text`, `hint`, `options`, `custom_args`,
`spec`…) restent en ligne mais vides (sans allocation) hors de leurs types ; ils passeront dans la part propre dans un
second temps si la mesure le justifie.

Variante écartée pour cette étape : props en `BTreeMap<&str, Value>` par nom Flutter (conception de la phase 3). Elle
réécrit chaque lecture de `n.props.<champ>` (≈ 4 000 accès dans ≈ 90 fichiers, avant la suppression de l'ancien
dessin) en lecture typée par le registre ; elle se fait mieux type par type, sur la base de la présente étape.

### Étape de format 4

`PROJECT_FORMAT = 4`, sur le modèle du format 3 (`model::upgrade_keeping_trees`, une étape par format sur le JSON tel
qu'enregistré, avant de remplir les arbres) :

1. `upgrade_to_format_4`, appliquée à chaque widget (`storage::each_widget`) d'un fichier de format 1 à 3 : enlève de
   `props` les champs et groupes qui ne sont ni communs ni dans `WidgetSpec::stored` du type.
2. Écriture : inchangée (compacte, format 2), mais un widget n'écrit plus que ses champs ; `golden/templates/` ne bouge
   pas (aucun défaut ne change ; s'il le fallait, l'étape écrirait l'ancien défaut d'abord).
3. Un fichier de format 4 relu par une version précédente est refusé (« format plus récent ») : déjà en place.

### Vérifications (porte 6 et règles)

- Chaque projet de `golden/projects/` (format 1), `golden/format2/*.json` et un fichier de format 3 enregistré par la
  version actuelle (`golden/format3/…`, à ajouter avant l'étape) : ouvert, puis enregistré au format 4, puis relu,
  donne le même projet (égalité de `Project`) et les mêmes octets au second enregistrement.
- « Le même projet » qu'avant l'étape : pour chaque widget, la valeur de chaque prop du registre (`PropSpec::get`) et
  chaque champ commun sont identiques avant et après l'étape ; T5 identique (l'export ne lit aucun reste) ; signatures
  de panneaux T4 identiques ; boîtes T6 et `layout::dump` des projets de test identiques.
- La vue de l'agent (`compact_node`) ne montre plus les restes : les tests de relecture de l'agent
  (`compact_widgets_read_back_the_same`…) passent sans changement.
- Mesures `widget_weight` avant / après dans le plan.
