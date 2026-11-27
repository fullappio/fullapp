---
date: 2026-11-27
type: fonctionnalite
cible: src/conformity.rs, src/widgets/image.rs, src/widgets/*.rs (export des propriétés)
statut: ouvert
---

## Observation

Branche `marketplace-export-final` : les deux échantillons (30 et 40 modèles) passent `dart analyze` sans erreur.
Dans la colonne « d export » du tableau de conformité (`/home/mabza/marketplace-data/conformity/conformite-20261127.md`,
193 lignes ✗), ont été traités : `fontWeightValue` (Text, RichTextSpan), `TextField.maxLinesValue` (et
`minLinesValue`), `ON_TIMER_END` (Timer : `onEnded`), `ON_TOGGLE_ON` / `ON_TOGGLE_OFF` d'une MouseRegion
(`onEnter` / `onExit`), la longueur d'une ProgressBar linéaire (`size.width`, px ou %).

Restent à mesurer de nouveau puis à traiter, ligne par ligne :

- Mesure : `conformity::code` ne compare que le fichier de la page ou du composant. Les propriétés de la page qui
  vont dans `main.dart` (`Scaffold.navBarItem.*`, 6 581 occurrences) sont comptées « non exportées » à tort.
- Changements sans effet sur le code de FlutterFlow non plus (le `mostRecentInputValue` d'une visibilité,
  `padding.type`) : à exclure de la colonne plutôt qu'à « corriger ».
- Lus mais non exportés : CircleImage `dimensions.height` (le diamètre seul est écrit ; essai retiré, il cassait
  le cas de l'éditeur où la hauteur garde sa valeur par défaut : il faudrait une marque d'import), Button `hover*`,
  PinCode (taille, bordure, clavier), Calendar, Chart, Tooltip, GoogleMap (`mapStyle`, `mapType`, `markerColor`),
  CheckboxListTile / SwitchListTile (`contentPadding`, `density`), Spacer `flexValue`, Container `elevationValue`,
  `Image.darkModePath`, actions `animation`, `auth:LOGIN` / `auth:CREATE_ACCOUNT` (retirées sans changer le code).

## Action proposée

Mesurer le code de toute l'app pour les propriétés de page ; exclure les métadonnées ; reprendre la liste ci-dessus
avec `fullapp --conformity <zips> --only <id>` sur le modèle de chaque ligne.

## Critère de vérification

Colonne « d export » : plus aucune ligne ✗ hors métadonnées, mesurée sur le tableau complet.
