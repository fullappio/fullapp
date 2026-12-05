# FullApp

Plan et portes de test : `doc/plan/PLAN_MIGRATION.md` ; architecture : `doc/plan/PLAN_ARCHITECTURE.md` ; la carte « où est quoi » : `CONTEXT.md`. Messages de commit en français, sans aucune attribution à une IA.

## Règles de travail

- **Projet Rust.** Toute fonctionnalité du produit (import, conversion, export, téléchargement des médias…) s’écrit en
  Rust dans FullApp. Python, Node ou Dart servent seulement aux analyses et manipulations ponctuelles, jamais dans le
  chemin du produit.
- **Tout d’un bloc, tests à la fin.** Écrire tout le code d’une mission d’un seul bloc, sans compilation, `cargo test`,
  banc, compilation Flutter ni capture intermédiaires. À la fin seulement : une compilation, puis les tests complets et
  les mesures ; corriger en bloc ce qui casse et revérifier une seule fois. Pas d’attentes ni de vérifications
  périodiques toutes les quelques minutes.

## Skills de l’agent

### Suivi des tickets

Les tickets sont des issues GitHub de `fullappio/fullapp`, gérées avec la CLI `gh`. Voir `doc/agent/issue-tracker.md`.

### Étiquettes de triage

Les cinq rôles canoniques gardent leurs noms par défaut (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). Voir `doc/agent/triage-labels.md`.

### Documentation du domaine

Contexte unique : `CONTEXT.md` et `doc/adr/` à la racine du dépôt. Voir `doc/agent/domain.md`.

### Journal d’amélioration

Lorsqu’une discussion révèle une friction, une idée non mise en œuvre ou une piste écartée, capturez-la immédiatement sous `.agents/feedback/` au format décrit dans son README — ne corrigez rien en silence. `/improve-mabza` intègre les entrées ouvertes.

## Taille des dossiers

Budgets (au-delà, faire le ménage avant de continuer) :

| Dossier | Budget | Remarque |
|---|---|---|
| `target/` | 15 Go | `cargo clean --profile dev` s’il dépasse ; le cache incrémental est supprimé après chaque série de compilations |
| `.claude/worktrees/` | 3 worktrees | un worktree fusionné est supprimé avec sa branche |
| `evidence/`, `shots/` | jamais copiés | hors git ; dans un worktree, un lien symbolique vers ceux du dépôt principal |
| `golden/` | pas de gros fichiers | seulement les références des portes (images PNG du banc T6, code exporté) |

- `script/menage.sh` fait ce ménage : caches incrémentaux, sorties des bancs (`target/t6*`), worktrees déjà fusionnés et
  sans changement, `cargo clean --profile dev` si `target/` dépasse 15 Go. Lancez-le après chaque fusion d’agent et avant une série
  de compilations.
- Dans un worktree d’agent : `CARGO_INCREMENTAL=0`. Sur macOS, le dossier de compilation peut être cloné depuis le dépôt
  principal (`cp -Rc`, sans coût disque) ; sous Linux, compilez à neuf (la copie prendrait toute la place).
- Les compilations lourdes et les agents tournent sur mabzawork (`/home/mabza/.t3/projects/uncode/app`, distant git
  `mabzawork`) ; le Mac mini sert à voir le résultat.

## Émulateurs locaux (développement et E2E)

Les services externes branchables de FullApp (GitHub, Google, Apple, Stripe, AWS, Firebase, Supabase, App Store Connect,
Google Play) sont émulés localement : **aucun compte réel, aucune clé réelle, aucune publication réelle** pendant le
développement. Les émulateurs tournent sur **mabzawork** ; le Mac les joint par le réseau, sauf Supabase (loopback,
voir plus bas). Le détail de la dernière campagne et les résultats sont dans
[`doc/mesure/emulate-e2e-20261125.md`](doc/mesure/emulate-e2e-20261125.md).

### Ports, services et comptes

| Service | Port | Émulateur | Compte / clé de test |
|---|---:|---|---|
| GitHub | 4001 | emulate.dev | `fullapp-test/fullapp-test`, jeton `test_token_fullapp` |
| Google (OAuth/Workspace) | 4002 | emulate.dev | `fullapp@example.com`, client `example-client-id.apps.googleusercontent.com` |
| Apple Sign In | 4004 | emulate.dev | `fullapp@icloud.com`, client `com.example.app` |
| AWS (S3) | 4007 | emulate.dev | bucket `fullapp-e2e`, région `us-east-1` |
| Stripe | 4009 | emulate.dev | clients `test@example.com` et `fullapp@example.com` (le test crée `fullapp-e2e@example.com`) ; toute clé `sk_test_…` est acceptée |
| Firebase Auth | 9099 | Firebase Emulator Suite | `fullapp@example.com` / `test1234`, projet `demo-fullapp` |
| Firestore | 8080 | Firebase Emulator Suite | document `e2e/fullapp` dans `demo-fullapp` |
| Supabase GoTrue + PostgREST | 4200 | `@pleaseai/emulate` | `fullapp@example.com` / `test1234`, `supabase_anon_key_example`, table `todos` |
| App Store Connect | 4300 | `@emulates/app-store-connect` | clé `mock-key`, issuer `mock-issuer`, rôle `ADMIN` (JWT ES256 généré par le test) |
| Google Play Developer | 4600 | WireMock (spec Android Publisher) | package `com.fullapp.test`, édition `fullapp-e2e-edit` |

Les autres services d’emulate.dev restent disponibles sur les ports voisins : Vercel 4000, Slack 4003, Microsoft 4005,
Okta 4006, Resend 4008, MongoDB Atlas 4010, Clerk 4011, Linear 4012, Twilio 4013, AI 4014. Le Hub Firebase occupe
4400 et 4500 ; WireMock est donc sur 4600.

Comptes par défaut également présents : GitHub `octocat/hello-world` (`test_token_admin` = admin, `test_token_user1` =
octocat), Google `testuser@example.com`, Stripe `test@example.com`, Supabase `todos` (ligne 1), Firebase
`fullapp@example.com`. Les seeds sont versionnés :

- [`script/emulate.fullapp.yaml`](script/emulate.fullapp.yaml) — comptes emulate.dev ;
- [`script/supabase.emulate.yaml`](script/supabase.emulate.yaml) — Supabase ;
- [`script/wiremock/`](script/wiremock/) — mappings Android Publisher.

### Installation (mabzawork, une fois)

Node **24** est requis par emulate (`registerHooks`) ; Java **21** est requis par Firestore.

