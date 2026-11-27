---
date: 2026-11-26
type: fonctionnalite
cible: src/ff_import.rs (icon_value), scripts/marketplace/assets.py (HOSTS), src/codegen (état de page non déclaré)
statut: integre
---

## Observation

Les emplacements de l’AppBar et des Drawers sont maintenant dessinés (branche `marketplace-slots`) ; ils montrent des
écarts qui ne tiennent pas aux emplacements :

1. Les icônes d’une police d’icônes personnalisée (`isCustom: true`, famille « Menu » de ShopApp
   QGCIxsGZCLvcnDz1aM0l) sont dessinées comme une lettre (« M », « B ») dans le leading comme dans le corps.
2. Une image d’un leading (4Fmp1s3QLLFuWnDDFklE, `www.news-medical.net`) n’est pas dans le cache : `assets.py` ne
   télécharge que les hôtes de `HOSTS` (`--marketplace-pages-bench` : « not on this computer: 1 »).
3. Les exports des modèles touchés gardent des erreurs `flutter analyze` qui existaient avant la branche : noms d’état
   de page non déclarés (`searchonof`, `cart` de ShopApp), `onGestureDetectorLocalPositionX`, `delta`, `itemNo`
   (shadcn ui, Fitness Onboarding), conversions String → int (Converto). Meal Planner passe sans erreur.

## Contexte

Captures avant/après de Converto, ShopApp, FinWallet, Meal Planner et Blurred Shapes Login (harnais
`--audit-browser`, action `open_template`) ; `flutter analyze` des exports avant/après.

## Action proposée

1. Lire les polices d’icônes personnalisées des modèles (`customIcons` du thème) et les dessiner par leur point de code.
2. Accepter dans `assets.py` toute adresse d’image d’un emplacement, ou lister l’hôte manquant.
3. Déclarer les états de page que les actions et les conditions lisent ; écrire les entrées des gestes
   (`details.localPosition`) sous le nom que FlutterFlow leur donne.

## Critère de vérification

Leading de ShopApp HomePage : l’icône de menu, non la lettre « M » ; `--marketplace-pages-bench` : 0 image absente ;
`flutter analyze` des exports de ShopApp, shadcn ui et Fitness Onboarding sans erreur.

## Suite

Branche `marketplace-leftovers` (le 27/11) :

1. Fait : les familles d’icônes du thème (`customIconFamilys`) sont lues, leur police prise dans le cache des médias,
   déclarée pour le canevas, l’aperçu et l’export (`fonts:` du pubspec) ; le leading de ShopApp montre l’icône de menu.
2. Non fait dans `assets.py` (règle du projet : aucune logique produit en Python ; le téléchargement des médias passe
   en Rust). Hôtes à couvrir : voir `2026-11-27-medias-hotes-manquants.md`.
3. Fait : ShopApp, shadcn ui kit, Fitness Onboarding et Converto exportés et analysés (état « Local State » ancien lu
   comme état d’app, entrées des gestes `details.*`, arguments des callbacks de composant, clés d’état partagées par
   des pages copiées) ; voir le rapport de la branche pour l’échantillon de 40 modèles.
