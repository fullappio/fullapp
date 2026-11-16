# Sauvegarde des fichiers et raccourcis corrigés · 12 novembre 2026

Les réglages de fichier conservent leur brouillon et leur ancienne configuration
si l’écriture échoue ; la nouvelle tentative sauvegarde et exporte les valeurs.
Save est inactif sans modifications, selon l’état visible de la capture fournie.
Les raccourcis ne modifient plus le widget caché par un fichier ou une autre
rubrique ; ils fonctionnent au retour au canvas.

263 tests passent. Les 23 parcours Chrome acceptés couvrent 751 commandes et
233 assertions, 17 destinations, 34 rubriques et neuf fichiers de configuration.
Les 120 comparaisons ont un rendu actuel ; 237 images comparatives et 378 états
de revue sont décodés dans le navigateur sans erreur. Build et rebuild_check
passent. Les essais exclus et les limites sont dans [le rapport courant](evidence/integration-final20261112/README.md).
La parité intégrale et les services authentifiés restent non démontrés.

---

# AI Skills raccordé et revue actualisée · 12 novembre 2026

L’écran AI Skills de la référence 367 est ajouté : création, édition, validations,
refus des doublons, abandon de brouillon, suppression et sauvegarde fonctionnent.
Les compétences du projet sont exportées et transmises aux quatre agents par
leurs descriptions et fichiers SKILL.md. Le livre et le cadre de l’état vide
suivent les preuves originales conservées. Personal et Team restent désactivés
sans connexion de compte ; aucune publication distante n’est simulée.

259 tests passent ; 17 parcours Chrome valident 560 commandes et 172 assertions.
378 états sont recapturés et les 120 références disposent d’une surface actuelle ;
237 images comparatives sont décodées sans erreur. Build et rebuild_check passent.
La parité complète reste non démontrée : les états/versions diffèrent et les
services authentifiés ne sont pas validés. Les essais exclus et les limites sont
conservés dans [le rapport](evidence/skills-completion20261112/README.md) et
[les comparaisons](evidence/skills-completion20261112/comparison.html).

---

# Sélecteurs et fichiers contrôlés sur captures · 12 novembre 2026

Pictogrammes du sélecteur corrigés d’après la capture, ressources originales
Lucide300/Firebase intégrées, navigation clavier et commande de visibilité des
réglages de fichier raccordées sans perdre le brouillon. 255 tests passent ;
14 parcours finaux couvrent 432 commandes et 127 assertions, 17 destinations,
33 rubriques et neuf fichiers. Build et rebuild_check réussissent.

Le [rapport comparatif](evidence/parity-completion20261112/README.md) conserve
120 références, 432 rendus de parcours et 376 états de revue récents. Les états
différents, trois essais exclus et AI Skills restent identifiés. La parité totale
et les services authentifiés ne sont pas déclarés validés.

---

# Intégration des composants et contrôle des captures · 12 novembre 2026

Les paramètres des composants alimentent désormais le canvas et les instances
imbriquées sans modifier les valeurs héritées lors d’une simple consultation.
L’export préserve les jetons en liste et importe les composants référencés.
La typographie du sélecteur a été rapprochée de la capture fournie.

Validation : 253 tests Rust et 2 tests Flutter passent ; build et rebuild_check
réussissent. La passe navigateur synchronisée couvre 354 commandes, 109 assertions,
17 destinations, 33 rubriques et neuf fichiers. Le rapport conserve 120 comparaisons,
dont 67 avec rendu récent et 53 avec rendu antérieur clairement identifié.
Les écarts et fonctions non vérifiées restent ouverts : aucune parité intégrale
à 100 % n’est affirmée. Voir [le rapport et les preuves](evidence/parity-final20261112/README.md).

---

# Suite d’après les captures · 12 novembre 2026

Le sélecteur de variables conserve désormais l’ouverture des groupes lors des
recherches, laisse replier les résultats filtrés et les révèle à nouveau quand
la requête change. Les menus traitent leurs touches avant le canvas : Échap
ferme le sélecteur en conservant la sélection et Delete n’efface pas le widget
en arrière-plan. L’indicateur supplémentaire d’Inline Function a été retiré
selon la capture fournie.

