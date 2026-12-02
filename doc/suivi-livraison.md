# Suivi de la livraison

État des étapes de la chaîne de livraison et des services cloud. Mise à jour à chaque
étape terminée. La référence technique est [`doc/livraison.md`](livraison.md).

Légende : ✅ fait et vérifié · 🟡 fait, à vérifier · ⬜ à faire · ⛔ bloqué

## 1. Dépôt et branches — ✅

| Point | État |
|---|---|
| Dépôt GitHub `Mabzadev/fullapp` (public) | ✅ |
| `main` = version publiée, `dev` = développement | ✅ |
| Version du workspace `0.0.6` (prochain tag ; dernier publié `v0.0.5`) | ✅ |
| `README.md`, `doc/livraison.md` | ✅ |
| Build reproductible sans `evidence/` (12 fichiers harnais dans `module/build/src/gate/harness/`) | ✅ |

## 0. Deux applications

| Application | Paquet | Identifiant | Mise à jour | Usage |
|---|---|---|---|---|
| **FullApp Studio** | `FullApp.app` | `dev.fullapp.studio` | automatique, versions publiées | la version normale, jamais modifiée à la main |
| **FullApp Dev** | `FullApp Dev.app` | `dev.fullapp.studio.dev` | aucune (coupée) | la version de travail, installée à part pour les essais |

`./script/build_dev_mac.sh [--release]` construit `dist/FullApp Dev.app` (`FULLAPP_DEV=1`), avec son
propre identifiant, sa propre icône et son propre paquet : Studio n'est jamais remplacé. La version
affichée est `0.0.3-dev`. Les données (projets, préférences) restent partagées.

## 2. Chaîne de compilation — 🟡

| Point | État |
|---|---|
| `.github/workflows/release.yml` : macOS, `dev` compile, `main` publie | ✅ |
| `FullApp.app` + `Info.plist` (`dev.fullapp.studio`) + icône | ✅ |
| DMG (`FullApp-<version>-mac.dmg`) pour le téléchargement | ✅ |
| ZIP (`FullApp-<version>-mac.zip`) pour la mise à jour, avec SHA-256 | ✅ |
| Artefacts téléchargeables depuis chaque passage (Actions) | ✅ |
| Premier passage vert sur `dev` et `main` | ✅ (30/11, run `46331703148`) |

## 3. Cloudflare — 🟡

| Point | État |
|---|---|
| Page de téléchargement `cloudflare/site/index.html` | ✅ |
| Manifeste `latest.json` (version, ZIP, DMG, empreinte, taille) | ✅ |
| Worker `fullapp-updates` déployé (`workers.dev`) | ✅ `https://fullapp-updates.mbza.workers.dev` |
| `…/latest.json` servi (HTTP 200, 406 octets) | ✅ |
| Secrets GitHub `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID` | ✅ posés (compte Mabza `8706f1b6…`) |
| Domaine `updates.fullapp.dev` sur le Worker | ⬜ (CNAME ou Custom domain à ajouter côté Cloudflare) |
| `https://updates.fullapp.dev/latest.json` en ligne | ⬜ |
| Pages `fullapp-studio` | ⛔ inutile : le jeton n'a pas `pages:write`, le Worker suffit |

## 4. Mise à jour dans l'application — 🟡

| Point | État |
|---|---|
| `lib/update` : manifeste, comparaison, téléchargement vérifié | ✅ |
| Remplacement du `.app` + relance (script, journal `updates/install.log`) | ✅ |
| Carte en bas à gauche du tableau de bord + progression + erreurs | ✅ |
| Vérification au lancement puis toutes les 6 h (`FULLAPP_UPDATE_DISABLE`) | ✅ |
| Version affichée dans le menu utilisateur | ✅ |
| Essai local avec `FULLAPP_UPDATE_URL` | ⬜ |
| Vraie mise à jour 0.0.5 → 0.0.6 sur le Mac | ⬜ (à faire à la prochaine version) |
| Repli sur le Worker quand `updates.fullapp.dev` ne répond pas | ✅ |

