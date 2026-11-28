---
date: 2026-11-28
type: fonctionnalite
cible: golden/page (banc des pages), module/build/src/gate/pages_bench.rs ; export du Markdown
statut: ouvert
---

## Observation

Avec des références refaites par l'app actuelle, vocostar est à 800/887 boîtes (9 pages par appareil sous
`baseline.tsv`) ; les dix autres projets sont à 100 %. Depuis c35efb96 (21/11), l'import de VocoStar donne aux pages
leurs déclencheurs et leurs états : l'app exécute On Page Load (index rend la page visible par `mainView`, UserVocals
et UserUpload appellent des fonctions sur des réponses d'API absentes : `type 'Null' is not a subtype of type
'List<AppBoardStruct>'`), le canevas montre la page avant ses actions. Écarts aussi sur les ComponentRef et
ConditionalBuilder (SettingsUser, UserUpload, onboard05) et sur une Visibility masquée (`0×0` dans l'app, absente du
canevas). Retirer On Page Load de la copie empire index.

Indépendamment : `MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: …))`
(`core/src/widget/markdown.rs`) échoue sur l'assertion de flutter_markdown (`bodyMedium?.fontSize != null`) dans une
app en mode debug ; la copie du banc la remplace par `ThemeData.localize(…, Typography.englishLike2014)`. Corriger
l'export change T5.

## Contexte

Remise à 100 % du banc des pages avant la fusion de la refonte dans `main` (le recul venait de `main`, pas de la
refonte).

## Action proposée

Choisir ce que le banc compare pour une page qui a des actions : l'app avant ses actions (On Page Load retiré et
conditions dont la valeur vient d'une action prises à leur valeur initiale des deux côtés), ou le canevas qui joue
On Page Load comme l'aperçu. Puis traiter les ComponentRef et ConditionalBuilder de SettingsUser, UserUpload et
onboard05 et la Visibility masquée ; réécrire `baseline.tsv` pour vocostar si le projet a vraiment changé de nœuds.
Corriger la feuille Markdown dans l'export (T5 refait).

## Critère de vérification

`golden/page/run.sh --compare` : vocostar à 100 % de ses boîtes, sans erreur de l'app due au banc.
