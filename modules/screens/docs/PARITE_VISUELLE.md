# Comparaison visuelle de la migration Rust

La référence est le projet original YUZU-Hub/appscreen, figé au commit `27c7667`. Les corrections reprennent ses contrôles, textes, catalogues, modèles et états. Les captures proviennent de l'application originale dans Chromium et du framebuffer réel de l'application eframe/egui. Aucun écran de comparaison n'est une maquette.

## Protocole

Les deux applications reçoivent les mêmes images et les mêmes valeurs. La fenêtre mesure 1440 × 900 pixels logiques. Les captures Chromium, produites à un facteur de pixels de 2, sont ramenées à cette résolution avec Lanczos3. Les captures natives utilisent un facteur de 1 sous Xvfb et Mesa. Les données natives de comparaison restent dans `artifacts/parity/native-*`, séparées de l'espace de travail de l'utilisateur.

L'image importée est une mire géométrique reproductible. Elle permet de vérifier les dimensions, les recadrages et les transformations sans utiliser de données personnelles. `examples/parity_fixtures.rs` produit cette image et sept états de composition. Les fichiers des tests conservent aussi les entrées exactes et les images issues du navigateur.

La validation a produit les captures originales, les captures Rust, les PNG exportés et `comparison.html` dans `artifacts/parity/`. Ce comparatif propose douze états, une séparation déplaçable et un zoom à 100 %. `comparison-autonome.html` intègre les 24 images et peut s'ouvrir hors ligne. `capture-manifest.json` conserve les empreintes des captures et du binaire, et `export-metrics.json` conserve les mesures. Lors du nettoyage, ces artefacts ont été archivés hors du dépôt dans `/home/mabza/.local/share/appscreen-cleanup/20261113-170604/artifacts/parity/`. Les petites références de régression restent dans `tests/fixtures/` ; les exemples Rust peuvent régénérer les entrées et les captures.

## États comparés

| État | Points vérifiés |
| --- | --- |
| État vide sombre | Largeur des panneaux, en-tête, actions, boutons d'import et d'export, dégradé et état vide |
| Texte avec composition 2D | Titre, sous-titre, champs, typographie, traduction, position et groupes repliables |
| Appareil 2D | Présélections, curseurs, séparateurs, ombre ouverte par défaut et bordure |
| Éléments | Boutons Graphic/Text/Emoji/Icon, liste, calques, propriétés et décoration de texte |
| Popouts | Liste, région source, image proportionnelle, masque et poignées de recadrage |
| iPhone 3D | Modèle GLB original, caméra, finitions, rotation, position et aide Interactive Controls |
| Samsung 3D | Modèle GLB original, matériaux, texture d'écran et palette des finitions |
| Fond avec image | Import, aperçu, ajustement, flou, superposition de couleur et bruit |
| Thème clair | Palette originale, contraste des contrôles et préférence au redémarrage |
| Sélecteur d'emoji | Recherche, catégories originales, grille, dimensions et défilement |
| Sélecteur de polices | Ancrage, recherche, catégories Popular/System/All, lignes et aperçu des familles |
| Réglages | Dimensions de la modale, arrière-plan flouté, fournisseurs, clé, modèle, thème, Cancel/Save |

## Corrections effectuées

La structure à trois colonnes reprend les largeurs de l'original : 320 pixels à gauche, 340 à droite. L'aperçu central reprend sa limite de 400 × 700 pixels, ses voisins et ses transitions. Les barres d'outils et intitulés ajoutés lors du premier portage ont été retirés. Les icônes SVG, menus de capture, catalogues, noms de contrôles, plages des curseurs et valeurs de réinitialisation viennent des sources originales.

Les propriétés des éléments et popouts suivent les groupes et l'ordre d'origine. Le recadrage est intégré au panneau. Les vignettes conservent les proportions de l'image. Les sélecteurs de polices et d'emoji reprennent leur présentation ancrée ou intégrée, avec la recherche et les catégories. Les réglages utilisent une modale aux dimensions de l'original et conservent séparément les identifiants de chaque fournisseur ; Cancel abandonne les modifications.

