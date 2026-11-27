# Réglages ajoutés au modèle — 27/11/2026

Branche `model-missing-settings`, rebasée sur main (`export-remaining`, `marketplace-sync-rust`). Réglages que
l'inventaire de conformité donnait « a lu ✗ » faute de place dans le modèle, chacun de l'import à l'export.

| Réglage | Modèle | Import | Canevas / aperçu | Panneau | Export Dart |
|---|---|---|---|---|---|
| TextField : icône de fin (`trailingIconValue`), taille et couleur des deux icônes | spec `trailing_icon`, `trailing_size/color`, `prefix_size/color` | ✓ | icônes de début et de fin dessinées | Icon Properties › Suffix Icon, Icon Size, Icon Color | `prefixIcon` / `suffixIcon: Icon(…, color:, size:)` |
| TextField : autocomplétion (options, liste, couleurs, styles, options liées) | champs `autocomplete*`, spec `option.*`, `substring.*`, liaison `autocomplete_options` | ✓ | — (liste à l'exécution, comme FlutterFlow) | Autocomplete Properties + Highlight Color, Text Style, Highlight Text Style | `RawAutocomplete<String>` (options filtrées, partie tapée surlignée) |
| TextField : coins un par un, styles label/indice/erreur complets | spec `radii`, `label.*`… (déclarés : gardés à l'enregistrement) | ✓ | coins dessinés ; remplissage arrondi d'un Underline | groupe de style existant | `BorderRadius.only`, styles complets |
| Form : `validations[]`, `autovalidateMode` | `model::FieldValidation`, spec `validations` (`form_validation`) | ✓ | aperçu : Validate Form applique les règles | Form Validation › chaque champ | `validator:` du TextField et du PinCode ; DropDown dans Validate Form |
| AppBar : `isSliver`, `pinned`, `floating`, `snap`, hauteurs (px, %), `titleInFlexibleSpaceBar`, `titlePadding` | `app_bar::Options` (+ `snap`) | ✓ | existant | + Snap | SliverAppBar `snap: true` |
| Image / fond de Container : Set Dark Mode et son image | spec `dark_path`, `bg_dark` (conventions de main) | ✓ | image sombre quand le canevas est sombre | Dark Mode Image ; fond : Set Dark Mode, Dark Mode Image | (main) |
| Image : héros, alignement, blur hash, cache | existants | ✓ | — | — | — |
| Barre de navigation : couleurs des icônes | `NavItemStyle::icon_color`, `active_icon_color` | ✓ | non dessinées (comme FlutterFlow) | non montrées (comme FlutterFlow) | non écrites (comme FlutterFlow) |
| Expandable `headerAlignment`, PageView (axe, glissement, points), Divider (hauteur, retraits, largeur), Carousel (lecture auto) | existants | ✓ | — | — | — |

Sauvegarde et aller-retour YAML : tests `ff_import_props::tests` (le widget relu de la sauvegarde et de l'archive YAML
est le même), `form_validation::tests`.

## Vérification

- `cargo test` : 1 794 réussis, 0 échec (références mises à jour : `golden/widgets/text_fields.dart` — un champ à
  autocomplétion s'écrit dans un RawAutocomplete ; `golden/panels/textfield/*` — Suffix Icon dans Icon Properties).
- `--conformity` sur 5 modèles qui utilisent ces réglages (wXjHXkbsYsQEdvZQ8b6y, SK9K0thRnJjJrmcbwBp8,
  slp8USShTghPB1xo7N4U, iltmelbvgnDIUTwtvYF8, 0rE5ZBH4QYmbK7bmuJjX ; 492 lignes, 534 s) : a ✓ pour
  `titleInFlexibleSpaceBar`, `isSliver`, `pinnedValue`, `validations[]` (requis, message, e-mail), `darkModePath`,
  `hasDarkModeAsset`, `image.hero`, `trailingIconValue` (a b c d ✓), `leadingIconValue`, `autocomplete`, `options`,
  `optionsValue`, `option*Value`, `optionTextStyle`, styles d'indice et de label, PageView `allowScrolling`, `outline`,
  `indicatorPadding`. ✗ restants, que FlutterFlow ignore aussi : coins écrits sous `FF_BORDER_RADIUS_ALL`, style
  d'autocomplétion d'un champ sans autocomplétion, axe horizontal (la valeur par défaut), couleurs d'icônes d'un
  élément absent de la barre.
- `--marketplace-compile`, 20 modèles qui utilisent ces réglages : 19 compilent, 7 builds web réussis. Reste 1 erreur
  hors de ces réglages : `createdDocumentReference` défini deux fois (DBwtGJ3AJc4vh0csGewE, export des actions).
- Captures du canevas comparées aux captures du catalogue : Movie Tickets (loupe et micro de la recherche),
  Authentication › Auth_2 (identique), Krasovka › HomePage (champ de recherche en pilule : rayon d'un Underline).

## Lenteur de `--conformity`

Une mesure sur 20 modèles a été arrêtée après 66 min à 1 522/1 649 lignes : aucune boucle (4 fils actifs), mais les
lignes restantes étaient celles de eeK44ys1Xegvxfo7bi2O (8 315 fichiers), réimporté puis redessiné (canevas, aperçu,
panneau) pour chaque changement de chaque propriété. Mesurer sur de petits modèles (`--only`) ou en `--no-ui`.