Compilation et `rebuild_check` réussis, 251 tests passent et un test existant reste
ignoré. Onze parcours Chrome acceptés couvrent 213 commandes d’entrée et 98
assertions ; 17 destinations, 33 rubriques et 9 fichiers sont parcourus. Le
[rapport et ses preuves](evidence/parity-interactions20261112/README.md) conservent
522 rendus récents, 120 cas comparatifs et les essais non réussis. Les images de
ces deux galeries sont toutes décodées dans le navigateur sans erreur.

La parité de toutes les fonctions et de tous les écrans à 100 % reste non
démontrée. Les différences et les services non vérifiés sont explicitement
conservés dans le rapport ; AI Skills reste sans équivalent confirmé.

---

# Nouvelle vérification de parité · 11 novembre 2026

Ajout de View All Pages avec aperçus et recherche, glyphes Material réels à la
place des emojis/symboles, et commandes de cadre/barre d’état/clavier/sombre
conformes aux preuves de la barre du canvas. Le bouton caméra enregistre un
PNG du canvas. Sept images de clavier sont reprises à l’identique de l’original.
Les dimensions et adaptateurs locaux sont explicitement distingués des règles
originales dans [le dossier de preuves](evidence/parity-20261111/README.md).

Le [rapport comparatif](evidence/parity-20261111/report/index.html) relie les
117 références conservées aux modules et aux rendus actuels. 116 ont une surface
correspondante, avec limites détaillées ; AI Skills reste sans équivalent vérifié.
21 originaux complets sont disponibles ; les autres références sont des extraits
traçables des planches conservées. Aucune égalité de pixels n’est affirmée.
L’inventaire complet du bundle installé couvre 1675 fichiers/2462 entrées.

Validation finale : compilation réussie, 219 tests passent/1 ignoré, 438 nouveaux
rendus CPU, 38 étapes navigateur pilotant les vrais contrôles egui et 25 étapes du
rapport. Les réglages ne modifient pas le projet. Le PNG est vérifié par le vrai
gestionnaire de capture avec le framebuffer du banc ; le dialogue OS ne l’est pas.
Le test Storyboard a été corrigé pour respecter le départage lexical original,
sans modifier le rangement du produit. Les essais non réussis restent consignés.
`rebuild_check` réussit build, démarrage natif 1846×1346 et les 434 valeurs de mécanique.

La parité à 100 % reste non démontrée : accès interactif à l’original refusé par la
politique d’approbation, services authentifiés non vérifiés, états/version/données
non identiques et écarts listés dans chaque ligne de la matrice. Le rapport
conserve ces limites ; il ne les remplace pas par des comportements inventés.

---

# Contrôle de parité — mise à jour du 11 novembre 2026

Le lot Scaffold ajoute trois options observées (accessibilité de fermeture du
clavier, retour Android, redimensionnement devant le clavier) avec sauvegarde et
export Flutter, corrige Safe Area dans le canvas et les débordements/alignements
du panneau. Les 210 tests Rust actifs et quatre tests des pages Flutter exportées
passent. Dix rendus actualisés et deux références originales ont été chargés et
capturés dans Chrome 157 ; l’export Flutter a également été ouvert et parcouru.
Preuves, architecture du bundle et limites : `evidence/completion-20261111/`.

La parité complète reste non démontrée. Le montage du DMG échoue ; l’UI originale
en cours d’exécution reste inaccessible à CUA. Les services cloud authentifiés,
tous les parcours et les écarts de rendu déjà listés ne sont pas déclarés terminés.

## État historique du 9 novembre 2026

Les 117 captures du rapport `/Users/appmonster/Workspace/capt/vocostar_rapport_complet` ont été revues en cinq planches. Les références 214, 355 et 356 ont aussi été inspectées en grand format. L’inventaire de chaque capture et ses limites est dans `evidence/parity-reference-inventory.csv`.

## Éléments complétés

