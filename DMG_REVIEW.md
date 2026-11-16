# Analyse du volume FlutterFlow monté · 11 novembre 2026

Le volume `/Volumes/FlutterFlow` contient **FlutterFlow 7.2.25**, et non
FlutterFlow Studio 7.2.41 actuellement installé. Le système de fichiers signale
effectivement la lecture seule (`statvfs.f_flag = 3`, bit `ST_RDONLY` présent).
Cette analyse lit directement les fichiers déjà montés ; aucune commande de
gestion d’image disque ni aucun programme du bundle n’a été exécuté.

Le [rapport consultable](evidence/mounted-dmg/index.html), sa
[synthèse JSON](evidence/mounted-dmg/summary.json), les
[empreintes complètes](evidence/mounted-dmg/mounted-inventory.json) et la
[comparaison](evidence/mounted-dmg/comparison.json) sont conservés dans `app/`.
Le [script](evidence/mounted-dmg/inspect_mounted.py) reproduit les lectures avec
la bibliothèque standard Python, sans sous-processus, réseau ou suivi de liens.

## Contenu observé

À la racine : `FlutterFlow.app`, le raccourci `Applications → /Applications`,
`.DS_Store`, `.VolumeIcon.icns` et `.background.tiff`. Les trois fichiers de
présentation ont aussi leur taille et SHA-256 dans la synthèse. Le raccourci
Applications n’a pas été suivi pour inventorier le volume.

Le bundle contient 1 414 fichiers physiques totalisant 507 433 975 octets,
168 liens symboliques non suivis, 55 frameworks et 30 familles déclarées dans
FontManifest. Les deux passages d’inventaire donnent la même empreinte de
contenu : `59c09e3b396459c1dd48a22d54f7330b1ca484d69eb99e704ca73ea20b88f653`.
Cette empreinte est celle des lignes normalisées de notre inventaire ; elle
est distincte de l’identifiant d’inventaire propre à Craft.

- Identifiant `io.flutterflow.prod.mac`, version/build `7.2.25`, nom et
  exécutable `FlutterFlow`, macOS 12.0 minimum, URL `flutterflow`.
- Exécutable natif universel x86_64/arm64 utilisant Swift/AppKit,
  `FFApplication` et MainMenu.nib. Framework FlutterMacOS et programme Dart AOT
  dans App.framework, eux aussi universels. Les exports Dart lus sont
  `_kDartSnapshotText` et `_kDartSnapshotData`.
- Plugins livrés pour Firebase/Auth/Database/Functions/Storage, Google Sign-In,
  audio, fichiers, préférences, SQLite, WebView, PTY et fenêtres multiples ;
  Sparkle fournit l’Updater et deux services XPC. Il s’agit de présence et de
  dépendances statiques, pas d’une validation des services distants.
- Ressources : images, SVG, shaders, polices Inter/Product Sans/Fira Code et
  polices d’icônes, pages Monaco/analyseur/Intercom, ainsi que 368 fichiers de
  changelog. NativeAssetsManifest déclare une table native-assets vide.
- Outils embarqués analysés sans les lancer : `analyzer_cli_macos_arm64`
  (18 186 256 octets), `analyzer_cli_macos_x64` (18 558 784 octets) et
  `local_codegen_macos_arm64` (22 970 720 octets). Leurs architectures et
  empreintes des sections `__text`/`__const` figurent dans l’inventaire.
- `project_template.zip` contient 136 fichiers et `server_template.zip` en
  contient quatre. Tous les membres ont été lus, hachés et leur CRC contrôlé,
  sans extraction. Le modèle pubspec contient des sentinelles de génération,
  des dossiers de ressources et les configurations des plateformes ; il ne
  constitue pas le code source complet de l’éditeur FlutterFlow.

## Différences avec l’installation 7.2.41

| Élément | Volume 7.2.25 | Installation 7.2.41 |
| --- | --- | --- |
| Nom/exécutable | FlutterFlow | FlutterFlow Studio |
| Fichiers physiques | 1 414 | 1 535 |
| Liens symboliques | 168 | 168 |
| Frameworks / familles de polices | 55 / 30 | 55 / 30 |
| Fichiers de changelog | 368 | 461 |
| Main SHA-256 | `b9289d1568179e357885f9da32c02a4b6f4678716b5e0850a3db0e9f43928a1d` | `edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b` |
| App SHA-256 | `1103c0bc3a42f3a60f732fdee1cc5bc449a3622ed7e01d505b49e49b13bf30a1` | `f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0` |