```sh
# Node 24 local
mkdir -p ~/tools
curl -fsSL https://nodejs.org/dist/v24.22.3/node-v24.22.3-linux-x64.tar.xz -o /tmp/node24.tar.xz
tar -xJf /tmp/node24.tar.xz -C ~/tools
export PATH=$HOME/tools/node-v24.22.3-linux-x64/bin:$PATH

REPO=/home/mabza/.t3/projects/uncode/app

# emulate.dev
mkdir -p ~/tools/emulate && cd ~/tools/emulate
npm init -y && npm install emulate
cp "$REPO/script/emulate.fullapp.yaml" fullapp.yaml

# Firebase Emulator Suite + JDK 21
mkdir -p ~/tools/firebase && cd ~/tools/firebase
npm init -y && npm install firebase-tools
mkdir -p ~/tools/jdk21
curl -fsSL "https://api.adoptium.net/v3/binary/latest/21/ga/linux/x64/jdk/hotspot/normal/eclipse" -o /tmp/jdk21.tar.gz
tar -xzf /tmp/jdk21.tar.gz -C ~/tools/jdk21 --strip-components=1
cat > firebase.json <<'JSON'
{"emulators":{"auth":{"host":"0.0.0.0","port":9099},"firestore":{"host":"0.0.0.0","port":8080},"ui":{"enabled":false}},"firestore":{"rules":"firestore.rules"}}
JSON
cat > firestore.rules <<'RULES'
rules_version = '2';
service cloud.firestore {
  match /databases/{database}/documents {
    match /{document=**} { allow read, write: if true; }
  }
}
RULES

# Supabase (pleaseai/emulate)
mkdir -p ~/tools/pleaseai && cd ~/tools/pleaseai
npm init -y && npm install @pleaseai/emulate
cp "$REPO/script/supabase.emulate.yaml" supabase.config.yaml

# App Store Connect
mkdir -p ~/tools/appstore && cd ~/tools/appstore
npm init -y && npm install @emulates/app-store-connect jose

# WireMock pour Play
mkdir -p ~/tools/wiremock/mappings
cd ~/tools/wiremock
curl -fsSL https://repo1.maven.org/maven2/org/wiremock/wiremock-standalone/3.13.2/wiremock-standalone-3.13.2.jar -o wiremock-standalone-3.13.2.jar
cp "$REPO"/script/wiremock/*.json mappings/
```

### Démarrage

Chaque émulateur est indépendant ; les ports doivent être libres. Lancés au premier plan, ils s’arrêtent avec `Ctrl-C`.
Sinon `ss -ltnp | grep ':4001'` donne le PID à arrêter (`kill <pid>`). Éviter `pkill -f emulate` depuis un shell dont
la ligne de commande contient « emulate ».

```sh
# emulate.dev (GitHub, Google, Apple, AWS, Stripe, …)
cd ~/tools/emulate
export PATH=$HOME/tools/node-v24.22.3-linux-x64/bin:$PATH
npx emulate start --host 0.0.0.0 --port 4000 --seed /home/mabza/tools/emulate/fullapp.yaml

# Firebase Auth + Firestore
cd ~/tools/firebase
export PATH=$HOME/tools/node-v24.22.3-linux-x64/bin:$HOME/tools/jdk21/bin:$PATH
./node_modules/.bin/firebase emulators:start --only auth,firestore --project demo-fullapp

# Supabase (loopback 127.0.0.1 uniquement)
cd ~/tools/pleaseai
export PATH=$HOME/tools/node-v24.22.3-linux-x64/bin:$PATH
npx emulate start --service supabase --port 4200 --seed /home/mabza/tools/pleaseai/supabase.config.yaml

# Google Play Developer (mock WireMock)
cd ~/tools/wiremock
export PATH=$HOME/tools/jdk21/bin:$PATH
java -jar wiremock-standalone-3.13.2.jar --port 4600 --bind-address 0.0.0.0 --root-dir /home/mabza/tools/wiremock
```

App Store Connect n’a pas besoin d’un serveur permanent : le test démarre le serveur sur 4300 (loopback, donc à lancer
sur mabzawork), vérifie le JWT ES256, crée un beta tester et s’arrête (`script/appstore_connect_e2e.mjs`).

### Tests E2E

```sh
# sur mabzawork : Supabase écoute en loopback
cd /home/mabza/.t3/projects/uncode/app
FULLAPP_EMULATE=http://127.0.0.1:4000 python3 script/emulate_e2e.py

# App Store Connect (JWT ES256 + beta tester)
APPSTORE_DIR=/home/mabza/tools/appstore node script/appstore_connect_e2e.mjs

# le bouton Settings › GitHub Connect de l’app (Mac)
FULLAPP_EMULATE=http://mabzawork:4000 cargo test -p fullapp-build setting::integration::github::tests::the_emulated_repository_is_reachable
```

Résultat attendu de `emulate_e2e.py` : `PASS GitHub`, `PASS Stripe`, `PASS Google OIDC`, `PASS Apple Sign In OIDC`,
`PASS Firebase Auth/Firestore`, `PASS Supabase Auth/PostgREST`, `PASS Google Play Developer mock`, `PASS AWS S3`.
App Store Connect : `PASS App Store Connect (ES256 JWT, beta tester create/read)`.

Variables utilisées :

| Variable | Défaut | Rôle |
|---|---|---|
| `FULLAPP_EMULATE` | `http://mabzawork:4000` (scripts) | base emulate.dev ; GitHub = base + `:4001` |
| `FULLAPP_GITHUB_TOKEN` | `test_token_fullapp` | jeton GitHub émulé |
| `FULLAPP_SUPABASE` | `<hôte>:4200` | base Supabase (loopback sur mabzawork) |
| `FULLAPP_PLAY` | `<hôte>:4600` | base du mock Play |
| `APPSTORE_DIR` | répertoire courant | dossier où `@emulates/app-store-connect` et `jose` sont installés |
| `APPSTORE_PORT` | `4300` | port du serveur App Store Connect de test |

Le Mac ne peut pas joindre `127.0.0.1:4200` de mabzawork : lancer le script E2E sur mabzawork, ou ouvrir un tunnel
`ssh -N -L 4200:127.0.0.1:4200 mabza@mabzawork` et utiliser `FULLAPP_SUPABASE=http://127.0.0.1:4200`.

### Code et documentation

- `module/build/src/setting/integration/github.rs` : `emulated_repository()` vérifie le dépôt sur GitHub émulé quand `FULLAPP_EMULATE` est posé ;
  le bouton Settings › GitHub `Connect` l’utilise.
- `module/build/src/studio/mod.rs` : Developer Menu › `Connect GitHub Repo` ouvre la page GitHub.
- `script/emulate_e2e.py` : GitHub, Stripe, Google, Apple, Firebase, Supabase, Play, S3.
- `script/appstore_connect_e2e.mjs` : App Store Connect, JWT ES256, beta tester.
- [`doc/mesure/emulate-e2e-20261125.md`](doc/mesure/emulate-e2e-20261125.md) : installation, résultats, limites.
- [`doc/mesure/live-activities-xcode-20261124.md`](doc/mesure/live-activities-xcode-20261124.md) :
  compilation de l’extension Live Activities.
