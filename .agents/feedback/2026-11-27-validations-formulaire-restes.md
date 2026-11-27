---
date: 2026-11-27
type: fonctionnalite
cible: src/form_validation.rs, src/actions.rs (Validate Form)
statut: integre
---

**Observation** — Les règles de Form Validation sont lues, montrées et exportées pour TextField, PinCode et DropDown.
Deux formes de `validations[]` restent seulement gardées (lues, panneau « Required ») sans effet à l'export :
`datePicker` (32 occurrences) et `uploadData` (89), et l'action de `dropDown.onValidationError` (snackbar, action
personnalisée : 30 occurrences).

**Contexte** — Mission « réglages absents du modèle » (27/11) : la date choisie et le fichier téléversé n'ont pas de
place d'état dans le code exporté (sortie locale de l'action), et l'action en cas d'erreur demande le lecteur
d'actions.

**Action proposée** — Garder la date choisie et le fichier téléversé dans `_values` à l'export des actions
`date_time_picker` et upload, puis les vérifier dans Validate Form (`form_validation::choice_checks`) ; lire
`onValidationError.actionOnError` avec `ff_import_actions` et l'exécuter avant `return`.

**Critère de vérification** — Un modèle à `datePicker` requis (4NEI2EV2uLI7XofXbLiK) : Validate Form vaut false tant
qu'aucune date n'est choisie, à l'export comme dans l'aperçu.

**Résultat (27/11, branche `export-dropdown-forms`)** — Intégré : la date et le fichier sont gardés dans `_values` par
leur action (`form_validation::KEEP`) et vérifiés par Validate Form ; « On Validation Error » est lu
(`ff_import_actions::Reader::form_errors`) et exécuté avant que Validate Form ne rende false, à l'export et dans
l'aperçu. Le critère est mesuré sur RideNexaApp (cQnGrNPZ9l7J2QizvRE7, date requise et snack bars) : dans
4NEI2EV2uLI7XofXbLiK la règle de date n'est pas requise.