- Captures 355–356 : styles de widgets nommés, création/édition avec aperçu clair/sombre et propriétés, sélection dans l’inspecteur. Un style enregistré met à jour les widgets liés dans les pages et composants en conservant leur texte, dimensions, actions et liaisons. Supprimer/détacher un style conserve l’apparence du widget. Les anciens projets continuent de se charger.
- Captures 353–355 : sections Corner radius et Shadows, jetons numériques utilisables dans l’éditeur de style. Le modèle local représente les ombres par leur élévation ; les ombres CSS/Flutter arbitraires et la liaison dynamique aux jetons ne sont pas reproduites.
- Captures 212–216 : navigation des groupes, Test parameters, All test runs, accès aux modèles de tests automatisés, descriptions et activation des tests. Les paramètres partagés persistent ; un test peut remplacer une valeur. Les instructions résolues se consultent et s’exportent. Les modèles Flutter incomplets sont explicitement ignorés à l’exécution ; aucun test vide n’est présenté comme réussi.
- Captures 364–365 : versions locales nommées, sauvegardes automatiques de l’état précédent (au plus une par cinq minutes), restauration avec copie préalable et annulation. L’intervalle et le stockage local sont des choix de reconstruction, pas des constantes récupérées de l’original.
- La sauvegarde remonte désormais les erreurs d’écriture et conserve l’état non sauvegardé au lieu d’afficher un succès. Les champs de tableaux utilisent la largeur disponible : les noms et valeurs ne se limitent plus à quelques caractères.
- L’ancien projet de contrôle contenait 81 types ; ce total ne correspondait pas à la palette originale. Le catalogue actuel propose 76 widgets confirmés et implémentés, plus 4 éléments de page (voir MECHANICS.md, correction du catalogue). Les vérifications antérieures de ce projet retrouvaient des définitions concrètes pour ses actions, fonctions et widgets personnalisés. L’export en ligne de commande retourne une erreur réelle lorsqu’un export échoue.

## Validation

73 tests Rust actifs passent ; 1 test historique du presse-papiers système reste ignoré. Les tests ajoutés couvrent la propagation des styles, la compatibilité des anciens fichiers, les paramètres partagés et leurs remplacements, les sauvegardes/restaurations/annulations, les erreurs de sauvegarde et les clics réels egui aux tailles 1100×700 et 1600×1000.

Build Rust : 0 erreur, 17 avertissements existants. 22 rendus de l’interface réelle sont disponibles dans `shots/parity-review/`. Ils utilisent la tessellation et le rendu CPU egui : ce ne sont pas des captures de fenêtre native. `shots/parity-review/comparison.html` place les références originales à côté des nouveaux rendus ; le projet de démonstration affiché diffère du projet VocoStar des références.

La galerie comparative a été chargée dans Chrome 156 par Craft `web_site_open` à 1440×1000 : document prêt, 18 images, aucune erreur script, aucune requête échouée après ajout de l’icône vide. Preuve `ev_9f09ba800151fd72d520cdb748198eebfc38d5af294f7e854da7bdaa92120182`. `web_page_screenshot_take` et `web_walkthrough_record` refusent l’accès avec « MCP tool call requires approval, but approval policy is never ». Aucun test d’interaction navigateur ni capture navigateur n’est donc affirmé. Le navigateur a été fermé ensuite.

L’export complet écrit 22 fichiers. L’analyse Flutter/Dart de ce projet ne trouve aucune erreur, mais signale 22 avertissements (résultats de démonstration inutilisés et branche morte) et 6 informations de dépréciation existantes ; la commande standard termine donc avec un code 1. Le premier lancement sans désactivation de la télémétrie a échoué sur une écriture hors sandbox ; la relance avec `--suppress-analytics` et le cache SDK autorisé fonctionne.

`rebuild_check` réussit : build, démarrage/affichage natif à 1414×1012, 213 valeurs de mécanique (168 sourcées, 45 estimées). La capture native `checks/round-0/screenshot.png` a été inspectée.

## Écarts encore ouverts

La parité complète n’est pas acquise. Le moteur distant de Test Pilot, les anciennes instructions de tests automatisés, les branches/commits/fusions cloud, la collaboration, la publication et les services distants ne sont pas reconstruits. Les vues locales correspondantes n’activent pas ces services. L’explorateur de ressources, les sources avancées de liaisons, les polices/icônes personnalisées et certains réglages typographiques restent partiels. Il n’existe aucune mesure automatique établissant une égalité pixel par pixel des 117 écrans ni de validation de tous leurs parcours interactifs.
