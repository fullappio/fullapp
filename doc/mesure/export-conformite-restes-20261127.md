# Export : derniers réglages lus mais non exportés (27/11/2026)

Branche `export-conformity-last`, sur mabzawork (Linux, Flutter de `~/development/flutter`).

## Constat

`--conformity --only WTia2vocFBedGeNC49J4,mcZqYMLon5kuf3v56ALt --no-ui`, avant : 32 lignes ✗ dans la colonne
« d export ». Chaque ligne a été relue (valeur changée et code exporté) : presque toutes sont des réglages que FlutterFlow
n'écrit pas non plus à l'endroit mesuré, l'export les écrivant déjà ailleurs (✓ dans l'inventaire complet du 27/11) :

| Ligne | Endroit mesuré | Pourquoi FlutterFlow ne l'écrit pas |
|---|---|---|
| `PageView.indicatorOptions.*` (10 lignes) | composant `pagamento` | `hasIndicator` faux : pas de points |
| `TextField.inputDecoration.border*`, `focusBorderColor`, `errorBorderColor` | mcZq…, `HomePage` | `inputBorderType: none` : `InputBorder.none` |
| `TextField.trailingIconValue`, `showClearButton` | WTia…, `Login` | champ mot de passe : le suffixe est l'œil |
| `Chart.lineChart.lines[].curved/fillBelowLine/showDots` | WTia…, `Painel` | `chartType: BAR` |
| `Image/CircleImage.cacheFadeDuration` | mcZq… | image d'asset, ou `cached: false` |
| `Image.type` | mcZq… | chemin d'asset du projet : en Network, aucune adresse |
| `Column.primary` | mcZq… | la Column ne défile pas |
| `Scaffold.navBarItem.show` | WTia… | l'app n'a pas de barre de navigation |
| `Button.text`, `Button.width` | WTia…, `detalhes` | 2ᵉ enfant d'une Column générée : seul le 1ᵉʳ est le modèle des éléments |
| `CheckboxListTile.subtitle.themeStyle` | composant `StatusServico` | sous-titre vide |
| `LIST_MAP` (inventaire complet) | Q5HI…, `HomePage` | occurrence dans une action désactivée (`disableAction`) |

La mesure les classe « · » avec leur motif (`conformity::not_written_here`, `after_first_generated`, actions
désactivées). La perturbation ne renomme plus une variable, un champ ou une fonction (`REFERENCES`) : renommés, ils
étaient inconnus du projet (`StaggeredView.visibility.visibleValue` : `escolhaTrue ✱`) ; elle change une valeur, dans le
premier élément d'une liste qui en a une. `FULLAPP_CONFORMITY_DUMP=<dossier>` écrit, pour chaque ligne restée ✗ à
l'export, le fichier, le chemin et la valeur avant/après.

## Corrigé

- **Widget personnalisé ancien** : un nœud `Container` qui nomme son widget par `customWidgetName` (66 instances dans
  31 modèles, dont Datepicker2 de WTia…, page `atividadesAgendadas`) était importé comme un Container vide ; il est
  importé en widget personnalisé, avec ses arguments et son callback (trigger `CALLBACK` : ✗ → ✓).

## Mesures

- `--conformity --only WTia2vocFBedGeNC49J4,mcZqYMLon5kuf3v56ALt --no-ui` : colonne « d export » 32 ✗ → 2 ✗ (lecture
  inchangée). Restent, hors périmètre (`.agents/feedback/2026-11-27-export-restes-bordure-titre-etat.md`) : la bordure
  d'un Container donnée par sa seule couleur (FlutterFlow écrit `Border.all(color: …)`), le titre d'un CheckboxListTile
  lié au document de la requête d'un ancêtre.
- `--marketplace-compile`, 10 modèles (WTia…, mcZq…, Q5HI…, BXjI…, et 6 modèles à widgets personnalisés anciens :
  3UhgN09S…, Xb58qnZd…, vvTUc1QQ…, HIJwTmhH…, UFXxzxTA…, YBjOpZFS…) : **10 compilent, 0 erreur Dart**.
- `cargo test conformity::` 8 réussis, `cargo test ff_import` 51 réussis, `cargo test custom_widget` 8 réussis (suite
  complète non lancée ici).
- `golden/export.sh` (Linux) : T5 identique à la référence, analyse sans erreur ni compte en hausse (Flutter 3.38.9).
