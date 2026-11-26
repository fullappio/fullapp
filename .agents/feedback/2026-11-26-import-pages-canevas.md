---
date: 2026-11-26
type: fonctionnalite
cible: src/layout/forms.rs, src/layout/editor.rs, src/model.rs (AppBar, Page)
statut: integre
---

## Observation

Après la migration des modèles de la marketplace (branche `marketplace-import-pages`), trois écarts restent visibles
sur le canevas et ne relèvent plus de l’import :

1. Un TextField avec libellé et indication dessine les deux en ligne, superposés (FinWallet « Email Address » sur
   « Enter your email… », Blurred Shapes Login). Flutter masque l’indication tant que le libellé est en ligne ; les
   captures FlutterFlow montrent un libellé flottant au-dessus de l’indication.
2. Une liste générée depuis un champ de document Firestore (« generatorVariable » de source FIRESTORE_REQUEST) montre
   son modèle une fois (`layout/editor.rs::copies` exige une source calculable) ; FlutterFlow le répète
   (Meal Planner, « Select your diet » : quatre `[dietType]`).
3. Le modèle n’a pas d’emplacement pour les widgets `leading`/`actions` d’une AppBar ni pour le contenu d’un Drawer :
   l’import les lit (leurs clés sont connues) mais ne peut pas les ranger ; il le dit dans le rapport
   (« the Drawer holds N widgets… »). ~600 actions des modèles portent sur ces widgets (agent des actions).

## Contexte

Vérification visuelle de Meal Planner, FinWallet, Treads.io, UpHomes, Blurred Shapes Login et Clean Welcome Page
(harnais `--audit-browser`, captures officielles du catalogue).

## Action proposée

1. Dans `forms::input_decorator`, appliquer la règle de Flutter (indication cachée sous un libellé en ligne) ou le
   libellé flottant des captures FlutterFlow, d’après une capture 69-textfield avec les deux textes.
2. Dans `editor::copies`, répéter aussi un modèle importé dont la liste vient d’une requête ou d’un champ de document.
3. Ajouter `AppBar::leading` / `AppBar::actions` et `Page::drawer_root` (canevas, export, aller-retour YAML), puis les
   remplir dans `ff_import::read_project`.

## Critère de vérification

`fullapp --marketplace-pages-bench` ne signale plus de contenu de Drawer non rangé ; FinWallet loginPage montre
« Email Address » au-dessus de « Enter your email… » ; EditPreferences de Meal Planner montre quatre lignes de régime.

## Suite

Fait sur la branche `marketplace-slots` : libellé flottant (0,75, ouvert dans la bordure d’un contour) au-dessus de
l’indication et `FloatingLabelBehavior.always` à l’export ; listes générées depuis une requête ou un champ de document
répétées sur le canevas (`generator_query`), un composant qui reçoit leur élément montrant le libellé de son paramètre
(« [dietType] ») ; `AppBar::leading/actions/bottom`, titre de tout type, `DrawerOptions::child` et `Page::slots`.
`--marketplace-pages-bench` compte les widgets de l’archive absents du projet : 0.
