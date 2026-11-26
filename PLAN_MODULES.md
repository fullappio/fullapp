# Plan : Build, Design et Screen dans FullApp

20 novembre 2026. Proposition, rien n'est encore fait dans le code.

But : une seule application. On ouvre un projet, on arrive dans **Build** (l'éditeur actuel), et la barre du haut permet
de passer à **Design** (le code de Screen Designer) et à **Screen** (le code d'AppScreen), comme on change de studio dans
Affinity. La structure des dossiers doit permettre d'ajouter d'autres modules plus tard sans toucher aux premiers.

## 1. Ce qui existe aujourd'hui

| | FullApp (Build) | Screen Designer | AppScreen |
|---|---|---|---|
| Emplacement | `app/` | `~/Workspace/fullappdesign/app` | `mabzawork:~/.t3/projects/appscreen` |
| Taille | 184 000 lignes, 299 fichiers | 16 000 lignes, 24 fichiers | 11 000 lignes, 31 fichiers |
| egui / eframe | 0.33 | 0.33.3 | **0.37** |
| Édition Rust | 2021 | 2021 | 2024, `unsafe` interdit |
| Données | un fichier par projet, avec `<projet>.media/` et `<projet>.history/` à côté | un seul `designs.json` pour tous les designs | un espace de travail avec plusieurs projets, images en base64 |
| Tests | les portes T1 à T7 | 34 | 30 |
| Git | suivi | aucun historique | le portage Rust n'est pas suivi |

Les trois applications dessinent leur propre fenêtre, enregistrent leurs propres polices (`ctx.set_fonts`) et posent
leur propre style sur egui. Dans une seule fenêtre, ces trois choses n'existent qu'une fois : c'est le gros du travail
d'intégration, plus que le déplacement des fichiers.

## 2. La navigation d'Affinity, relevée sur ce Mac

Affinity 3.3.3, lancé le 20 novembre. Captures : `docs/modules/affinity-studio-vector.png`,
`affinity-studio-pixel.png`, `affinity-studios-menu.png`.

1. Le sélecteur est **dans la barre de titre**, juste après les boutons de la fenêtre et le logo.
2. Chaque studio est une **pastille avec une icône et un nom**. Les pastilles sont groupées dans un cadre arrondi plus
   sombre que la barre.
3. Le studio actif est une pastille **pleine, à la couleur du studio** (cyan pour Vector, rose pour Pixel), texte
   foncé. Les autres sont transparentes, texte clair.
4. Changer de studio remplace la colonne d'outils à gauche, les panneaux à droite et la partie droite de la barre. Le
   document reste ouvert, au même endroit et au même zoom.
5. Quand toutes les pastilles ne tiennent pas, un « » » montre la suite.
6. Le bouton « ⋮ » ouvre la liste de tous les studios, chacun avec sa tuile de couleur et un interrupteur pour
   l'afficher ou le masquer dans la barre.

Ce que FullApp reprend :

```
● ● ●  [logo]  ┌ Build │ Design │ Screen ┐ ⋮    …barre du module actif…
```

- La barre garde ses **45 px** : rien ne bouge en dessous, le canevas de Build et ses références ne changent pas.
- Le logo ramène toujours au tableau de bord. Le sélecteur vient juste après.
- Une couleur par module : violet (l'accent de FullApp) pour Build, cyan pour Design, rose pour Screen.
- À droite du sélecteur, chaque module dessine sa propre barre. Pour Build, c'est la barre actuelle (nom du projet,
  annuler, rétablir, page, recherche, agent, aperçu, lancement).
- **Ouvrir un projet arrive toujours sur Build**, quel que soit le module utilisé la dernière fois.
- Chaque module garde son état (sélection, zoom, panneau ouvert) tant que le projet est ouvert. Un module n'est
  chargé qu'au premier clic sur sa pastille.
- Raccourcis : ⌘1 Build, ⌘2 Design, ⌘3 Screen (libres : Build utilise Tab+1, 2, 3).
- Le menu « ⋮ » liste les modules avec un interrupteur. C'est là qu'un nouveau module apparaît. « » » ne sert qu'à
  partir de cinq ou six modules, il vient avec le menu.
- Non repris : « Create Studio ». Dans Affinity, il compose un studio à partir de panneaux existants, FullApp n'a pas
  d'équivalent.

## 3. Structure des dossiers

Un module est une **crate à part dans le même espace de travail Cargo**, compilée dans le binaire `fullapp`.

```
app/
├── Cargo.toml                 espace de travail : les membres et les versions communes (egui 0.33, serde, image…)
├── src/                       le binaire fullapp : la coque et Build
│   ├── main.rs
│   ├── shell/                 nouveau
│   │   ├── studio_bar.rs      les pastilles
│   │   ├── registry.rs        la liste des modules : une ligne par module
│   │   └── build_module.rs    Build présenté à la coque comme les autres
│   └── …                      Build actuel, à la même place
├── modules/
│   ├── kit/                   crate fullapp-kit : ce que tous les modules partagent
│   │   └── src/               module.rs (le contrat), project.rs (les dossiers du projet), storage.rs (écriture
│   │                          sûre), chrome.rs (couleurs, pastilles, boutons), fonts.rs, exchange.rs
│   ├── design/                crate fullapp-design, le code de Screen Designer
│   │   ├── src/               module.rs, model.rs, layout.rs, render.rs, theme.rs, generator.rs, ai/, ui/
│   │   ├── assets/
│   │   └── tests/
│   └── screens/               crate fullapp-screens, le code d'AppScreen
│       ├── src/               module.rs, model.rs, storage.rs, services.rs, render/, ui/
│       ├── assets/            polices, modèles 3D des téléphones, préréglages (18 Mo)
│       └── tests/
└── docs/modules/              ce plan en détail, les captures de référence
```

Trois règles tiennent l'ensemble :

1. **Un module ne dépend que de `kit`.** Jamais d'un autre module, jamais du binaire. Cargo le garantit : une
   dépendance interdite ne compile pas.
2. **Ce qui passe d'un module à l'autre passe par `kit`** (`exchange.rs` : une capture d'écran avec son nom, sa taille
   et sa langue, par exemple). C'est la coque qui la remet au module destinataire.
3. **Un module range ses données dans son dossier du projet** et nulle part ailleurs.

Pourquoi des crates et pas des sous-dossiers de `src/` : modifier Design ne recompile pas les 184 000 lignes de Build,
les tests d'un module tournent seuls (`cargo test -p fullapp-design`), et AppScreen garde son édition 2024 et son
interdiction de `unsafe` sans rien imposer au reste.

Build reste dans `src/` pour l'instant. Le déplacer dans `modules/build/` toucherait 299 fichiers et tous les chemins
cités dans les plans, les scripts et les références, sans rien apporter à l'utilisateur. La coque le traite déjà comme
un module ; le déplacement peut se faire à la fin, quand les frontières auront fait leurs preuves (phase 6).

### Le contrat d'un module

```rust
pub trait Module {
    fn info(&self) -> ModuleInfo;                           // identifiant, nom, icône, couleur de la pastille
    fn open(&mut self, project: &ProjectDirs) -> Result<()>; // lire ses données du projet
    fn toolbar(&mut self, ui: &mut egui::Ui, shell: &mut Shell); // sa partie de la barre du haut
    fn ui(&mut self, ctx: &egui::Context, shell: &mut Shell);    // ses panneaux et sa zone centrale
    fn undo(&mut self);
    fn redo(&mut self);
    fn dirty(&self) -> bool;
    fn save(&mut self) -> Result<()>;
    fn receive(&mut self, item: Exchange) -> bool;          // ce qu'un autre module lui envoie
    fn close(&mut self) -> Result<()>;
}
```

### Ajouter un module plus tard

1. Créer `modules/<nom>/` avec son `Cargo.toml`.
2. Y écrire un type qui implémente `Module`.
3. L'ajouter aux membres de l'espace de travail et écrire sa ligne dans `src/shell/registry.rs`.

La pastille, le raccourci, l'entrée du menu « ⋮ », le dossier de données et l'enregistrement viennent de la coque.

### Les données d'un projet

Aujourd'hui : `<projet>.json`, `<projet>.media/`, `<projet>.history/`. Chaque module ajoute son dossier à côté, sur le
même modèle :

```
projects/
├── mon_app.json           Build
├── mon_app.media/
├── mon_app.history/
├── mon_app.design/        design.json, images
└── mon_app.screens/       screens.json, assets/ (les images en fichiers, plus en base64)
```

Une application a **un** design et **un** jeu de visuels de store. Les écrans d'accueil et les listes de projets de
Screen Designer et d'AppScreen disparaissent : la seule liste de projets est le tableau de bord de FullApp. Dupliquer,
renommer ou supprimer un projet emporte tous ses dossiers.

## 4. Le point technique qui décide du reste : la version d'egui

Une fenêtre, c'est une seule version d'egui. FullApp et Screen Designer sont en 0.33, AppScreen en 0.37. Mesuré le
20 novembre sur mabzawork, dans des copies jetées ensuite (première passe du compilateur) :

| Sens | Erreurs | Fichiers | Nature |
|---|---|---|---|
| AppScreen ramené à 0.33 | 20 | 6, tous dans `src/app/` | `Id::unique`, `egui::Panel`, la forme du trait `App`, la capture d'écran, trois options d'eframe absentes en 0.33 |
| FullApp monté à 0.37 | 146 | 33 | les panneaux (`SidePanel` disparaît), les identifiants, les événements clavier, les rôles d'accessibilité |

**Décision proposée : tout l'espace de travail reste en 0.33, et l'interface d'AppScreen y est ramenée pendant son
portage.** Son moteur de rendu (`render/`, 1 700 lignes) n'utilise pas egui et ne bouge pas. Monter FullApp en 0.37
changerait les panneaux de Build au moment où ses portes comparent des captures au pixel : c'est un chantier à part,
à faire plus tard pour tout l'espace de travail d'un coup (phase 6).

## 5. Les phases

Chaque phase se termine par une porte. On ne passe à la suivante que si elle est verte. Les compilations et les agents
tournent sur mabzawork, le Mac sert à voir le résultat.

### Phase 0 : mettre le code à l'abri

- AppScreen : le portage Rust est commité dans son dépôt (aujourd'hui `main` contient encore la version Web).
- Screen Designer : `git init` et un premier commit.
- Porte : 34 et 30 tests verts, notés comme point de départ.

### Phase 1 : la coque et le sélecteur (FullApp seul)

- `Cargo.toml` devient un espace de travail ; `modules/kit` avec le contrat ; `src/shell/`.
- La barre du haut est coupée en deux : la coque (logo, pastilles, « ⋮ ») et la barre de Build.
- Build est branché comme un module. Design et Screen ont leur pastille et un écran vide.
- Porte : toutes les portes actuelles de FullApp vertes, T6 sans un pixel de différence sur le canevas ; ouvrir un
  projet arrive sur Build ; la barre comparée aux captures d'Affinity.

### Phase 2 : Design

- Le code de Screen Designer est importé **tel quel dans un premier commit**, puis adapté dans les suivants : les
  changements restent lisibles.
- Retrait de sa fenêtre, de son écran d'accueil et de sa liste de designs ; ses panneaux dans le contrat `Module`.
- Ses couleurs et ses polices passent par `kit` : mêmes thèmes clair et sombre que Build.
- Stockage dans `<projet>.design/` avec l'écriture sûre de `kit`. Les deux défauts relevés à l'audit sont corrigés
  ici : un fichier illisible est mis de côté au lieu d'être remplacé par une liste vide, et l'export PNG rend le cadre
  à sa taille exacte au lieu de recadrer la fenêtre.
- Reprise des designs existants (`~/Library/Application Support/ScreenDesigner/designs.json`) : « Importer un design ».
- Porte : les 34 tests verts dans l'espace de travail ; MediConnect importé, ses sept écrans identiques aux captures
  de l'application d'origine.

### Phase 3 : Screen

- Même import en deux temps.
- Interface ramenée à egui 0.33 (§ 4) ; liste des polices du système par le moteur de texte de FullApp, l'option
  `system_fonts` d'eframe n'existant pas en 0.33.
- Stockage dans `<projet>.screens/`, images en fichiers.
- L'export sans fenêtre est gardé : `fullapp screens export <projet> <sortie.zip> [langue]`.
- Porte : les 30 tests et les références de rendu 2D et 3D verts ; un ZIP multilingue exporté depuis FullApp
  identique à celui d'AppScreen seul.

Les phases 2 et 3 ne se touchent pas : deux agents en parallèle sur mabzawork, chacun dans son dossier `modules/`.

### Phase 4 : les ponts, ce qui justifie l'intégration

- **Build → Screen** : les pages de l'application rendues par le canevas exact, par appareil et par langue, envoyées
  comme captures dans Screen. Les visuels de store se font à partir de l'application elle-même.
- **Design → Screen** : un cadre exporté à sa taille exacte devient une capture.
- Une seule page de réglages pour les agents et les clés (aujourd'hui trois), un seul client HTTP (aujourd'hui
  `ureq` et `reqwest`), une seule version de `rfd`.

### Phase 5 : Design → Build

Convertir un écran de Design en page de Build, et partager le thème (couleurs, styles de texte) entre les deux. Les
deux modèles sont des arbres de widgets, mais pas les mêmes : cette phase demande son propre plan, après la phase 2.

### Phase 6 : plus tard, si utile

- Build déplacé dans `modules/build/`.
- Tout l'espace de travail monté à la dernière version d'egui.

## 6. Risques

| Risque | Parade |
|---|---|
| Trois styles et trois jeux de polices dans une seule fenêtre | un seul enregistrement dans `kit`, les modules n'appellent plus `set_fonts` ni `set_style` |
| La barre de Build modifiée casse des références | hauteur de 45 px gardée ; porte T6 à la fin de la phase 1 |
| Perte de données pendant la reprise | les fichiers d'origine ne sont jamais modifiés, l'import copie |
| Taille du binaire et de `target/` (modèles 3D, `cosmic-text`, `gltf`) | budget de 15 Go inchangé, `scripts/menage.sh` ; mesure à la fin de la phase 3 |

## 7. Ce que je décide par défaut

- egui 0.33 partout ; AppScreen y est ramené.
- Build reste dans `src/` jusqu'à la phase 6.
- Un design et un jeu de visuels par application.
- Les dépôts de Screen Designer et d'AppScreen restent comme archives ; le code vivant est dans `app/modules/`.
