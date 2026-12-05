# Projets de test

Les projets enregistrés qui servent aux portes : T5 (`golden/export.sh`, le code généré), le banc des pages
(`golden/page/`), et des tests unitaires. Ce sont de vrais projets de l'éditeur (format 5), enregistrés tels quels.

## Les médias d'un projet vivent avec lui

Une image (ou un fichier : Lottie, Rive, vidéo, base SQLite) importée dans un projet est copiée dans le dossier
`<projet>.media/` à côté du fichier du projet (`media::storage_dir`, `media::import_file`). Pour lire un média,
l'application (éditeur, canevas, export, ligne de commande avec `--project`) le cherche (`media::local_path`) :

1. un chemin absolu tel quel, s'il existe ;
2. un chemin relatif à partir du dossier du fichier du projet, sinon du dossier courant ;
3. par son nom de fichier dans le dossier `.media` du projet : un chemin absolu d'un autre ordinateur, ou de l'ancien
   nom du projet (`/Users/…/my_ai_app-…-5.media/x.png`), retrouve le fichier quand le projet a été déplacé ou copié
   avec son dossier `.media`.

Rien d'autre : pas d'ancien dossier d'export (`~/FullApp Projects/<paquet>/assets/images/`, que l'export réécrit et
qui n'appartient pas au projet), pas de recherche sur le disque. Un média introuvable est une erreur de l'export
(« Image unavailable ») et l'app montre l'erreur de Flutter.

Ici, les médias sont dans `ai_small.media/`, `medica.media/` et `vocostar.media/`, désignés par un chemin relatif au projet
(`medica.media/doctor_lea_1d7c830b55cbb775.jpg`) : les portes donnent le même résultat sur toutes les machines. Le nom
du fichier exporté se calcule sur ce chemin (`media::export_path`), donc ne dépend pas non plus de la machine.

## vocostar.json : refait depuis l'archive de FlutterFlow (18/11)

L'ancien fichier venait d'un import enregistré quand le format 5 jetait les marques de l'import (listes générées,
valeurs UI Builder, image sans chemin…) et sans les variables d'état ni le code personnalisé du projet : comparé aux
captures de FlutterFlow (`evidence/rubriques20261114/rebuild-after/21-vocostar-captures/flutterflow/`), presque chaque
page différait. Il est refait avec l'importeur depuis l'export YAML du 15/11 (`vocal-transform-z2j7dp_yamls (1).zip`,
sur le Mac dans ~/Downloads) :

    fullapp --flutterflow-to-project "vocal-transform-z2j7dp_yamls (1).zip" vocostar.json

puis les fichiers du projet téléchargés depuis le stockage de FlutterFlow (logo, police d'icônes MyFlutterApp, Lottie)
copiés dans `vocostar.media/` sous un nom relatif. Son export passe maintenant (« ok »).

## vocostar.json : refait depuis l'archive du 20/11, avec ses données et ses actions

Refait par l'importeur depuis `vocal-transform-z2j7dp_yamls.zip` (20/11, sur mabzawork dans ~/vocostar-source), seule
dans un dossier (sans le code exporté à côté, dont les vidéos pèseraient 11 Mo) :

    fullapp --read-flutterflow vocal-transform-z2j7dp_yamls.zip      # 279 actions (0 left out)
    cd golden/project && fullapp --flutterflow-to-project <dossier>/vocal-transform-z2j7dp_yamls.zip vocostar.json

L'import copie lui-même les fichiers du projet dans `vocostar.media/` (`ff_import_data::own_media`, comme un média
ajouté à la main) : les 8 que l'archive nomme, pris au stockage de FlutterFlow. Le projet a ses blocs d'actions, ses
événements, le cache de sa requête, ses dossiers, son storyboard, ses permissions, les réglages des fichiers de
l'archive (authentification personnalisée, Firebase, écran de démarrage, barre d'app…) et toutes ses actions
(`ff_import_actions` : déclencheurs, chaînes, conditions, valeurs liées, transitions). Les identifiants des pages et des
widgets sont neufs à chaque import : le code de référence T5 (`golden/code/vocostar/`) change avec eux.

## appwrite_auth.json : l'authentification Appwrite

Fait par `setting::integration::appwrite::test_project()` (cœur de Build) et écrit par
`cargo test -p fullapp-build-core write_the_test_project -- --ignored` : pages de connexion (`LoginPage`, page
d'entrée) et d'inscription (`SignUpPage`), page connectée (`HomePage`, l'email et l'ID de l'utilisateur, Log Out). Ses
valeurs Appwrite sont factices (`https://appwrite.example.com/v1`, `fullapp-test-project`) ; le test de bout en bout
(voir `AGENTS.md`) les remplace par celles de `~/.config/fullapp/appwrite-test.env`, hors du dépôt.

## appwrite_oauth.json : Google, Apple et invité avec Appwrite

Fait par `setting::integration::appwrite::test_oauth_project()` et écrit par le même test ignoré : la page de
connexion d'`appwrite_auth` avec en plus « Continue with Google », « Continue with Apple » et « Continue as a guest »
(Log In, fournisseurs Google, Apple et Anonymous), et sur la page connectée « Save my account » (vers l'inscription,
qui change l'invité en compte email). Même identifiant d'app que `appwrite_auth` (`com.mycompany.appwriteauth`) : une
seule plateforme à déclarer dans la console Appwrite. C'est ce projet que le test de bout en bout exporte.

## firebase_actions.json : chaque action Firebase

Fait par `setting::project_setup::firebase::export::test_project()` (cœur de Build) et écrit par
`cargo test -p fullapp-build-core write_the_firebase_test_project -- --ignored` : relié au projet factice
`fullapp-firebase-demo` (options Android, iOS et Web, bucket `fullapp-firebase-demo.firebasestorage.app`), Firebase
Auth, push, collections `users` et `items` ; une liste de `items` (Query Collection), un texte lu par Document from
Reference et un bouton par groupe d'actions (Firestore, connexion email, téléphone, Storage, Analytics et push, Cloud
Functions). Son export passe `dart analyze` sans erreur ; éteindre Firebase n'exporte plus aucun code Firebase.
