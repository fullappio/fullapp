# Livraison, versions et mises à jour

La chaîne de livraison de FullApp Studio : GitHub, GitHub Actions (compilation macOS),
Release GitHub (l'archive), Cloudflare Pages (la page de téléchargement et le manifeste
de mise à jour), et la mise à jour automatique dans l'application.

## Versions

La version est unique pour tout le dépôt : `[workspace.package] version` dans `Cargo.toml`.
Tous les paquets du workspace la reprennent (`version.workspace = true`), donc
`env!("CARGO_PKG_VERSION")` (affiché dans le menu utilisateur, comparé par le
gestionnaire de mise à jour) vaut toujours la version publiée.

Première version publique : **0.0.1**.

Pour publier :

1. changer `version` dans `Cargo.toml` (par exemple `0.0.2`) ;
2. committer sur `dev`, puis fusionner `dev` dans `main` ;
3. pousser `main` : la chaîne de livraison fait le reste.

## Branches

| Branche | Rôle | Effet d'un push |
|---|---|---|
| `dev` | le développement | rien n'est publié (tests et compilation locaux) |
| `main` | la version publiée | compilation macOS, Release GitHub `v<version>`, manifeste et envoi Cloudflare |

## Ce que fait la chaîne (`.github/workflows/release.yml`)

1. lit la version dans `Cargo.toml` ;
2. compile `cargo build --release -p fullapp` sur `macos-14` ;
3. fabrique `FullApp.app` (binaire, `asset/icon/fullapp.icns`, `Info.plist`
   `dev.fullapp.studio`), signe à la volée (`codesign --sign -`) et produit
   `FullApp-<version>-mac.zip` avec son SHA-256 ;
4. crée la Release GitHub `v<version>` et y attache l'archive ;
5. écrit `latest.json` (version, date, notes, archive macOS et son empreinte) ;
6. envoie `cloudflare/site/` et `latest.json` sur Cloudflare Pages
   (projet `fullapp-studio`).

`latest.json` est le manifeste lu par l'application :

```json
{
  "version": "0.0.2",
  "released": "2026-12-01T10:00:00Z",
  "notes": "FullApp 0.0.2",
  "macos": { "url": "https://github.com/…/FullApp-0.0.2-mac.zip", "sha256": "…", "size": 150000000 }
}
```

Le fichier versionné `cloudflare/site/latest.json` garde le dernier manifeste **publié** (aujourd'hui `0.0.5`) ; à chaque passage sur `main`, le workflow le réécrit dans le runner avec la version de `Cargo.toml` et le déploie sur le Worker. Il n'est pas commité automatiquement dans le dépôt.

## Cloudflare

Le site et le manifeste sont servis par le Worker **`fullapp-updates`**
(`cloudflare/wrangler.toml`, fichiers statiques de `cloudflare/site/`) :

- `https://fullapp-updates.mbza.workers.dev/` — page de téléchargement ;
- `https://fullapp-updates.mbza.workers.dev/latest.json` — manifeste.

`updates.fullapp.dev` reste l'adresse par défaut de l'application ; le Worker est le
repli automatique tant que le domaine n'est pas attaché (Cloudflare → Workers →
`fullapp-updates` → Custom domains, ou un CNAME `updates` vers `…workers.dev`).

## Secrets à poser une fois sur GitHub

Dans `Mabzadev/fullapp` → Settings → Secrets and variables → Actions :

| Secret | Valeur |
|---|---|
| `CLOUDFLARE_API_TOKEN` | jeton avec `Workers Scripts:Edit` sur le compte `bc07854b9fb8d7831b9d34b7f9ae6e3c` |
| `CLOUDFLARE_ACCOUNT_ID` | l'identifiant du compte Cloudflare (`npx wrangler whoami`) |

Sans eux, la compilation et la Release fonctionnent quand même ; l'étape Cloudflare
l'affiche en avertissement et ne publie pas le manifeste.

Le Worker existe déjà et sert la page et le manifeste. Ce qui reste : poser les deux
secrets pour que chaque passage sur `main` mette le manifeste à jour, puis attacher
`updates.fullapp.dev` au Worker.

## Mise à jour dans l'application

`lib/update` (crate `fullapp-update`) :

- `manifest_url()` lit `https://updates.fullapp.dev/latest.json` (ou `FULLAPP_UPDATE_URL`) ;
- `check()` lit le manifeste ; `Release::newer_than()` compare les versions ;
- `download()` télécharge l'archive, vérifie le SHA-256 et la décompresse dans
  `<data>/updates/<version>/` ;
- `apply_macos()` écrit un script qui attend la fermeture de FullApp, remplace le
  paquet `.app` et le relance (journal : `<data>/updates/install.log`).

Dans le tableau de bord (`module/build/src/dashboard/update.rs`), au lancement (puis
toutes les six heures) la vérification tourne hors du fil de l'interface. Quand une
version est plus récente, une carte apparaît **en bas à gauche**, au-dessus de la carte
du forfait : version, note, bouton **Installer**. Le téléchargement montre sa progression,
puis FullApp se ferme, se remplace et redémarre. Le menu utilisateur affiche la version.

`FULLAPP_UPDATE_DISABLE=1` coupe la vérification ; `FULLAPP_UPDATE_URL=<url>` la pointe
ailleurs (préproduction, test local).

## Essayer une mise à jour sans publier

```sh
# un manifeste local qui annonce une version plus récente
python3 -m http.server 8123 --directory /tmp/fullapp-updates &
FULLAPP_UPDATE_URL=http://127.0.0.1:8123/latest.json ./target/debug/fullapp --dashboard
```

Le manifeste peut pointer une archive fabriquée à la main ; sans `.app` empaquetée,
l'installation refuse de remplacer le binaire de développement et le dit.

## État et suites

- macOS est la seule cible publiée pour l'instant (`linux` et `windows` existent dans
  le manifeste mais ne sont pas produits).
- Les sauvegardes de projets dans le cloud (fullbase, `api.fullapp.dev`) sont en place :
  bucket `projects`, un dossier par utilisateur (`<userId>/projets/<projectId>/project.json`,
  `<userId>/informations/...`), permissions par fichier, copie automatique à chaque
  enregistrement, migration des anciennes sauvegardes racine et restauration dans la page Compte.