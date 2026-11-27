---
date: 2026-11-27
type: fonctionnalite
cible: téléchargement des médias des modèles (port Rust de scripts/marketplace/assets.py)
statut: integre
---

## Observation

Le cache partagé `template-assets` (12 321 références, 153 erreurs) couvre toutes les images, polices et animations
que l’import lit (`--marketplace-pages-bench` : 1 média absent sur 30 401). Les adresses d’images référencées par les
629 modèles et absentes du cache viennent de trois hôtes que `assets.py` n’accepte pas (adresse sans extension de
média, hors de sa liste `HOSTS`) :

- `encrypted-tbn0.gstatic.com` (5 adresses, `images?q=tbn:…`) ;
- `lh5.googleusercontent.com` (1, Barber `14HHHQqkV01JnsRxhbNJ`) ;
- `www.news-medical.net` (1, `image.axd?picture=….jpg`, leading d’iMessage `4Fmp1s3QLLFuWnDDFklE`).

Les autres adresses non cachées des modèles sont des liens et des points d’API (api.openai.com, buildship.run…), pas
des médias. 77 adresses du cache sont mortes (`errors.json` : 404/403).

## Contexte

Analyse ponctuelle des archives `fullapp/*.zip` contre `template-assets/index.json` (branche `marketplace-leftovers`).
`assets.py` n’a pas été modifié : la règle du projet met le téléchargement des médias en Rust.

## Action proposée

Dans le téléchargement Rust des médias : accepter toute adresse lue dans un champ d’image (`path`, `image`, `photo`,
`avatar`) quel que soit l’hôte, en vérifiant le type du contenu reçu (image), ce qui couvre ces trois hôtes ; garder
l’index existant en ajout seulement.

## Critère de vérification

`fullapp --marketplace-pages-bench <zips> --assets <cache>` : « not on this computer: 0 ».

## Intégration (27/11, branche marketplace-import-final)

Le téléchargeur Rust accepte toute adresse d'un champ d'image (y compris un paramètre de composant de type ImagePath,
reconnu par sa clé), quel que soit l'hôte et la fin (`image.axd`), et ne la garde que si elle sert une image, une
animation ou une police ; les anciennes images aléatoires (« 500x500?mot ») sont celles d'Unsplash Source, service
fermé, classées mortes. `fullapp --marketplace-assets marketplace-local` a ajouté 7 médias (dont les trois hôtes) ;
`--marketplace-pages-bench marketplace-local` : « not on this computer: 0 », 76 adresses mortes.
