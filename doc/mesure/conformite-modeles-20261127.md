# Conformité des modèles de la marketplace — 27/11/2026

Branche `marketplace-conformity`, rebasée sur main (après marketplace-leftovers). Zips régénérés par `native.py`
dans `/home/mabza/marketplace-data/conformity/zips` (629), médias en cache.

## Commandes

- `fullapp --marketplace-compile <zips> --work <dossier> [--only …] [--build-web …]` : export, `flutter pub get`,
  `dart analyze` (et `flutter build web`) de chaque modèle (AGENTS.md). Le corpus entier n'a pas été relancé après les
  corrections (décision du 27/11 : échantillon de 30 modèles seulement).
- `fullapp --conformity <zips>` : inventaire mesuré (une occurrence de chaque élément changée dans son archive, import,
  canevas, aperçu, panneau et code comparés). Tableau complet : `/home/mabza/marketplace-data/conformity/
  conformite-20261127.md` et `.json` (3 138 lignes, 1 023 s, 5 mesures à la fois ; mesuré avant le rebase).

## Avant / après

| Mesure | Départ | Après |
|---|---:|---:|
| Banc d'import : modèles sans erreur ni action laissée de côté | 613 / 629 | 624 / 629 |
| Valeurs non lues | 1 177 | 107 |
| Actions laissées de côté | 17 | 0 |
| Erreurs du panneau des problèmes (dont « Document reference in Update Document ») | 15 (2) | 13 (0) |
| Compilation, les 629 (départ) | 346 compilent, 3 249 erreurs, 23 échecs avant l'analyse | non relancé |
| Compilation, échantillon de 30 (couvre 181 des 190 types de widgets, actions et déclencheurs) | 7 compilent, 244 erreurs, 3 échecs | 14 compilent, 69 erreurs, 0 échec |
| Build web (Meal Planner, piano IXDC24, Quiz - Finale, Ultimate Widget Pack) | — | 2 construits ; 2 en erreur Dart |

Une passe complète intermédiaire (avant le dernier bloc, arrêtée à 540 modèles par la limite de durée) comptait
366 modèles qui compilent sur ces 540.

## Inventaire (part des occurrences mesurées)

| Famille | Types | Occurrences | a lu | b canevas | b aperçu | c panneau | d export |
|---|---:|---:|---:|---:|---:|---:|---:|
| widgets | 84 | 353 965 | 100 % | 100 % | 100 % | 100 % | 100 % |
| propriétés | 2 894 | 2 376 341 | 68 % | 65 % | 63 % | 94 % | 95 % |
| déclencheurs | 37 | 29 254 | 100 % | · | · | 100 % | 99 % |
| actions | 88 | 49 004 | 100 % | · | · | 99 % | 98 % |
| sources de valeur | 35 | 147 251 | 68 % | 36 % | 5 % | 42 % | 99 % |

Une occurrence par ligne : une propriété dont la valeur changée ne change rien (sa valeur par défaut, une métadonnée
comme `padding.type`, `borderRadius.type`, `translationIdentifier`) compte « non lue ». À reprendre en tête :
`Text.text.selectable` (70 541 occurrences), `Container.container.animationDurationValue`, `Text.text.textAlignValue`,
`Scaffold.scaffold.backgroundColorValue` et `navBarItem.*` (non lus) ; `Text.text.fontWeightValue`,
`TextField.textField.maxLinesValue`, couleurs de ProgressBar, déclencheurs ON_TIMER_END / ON_TOGGLE_ON / OFF (lus, non
exportés à l'occurrence mesurée) ; sources CONSTANTS, DESIGN_TOKENS, FIRESTORE_REQUEST, ENUMS.

## Reste

- Erreurs Dart de l'échantillon : arguments liés `{{var:…}}` encore écrits en jeton à un endroit (StoryBot, GemLuxe :
  « Expected an identifier »), paramètres requis d'un widget personnalisé non passés (GemLuxe), listes `List<dynamic>`
  vers des paramètres typés (`List<DocumentReference>` des `create…RecordData`), noms de pages et de requêtes
  (`Login`, `MainMenu`, `query…`) dans des composants, classes d'enregistrements Firestore et Supabase lues par le code
  personnalisé (ElectroStock).
- Fichiers de code personnalisé et Library Values : absents des zips (journal du 27/11) ; l'archive Rust du portage
  (branche marketplace-rust-import) les écrit, leur lecture dans `ff_import` reste à faire, et les deux commandes de
  contrôle sont à passer à `marketplace_bench::Source::all` après sa fusion.
