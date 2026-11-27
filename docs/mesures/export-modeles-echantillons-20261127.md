# Export Dart des modèles : les deux échantillons — 27/11/2026

Branche `marketplace-export-final`. Échantillons : les 30 modèles de l'agent de conformité (181 des 190 types de
widgets, actions et déclencheurs) et les 40 de l'agent « derniers restes », 67 modèles distincts. Archives
`/home/mabza/marketplace-data/marketplace-local/fullapp`, médias en cache, Flutter 3.38.9.

```sh
./target/debug/fullapp --marketplace-compile /home/mabza/marketplace-data/marketplace-local/fullapp \
  --only <les 67 identifiants> --work <dossier> --jobs 8 \
  --build-web NKc7J3P074sJZWolBNzv,y1ZvSwCvEWBnRtZ4a60j,IxGaeKZXqYWjheS2ilLL,1aDvIbVAzmzL09wtC5Oc,3dvSVO0Mrlce1J7AL5E1
```

## Avant / après

| Mesure | Départ | Après |
|---|---:|---:|
| Échantillon de 30 : erreurs `dart analyze` (modèles en erreur) | 69 (16) | 0 (0) |
| Échantillon de 40 : erreurs `dart analyze` (modèles en erreur) | 20 (7) | 0 (0) |
| Les 67 : modèles qui compilent | 44 | 67 |
| Builds web (Meal Planner, piano IXDC24, Quiz - Finale, Ultimate Widget Pack, Content Creator Toolkit) | 2 / 5 | 5 / 5 |
| `cargo test` | — | 1 769 réussis, 0 échec |

## Ce qui a été corrigé (à la racine, dans l'export ou dans la lecture quand la donnée manquait)

- Blocs d'actions sans paramètre : plus de `{}` vide (« Expected an identifier »).
- Paramètre de page lu par sa clé : une référence garde le nom d'avant un renommage (GemLuxe, ElectroStock).
- Widget Builder : le composant construit reçoit les valeurs liées à la réponse d'API autour (lues par le lecteur
  d'actions), ses callbacks (le flux du widget personnalisé) et la valeur par défaut des autres paramètres.
- Sorties d'action lues hors de leur flux (un autre déclencheur, un widget) : un champ du State, comme le modèle de
  page de FlutterFlow (Movie Template, Quiz - Finale, ElectroStock, Adapty, SmartPickers).
- État d'un composant lu par la page ou le composant qui le contient (`componentNodePath`) : lu dans le registre des
  services de variables, où le composant s'inscrit ; ses changements reconstruisent les pages.
- Code personnalisé : imports des enregistrements Firestore, des lignes Supabase, des composants et pages qu'il
  construit, de `dateTimeFormat` ; un import d'extension n'est plus retiré pour un membre de même nom ailleurs.
- Champs enum d'une structure avec valeur par défaut : accesseur non nul (Adapty).
- Paquets incompatibles avec Flutter 3.38 : surcharges `html`, `fleather`, `archive`,
  `simple_animation_progress_bar` (`KNOWN_BREAKS`) ; paquets des widgets des emplacements et des blocs d'actions.
- Listes `List<dynamic>` données aux listes typées des enregistrements ; type `UploadedFile` ; paramètre enum d'un
  widget personnalisé ; pages importées par les composants qui les nomment ; requête de page lue depuis le titre de
  l'AppBar ; condition de visibilité illisible ; classes de paquets (`Share`…) ; méthode d'une classe absente.
- Colonne « d export » de la conformité : `fontWeightValue` (Text, RichTextSpan), `maxLinesValue`, `ON_TIMER_END`,
  `ON_TOGGLE_ON` / `OFF` d'une MouseRegion, longueur d'une ProgressBar linéaire. Le reste :
  `.agents/feedback/2026-11-27-colonne-export-conformite.md`.

Références modifiées volontairement : `golden/widgets/*_widgets.dart` (le Timer de lib/core prend `onEnded`).