- [`doc/mesure/web-deployment-20261124.md`](doc/mesure/web-deployment-20261124.md) : remesure pixel.

### Limites à connaître

- **App Store** : l’API et TestFlight sont émulées (apps, users, beta groups/testers, JWT ES256) ; l’**upload binaire
  et la publication App Store** demandent un vrai compte Apple. Le paquet ne modélise pas les builds, les emails
  d’invitation ni la review TestFlight.
- **Google Play** : WireMock ne couvre que le contrat Android Publisher utilisé (`edits`, `reviews`) ; ce n’est pas un
  émulateur Play complet. La publication réelle et la facturation demandent un compte Play Developer (ou un mock
  billing séparé, `google-billing-mock` n’étant pas disponible sur npm).
- **Supabase** : GoTrue et PostgREST sont émulés ; **RLS n’est pas émulé** (anon et service_role ont les mêmes
  droits). `supabase start` officiel demanderait Docker/root, indisponible sur mabzawork.
- **Firebase** : Auth et Firestore sont émulés ; Functions/Hosting de production ne le sont pas.
- Le marketplace FlutterFlow, les comptes et la publication App Store/Play restent hors émulateurs : ce sont des
  services réels, à brancher avec les comptes de la personne qui développe.
- Les clés de ces émulateurs sont **fausses et locales** : ne jamais y mettre une vraie clé Apple, Google, Stripe,
  Firebase ou AWS, et ne jamais committer de secret.

## Appwrite (authentification des apps créées)

**Connexion** (Réglages › Backend › Appwrite) : allumer l'interrupteur (l'adresse de l'API se remplit avec
`https://cloud.appwrite.io/v1`), puis une seule carte, dans cet ordre : adresse de l'API, ID du projet, clé API (gardée
dans le trousseau par l'Accès admin, jamais dans le projet ni dans le code exporté). Dès que les trois sont là, FullApp
vérifie la connexion seul (`appwrite::discover`, hors du fil de l'interface) et lit **toutes** les bases avec leurs
collections et tous les buckets : une seule base ou un seul bucket est choisi d'office, sinon une liste propose de choisir
(`appwrite.databases`, `appwrite.buckets`, `appwrite.database_id`, `appwrite.bucket`). Une phrase dit l'état : connecté
(base, nombre de collections) ou ce qui manque. « Réimporter le schéma » relit tout. Les collections supprimées côté
Appwrite disparaissent des Data Types ; un nom déjà pris par un autre Data Type est signalé et laissé de côté ; une base
sans collection est une erreur dite. Changer l'adresse ou le projet garde la clé (`admin_access::follow_identity`).
Le code Appwrite (paquet, client, auth, actions) n'est exporté que si Appwrite est **allumé et configuré**
(`appwrite::active` : interrupteur, adresse, ID du projet).

Authentification : le type
« Appwrite » de Réglages › Authentication : email et mot de passe, Google, Apple (`createOAuth2Session`) et anonyme
(`createAnonymousSession` ; Create Account change un invité en compte email par `updateEmail`). GitHub, JWT et
téléphone restent refusés (`APPWRITE_UNSUPPORTED`). Les identifiants OAuth se règlent dans la console Appwrite, jamais
dans l'app ; la carte des fournisseurs donne l'URI de redirection de Google et d'Apple
(`<API>/account/sessions/oauth2/callback/<google|apple>/<ID du projet>`). Seulement quand Google ou Apple sert :
l'activité de rappel `CallbackActivity` (schéma `appwrite-callback-<ID du projet>`) dans `AndroidManifest.xml` et
`web/auth.html` ; iOS (≥ 13) et macOS (≥ 10.15, `network.client`) n'ont rien de plus à ajouter. Tout est dans
`module/build/core/src/setting/integration/appwrite.rs` (clés `appwrite.*`, erreurs, paquet `appwrite`, client créé
dans `main`, `lib/backend/appwrite/appwrite.dart`, `lib/auth/appwrite_auth/appwrite_auth.dart`, `lib/auth/auth_util.dart`).
Projets de test : `golden/project/appwrite_auth.json` (email) et `appwrite_oauth.json` (email, Google, Apple, invité ;
même identifiant `com.mycompany.appwriteauth`), valeurs factices, dans la porte T5.

Données : le schéma importé va dans les Data Types du dossier `Appwrite` et remplit le panneau des requêtes
(`Appwrite Query`, filtres et tri). Les actions s'exportent avec `lib/backend/appwrite/appwrite.dart` (`AppwriteTable`,
une classe par collection utilisée) ; leur éditeur (`module/build/src/action/backend_editor.rs`) choisit la collection
et le bucket dans des listes, donne une ligne par champ et par filtre, et écrit les mêmes paramètres texte :

- `appwrite_create_document`, `appwrite_update_document` : champs typés d'après les attributs ; l'ID du document est
  une valeur liée (variable, état, widget) ou un texte, `ID.unique()` s'il est vide à la création ;
- `appwrite_read_document`, `appwrite_delete_document` : ID lié ou texte ;
- `appwrite_query_collection` et la requête de widget `Appwrite Query` : une ligne par filtre `champ opérateur valeur`,
  opérateurs `=` (ou `==`), `!=`, `>`, `>=`, `<`, `<=`, `contains`, `not contains`, `starts with`, `ends with`,
  `search`, `is null`, `is not null` (valeurs entre guillemets acceptées, dates envoyées en ISO), tri, limite,
  document unique (`limit: 1`) ;
- `appwrite_upload_file` et « Upload/Save Media » : fichier envoyé dans le bucket choisi, URL publique rendue.

Problèmes signalés au lieu d'exporter du code faux : collection absente du schéma importé, champ inconnu, ligne de filtre
illisible (« Line N of the filter… »), et permissions : une collection utilisée qui ne donne pas la lecture ou
l'écriture aux utilisateurs (`read("users")`, `any`…) sans sécurité par document est un avertissement dans le panneau et
dans la liste des problèmes. Projet de test : `golden/project/appwrite_actions.json` (base `shop`, collection `todos`,
chaque action, les 13 opérateurs, une liste avec requête) ; son export passe `dart analyze` sans erreur.

