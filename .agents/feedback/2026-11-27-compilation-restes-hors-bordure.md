---
date: 2026-11-27
type: fonctionnalite
cible: src/ff_import_actions.rs (arguments de composant), import des paramètres de page (Image uploaded_file), canevas (marges de BestOfferOrederDetail)
statut: ouvert
---

## Observation

`--marketplace-compile` sur 18 modèles (mission bordure / CheckboxListTile / état ancien) : 14 compilent ; restent,
hors de ces trois sujets :

- `dqg3hYMoaNNWHdHS54zR` (Calendar View) : `lib/components/week_days.dart:40`, `DayPicker(day: functions.dateInfo(…))`
  passe un `String` à un paramètre `DateTime` (2 erreurs) ;
- `GGbSTey1uRZglk8gJkq7` (MP - Bikz) : actions personnalisées qui appellent des widgets comme des fonctions
  (`FindMyBike`, `PopupHelp`, `EnterPin`, `PopupSettings`) et `SliderTrack`/`SliderThumb` non définis (6) ;
- `9tT53FpFzV8vJRyM4mWh` (tutorialCoach) : `tutorial_run_string.dart:166`, corps qui peut finir sans retour (1) ;
- `DLvXlvmc7liAWqtrk4D9` (PawlyApp) : l'export s'arrête, « Image #… uploaded_file is set from Page Parameters
  « imageUpload », which doesn't exist ».

Canevas de `38mo5HQ7qDM4O6BHunfU` BestOfferOrederDetail : le cadre « Trusted breeder badge » commence à x = 0 (16 sur
la capture officielle), le séparateur vertical entre « Trusted Breeder » et « Since 2018 » est trop haut, l'en-tête
(Share) décalé.

## Contexte

Mission `export-border-checkbox` (27/11) ; pas de binaire de `main` pour comparer, mais aucune de ces erreurs ne touche
une bordure, une liste de requête ou une mise à jour d'état.

## Action proposée

Dire pour chacun si l'erreur vient du code de l'auteur (à laisser, comme FlutterFlow le compile) ou de l'export
(argument de composant converti au type du paramètre ; paramètre de page `imageUpload` déclaré) ; mesurer la marge du
badge contre la capture.

## Critère de vérification

Les quatre modèles : erreurs restantes toutes dans `lib/custom_code/` écrit par l'auteur, export de PawlyApp complet ;
badge de BestOfferOrederDetail à x = 16 sur le canevas.