Dans le sens volume → installation, 1 487 entrées physiques sont identiques,
93 changent, 123 apparaissent et deux disparaissent. Les ajouts incluent
93 changelogs, la nouvelle marque Studio et des médias de présentation. Les
deux retraits sont l’ancien chemin d’exécutable et `ff_workspace_mark.png`.
Les changements concernent notamment les programmes, signatures, icônes,
analyseur, générateur local et éditeur Monaco. Le détail exhaustif est en JSON.

Les 140 fichiers internes des deux ZIP sont identiques entre versions malgré
des empreintes différentes des conteneurs. Le manifeste de polices est
identique. Les sections de code `__text` x86_64/arm64 de FlutterMacOS sont
identiques malgré une empreinte globale différente ; cela ne démontre pas
l’identité de toutes les autres sections. Les sections de code du main et
d’App diffèrent. Aucune nouvelle règle de comportement n’est déduite de cette
seule comparaison, et les adresses de fonctions 7.2.41 ne sont pas réutilisées
comme adresses 7.2.25.

Le compteur Craft de comparaison indique 1 459 éléments identiques : il
inclut les 140 fichiers ZIP internes et exclut les 168 liens. Notre compteur
physique inclut ces liens et compte les ZIP une seule fois :
`1487 - 168 + 140 = 1459`. Les 93 changements, 123 ajouts et deux retraits
concordent entre les deux méthodes. L’inventaire Craft complet a 2 341 entrées
en comptant aussi les répertoires et membres ZIP, sans troncature ni erreur CRC.

## Signature et limites

Le main arm64 est signé avec l’identifiant `io.flutterflow.prod.mac`, équipe
`KLAJ5X6PJP`, hardened runtime ; les 1 466 pages de code contrôlées correspondent
à leurs empreintes. Les onze droits décodés incluent JIT, réseau client/serveur
et entrée audio, avec app-sandbox et get-task-allow à false. Un CMS est présent,
mais `cms_verification` est null : son authenticité et la notarisation ne sont
pas établies par cette lecture. La lecture du main seul ne vérifie pas toutes
les ressources scellées du bundle.

Les [preuves Craft](evidence/mounted-dmg/craft-evidence.json) conservent les
identifiants, paramètres et limites : plist
`ev_e67ecfd1119a5e7c963732a5c5deac377a31fb8d625e282f6901e51fde578ab4`,
inventaire `ev_25dc20c1e06cba049a5f40398a735da4ed4d7aa1d9bbf0e3390791aa2db035f3`,
comparaison `ev_c124967230a41702b77cd8333786144fd0769c5673f76e698f60b2ab62e07ec0`.
Les lectures Mach-O paginent les symboles ; aucune analyse exhaustive de tous
les imports/exports ou décompilation complète de 7.2.25 n’est revendiquée.

Cette passe corrige la provenance de la référence et ajoute un diagnostic
reproductible dans `app/`. Les comportements déjà reconstruits à partir de
7.2.41 restent rattachés à cette version. La parité complète du clone et les
comptes cloud ne sont pas établis par l’analyse statique du DMG.

Les résultats de compilation et de vérification navigateur/rebuild_check sont
conservés séparément dans `evidence/mounted-dmg/validation.json`.

## Vérifications terminées

La compilation native réussit sans erreur, avec les 18 avertissements déjà
présents. Les sept contrôles d’inventaire passent, notamment la concordance
avec Craft des architectures et des différences, et la stabilité des empreintes.
Le rapport est capturé et examiné à 1 280 et 402 pixels ; Chrome 157 termine
18 étapes finales et les 13 assertions sur les filtres, liens et chargements
passent. Aucune erreur de console ni requête échouée dans ces deux parcours.

Trois nouveaux rendus natifs sont chargés dans le navigateur et examinés.
Ce sont des images statiques de la reconstruction, pas une validation de ses
interactions. `rebuild_check` réussit la compilation, le démarrage/dessin natif
à 1 846 × 1 346 et la vérification des 433 valeurs de mécanique. La capture de
démarrage est conservée dans `evidence/mounted-dmg/rebuilt-startup.png`.
La question d’identité DMG/installation a été résolue dans le journal Craft.
Le navigateur privé et le serveur local de vérification sont arrêtés.
