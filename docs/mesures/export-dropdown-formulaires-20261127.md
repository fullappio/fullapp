# Export : listes déroulantes de FlutterFlow, validations de formulaire, derniers restes (27/11/2026)

Branche `export-dropdown-forms`, sur mabzawork (Linux, Flutter 3.38.9).

## Ce qui change

- **DropDown comme FlutterFlow** (décision prise) : chaque liste déroulante est exportée en `FullDropDown`, le
  `FlutterFlowDropDown` de FlutterFlow sur le paquet `dropdown_button2` (2.3.9, la version qu'épingle FlutterFlow,
  ajoutée au `pubspec.yaml` ; importée seulement par `lib/core/widgets/full_drop_down.dart`). `DropdownButton2` pour
  plusieurs choix, une recherche, le menu sous le champ (Fix Position : `isOverButton: false`), une hauteur maximale ;
  le `DropdownButtonFormField` de Flutter quand le menu s'ouvre sur le champ (avec le libellé « DropDown Label Text »).
  Décalage du menu, élévation, bordure (et sa couleur au focus), remplissage, marge, soulignement, icône, libellés des
  options, recherche (champ et filtre), multi-sélection (cases, menu ouvert) : comme FlutterFlow. L'export standard
  (`DropdownButtonFormField` / `DropdownMenu` écrits en ligne) est retiré : **toutes les listes déroulantes exportées
  changent**. Le canevas dessine la même structure (`DecoratedBox` › bouton de `dropdown_button2`, ou le champ de
  formulaire et son soulignement) ; l'aperçu compilé exécute le code exporté.
- **Validations de formulaire** : une règle `datePicker` ou `uploadData` (lue aussi par `legacyNodeKey`) vérifie la date
  choisie ou le fichier téléversé par l'action du widget qu'elle nomme : l'action le garde dans `_values['<widget>']`
  (réglage `keep`), Validate Form le vérifie après les validateurs des champs, comme le code de FlutterFlow ; l'action
  « On Validation Error » (`actionOnError` : snack bar, action personnalisée…) est lue avec la règle et exécutée quand
  son choix manque, avant que Validate Form ne rende false — à l'export et dans l'aperçu. Une liste déroulante à choix
  multiples est vérifiée sur sa liste.
- `CircleImage`/`Image` : un chemin pris à une variable que l'import ne liait pas (champ d'une structure de l'App State,
  paramètre de composant lu avec opérations, document) est lié comme la valeur d'un Text ; `cached` s'applique.
- `LIST_MAP` : une liste d'enum filtrée garde son type (`RealtimeAction.values.where(…).toList()`), l'enum étant nommé
  d'après sa clé (un nom ancien, « xanoWsMessageType », n'existait plus).
- `createdDocumentReference` défini deux fois (Kanban, DBwtGJ3AJc4vh0csGewE) : Create Document sans sortie écrit
  `await ….doc().set(…)` sans variable.
- `StaggeredView.emptyListWidget.center` remesuré sur un StaggeredView généré (WTia2vocFBedGeNC49J4) : ✓ à l'export.
- Porte T5 (régressions de main) : import inutile de `/core/widgets.dart` (le mot `async` d'un getter de `auth_stub.dart`
  était pris pour un nom déclaré), code écrit après `return` (Return Value, Terminate, Break), `if (false)` à la place
  d'une condition par fonction personnalisée (Medica), `{dynamic data}` perdu par les blocs d'actions (online_actions),
  `dart:typed_data` en trop dans `action_utils.dart`, import de util gardé pour une variable locale `max` ;
  `golden/analyze.sh` lit un message sur plusieurs lignes et ne passe plus les règles par `awk -v`.
- Erreurs Dart de l'échantillon corrigées : liste passée à un composant depuis un élément de liste (`String` pour
  `List<String>?`), `List<dynamic>` donné à `List<int>` d'une fonction, `CustomToast` déclaré par deux actions
  (`ambiguous_export` : caché des deux exports), `hasData()` d'un champ `data` à côté d'un champ `hasData`.

## Mesures

- `cargo test` : 1 797 réussis, 0 échec, 41 ignorés.
- `golden/export.sh` : différences voulues (celles de main depuis le 24/11 et celles-ci) ; analyse : aucune erreur,
  aucun compte en hausse sur les 11 projets (Flutter 3.38.9). Référence refaite sous Linux (`--update`) ; celle de
  macOS est à refaire sur le Mac.
- `--marketplace-compile`, 20 modèles (DropDown, Form, date et fichier requis, actions d'erreur, LIST_MAP, Kanban,
  StaggeredView, images liées) : **20 compilent, 0 erreur Dart** ; build web de 3 (BXjI90NDvjVEGqyBRS1g,
  mcZqYMLon5kuf3v56ALt, cQnGrNPZ9l7J2QizvRE7) : 3 réussis.
  Échantillon : tFk5HBpCtJZrffeQyOeu, cQnGrNPZ9l7J2QizvRE7, eCmPVWRWDbXLacEQNaAC, N5KOSS0x0pDz6Rbhvqvm,
  4NEI2EV2uLI7XofXbLiK, 4zwO8BkfEpkDBnEYuFUK, XPj28SQTMkmQle1RNXZx, BXjI90NDvjVEGqyBRS1g, Q5HICbTYpkySLfwbM1lp,
  WTia2vocFBedGeNC49J4, DBwtGJ3AJc4vh0csGewE, dZL7GhSz4CAPLvxhaFFW, Fr6qknf0kvkqUrjrFqKS, sLksRUP88tbeYH0Oyz79,
  duFUJD0XmkTKi7jW9jVU, 88oEwYGT97fLNjuC1zkF, vmhlNfnF2qACw4qr3hlu, LWpsNS00rP7zyjL0LzEn, mcZqYMLon5kuf3v56ALt,
  7YbPf6R4gKKpxem1xiHY.
- Code exporté vérifié : RideNexaApp (cQnGrNPZ9l7J2QizvRE7) garde la date (`_values['1843'] = datePicked`) et montre
  ses snack bars « Please select the date » avant de s'arrêter ; Footique (tFk5HB…) appelle son action personnalisée
  quand le pays n'est pas choisi.
- `--conformity --only` BXjI90NDvjVEGqyBRS1g, mcZqYMLon5kuf3v56ALt, Q5HICbTYpkySLfwbM1lp, WTia2vocFBedGeNC49J4 (649
  lignes) : `DropDown.dropDown.fixPosition` ✓ dans les cinq colonnes ; `CircleImage.image.cached` ✓ à l'export ;
  `StaggeredView.emptyListWidget.center` ✓ à l'export. Restent ✗ à l'export, hors de cette mission (journal
  `2026-11-27-export-restes-conformite.md`) : indicateur du PageView d'un composant, bordure et icône de fin d'un
  TextField, options des courbes d'un Chart, `cacheFadeDuration`, visibilité liée d'un StaggeredView, `LIST_MAP`/`ENUMS`
  mesurés en retirant toute la source (l'expression devient illisible).

## Limites

- Une règle `uploadData` ou `datePicker` qui nomme un widget sans action de date ou de téléversement (ClassAttendance,
  Basic KYC) ne vérifie rien : aucune valeur ne peut la satisfaire.
- La date ou le fichier gardé pour une règle ne s'efface pas avec Clear Uploaded Data.
