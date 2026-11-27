# Import des modèles de la marketplace : le reste de la lecture — 27/11/2026

Branche `marketplace-import-final`. Tout est mesuré sur les sources Rust (`marketplace-local`, `Source::all`), les
médias lus du cache seulement (`FULLAPP_NO_ASSET_DOWNLOAD=1`), avec le binaire de `main` (« avant ») et celui de la
branche.

## Commandes

```sh
./target/debug/fullapp --marketplace-bench marketplace-local
./target/debug/fullapp --marketplace-pages-bench marketplace-local
./target/debug/fullapp --marketplace-assets marketplace-local --workers 16      # cache complété (ajouts seulement)
./target/debug/fullapp --conformity marketplace-local --jobs 5 --markdown conformite.md --json conformite.json
./target/debug/fullapp --marketplace-compile marketplace-local --work <dossier> --only <10 modèles>
```

Tableau complet : `/home/mabza/marketplace-data/conformity/conformite-20261127-import.md` et `.json` (3 138 lignes,
2 638 s, 5 mesures à la fois).

## Avant / après

| Mesure | Avant (main) | Après |
|---|---:|---:|
| Valeurs non lues (banc d'import) | 107 dans 46 modèles | 0 |
| Actions lues / laissées de côté | 45 064 / 0 | 45 064 / 0 |
| Erreurs du panneau des problèmes | 13 | 15 (+2 : images Uploaded File liées à un paramètre supprimé, voir plus bas) |
| Médias absents (banc des pages) | 9 dans 6 modèles | 0 |
| Adresses mortes (listées plus bas) | 68 | 76 (les 8 « 500x500?… » reconnues comme Unsplash Source) |
| Médias en cache | 12 321 | 12 328 (gstatic, lh5.googleusercontent, news-medical, freeiconspng) |
| Compilation, échantillon de 10 modèles à fichiers de code ou Library Values | 0 compile, 102 erreurs Dart (passe de départ) | 6 compilent, 8 erreurs |

Conformité, part des occurrences (toutes les lignes comptées, même calcul avant et après ; « avant » est le tableau
du 27/11 mesuré sur les zips par l'ancienne mesure) :

| Famille | a lu | b canevas | b aperçu | c panneau | d export |
|---|---:|---:|---:|---:|---:|
| propriétés | 68 % → 88 % | 44 % → 54 % | 37 % → 40 % | 63 % → 84 % | 64 % → 84 % |
| sources de valeur | 68 % → 99 % | 10 % → 41 % | 1 % → 23 % | 28 % → 41 % | 68 % → 98 % |
| actions | 100 % | · | · | 92 % → 99 % | 98 % |
| widgets, déclencheurs | 100 % | | | | |

Lignes passées à ✓ : 340 « a lu », 221 « b canevas », 299 « c panneau ». Les lignes passées de ✓ à ✗ (40 lu,
84 canevas, 22 panneau) ont été vérifiées : le même modèle mesuré seul donne ✗ aussi avec le binaire de main (zoom de
StaticMap, lu depuis ; `emptyListWidget` de ListView ; métadonnées `*.type`). L'ancien ✓ venait de l'instabilité de
l'ancienne mesure, pas d'une régression.

La mesure elle-même (`src/conformity.rs`) :
- le canevas et l'aperçu sont comparés aux images qu'ils dessinent. Skia rastérise les textes et les calques en
  textures, que l'ancienne empreinte ignorait : toute couleur ou tout style de texte comptait « non dessiné » ;
- une propriété est mesurée là où sa valeur n'est pas la plus courante (souvent le défaut de FlutterFlow), changée en
  une autre valeur que les modèles lui donnent, puis remesurée dans deux autres modèles au plus si elle n'y est pas lue ;
- une source est mesurée dans trois de ses emplois au plus.

## Ce que lit maintenant l'import

- **Fichiers de code** (« Add Code File », 59 modèles) :
  - lus comme sources de `sources::CODE_FILES`, dans leur dossier de l'explorateur (`folders.yaml`, que le portage
    Rust écrit maintenant) ;
  - exportés en `lib/custom_code/<nom>`, leurs imports relatifs dits depuis `lib`, et importés par les fichiers générés
    qui nomment leurs classes ;
  - « Add Code File » en crée un.
- **Library Values** (`library-values.yaml`, 15 bibliothèques) : nom, type, défaut (un enum par le nom de sa valeur) et
  nullabilité, dans Réglages › Library Values ; `lib/library_values.dart` les déclare typés.
- **Réglages des widgets** (agent B, `src/ff_import_props.rs`) :
  - Text : selectable, autoSize, taille minimale, souligné, barré, ombres, dégradé, animation ;
  - style propre du RichText ;
  - Container : animation implicite (durée, courbe), safe area et ses bords, clip, coins un par un ;
  - TextField : style, styles du label, de l'indice et de l'erreur, bordures et couleurs, remplissage, contentPadding,
    dense, icônes, œil du mot de passe, Additional Properties ;
  - Image : coins, type, format, cache, fondu, image d'erreur, mode sombre, variable d'un fichier uploadé ;
  - Button : coins, couleurs et condition désactivées, indicateur de chargement, survol, position de l'icône ;
  - DropDown, PinCode, Expandable, MouseRegion, GridView, Switch, ProgressBar, StaticMap (zoom, inclinaison,
    rotation) ; espacement de début et de fin et scrollPhysics des listes.
- **Valeurs** (agent A) : valeurs vides, RevenueCat, permissions, existence d'un document, sorties des sélecteurs et des
  uploads, arguments de callback par clé, enums, Library Values, design tokens, chemins JSON, JWT, statiques des classes
  du code personnalisé ; paramètres de composant donnés par un enum, une constante ou un design token.
- **Nombres des widgets** donnés par une constante ou un design token : ils ont leur valeur (`ff_import_values`).
- **Médias** : toute adresse d'un champ d'image (un paramètre de composant ImagePath, reconnu par sa clé), quels que
  soient son hôte et sa fin, gardée seulement si elle sert une image. Unsplash Source (service fermé) est mort.

## Reste, et pourquoi

- Les deux nouvelles erreurs viennent des modèles eux-mêmes : Web3 Crypto App et PawlyApp lient une image Uploaded File
  à un paramètre de page ou de composant qui n'existe plus (`6gqfao`, `qs100r`). FlutterFlow le signale de même.
- Pas encore dans le modèle : l'icône de fin et les options d'autocomplétion du TextField, `titleInFlexibleSpaceBar` de
  l'AppBar, `validations[]` du Form, `darkModePath` de l'Image, les couleurs propres des items de la barre de navigation,
  `Expandable.headerAlignment` (haut ou centre).
- Côté export (`.agents/feedback/2026-11-27-export-apres-import.md`) : les 8 erreurs Dart restantes de l'échantillon.

## Adresses mortes (banc des pages, 74 distinctes)

| Adresse | Pourquoi | Modèles |
|---|---|---|
| `false` | pas une adresse (le modèle lui-même) | Nf4jmbbPyKyq8mmeOd98 |
| `https://1757140519.rsc.cdn77.org/blog/wp-content/uploads/sites/6/2019/04/h_uncle-b_s-logo_13.png` | <urlopen error error sending request for url (https://175714 | WTia2vocFBedGeNC49J4 |
| `https://cleanfocus.com.au/wp-content/uploads/2023/04/commercial-cleaning-services-cleaning-assistant.jpg` | HTTP Error 404: Not Found | 1IiT4C8pbl8qbs7XfYxA |
| `https://clickere.in/cdn/shop/files/sb2_1200x1200.jpg?v=1691820330` | HTTP Error 404: Not Found | ipniPXNlxMmwPhn7MS4x |
| `https://empire-s3-production.bobvila.com/articles/wp-content/uploads/2021/11/The-Best-Home-Repair-Service-Opti` | <urlopen error error sending request for url (https://empire | 1IiT4C8pbl8qbs7XfYxA |
| `https://firebasestorage.googleapis.com/v0/b/g-p-t-4o-gwizk5.appspot.com/o/Screenshot%202024-09-20%20at%201.53.` | HTTP Error 402: Payment Required | vYZzVPlXsNuWDHJXCvBd |
| `https://geekhere.com.br/wp-content/uploads/2022/09/cyberpunk-edgerunners-1260x708.jpg` | <urlopen error error sending request for url (https://geekhe | WTia2vocFBedGeNC49J4 |
| `https://i.ibb.co/2KZSBNV/138-1383488-vinyl-record-music-love-music-player-music-player.png` | HTTP Error 404: Not Found | RbWzPzBvrcQMI1mL2fY4 |
| `https://i.picsum.photos/id/10/2500/1667.jpg?hmac=J04WWC_ebchx3WwzbM-Z4_KC_LeLBWr5LZMaAkWkF68` | <urlopen error error sending request for url (https://i.pics | PNl6DAxgJx1703oO4RNx |
| `https://i.picsum.photos/id/1027/2848/4272.jpg?hmac=EAR-f6uEqI1iZJjB6-NzoZTnmaX0oI0th3z8Y78UpKM` | <urlopen error error sending request for url (https://i.pics | PNl6DAxgJx1703oO4RNx |
| `https://i0.wp.com/matchboxdesigngroup.com/app/uploads/2021/11/Non-Traditional-Photography-Shot.jpg?resize=800%` | HTTP Error 404: File Not Found | 4Fmp1s3QLLFuWnDDFklE |
| `https://ibuyfirst.ng/storage/2022/05/IMG-20220509-WA0010.jpg` | HTTP Error 404: Not Found | ipniPXNlxMmwPhn7MS4x |
| `https://images.metmuseum.org/CRDImages/dp/original/DP108505.jpg` | HTTP Error 404: Not Found | gCkQsSApnNbsU784syZQ |
| `https://images.unsplash.com/photo-1549887534-1541e9326642?ixlib=rb-1.2.1&ixid=MnwxMjA3fDB8MHxwaG90by1wYWdlfHx8` | HTTP Error 404: Not Found | WQGJPO5QcJ9fEd9qFvZp |
| `https://images.unsplash.com/photo-1597223557154-721c1cecc4b0?ixlib=rb-1.2.1&ixid=MnwxMjA3fDB8MHxzZWFyY2h8M3x8Z` | HTTP Error 404: Not Found | KKHcxPSRRy4M9V385M4E |
| `https://lottie.host/7d591c38-dd02-4d16-aa1c-b488f9e68525/XC65c8QPHC.json` | HTTP Error 403: Forbidden | DBwtGJ3AJc4vh0csGewE |
| `https://media-exp1.licdn.com/dms/image/C5603AQE3VgzUJ1qikw/profile-displayphoto-shrink_800_800/0/1517685507055` | HTTP Error 400: Bad Request | 1IiT4C8pbl8qbs7XfYxA |
| `https://media.istockphoto.com/id/1318482009/photo/young-woman-ready-for-job-business-concept.jpg?s=612x612&w=0` | HTTP Error 404: Not Found | 1IiT4C8pbl8qbs7XfYxA |
| `https://media.licdn.com/dms/image/C4D03AQGN8FdNqBcnUQ/profile-displayphoto-shrink_800_800/0/1611785362914?e=21` | HTTP Error 400: Bad Request | 1IiT4C8pbl8qbs7XfYxA |
| `https://meishop-dicasmei-uploads.s3.amazonaws.com/wp-content/uploads/2021/08/Diarista.png` | HTTP Error 403: Forbidden | WTia2vocFBedGeNC49J4 |
| `https://mighty.tools/mockmind-api/content/human/44.jpg` | HTTP Error 404: Not Found | azUsKMqmITrgwwBOxq42 |
| `https://s3-alpha-sig.figma.com/img/2abf/795d/76aee5a90dfc7ddbe9d60f3a6cf9ab2d?Expires=1740355200&Key-Pair-Id=A` | HTTP Error 403: Forbidden | WB7W9hUf1VusO0XdIT08 |
| `https://s3-alpha-sig.figma.com/img/336d/f085/39a789724304466e1b9185ede7cd2ab2?Expires=1739750400&Key-Pair-Id=A` | HTTP Error 403: Forbidden | WB7W9hUf1VusO0XdIT08 |
| `https://s3-alpha-sig.figma.com/img/8edc/82de/970652999e82613f3c3525d1db5fb12e?Expires=1743379200&Key-Pair-Id=A` | HTTP Error 403: Forbidden | 2gYOc4dQai8J3CQXj54Q |
| `https://scanbot.io/wp-content/uploads/2022/03/gs1-128-barcode-460x145.png` | HTTP Error 404: Not Found | mp4ESnAq5F4TX8em8PBU |
| `https://source.unsplash.com/random/1280x720?beach&3` | Discontinued service: source.unsplash.com no longer serves p | NYUOB1PE4Kfq13pdp3WE |
| `https://source.unsplash.com/random/1280x720?profile&2` | Discontinued service: source.unsplash.com no longer serves p | NYUOB1PE4Kfq13pdp3WE |
| `https://source.unsplash.com/random/1280x720?profile&5` | Discontinued service: source.unsplash.com no longer serves p | E7mmabEDjwoj4rL3bKcS, NYUOB1PE4Kfq13pdp3WE |
| `https://source.unsplash.com/random/1280x720?user&2` | Discontinued service: source.unsplash.com no longer serves p | 7YaEPiq7kf1smtOClG0N, PNl6DAxgJx1703oO4RNx |
| `https://source.unsplash.com/random/400x400?car#logo` | Discontinued service: source.unsplash.com no longer serves p | 772FhURusRST155oow3K |
| `https://source.unsplash.com/random/500x500?delivery person` | Discontinued service: source.unsplash.com no longer serves p | VKU4iw0jYADTkqInSO5K |
| `https://source.unsplash.com/random/500x500?glow serum beauty cosmetics#1` | Discontinued service: source.unsplash.com no longer serves p | B2kblx7IFe7memmHJXAJ |
| `https://source.unsplash.com/random/500x500?notre dame#5` | Discontinued service: source.unsplash.com no longer serves p | i7PlvMyqeBpRJoZjI3pU |
| `https://source.unsplash.com/random/500x500?paris cafe#4` | Discontinued service: source.unsplash.com no longer serves p | i7PlvMyqeBpRJoZjI3pU |
| `https://source.unsplash.com/random/500x500?pattern` | Discontinued service: source.unsplash.com no longer serves p | VKU4iw0jYADTkqInSO5K |
| `https://source.unsplash.com/random/500x500?person` | Discontinued service: source.unsplash.com no longer serves p | zjpsNwEdIQGQMmSChjbx |
| `https://source.unsplash.com/random/800x800?travel#2` | Discontinued service: source.unsplash.com no longer serves p | i7PlvMyqeBpRJoZjI3pU |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/a-i-tarot-card-identifier-app-vp5a8f/a` | pas une adresse (le modèle lui-même) | ayx8fZKLMyTgDcybvUCs |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/a-ivideogenerator-2p82pv/assets/k4iw8l` | pas une adresse (le modèle lui-même) | EWGGNll4koC4yhcqoHE2 |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/ai-vegetable-identifierapp-b04tn1/asse` | pas une adresse (le modèle lui-même) | SuIRWvNnS0nbqZ2xgSUp |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/antique-storeidentifier-app-6b7l4f/ass` | pas une adresse (le modèle lui-même) | 19g2v5A4Dke013frUz8n |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/box-space-app-i2pakh/assets/gqbsqbywgz` | pas une adresse (le modèle lui-même) | GvbEMaiQL4V4PPATbFnv |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/branchio-dynamic-linking-akp5u6/assets` | pas une adresse (le modèle lui-même) | oAco1HzQHxtOVE1ssTcC |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/doctor-appointment-72la8u/assets/ejaje` | pas une adresse (le modèle lui-même) | PFhDhAGwqx3uvKYQQ47R |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/ecovolt-hdbuzw/assets/4z68akhjfbmy/cha` | pas une adresse (le modèle lui-même) | xHEnovkn1ji3OsyxESv6 |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/grove-groove-i52d88/assets/1kjeulwluru` | pas une adresse (le modèle lui-même) | mIA79TLeLnwTkjgve4V9 |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/karabakh-ru-03inmt/assets/p9cyudm4hk1b` | pas une adresse (le modèle lui-même) | vvV3zJCCzmfrSuHlAawM |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/law-agent-booking-1m17g3/assets/p1ffiz` | pas une adresse (le modèle lui-même) | e2E2dw0zVZvZgrtJGi6O |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/law-agent-booking-1m17g3/assets/pvyo4d` | pas une adresse (le modèle lui-même) | e2E2dw0zVZvZgrtJGi6O |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/law-agent-booking-1m17g3/assets/rbhxn4` | pas une adresse (le modèle lui-même) | e2E2dw0zVZvZgrtJGi6O |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/lovify-datingapp-oyi06l/assets/3idl1vn` | pas une adresse (le modèle lui-même) | AduVfTs1BQ6sxqVUwE3F |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/lovify-datingapp-oyi06l/assets/tjd5av6` | pas une adresse (le modèle lui-même) | AduVfTs1BQ6sxqVUwE3F |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/medi-flow-vafqeh/assets/ackbe73gvo31/F` | pas une adresse (le modèle lui-même) | MMQGn3flEuEAOPw6xCAm |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/medi-flow-vafqeh/assets/hruu2k0ahfsp/G` | pas une adresse (le modèle lui-même) | MMQGn3flEuEAOPw6xCAm |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/medi-flow-vafqeh/assets/zhls15zc6ml2/F` | pas une adresse (le modèle lui-même) | MMQGn3flEuEAOPw6xCAm |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/pawly-7sfgcc/assets/c2508974ew4n/intro` | pas une adresse (le modèle lui-même) | DLvXlvmc7liAWqtrk4D9 |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/that-mobile-dev-agency-b04h9e/assets/j` | pas une adresse (le modèle lui-même) | 128VN8f5bRS6bKJ4oxSj |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/website-template-a3qlov/assets/2zvc8uw` | pas une adresse (le modèle lui-même) | 31Ji2wymVyJ88hFtPMbt |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/world-cup-mobile-app-921d1c/assets/73s` | pas une adresse (le modèle lui-même) | sWQGrB0ceChpvjDjc7EV |
| `https://storage.googleapis.com/flutterflow-io-6f20.appspot.com/projects/world-cup-mobile-app-921d1c/assets/vau` | pas une adresse (le modèle lui-même) | sWQGrB0ceChpvjDjc7EV |
| `https://tycyccrnmyrthcwhivdd.supabase.co/storage/v1/object/public/dummyimg/BackGrounds/flags_UK.png` | <urlopen error error sending request for url (https://tycycc | NlomF3XA8UhKlO9tUsnv |
| `https://upload.wikimedia.org/wikipedia/commons/thumb/5/51/Facebook_f_logo_%282019%29.svg/2048px-Facebook_f_log` | HTTP Error 400: Use thumbnail sizes listed on https://w.wiki | Z0EVsHZsitxdrCpigM9D |
| `https://upload.wikimedia.org/wikipedia/commons/thumb/5/53/Google_%22G%22_Logo.svg/1200px-Google_%22G%22_Logo.s` | HTTP Error 400: Use thumbnail sizes listed on https://w.wiki | IbbMTboFSVgzuUOottqy |
| `https://upload.wikimedia.org/wikipedia/commons/thumb/5/5e/Visa_Inc._logo.svg/2560px-Visa_Inc._logo.svg.png` | HTTP Error 400: Use thumbnail sizes listed on https://w.wiki | GXrkeUBAWsp23STWKBfy |
| `https://upload.wikimedia.org/wikipedia/commons/thumb/a/a5/Flag_of_the_United_Kingdom_%281-2%29.svg/1200px-Flag` | HTTP Error 400: Use thumbnail sizes listed on https://w.wiki | 62aqhPBeY9gTWGLycUjp |
| `https://upload.wikimedia.org/wikipedia/commons/thumb/b/b8/2021_Facebook_icon.svg/480px-2021_Facebook_icon.svg.` | HTTP Error 400: Use thumbnail sizes listed on https://w.wiki | IbbMTboFSVgzuUOottqy |
| `https://upload.wikimedia.org/wikipedia/commons/thumb/b/b8/LoriGrenier2023.jpg/440px-LoriGrenier2023.jpg` | HTTP Error 400: Use thumbnail sizes listed on https://w.wiki | 0rE5ZBH4QYmbK7bmuJjX |
| `https://upload.wikimedia.org/wikipedia/commons/thumb/c/c1/Google_%22G%22_logo.svg/800px-Google_%22G%22_logo.sv` | HTTP Error 400: Use thumbnail sizes listed on https://w.wiki | Z0EVsHZsitxdrCpigM9D |
| `https://uploader-assets.s3.ap-south-1.amazonaws.com/codepen-default-placeholder.png` | HTTP Error 404: Not Found | XPj28SQTMkmQle1RNXZx |
| `https://www.maryhelp.com.br/dicas/wp-content/uploads/2018/03/contratou-uma-profissional-diarista-saiba-como-or` | Unexpected response type text/html | WTia2vocFBedGeNC49J4 |
| `https://www.mastercard.com/content/dam/public/mastercardcom/in/en/logos/mastercard-og-image.png` | HTTP Error 403: Forbidden | 5s1A72KUI8gYhMrWpwUg |
| `https://www.najmc.com/wp-content/uploads/2020/08/ecommerce-marketing.jpg` | HTTP Error 410: Gone | ipniPXNlxMmwPhn7MS4x |
| `https://www.nayakam.com/wp-content/uploads/2021/01/paint-worker.jpg` | <urlopen error error sending request for url (https://www.na | 1IiT4C8pbl8qbs7XfYxA |
| `https://www.projectcubicle.com/wp-content/uploads/2022/06/ecommerce-advertising-examples-min.jpg` | HTTP Error 404: Not Found | ipniPXNlxMmwPhn7MS4x |
