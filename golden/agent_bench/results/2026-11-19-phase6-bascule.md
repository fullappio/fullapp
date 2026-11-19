# Banc T7 · 19/11/2026 · phase 6 de PLAN_CODE_PROPRE.md (la bascule)

Suite de [2026-11-19-phase0bis.md](2026-11-19-phase0bis.md). mabzawork (Linux), Claude Code 2.1.327, modèle par défaut
de la CLI **`claude-fable-5-1`** (le même qu'en phase 0 bis), `run.py --jobs 3`, 10 minutes au plus par demande.

## Ce qui a changé dans le banc

- **Demandes 25 à 32** (README) : chacune crée une page neuve de zéro (profil, réservation, statistiques, contact, FAQ,
  écrans d'accueil, abonnement, paramètres), là où l'agent écrit lui-même son Flutter. La phase 0 bis notait que les
  24 premières, qui modifient surtout des pages existantes, ne départageaient plus le nombre d'essais.
- **`run.py` autorise le serveur MCP `fullapp`** (et `flutterflow_ai` pour un binaire plus ancien) : depuis la partie
  produit de la phase 6 le serveur s'appelle `fullapp`, et `run.py` n'autorisait plus que `mcp__flutterflow_ai` (ses
  outils auraient été refusés). Aucun passage n'avait encore été fait depuis.

## Passages

- **F1, F2** : l'état final de la bascule (binaire du commit `4e6dba2`, qui ne diffère du final que par des textes du
  plan et un commentaire), les 32 demandes, deux passages.
- **B1, B2** : le départ de la bascule (`cd13ce4`, main : phases 0 à 5 et partie produit de la phase 6), les 8 demandes
  nouvelles, deux passages, pour comparer les pages neuves dans le même banc.
- Les 24 premières demandes se comparent aux passages d'arrivée de la phase 0 bis (**C** `4d32f25`, **D** `4bd07ab`),
  faits dans le même banc corrigé.

Réussite notée à la main (2/1/0, README) par deux agents relecteurs, à l'aveugle (les 80 passages renommés au hasard,
même critère pour tous ; demandes 1–16 à l'un, 17–32 à l'autre ; ils ne savaient pas quel passage venait de quel
binaire). Pendant F1, le banc des pages puis `flutter build web` tournaient sur la machine (durées un peu plus longues).

| passage | demandes | réussite | refus FullApp (dont MCP) | refus de permission du banc | appels d'outil | durée cumulée | tokens entrée / sortie | coût |
|---|---|---|---|---|---|---|---|---|
| arrivée phase 0 bis C `4d32f25` | 1–24 | 45 / 48 | 2 (0) | 3 | 337 | 1 473 s | 13,46 M / 108 k | 22,6 $ |
| arrivée phase 0 bis D `4bd07ab` | 1–24 | 47 / 48 | 2 (0) | 3 | 328 | 1 483 s | 13,60 M / 105 k | 21,9 $ |
| **bascule F1** | 1–24 | **47 / 48** | 2 (2) | 2 | 304 | 1 443 s | 13,68 M / 104 k | 21,5 $ |
| **bascule F2** | 1–24 | **47 / 48** | 0 (0) | 0 | 345 | 1 544 s | 14,81 M / 111 k | 23,3 $ |
| départ B1 `cd13ce4` | 25–32 | 15 / 16 | 4 (0) | 1 | 151 | 648 s | 5,69 M / 49 k | 9,6 $ |
| départ B2 `cd13ce4` | 25–32 | 16 / 16 | 4 (0) | 2 | 123 | 674 s | 5,51 M / 53 k | 9,4 $ |
| **bascule F1** | 25–32 | **16 / 16** | 4 (0) | 1 | 133 | 708 s | 6,09 M / 53 k | 10,4 $ |
| **bascule F2** | 25–32 | **16 / 16** | 1 (0) | 0 | 109 | 559 s | 5,26 M / 43 k | 8,6 $ |

Moyennes. **Demandes 1–24**, arrivée de la phase 0 bis → bascule : réussite 46 → 47 / 48 ; refus FullApp 2 → 1 ;
refus de permission 3 → 1 ; appels d'outil 333 → 325 ; durée 1 478 → 1 494 s (+1 %) ; tokens d'entrée 13,53 →
14,25 M (+5 %), de sortie 107 → 108 k ; coût 22,3 → 22,4 $. **Demandes 25–32 (pages neuves)**, départ → bascule :
réussite 15,5 → 16 / 16 ; refus FullApp 4 → 2,5 ; refus de permission 1,5 → 0,5 ; appels d'outil 137 → 121 (−12 %) ;
durée 661 → 634 s (−4 %) ; tokens d'entrée 5,60 → 5,68 M (+1 %), de sortie 51 → 48 k (−6 %) ; coût 9,5 → 9,5 $.
FORMATS.md (ou get_formats) lu dans 9 et 9 des 24 premières (11 et 8 en phase 0 bis), et dans 4 et 4 des pages neuves
(départ : 4 et 2).

**Lecture.** La bascule ne change pas ce que l'agent lit pour écrire les pages (le format des pages, les outils et les
instructions sont ceux de la phase 0 bis, à la marque près) : elle change le code exporté et les noms du code
personnalisé. Le banc ne montre donc pas de recul, et pas de gain hors du bruit : réussite égale ou un peu meilleure,
temps et tokens égaux à quelques pour cent près (l'écart d'un passage à l'autre est du même ordre : F1 · F2 sur 1–24,
1 443 · 1 544 s). Sur les pages neuves, les refus de FullApp baissent (8 → 5 sur deux passages) et les appels d'outil
aussi, mais sur 8 demandes ; ils viennent d'arguments devinés sur le kind du builder : `CircleImage(image:)`,
`Expandable(borderRadius:)`, `ListTile(leadingIconColor:)`, et de « Log Out » sans authentification (une limite
réelle, dite par le message), chaque fois corrigés au premier essai suivant. **À corriger ensuite** (relevé par le
relecteur, B1 n° 26) : une liaison écrite sous une clé que le widget n'a pas (`'title'` sur une ListTile, dont le titre
se lie par `'text'`) est acceptée sans un mot et ne fait rien ; le lecteur devrait la refuser avec la clé à écrire.

