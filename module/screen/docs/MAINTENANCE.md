# Organisation et nettoyage du projet

Le code applicatif, les outils de développement et les tests sont écrits en Rust. Le dépôt ne contient plus de frontend HTML/CSS/JavaScript, de scripts Python/shell, de configuration Node/Tauri/Docker ni d'archives d'une ancienne version. Les modèles GLB, images, SVG, polices et catalogues JSON sont des ressources utilisées par le moteur Rust. Cargo et les workflows CI conservent leurs formats de configuration TOML et YAML.

## Responsabilités

| Module | Responsabilité |
| --- | --- |
| `src/app/mod.rs` | État de l'éditeur et cycle eframe |
| `src/app/commands.rs` | Actions de l'interface, raccourcis et création de projets |
| `src/app/history.rs` | Annulation/rétablissement et budget de l'historique |
| `src/app/imports.rs` | Import des images et conflits de traductions |
| `src/app/jobs.rs` | Résultats asynchrones, sauvegarde automatique et déclenchement des rendus |
| `src/app/preview.rs` | Travailleur de composition et vignettes |
| Autres modules de `src/app/` | Panneaux, contrôles, modales et sélecteurs natifs |
| `src/model.rs` | Données, normalisation et renouvellement des identifiants |
| `src/storage.rs` | Import/export JSON et écritures atomiques |
| `src/services.rs` | Client HTTP partagé, fournisseurs IA, polices et icônes |
| `src/render/` | Composition, typographie et rendu des modèles 3D |
| `assets/` | Ressources embarquées et licences |

## Dette retirée

- Suppression de la fenêtre de recadrage remplacée par l'éditeur intégré, des anciennes commandes de presse-papiers de style, des paramètres et fonctions inutilisés, et d'une branche 3D devenue inaccessible.
- Centralisation de la duplication des projets et des captures. Les éléments et popouts des copies reçoivent aussi de nouveaux identifiants ; les imports utilisent le même mécanisme.
- Remplacement du mode de dialogue de projet exprimé par une chaîne par un enum Rust.
- Séparation des commandes, imports, historiques, tâches de fond et tests auparavant regroupés dans le module principal.
- Mise en forme des blocs Rust compacts, mise en cache des catalogues immuables et partage du client HTTP.
- Limitation du cache des images décodées à 48 entrées et 128 MiB. Les textures correspondant aux objets supprimés sont libérées.
- Association de la révision à chaque résultat de rendu, y compris aux erreurs : un résultat périmé ne remplace pas l'aperçu et ne bloque pas le rendu courant.
- Rejet des enregistrements JSON de type incorrect, déduplication stable des langues et conservation des noms Unicode lors de la détection des suffixes régionaux.
- Traitement des réponses IA malformées sans panique.
- Regroupement des ressources sous `assets/`, suppression des doublons et liste explicite des fichiers inclus dans le paquet Cargo.
- Restriction de la visibilité des types et fonctions internes ; `unreachable_pub = "deny"` interdit de réintroduire des exports inaccessibles.

Les anciens comparatifs et archives ont été conservés hors du dépôt dans `/home/mabza/.local/share/appscreen-cleanup/20261113-170604/`. Les références PNG des tests restent versionnables dans `tests/fixtures/`.

## Validation

```sh
cargo fmt --all --check
cargo clippy --all-targets --offline --locked -- -D warnings
cargo test --all-targets --offline --locked
cargo build --release --offline --locked
cargo package --list --allow-dirty --offline
git diff --check
```

Les 30 tests hors réseau comprennent les références visuelles, les exports, les imports et les régressions corrigées pendant ce nettoyage. Le test réseau optionnel Google Fonts/Lucide a aussi été exécuté avec succès dans un répertoire isolé ; il reste ignoré par défaut. Aucun fournisseur d'IA payant n'a été appelé.

Les captures natives 2D et iPhone 3D avant/après nettoyage sont identiques pixel par pixel. L'export iPhone 3D complet est également inchangé. Le binaire release a été lancé dans une vraie fenêtre X11/OpenGL, puis fermé normalement ; la sauvegarde atomique au format natif et ses permissions ont été vérifiées. La compilation macOS et la notarisation restent à vérifier sur Mac.

## Espace disque

La règle de mesure, de budget et de nettoyage est définie dans [AGENTS.md](../AGENTS.md). Cargo ne fournit pas ici de quota disque : le budget est vérifié après les compilations et tests.

Le profil `dev` désactive les informations de débogage et la compilation incrémentale ; le profil `test` hérite de ces réglages. Cela réduit les artefacts générés, au prix de recompilations qui peuvent être plus lentes. Les assertions de débogage et les contrôles de dépassement restent actifs.
