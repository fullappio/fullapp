---
date: 2026-11-26
type: fonctionnalite
cible: src/ff_import.rs, src/ff_import_data.rs, src/codegen (export des modèles de la marketplace)
statut: ouvert
---

## Observation

Test Live compile les modèles en local, mais la conversion bloque ou appauvrit le résultat : Meal Planner
(`NKc7J3P074sJZWolBNzv`) s’arrête à l’export (« Non-existent Collection specified in backend query » sur
Onboarding_CreateAccount, AboutUs, Dashboard, MealDetails, Profile, accordionSection) ; Hotel UI/UX
(`RLmrETbBNgZWqujnYMG4`) et Apartment Rental (`g0VCxVEYrNh6eqGnumjx`) échouent à la compilation Dart sur des polices
personnalisées exportées comme Google Fonts (`GoogleFonts.brazila`, `GoogleFonts.sFPRO`) ; Real Estate et Music App
Streaming compilent mais leurs textes valent « Hello World ».

## Contexte

Vérification de bout en bout de Test Live (branche `marketplace-test-live`) : import dans une instance FullApp,
export, `flutter build web`, service local et ouverture du navigateur.

## Action proposée

Côté conversion (agents de l’import) : importer les collections Firestore des modèles (ou ne pas exiger la collection
pour exporter une requête de modèle), exporter les polices non Google comme polices d’assets, et lire les textes des
widgets des archives de la marketplace.

## Critère de vérification

`fullapp --test-live NKc7J3P074sJZWolBNzv` atteint « Running » et la page servie montre les écrans de Meal Planner ;
Hotel UI/UX compile sans erreur `GoogleFonts.*`.