Le rendu corrige les coordonnées des dégradés Canvas, l'alpha des glyphes, les cadres décoratifs, les coins arrondis, la mise en page du texte et la composition des calques. Le rendu 3D reprend les GLB, la caméra et les transformations originales, les normales des surfaces, les matériaux, les trois lumières et la conversion sRGB. Le panneau 3D affiche l'aide de l'original ; les réglages d'ombre et de bordure restent dans le panneau 2D.

Le bruit conserve les deux intensités utilisées par les chemins Canvas d'origine : aperçu actif/PNG et aperçus secondaires/ZIP. Le générateur Rust est déterministe, tandis que l'original utilise Math.random ; les motifs de bruit ne peuvent donc pas être identiques pixel par pixel.

## Mesures des exports

Les compositions complètes sont exportées à 1320 × 2868. Le tableau donne l'erreur absolue moyenne par canal RVB, sur une échelle de 0 à 255. Une petite erreur globale ne suffit pas à prouver la parité de tous les contrôles ; elle complète les captures et la vérification des interactions.

| Composition | Erreur moyenne RVB / 255 |
| --- | ---: |
| Texte en haut, appareil 2D | 1,522 |
| Texte en bas | 1,554 |
| Élément avec lauriers et étoile | 1,574 |
| Popout | 1,575 |
| iPhone 3D | 1,694 |
| Samsung 3D | 1,935 |
| Fond avec image floutée | 2,238 |

La comparaison de l'état vide mesure 1,133/255. Les sondes de couleur des panneaux sont identiques ; les sondes du dégradé diffèrent d'au plus un niveau de couleur.

## Régressions et commandes

Les 30 tests hors réseau passent après nettoyage. Six compositions du navigateur sont figées dans `tests/fixtures/web-*.png`. Le test impose une erreur moyenne inférieure à 3/255 sur l'ensemble, et vérifie aussi les régions du texte et des décorations. Les autres tests couvrent les imports, les sauvegardes, les langues, les dimensions PNG, les archives ZIP, les deux modèles GLB, l'annulation/rétablissement, l'alpha du texte, les proportions des vignettes, les réglages des fournisseurs, les valeurs initiales et les quarts de pas du curseur d'épaisseur. Ils vérifient aussi le thème au démarrage, l'indépendance des identifiants des copies, les résultats de rendu périmés et les réponses IA malformées.

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --locked --offline
cargo build --release --locked
```

Pour recréer des entrées de comparaison et exporter une composition :

```sh
cargo run --locked --example parity_fixtures -- artifacts/parity
cargo run --release --locked --example render_project -- \
  artifacts/parity/fixture-2d.json artifacts/parity/native-render-2d.png
```

Pour capturer l'interface native dans une session graphique, après ouverture de l'état voulu :

```sh
APPSCREEN_DATA_DIR="$PWD/artifacts/parity/native-2d-text" \
  cargo run --release --locked --example capture_native -- \
  artifacts/parity/native-2d.png
```

L'exemple attend le rendu de la composition, la fin des tâches et l'arrière-plan de la modale avant de sauvegarder le framebuffer. Il exige un répertoire de données explicite. Sous Linux sans écran, la même commande peut être exécutée dans Xvfb avec Mesa.

Pour rouvrir l'original, extraire `git archive 27c7667` dans un dossier temporaire et le servir localement. Charger les JSON de scène dans son état, réhydrater les images, synchroniser ses contrôles et capturer le même onglet. Exporter son Canvas directement pour les références de composition. Les références doivent toujours être renouvelées depuis cette version originale, jamais depuis le moteur Rust.

## Limites constatées

Cette vérification est réalisée sous Linux. L'anticrénelage, la sélection des graisses, les métriques et les emoji peuvent varier entre Chromium, le moteur natif et les polices installées sur macOS ou Windows. De petits écarts de texte, de bord de modèle et d'échantillonnage du flou restent visibles dans les superpositions. Les captures ne constituent pas une certification d'identité pixel par pixel sur toutes les plateformes et toutes les combinaisons de paramètres.

Les appels payants aux fournisseurs d'IA ne font pas partie de cette vérification. La compilation et l'installation macOS doivent être vérifiées sur Mac ; la tâche DMG précédemment annulée n'a pas été relancée.
