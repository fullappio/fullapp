# FullApp Studio

L'éditeur visuel d'applications Flutter : on décrit l'écran ou on part d'un modèle,
FullApp écrit le projet Flutter et l'exporte. Écrit en Rust (egui), sans compte
obligatoire : le mode local reste disponible.

- Site et téléchargement : <https://fullapp.dev>
- Comptes et sauvegardes : Appwrite, `https://api.fullapp.dev`
- Livraison et mises à jour : GitHub + Cloudflare ([`doc/livraison.md`](doc/livraison.md))

## Compiler

```sh
cargo build                     # binaire de développement : target/debug/fullapp
cargo build --release -p fullapp # binaire de publication
cargo test --workspace           # suite complète
```

macOS et Linux (X11/Wayland) ; la livraison automatique ne publie que macOS pour
l'instant.

## Mises à jour

L'application lit le manifeste publié par la chaîne de livraison
(`https://updates.fullapp.dev/latest.json`) au lancement et toutes les six heures.
Quand une version plus récente existe, une carte apparaît en bas à gauche du tableau
de bord : **Installer** télécharge, vérifie l'empreinte, remplace `FullApp.app` et
redémarre. Voir [`doc/livraison.md`](doc/livraison.md).

## Organisation

| Dossier | Contenu |
|---|---|
| `app/fullapp` | l'application (fenêtre, préférences, ligne de commande, serveur MCP) |
| `module/build` | Build : l'éditeur, l'export Flutter, les imports, la marketplace |
| `module/design`, `module/screen` | les studios Design et Screen |
| `lib/*` | bibliothèques partagées (modèle, thème, i18n, compte, mises à jour) |
| `doc/` | architecture, livraison, mesures |