## 5. Sauvegardes cloud (Appwrite, `api.fullapp.dev`) — 🟡

| Point | État |
|---|---|
| Client Storage (téléversement multipart, liste, lecture, suppression) | ✅ |
| Dossiers par utilisateur (`<userId>/projets/<projectId>/project.json`, `<userId>/informations/...`) | ✅ |
| Copie automatique du projet ouvert à chaque enregistrement | ✅ |
| Section « Sauvegardes cloud » dans la page Compte (liste, restaurer, migrer) | ✅ |
| `fullapp --cloud-setup` : crée le bucket `projects` et corrige son ACL (`create("users")` seulement) | ✅ |
| Bucket `projects` créé sur le serveur (fullbase, `api.fullapp.dev`) | ✅ |
| Migration des anciennes sauvegardes racine (`fullapp --cloud-migrate` ou bouton « Migrer ») | 🟡 (code prêt, à lancer sur le compte) |
| Essai réel : modifier un projet, voir la sauvegarde, la restaurer | 🟡 (API vérifiée de bout en bout le 30/11 : 201, liste, téléchargement identique, suppression) |
| Limite par projet : 5 Mo (offre), JSON, permissions par utilisateur | ✅ |

## 6. Les services de FullApp sur Appwrite (choix b) — ⬜

Les services du studio passent par le compte Appwrite du studio (`api.fullapp.dev`) :
projets (bucket `projects`), médias, clés d'IA et licences.

| Point | État |
|---|---|
| Projets : bucket `projects`, un dossier `<userId>/projets/<projectId>` par projet | 🟡 (code prêt) |
| Médias : bucket `media` (assets des projets) | ⬜ |
| Clés d'IA : variables serveur / coffre, jamais dans l'app | ⬜ (conception) |
| Licences et droits : collection `entitlements` | ⬜ (conception) |

## 7. Distribution — 🟡

| Point | État |
|---|---|
| DMG macOS en téléchargement direct | ✅ ([Release v0.0.1](https://github.com/Mabzadev/fullapp/releases/tag/v0.0.1), DMG 58 Mo) |
| Mise à jour automatique dans l'application | ✅ (code) / ⬜ (essai réel) |
| Version web de l'éditeur hébergée sur Cloudflare | ⬜ (hors périmètre pour l'instant : binaire natif, pas de cible wasm) |

## Journal

| Date | Étape | Détail |
|---|---|---|
| 2026-11-30 | 1 | Dépôt poussé (`main`, `dev`), version 0.0.1, harnais sortis de `evidence/` |
| 2026-11-30 | 4 | Crate `fullapp-update` et carte de mise à jour en bas à gauche |
| 2026-11-30 | 5 | Sauvegardes Appwrite (code) |
| 2026-11-30 | 2/7 | CI macOS : `.app`, DMG, ZIP, artefacts, publication sur `main` |
| 2026-11-30 | 5 | Bucket `projects` créé (5 Mo par fichier, JSON, permissions par utilisateur) |
| 2026-11-30 | 2 | Release `v0.0.1` publiée (DMG 58 Mo, ZIP 54,7 Mo), puis reconstruite avec signature valide (strip avant codesign) |
| 2026-11-30 | 3 | Worker Cloudflare `fullapp-updates` déployé, page et manifeste en ligne |
| 2026-11-30 | 4 | Repli automatique sur le Worker quand le domaine n'est pas attaché |
| 2026-11-30 | 2 | CI verte : DMG en image de taille fixe, Release et manifeste à chaque passage sur `main` |
| 2026-11-30 | 2 | Signature ad-hoc corrigée (le binaire était modifié après codesign) : l'app installée se lance |
| 2026-11-30 | 3 | Jeton Cloudflare posé dans les secrets GitHub ; Worker déployé sur le compte Mabza |
| 2026-11-30 | 7 | 0.0.3 : Import FlutterFlow sur l'accueil, Gérer l'équipe interne, Resources réelles, Billing sur le compte réel |