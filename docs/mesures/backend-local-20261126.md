# Backend local des modèles — mesures et vérification (26/11/2026)

Branche `marketplace-local-backend`. Module `src/local_backend*` (voir `AGENTS.md`, « Backend local des projets »).

## Ce que fait FullApp, en Rust

- **Branchement** : `ff_import::marketplace_project_at` appelle `local_backend::attach` (Clone for Free, Test Live,
  banc). Un modèle qui utilise Firestore, Firebase Auth, le stockage Firebase ou une action Firebase passe sur le
  Firebase local (`local.firebase`, projet `demo-…`, options de démonstration) ; un modèle Supabase sur le Supabase
  local (`local.supabase`, tables déduites de ses requêtes et actions, schéma OpenAPI appliqué) ; tous ont
  `local.services` (carte de démonstration, achats RevenueCat et notifications simulés).
- **Émulateurs Firebase** (`local_backend::emulators`) : FullApp écrit `firebase.json` et les règles, choisit les
  ports (9399/8399/9398, sinon libres), lance `firebase emulators:start` dans son propre groupe de processus, attend
  que les ports répondent, garde les données (`--export-on-exit`/`--import`), et l'arrête au dernier bail rendu.
- **Outils** (`local_backend::tools`) : Node ≥ 20, Java ≥ 21, `firebase-tools` cherchés (PATH, Homebrew, nvm,
  Volta, JDK installés, Android Studio) ; ce qui manque est dit avec la commande à taper, et
  `fullapp --local-backend install` (ou le bouton « Install the local backend tools ») télécharge Node.js 24,
  Temurin 21 et `firebase-tools` dans `<data>/local-backend/tools`.
- **Données d'exemple** (`local_backend::seed`) : écrites par l'API REST des émulateurs (`documents:commit`, en
  propriétaire) ; valeurs d'après le nom et le type des champs, les références du schéma, les images du modèle et
  ses valeurs d'exemple (`mostRecentInputValue`) ; compte `demo@fullapp.dev / fullapp123` et comptes que le modèle
  utilise lui-même (Threads : `jasper@nomo.codes / 123456`) ; chaque compte créé dans l'app reçoit ses
  enregistrements (copie de ceux du compte de démonstration, document `users` complété).
- **Supabase** (`local_backend::supabase_server`) : serveur HTTP + WebSocket intégré (GoTrue, PostgREST, stockage,
  temps réel Phoenix 1.0/2.0), données par projet dans `<data>/local-backend/supabase/`.
- **App exportée** : `lib/backend/local_backend.dart` lit `fullapp_backend.json` (écrit par Test Live / Run Mode à
  côté de l'app web) et branche Firebase sur les émulateurs (`useAuthEmulator`, `useFirestoreEmulator`,
  `useStorageEmulator`) ; `SupaFlow` prend l'URL et la clé du serveur local.

## Banc `fullapp --marketplace-bench` (629 modèles)

| | avant (main du 26/11 matin) | après (même base) | après rebase sur main (emplacements fusionnés) |
|---|---:|---:|---:|
| erreurs | 1 442 | 702 | 717 |
| erreurs de configuration de compte | 744 | 0 | 0 |
| « Firebase Auth or Supabase must be properly configured… » | 217 | 0 |
| « In order to use Firebase… » | 217 | 0 |
| « Firebase Setup — … config files are not uploaded » | 155 | 0 |
| Google Map sans clé (erreurs) | 88 | 0 (un avertissement « carte de démonstration ») |
| Supabase (non activé, table absente du schéma, Auth) | 52 | 0 |
| RevenueCat / « Firebase functions not deployed » (push) | 10 | 0 |

Les erreurs ajoutées par la base rebasée (dimensions de Custom Widgets, styles « Custom », icônes fa:thin) viennent
des widgets d'AppBar et de Drawer que la branche « emplacements » lit désormais. Les 5 « Email required! » restants (Journeasy, Balanced Being) viennent des constantes lues par leur seule clé : la
correction est sur la branche de l'agent widgets (« Constantes par clé »). Une erreur visible désormais
(ElectroStock, « Update Row … needs its matching rows ») est un défaut du modèle lui-même (`matchingRowsQuery: {}`).

## Test Live de bout en bout (harnais `--audit-browser … --test-live`, Chromium headless)

| Modèle | Compte | Listes | Détail |
|---|---|---|---|
| Meal Planner `NKc7J3P074sJZWolBNzv` | création (onboarding → Create Account) et connexion démo | grille « This week's meals » : 8 plats de Firestore | MealDetails lit son document (favori coché pour le compte démo) |
| Legacy `88oEwYGT97fLNjuC1zkF` | création + profil, connexion | PageView « eras » : 8 ères de Firestore | page « entries » : 8 questions de Firestore |
| FirestoreToCSV `Gli4Cq5Y6BXPIGqXIBUK` | — | produits semés (Smart Watch, Desk Lamp…) | — |
| Threads `458zYG19Mc3X9Ux8s5UZ` | « Get Started » = connexion avec le compte du modèle (créé localement) | fil d'accueil généré depuis Firestore | — |
| MovieApp `iltmelbvgnDIUTwtvYF8` | connexion démo | carrousel + grille « Movie For You » (City of Lights, Midnight Express…) | page « details » ouverte (son filtre vient d'un paramètre non lu par l'import) |
| SimpleBlog `Uk9cmjDqtpcFUz2puFaa` | création de compte puis connexion | 8 articles (titres dans l'arbre d'accessibilité ; image de carte non importée) | page de l'article ouverte |
| Replicate Drawing `43jZGI4gyqWPE4kplm4v` | invité (connexion anonyme de l'émulateur) | — (sa barre d'onglets ne navigue pas) | — |
| Supabase (client `supabase_flutter` 2.16 réel) | signUp, signIn, mot de passe refusé | select/filtres/tri, `.stream()` en direct | `single`, `maybeSingle`, insert/update/delete |

Captures : `evidence/backend-local-20261126/` (hors git). Code exporté de ces 7 modèles : `dart analyze` sans erreur.

Les textes liés à un paramètre de composant (« [meal_name] »), les textes « Hello World » et la navigation de
Replicate Drawing relèvent de l'import (agents widgets et compilation).

## Installation vérifiée

Environnement vide (`HOME` factice, `PATH=/usr/bin:/bin`, Java 17 seulement) :
`fullapp --local-backend install` → Node.js 24.22.3, Temurin 21, `firebase-tools` 15, émulateur Firestore en 26 s
(≈ 820 Mo) ; `start` sur des ports libres (les préférés étant pris), `stop` sans processus restant.