```sh
# test de bout en bout, ignoré par défaut : exporte le projet de test avec les valeurs de
# ~/.config/fullapp/appwrite-test.env (APPWRITE_ENDPOINT, APPWRITE_PROJECT_ID, APPWRITE_API_KEY ; hors du dépôt),
# `flutter test` crée fullapp-test-<horodatage>@example.com, se déconnecte, se reconnecte, lit l'utilisateur ; puis
# une session anonyme (lecture, déconnexion) et un second invité changé en compte email ; les comptes sont supprimés
# par l'API Users avec la clé (Rust). Google et Apple sont couverts par les tests du code généré.
# Documents : la clé crée une base et la collection `todos` (attributs texte, booléen, entier, réel, date, liste),
# FullApp la découvre, l'app générée crée, lit, modifie, cherche (filtres) et supprime des documents (APPWRITE_DOCS_OK),
# puis la base et les comptes sont supprimés.
cargo test -p fullapp-build-core appwrite_end_to_end -- --ignored --nocapture
```

Appwrite refuse un client dont la plateforme n'est pas déclarée dans la console (« Invalid Origin ») : le test le dit
et donne l'identifiant à déclarer (plateforme Flutter Linux, identifiant = paquet Android du projet).

## Réglages › Backend et onglet Backend

Le groupe de la colonne des réglages s'appelle « PROJECT SETTINGS » (clé interne `APP SETTINGS` inchangée). Une seule page
« Backend » (en tête du groupe) remplace dans la colonne les pages Firebase, Supabase, Appwrite et SQLite
(`module/build/src/setting/app_setting/backend.rs`). Un seul panneau réunit à gauche la liste compacte des quatre
backends (petit logo `asset/backend/*.svg`, nom, sous-titre, interrupteur) et à droite la configuration du backend
sélectionné (`body` de chaque module), séparés par un trait. La configuration ne s'affiche que si l'interrupteur du
backend est allumé ; cliquer un nom sélectionne le backend. Le choix est gardé dans `schema.settings_backend`, et
`settings_focus` l'ouvre depuis un lien. Aucun backend n'est natif : Firebase a son interrupteur `firebase.enabled` (allumé
aussi si le projet est déjà connecté) et un seul bouton « Se connecter avec Google » ; sous l'interrupteur restent le
Project ID, `google-services.json`, `GoogleService-Info.plist`, la config web et les émulateurs locaux pour la
configuration manuelle. L'éteindre quand le projet est connecté demande confirmation puis retire la connexion
(`firebase::export::disconnect`). Les backends restent indépendants. Les quatre pages gardent leur entrée dans
`SECTIONS` (états de parité, audits) ; un lien vers l'une d'elles (`setting::go_to`) ouvre Backend. Push Notifications
n'a plus de ligne dans la colonne : ses réglages sont dans l'onglet Backend › Firebase.

**Réglages › In App Purchases** (`module/build/src/setting/app_setting/in_app_purchase.rs`) : une seule page, dans le
groupe PROJECT SETTINGS, remplace Stripe, Braintree, RevenueCat et Razorpay dans la colonne, avec le même panneau que
Backend (liste compacte à gauche,
configuration à droite seulement si l'interrupteur est allumé, poignées pour réordonner pendant la session). Les quatre
pages d'origine restent dans `SECTIONS` pour les états de parité ; un lien vers l'une d'elles ouvre la page commune sur
le bon moyen de paiement. Le corps réutilise `integration/payment/page.rs::body`, dont les colonnes s'adaptent à la
largeur du volet.

**Connexion Google Firebase** (`module/build/core/src/setting/project_setup/firebase/connect.rs`, panneau
`module/build/src/setting/project_setup/firebase/page.rs`) : allumer Firebase, puis « Se connecter avec Google » ouvre
le navigateur sur le client OAuth « application de bureau » de FullApp (PKCE S256, retour sur
`http://127.0.0.1:<port libre>`, `access_type=offline`, portées `openid email https://www.googleapis.com/auth/cloud-platform`).
Les projets Firebase du compte s'affichent (`firebase.googleapis.com/v1beta1/projects`) ; choisir l'un lit ou crée l'app
Android (paquet du projet), l'app iOS (`bundle_id`) et l'app Web (la création attend l'opération longue, 3 min au
plus), puis `connect::apply` écrit l'ID et le nom du projet, le bucket Storage (options, sinon
`resources.storageBucket` du projet), `google-services.json`, `GoogleService-Info.plist`, la config web, les options des
trois plateformes, et allume Firebase. « Nouveau projet » crée un projet Google Cloud (Cloud Resource Manager v1,
`POST /v1/projects`) puis lui ajoute Firebase (`projects/<id>:addFirebase`). Une fois relié, le panneau montre le nom du
projet, son ID, ses plateformes, le bucket et le compte Google, avec « Changer de projet » (sans repasser par le
navigateur) et « Déconnecter ». La configuration manuelle (Project ID, fichiers, config web) reste repliée sous le lien
« Configuration manuelle ».

- Jeton : seul le refresh token est gardé, dans le trousseau (Accès admin, emplacement `firebase-google`) ; l'onglet
  Backend en tire un jeton d'accès (gardé en mémoire jusqu'à son expiration). Un compte de service (JSON) reste
  possible : enregistré, il donne aussi l'ID du projet s'il manquait.
- Client OAuth : `FULLAPP_GOOGLE_CLIENT_ID` et `FULLAPP_GOOGLE_CLIENT_SECRET` à l'exécution, sinon intégrés à la
  compilation (`option_env!`) ; `script/build_dev_mac.sh` charge `~/.config/fullapp/oauth.env` (`set -a`) avant
  `cargo build`. Jamais dans le dépôt. Sans client, le panneau le dit et propose le compte de service.
- Adresses remplaçables (tests) : `FULLAPP_FIREBASE_API`, `FULLAPP_RESOURCE_MANAGER_API`, `FULLAPP_GOOGLE_TOKEN_URL` ;
  `connect::mock::google` est le faux Google des tests (jeton, projets, apps, opérations, création de projet).