Notes à 1 : C·D → F1 n° 17 (le « chargement » est une attente simulée sur une page qui ne charge rien, dit par
l'agent ; même note qu'avant), F2 n° 8 (la page d'accueil de travel_app n'a pas de bouton : l'agent ne change rien et
demande quoi viser ; l'autre passage prend les puces, 2), B1 n° 26 (erreur silencieuse ci-dessus).

## Par demande

Demandes 1–24 : C · D → F1 · F2. Demandes 25–32 : B1 · B2 → F1 · F2.

| n° | réussite | refus FullApp | refus de permission | durée (s) | tokens entrée (k) |
|---|---|---|---|---|---|
| 1 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 26 · 37 → 29 · 55 | 294 · 493 → 350 · 607 |
| 2 | 2 · 2 → 2 · 2 | 1 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 111 · 42 → 44 · 50 | 1022 · 539 → 546 · 522 |
| 3 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 16 · 19 → 16 · 21 | 275 · 277 → 277 · 237 |
| 4 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 28 · 28 → 20 · 28 | 298 · 349 → 282 · 399 |
| 5 | 1 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 79 · 87 → 68 · 81 | 670 · 812 → 774 · 981 |
| 6 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 1 · 0 → 0 · 0 | 74 · 41 → 26 · 57 | 638 · 461 → 295 · 611 |
| 7 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 67 · 53 → 58 · 46 | 643 · 428 → 500 · 537 |
| 8 | 1 · 2 → 2 · 1 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 42 · 62 → 45 · 40 | 257 · 558 → 525 · 349 |
| 9 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 40 · 60 → 46 · 65 | 442 · 617 → 558 · 632 |
| 10 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 1 · 1 → 1 · 0 | 94 · 76 → 66 · 62 | 815 · 634 → 624 · 675 |
| 11 | 2 · 2 → 2 · 2 | 1 · 1 → 0 · 0 | 0 · 1 → 0 · 0 | 86 · 105 → 67 · 88 | 836 · 866 → 734 · 785 |
| 12 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 31 · 35 → 33 · 34 | 412 · 411 → 302 · 420 |
| 13 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 38 · 30 → 32 · 32 | 386 · 427 → 421 · 437 |
| 14 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 50 · 117 → 135 · 124 | 466 · 640 → 738 · 699 |
| 15 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 83 · 78 → 71 · 71 | 946 · 562 → 691 · 935 |
| 16 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 107 · 74 → 95 · 115 | 717 · 673 → 554 · 789 |
| 17 | 1 · 1 → 1 · 2 | 0 · 0 → 0 · 0 | 1 · 0 → 0 · 0 | 104 · 122 → 100 · 135 | 669 · 872 → 1016 · 1294 |
| 18 | 2 · 2 → 2 · 2 | 0 · 1 → 2 · 0 | 0 · 1 → 1 · 0 | 93 · 108 → 212 · 134 | 848 · 931 → 1546 · 1133 |
| 19 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 76 · 72 → 69 · 78 | 709 · 744 → 733 · 632 |
| 20 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 39 · 39 → 37 · 52 | 447 · 445 → 406 · 505 |
| 21 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 39 · 45 → 50 · 39 | 405 · 450 → 528 · 403 |
| 22 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 81 · 69 → 56 · 63 | 456 · 552 → 567 · 490 |
| 23 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 35 · 45 → 35 · 41 | 443 · 481 → 383 · 420 |
| 24 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 33 · 39 → 34 · 34 | 367 · 377 → 327 · 318 |
| 25 | 2 · 2 → 2 · 2 | 0 · 0 → 2 · 0 | 0 · 0 → 0 · 0 | 45 · 34 → 52 · 34 | 476 · 473 → 673 · 355 |
| 26 | 1 · 2 → 2 · 2 | 1 · 0 → 0 · 0 | 1 · 0 → 0 · 0 | 81 · 84 → 76 · 93 | 901 · 796 → 753 · 1036 |
| 27 | 2 · 2 → 2 · 2 | 1 · 1 → 0 · 0 | 0 · 0 → 0 · 0 | 55 · 58 → 60 · 55 | 537 · 538 → 536 · 591 |
| 28 | 2 · 2 → 2 · 2 | 0 · 1 → 0 · 0 | 0 · 1 → 0 · 0 | 44 · 68 → 36 · 44 | 418 · 542 → 405 · 416 |
| 29 | 2 · 2 → 2 · 2 | 0 · 0 → 1 · 0 | 0 · 1 → 1 · 0 | 90 · 199 → 132 · 86 | 468 · 1202 → 985 · 596 |
| 30 | 2 · 2 → 2 · 2 | 1 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 132 · 72 → 109 · 82 | 1333 · 501 → 931 · 768 |
| 31 | 2 · 2 → 2 · 2 | 0 · 0 → 0 · 0 | 0 · 0 → 0 · 0 | 93 · 97 → 142 · 86 | 534 · 645 → 876 · 619 |
| 32 | 2 · 2 → 2 · 2 | 1 · 2 → 1 · 1 | 0 · 0 → 0 · 0 | 107 · 62 → 100 · 79 | 1020 · 813 → 934 · 881 |