- Une seule condition pour tout le code Firebase exporté : `firebase::export::ready` = interrupteur allumé et projet
  relié (ID et options complètes d'une plateforme ; un ID seul ne suffit pas). Prêt : `main` appelle
  `Firebase.initializeApp(options: DefaultFirebaseOptions.currentPlatform)` et `lib/firebase_options.dart` est écrit ;
  sinon aucun paquet ni code Firebase n'est exporté, et le panneau des problèmes dit s'il faut allumer ou relier
  Firebase (Réglages › Backend › Firebase).
- Actions (groupe Firestore du sélecteur : Create, Read, Update, Delete Document, Query Collection ; Authentication :
  connexion, compte, téléphone, email, mot de passe, vérification, suppression ; Upload/Save Media et Delete Data dans
  Storage ; Upload Signature ; Firebase Analytics ; Trigger Push Notification ; Cloud Function Call ; requêtes des widgets
  Query Collection et Document from Reference) : toutes dans `golden/project/firebase_actions.json`, exporté sans erreur
  `dart analyze`.
- Réglages Google Cloud (projet du client OAuth) : écran de consentement (External, en test avec les comptes testeurs ;
  la portée `cloud-platform` est sensible et demande la validation de Google pour publier), client OAuth de type
  « Application de bureau », API activées : Firebase Management, Cloud Resource Manager, et pour l'onglet Backend
  Identity Toolkit, Cloud Firestore, Cloud Storage JSON, Cloud Functions, Secret Manager.

```sh
cargo test -p fullapp-build-core firebase::connect                 # le parcours OAuth complet contre le faux Google
cargo test -p fullapp-build-core write_the_firebase_test_project -- --ignored   # réécrit firebase_actions.json
./target/debug/fullapp --screenshot f.png --window-size 1600x1000 --left settings --settings-section 37 --settings-backend firebase [--project golden/project/firebase_actions.json]
```

**Connexion Supabase** (`module/build/core/src/setting/integration/supabase/connect.rs`, interface
`module/build/src/setting/integration/supabase/page.rs`) : allumer Supabase, puis « Se connecter avec Supabase ». Le
navigateur ouvre `https://api.supabase.com/v1/oauth/authorize` (PKCE) ; le retour arrive sur la boucle locale à port fixe
`http://localhost:54317/callback` (`connect::REDIRECT_URI`, à déclarer tel quel dans l'app OAuth ; si le port est pris,
le panneau le dit) et le code est échangé sur `/v1/oauth/token` (Basic `client_id:secret`). On choisit ensuite le projet
dans une liste groupée par organisation (projets en pause grisés) ; FullApp lit seul l'URL `https://<ref>.supabase.co`,
la clé publique et la clé secrète (`/v1/projects/{ref}/api-keys?reveal=true`), importe le schéma (`/rest/v1/` avec la
clé secrète), liste les buckets (un seul : choisi d'office ; sinon liste ; un bucket privé fait rendre des URL signées
par Upload/Save Media) et ajoute l'URL de retour de l'auth à `uri_allow_list` du projet. Les jetons d'accès et de
rafraîchissement et la clé secrète vont au trousseau (Accès admin, emplacements `supabase-oauth` et
`supabase-secret-key`) : l'onglet Backend s'en sert pour l'API Management (Edge Functions, secrets) et rafraîchit le
jeton expiré ; plus de `sbp_` à coller. Connecté : nom du projet, « Changer de projet », « Réimporter le schéma »
(sans redemander la clé), « Déconnecter » (oublie le projet de l'environnement courant et les secrets ; Supabase reste
allumé). Éteindre l'interrupteur garde la configuration. Le lien « Serveur auto-hébergé » garde la saisie URL + clé
(sans onglets). Sous la connexion : bucket, URL signées (durée), URL de retour de l'auth (défaut
`<schéma de l'app>://login-callback`, filtre d'intention Android et `CFBundleURLSchemes` iOS ajoutés à l'export ; sur le
web, la Site URL du projet), schéma Postgres. Une valeur vide d'un environnement reprend celle de Production.
Rien de Supabase n'est exporté (fichier, `SupaFlow`, import dans `main`) tant que Supabase est éteint ou sans URL ni
clé ; les actions le disent dans le panneau des problèmes. `SupaFlow.initialize` ne lève plus (try/catch dans `main`).

- Client OAuth : `FULLAPP_SUPABASE_CLIENT_ID` et `FULLAPP_SUPABASE_CLIENT_SECRET` (environnement, sinon lus à la
  compilation par `option_env!` ; `script/build_dev_mac.sh` charge `~/.config/fullapp/oauth.env`, hors du dépôt). Sans
  eux, le panneau le dit et propose le serveur auto-hébergé. L'app OAuth se crée dans Supabase › Organization settings ›
  OAuth Apps (« Publish OAuth app »), callback `http://localhost:54317/callback`, scopes : Organizations Read,
  Projects Read, Secrets Read/Write, Storage Read, Edge Functions Read, Auth Read/Write.
- Tests : `FULLAPP_SUPABASE_MANAGEMENT` remplace l'API Management, `FULLAPP_SUPABASE_PROJECT_URL` le modèle d'URL des
  projets (`{ref}`) ; `connect::fake` est un faux Supabase complet.
- Projet de test `golden/project/supabase_actions.json` (valeurs factices ; chaque action : lignes, requête d'un widget,
  RPC, Edge Function, envoi de médias, email, Google, Apple, GitHub, changement d'email et de mot de passe).

```sh
cargo test -p fullapp-build-core supabase                        # connexion (faux serveur), export, rien si éteint
cargo test -p fullapp-build-core supabase_end_to_end -- --ignored --nocapture
# le code exporté contre l'émulateur (4200, FULLAPP_SUPABASE) : compte, connexion, mots de passe, email, lignes
```

L'émulateur ne sert ni RPC, ni Edge Functions, ni Storage, ni OAuth : ces actions sont vérifiées par le code exporté
(`dart analyze`) et les tests du code généré.

**Ordre des backends** (`setting/app_setting/backend_order.rs`, `editor/left/rail_order.rs`) : l'onglet Backend et la
liste des Réglages partagent le même ordre ; tant que l'utilisateur n'a pas glissé un onglet, le backend dont le type
d'authentification est actif passe en premier. Un glisser-déposer (rail ou onglets Backend) fixe l'ordre et prime
ensuite sur la règle ; il est gardé dans les préférences (`build_left_rail_order`, `build_backend_order`).

**Accès admin** (`setting/app_setting/admin_access.rs`) : sous chaque backend, la clé qui permet à FullApp de lire et de
modifier le backend — compte de service Firebase (JSON), clé secrète et jetons OAuth Supabase (ou, pour un serveur
auto-hébergé, jeton d'accès `sbp_` ; API Management pour Edge Functions et secrets), clé API Appwrite. Gardée dans le trousseau (`fullapp_account::Vault::secret`, service
`dev.fullapp.studio`, nom `backend:<emplacement>:<identité du backend>` ; sans trousseau `<data>/backend-secrets.json`
en 600), jamais dans le projet ni dans le code exporté (testé). Les émulateurs Firebase locaux n'en demandent pas.

**Onglet Backend** du rail (ancien onglet Firestore, Tab+6 ; Cloud Functions n'a plus de bouton dans le rail),
`module/build/src/editor/data/backend.rs` : un onglet par backend activé, l'en-tête (logo, identité, accès admin,
« Project Settings »), puis « Manage your back-end » : Database (grille des tables avec leur nombre de lignes,
enregistrements, édition et suppression d'une ligne ; Firebase : le schéma des collections du projet, « Create
Collection »), Storage (buckets, fichiers), Users (liste, ajout, suppression ; les méthodes de connexion restent dans
Réglages › Authentication), Secrets (noms seulement ; Firebase Secret Manager, Supabase Management API, variables des
fonctions Appwrite), Push Notifications (Firebase : les réglages FCM ; Appwrite : fournisseurs Messaging ; Supabase :
renvoi vers Firebase ou OneSignal), Functions (Firebase : les Cloud Functions du projet ; Supabase : Edge Functions ;
Appwrite : Functions). Les appels sont dans le cœur, `module/build/core/src/setting/integration/admin.rs` (REST de
Firestore, Identity Toolkit, Storage, PostgREST, GoTrue admin, Storage Supabase, API Appwrite), lancés hors du fil de
l'interface ; « Refresh » relit tout.

```sh
# émulateurs Firebase (8080, 9099) et Supabase (4200) de mabzawork
cargo test -p fullapp-build-core admin::tests -- --include-ignored
```

**Fraîcheur de l'onglet Backend** (`editor/data/backend.rs`) : la clé du cache des lectures contient une empreinte
(`backend::fingerprint(p, kind)` : réglages `<backend>.*` et `local.*`, identité, secrets d'Accès admin chargés) ; changer
un réglage, une connexion ou une clé relit donc le backend tout seul. `backend::refresh()` force une relecture (appelé
par `admin_access::store`/`clear`). **Les secrets suivent leur backend** (`setting/app_setting/admin_access.rs`) :
`keeping_secrets(p, |p| …)` enveloppe un changement d'adresse ou de projet ; `follow_identity(p, kind, ancienne)` déplace
le secret de `backend:<emplacement>:<ancienne identité>` vers la nouvelle ; `track(scope, p)` (appelé à chaque image par
Réglages › Backend et l'onglet Backend) le fait pour toute modification, même en passant par un champ vide.

**Limites connues** : les requêtes du panneau latéral couvrent Firestore (`Query Collection`, `Document from
Reference`), Supabase (tables importées), Appwrite (collections importées), SQLite, l'API et Algolia. Appwrite suit les
documents et les fichiers, pas encore le temps réel (`listen_for_changes`) ni les Cloud Functions du projet ; ses
actions demandent l'endpoint, l'ID du projet et, pour les fichiers, un bucket. Les problèmes d'action le disent au lieu
d'exporter du code vide.

## SQLite (base locale des apps créées)

Réglages › Backend › SQLite : allumer l'interrupteur suffit. Le nom de la base est pris du projet (au moins 4
caractères) ; le fichier `.db` est facultatif (« No file : empty database ») : sans lui, une base vide est créée au
premier lancement, avec un fichier elle est copiée depuis `assets/database.db`. Puis les requêtes de lecture (colonnes)
et de mise à jour, variables écrites `${nom}` (l'ancienne forme `[nom]` est lue et réécrite ; `'${nom}'` entre
guillemets est accepté). Tout passe par un seul runtime en lecture-écriture sur un seul fichier,
`lib/backend/sqlite/sqlite_manager.dart` (`SQLiteManager.instance`) : requêtes de widget, actions et aperçu de
l'inspecteur. Booléens en 0/1, dates en millisecondes, listes et maps en JSON. Code exporté seulement si SQLite est
allumé (`sqlite::exported`).

- `sqlite_run_query` (« SQLite Run Query ») : exécute une requête nommée (lecture ou mise à jour) avec ses variables
  liées ; une variable sans valeur est un problème. Sortie `sqliteRows` pour une lecture.
- `sqlite_query` : SQL brut, sur le même runtime (`read` ou `write`).
- Requête de widget SQLite : requête nommée, arguments liés.

Projet de test : `golden/project/sqlite_actions.json` (création de table, ajout, mise à jour, lecture, liste). SQLite n'a
pas d'onglet dans l'onglet Backend : FullApp n'a pas de lecteur SQLite (aucune dépendance), et un nouveau type de
backend toucherait l'Accès admin, l'ordre et les appels admin partagés.

```sh
# écrit puis relit dans la même base, par le code exporté (flutter test, sqflite_common_ffi)
FLUTTER=~/flutter/bin/flutter cargo test -p fullapp-build-core sqlite_end_to_end -- --ignored --nocapture
```

## Providers IA du panneau AI Builder

Le panneau de l'AI Builder (Réglages de l'agent) a un champ « Providers » : liste des fournisseurs connus, ID libre et
champ de configuration (`ai.<agent>.provider`, `ai.<agent>.provider_config`, `ai.providers`). Le catalogue
`module/build/core/src/ai/providers.rs` reprend les identifiants, libellés, modèles par défaut et variables
d'environnement de T3 Code (MIT, Copyright (c) 2026 T3 Tools Inc.) : Codex, Claude, Antigravity, Gemini CLI, Cursor,
Grok, Kiro, Muse Code, Pi, OpenCode, ACP Registry, fx. Aucun code de T3 Code n'est copié : seuls ces identifiants et
modèles factuels sont adaptés. Les modèles restent modifiables à la main, comme les `customModels` de T3 Code.

## Marketplace locale : import des modèles (Rust)

FullApp lit elle-même le dossier `marketplace-local` : le catalogue brut `catalog.json` (instantané des fiches publiées)
et les sources `templates/<id>.pbtxt`. Tout le chemin est en Rust, dans le cœur de Build, `module/build/core/src/marketplace/import/` :

1. `proto` décode la source (proto FlutterFlow sérialisé) en JSON proto3, comme l’écrivaient les classes Dart de
   FlutterFlow, avec le schéma appris `schema.json` (numéro de champ → nom, type, valeurs d’enum, par contexte) ;
2. `migrate` (champs `legacy*` des widgets, du thème, des composants, de l’état ; `legacy_tags.json` pour les
   liaisons par numéro de champ) et `logic` (actions, déclencheurs, conditions, requêtes, routage, collections) ;
3. `files` écrit les fichiers de « Download Project YAMLs » (composants pris aux bibliothèques du catalogue compris) ;
4. `import::flutterflow::marketplace_project_at` les importe (« Clone for Free », Test Live, les deux bancs) ; `assets` télécharge
   d’abord les médias qui manquent au cache (en parallèle, reprenable, sans réseau si tout est en cache) ;
5. `catalog` donne à la page Templates ses fiches ; les vignettes sont faites une fois dans le cache de FullApp
   (`marketplace-thumbnails/`, une par couverture) ;
6. `update` met le dossier à jour depuis la marketplace elle-même, sans compte (Dashboard › Templates › « Update
   marketplace », ou « Download the marketplace » s’il n’y a pas encore de dossier ; `fullapp --marketplace-update`) :
   catalogue public (Firestore `marketplace_items` publiés, total vérifié, `readTime` figé), sources `.pbtxt` des
   modèles gratuits nouvelles ou dont la fiche a changé (version, `last_updated` ; `sources-state.json`), images des
   fiches manquantes, puis contrôles (sources lues par `proto::decode` sans champ inconnu du schéma, images présentes,
   `checksums.json`, `decode-report.json`) et rapport `update-report.json`. Parallèle, débit limité, reprenable ;
   `catalog.json` et `free-sources.json` sont écrits en dernier.

Les fichiers de code personnalisé (« Add Code File », `custom-code-files/`) sont des sources de la catégorie
`editor::data::sources::CODE_FILES`, exportées en `lib/custom_code/<nom>` avec leurs imports relatifs dits depuis `lib`
(`editor::data::sources::rooted_imports`) ; les Library Values d'une bibliothèque (`library-values.yaml`) sont celles de
Réglages › Library Values ; les dossiers de l'explorateur viennent de `folders.yaml` ; les nombres d'un widget pris à
une constante ou à un design token ont leur valeur (`import::flutterflow::values`).

Aucune archive intermédiaire : `fullapp/` n’est plus lu. Plus aucun script : la collecte (`download.py`,
`catalog.mjs`, `build.py`, `metadata.py`) est en Rust, et la galerie HTML (`index.html`, `data.js`…) est retirée — la
page Templates de FullApp la remplace. `visible-prices.json` (relevé fait au navigateur le 26/11) n’est plus produit
ni lu.

```sh
./target/debug/fullapp --marketplace-bench marketplace-local [--only <id>,…] [--json rapport.json] [--export <dossier>]
# erreurs du panneau des problèmes, comme « Clone for Free » ; --export écrit le code Flutter de chaque modèle
# (dans un projet fait avant par `flutter create --platforms=web --empty`) pour flutter analyze / build web
./target/debug/fullapp --marketplace-pages-bench marketplace-local [--assets <cache>] [--json rapport.json]
./target/debug/fullapp --marketplace-update [marketplace-local] [--workers 8] [--rate 25] [--refresh] [--no-media] [--json rapport.json]
# met le dossier à jour (créé s’il manque) ; statut 1 si un contrôle échoue. Complet dans un dossier neuf : ≈ 17 min
# (9,3 Go) ; ensuite ≈ 17 s quand rien n’a changé. Ne pas le lancer sur un dossier de liens vers une copie partagée.
./target/debug/fullapp --marketplace-assets marketplace-local [--workers 16] [--refresh] [--retry-dead]   # médias de tous les modèles
./target/debug/fullapp --marketplace-schema check marketplace-local   # décodeur contre decoded/*.json : 629 / 629
./target/debug/fullapp --marketplace-schema learn marketplace-local   # réapprend schema.json et legacy_tags.json
./target/debug/fullapp --marketplace-parity marketplace-local <dossier d’archives>   # import Rust contre des archives
cargo test -p fullapp-build marketplace::import                      # fixtures : 7 modèles représentatifs
```

Les bancs lisent les médias du cache seulement (mêmes chiffres à chaque passage) ; ils acceptent aussi un dossier
d’archives `<id>.zip`. Le cache des médias (`index.json`, `errors.json` des adresses mortes,
`<sha256[:2]>/<sha256><ext>`) est `<marketplace-local>/template-assets` (lien symbolique vers le cache) ou
`$FULLAPP_TEMPLATE_ASSETS` ; `FULLAPP_NO_ASSET_DOWNLOAD` interdit tout téléchargement au clonage.

Le schéma proto n’est pas publié : `schema.json` a été appris des 629 modèles, présents à la fois en binaire et en
JSON (`decoded/`, écrit autrefois par les classes Dart). `learn` ne sert qu’avec un tel dossier `decoded/`.

Contrôles des 629 modèles (Rust, reproductibles ; les sources de `marketplace-local` comme les bancs, ou encore un
dossier d'archives `<id>.zip` avec le cache des médias en `<zips>/../template-assets`) :

```sh
# compilation : chaque modèle importé (« Clone for Free »), exporté, ses paquets résolus (`flutter pub get`, puis
# pub.dev, puis ses dépendances propres à toute version), `dart analyze` ; --build-web all|<1 sur n>|<id>,… compile
# aussi l'app web. Statut non nul s'il reste une erreur Dart. Le projet d'un modèle est supprimé après mesure (le code
# d'un modèle en erreur reste, sans paquets ni build). Plusieurs modèles à la fois (--jobs, défaut : cœurs - 2).
./target/debug/fullapp --marketplace-compile marketplace-local --work <dossier> [--jobs 12] [--only <id>,…] [--build-web 10] [--json rapport.json]
# inventaire de conformité : chaque type de widget, propriété, déclencheur, action et source de valeur des modèles,
# avec (a) lu à l'import, (b) dessiné sur le canevas et dans l'aperçu, (c) montré dans le panneau, (d) exporté —
# mesurés en changeant une occurrence dans son archive et en comparant import, dessin, panneau et code. Une propriété
# est mesurée là où sa valeur n'est pas la plus courante (souvent le défaut), changée en une autre valeur des modèles,
# puis dans deux autres modèles si elle n'y est pas lue ; le canevas et l'aperçu sont comparés à leurs images (textes et
# calques rastérisés), pas seulement à leurs formes.
./target/debug/fullapp --conformity marketplace-local [--jobs 4] [--markdown conformite.md] [--json conformite.json] [--no-ui]
```

## Compte du studio (Appwrite)

Les utilisateurs du studio ont un compte sur le serveur Appwrite de FullApp (`https://api.fullapp.dev/v1`, connexion par
e-mail et mot de passe). `lib/account` est un client de l'API Account seule : **aucune clé de serveur n'entre dans le
binaire**. Au lancement de la fenêtre, la session gardée est relue et vérifiée (`GET /account`) ; sans session, l'écran de
connexion s'ouvre (inscription, « Mot de passe oublié », « Continuer sans compte », qui garde le mode local et s'en
souvient). Les captures, bancs, portes, Test Live et le serveur MCP ne demandent jamais de connexion (scène = mode local).

- Adresse et ID du projet : Préférences › Compte (préférence `account`), ou `FULLAPP_APPWRITE_ENDPOINT`,
  `FULLAPP_APPWRITE_PROJECT` ; lien de récupération : `FULLAPP_ACCOUNT_RECOVERY_URL` (défaut
  `https://fullapp.dev/account/recovery`).
- Session : trousseau du système (service `dev.fullapp.studio`) ; sans trousseau, ou avec `FULLAPP_ACCOUNT_NO_KEYCHAIN`,
  `<data>/account-session.json` en 600.
- Test sur le vrai serveur (lit `~/.config/fullapp/appwrite-test.env`, crée puis supprime `fullapp-test-<horodatage>@example.com`) :
  `cargo test -p fullapp-account --test appwrite -- --ignored --nocapture`. La clé de ce fichier ne sert qu'au nettoyage
  (API Users) : ne jamais la copier dans le code, un test, un journal ou un commit.

## Commandes de développement

```sh
source ~/.cargo/env
export CARGO_INCREMENTAL=0
cargo build --workspace                                # binaire target/debug/fullapp
cargo test --workspace --no-fail-fast                  # suite complète (1 967 tests au 28/11)
cargo test -p fullapp-build settings_parity            # porte des états de parité

# Mac : porte T5 (code Flutter exporté) et page de suivi
golden/export.sh
python3 script/suivi_parite.py   # → evidence/suivi-parite.html
```

Les états de parité sont dans `golden/settings_parity/` ; les preuves (captures FlutterFlow, rendus FullApp, écarts)
sont hors git dans `evidence/` (lien symbolique dans les worktrees). Les commits restent en français et sans
attribution à une IA.

### Comparer au pixel avec une base (sombre/anglais)

- **Binaire de la base** : un worktree de la base (`git worktree add --detach <dossier> <commit>`) avec son propre
  dossier `target` (jamais `CARGO_TARGET_DIR` partagé : les artefacts des crates du workspace s'écrasent) et le lien
  `evidence` (la base `main` en lit à la compilation). `cargo build` seul, des deux côtés : un binaire compilé après
  `--all-targets` active `test-support` du cœur et tire d'autres photos d'exemple. Copier les deux binaires à part avant
  de lancer les tests.
- **Captures de l'app** sous Xvfb : `Xvfb :91 &`, puis `DISPLAY=:91 LD_LIBRARY_PATH=<libs> fullapp --screenshot
  <fichier.png> --window-size 1600x1000 [--dashboard | --left settings --settings-section 0 | --studio design|screen |
  --preferences appearance] [--builder-light] [--language fr]` ; `<libs>` contient `libxkbcommon-x11.so.0` et
  `libxcb-xkb.so.1` (paquets `libxkbcommon-x11-0` et `libxcb-xkb1` extraits par `apt-get download` + `dpkg-deb -x`,
  absents de mabzawork). Deux binaires du même code donnent des captures identiques octet pour octet.
- **Parité des réglages** : `fullapp --audit <dossier> --settings-parity [--only <fichier d'états>]`, lancé depuis la
  racine de son dépôt ; ≈ 3 s par état, donc un processus par fichier d'états en parallèle (6 à la fois) pour les
  2 888 états. `--only` filtre par sous-chaîne : ne pas lui passer `project` (le dossier des projets des états), qui
  prendrait presque tous les états.

## Test Live (marketplace locale)

Sur la fiche d’un modèle importable, « ▶ Test Live » lance une seconde instance :
`fullapp --test-live <id> --marketplace-root <marketplace-local> [--flutter-sdk <dossier>]` (`module/build/src/marketplace/test_live.rs`).
Elle importe le modèle dans un projet temporaire (`$TMPDIR/fullapp-test-live-<pid>`, jamais dans la liste des
projets, supprimé à la fermeture), l’affiche dans l’aperçu intégré, compile le build web avec Flutter et l’ouvre dans
le navigateur. Les builds sont gardés par modèle dans `~/Library/Caches/fullapp/test-live/<id>` (5 modèles au plus ;
la clé est le code exporté et le SDK) ; le journal de chaque lancement est `…/test-live/<id>.log`.

```sh
# vérifier sans écran : l’instance dans le harnais (captures frame-NNN.png, état test_live dans trace.json)
./target/debug/fullapp --audit-browser <dossier> --test-live NKc7J3P074sJZWolBNzv --marketplace-root "$PWD/marketplace-local"
# puis POST /action {"kind":"wait_test_live","until":"done"}

# une page d'un modèle sur le canevas (captures avant/après, comparaison aux captures officielles du catalogue)
./target/debug/fullapp --audit-browser <dossier>
# POST /action {"kind":"open_template","id":"QGCIxsGZCLvcnDz1aM0l","page":"HomePage","element":"Drawer"}
# puis {"kind":"capture"} → <dossier>/downloaded-canvas.png ; "widget": "<nom ou texte>" sélectionne un widget
```

Les widgets hors du corps d'une page (titre, Leading, Actions, fond et bas de l'AppBar, icône du FAB, contenu des
Drawers) sont dans `Page::slots` : chercher, parcourir ou exporter les widgets d'un projet passe par
`Project::roots`/`Page::walk_all`, pas seulement par `page.root`.

Sous Xvfb sur mabzawork, la fenêtre a besoin de `libxkbcommon-x11` (voir `.agents/feedback/2026-11-26-xkbcommon-x11.md`).

## Backend local des projets (`module/build/src/run/local_backend/`)

Un modèle cloné (ou un Test Live) n'a pas le Firebase ni le Supabase de son auteur : `import::flutterflow::marketplace_project_at`
le branche sur le backend local (`local.firebase`, `local.supabase`, `local.services` dans les réglages du projet).

- **Firebase** : la suite d'émulateurs (Auth, Firestore, Storage) que FullApp lance et arrête lui-même
  (`<data>/local-backend/firebase`, une suite pour la machine, ports 9399/8399/9398 sinon des ports libres, données
  gardées entre deux lancements). Il faut Node.js ≥ 20, Java ≥ 21 (Firestore) et `firebase-tools` ; FullApp les cherche
  (PATH, Homebrew, nvm, JDK installés, Android Studio) et sait les installer dans son dossier
  (`fullapp --local-backend install`, ou le bouton « Install the local backend tools »).
- **Supabase** : un serveur intégré à FullApp (GoTrue, PostgREST, stockage, temps réel), rien à installer ; tables
  déduites des requêtes et actions du modèle.
- **Données d'exemple** : `run::local_backend::seed` remplit chaque collection d'après ses champs, crée le compte
  `demo@fullapp.dev / fullapp123` et les comptes que le modèle utilise lui-même ; un compte créé dans l'app reçoit ses
  propres enregistrements.
- L'app lit les ports dans `fullapp_backend.json` à côté de l'app web ; Google Maps sans clé (carte de démonstration),
  RevenueCat et les notifications push sont simulés dans l'app.
- Brancher son propre projet (Réglages › Backend, Firebase ou Supabase) coupe le backend local du service.

```sh
./target/debug/fullapp --local-backend status     # outils trouvés, émulateurs lancés ou non
./target/debug/fullapp --local-backend install    # Node.js, JDK 21, firebase-tools dans <data>/local-backend/tools
./target/debug/fullapp --local-backend start      # la suite d'émulateurs (reste lancée) ; stop pour l'arrêter
FULLAPP_LOCAL_BACKEND=<dossier>                   # un autre dossier que <data>/local-backend (tests, harnais)
```
