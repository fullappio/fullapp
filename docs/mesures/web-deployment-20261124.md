# Remesure au pixel — Settings › Web Deployment (24/11/2026)

Commande : `target/debug/fullapp --audit evidence/settings-parite-20261121/fullapp/apres --settings-parity --only 03-app-settings/05-web-deployment`

Puis `tools/mesure/ink.py` sur chaque paire (capture originale + texte OCR ↔ rendu FullApp + texte).

- États du fichier : **94**
- Rendus : **94 / 94**, 0 échec
- Comparés : **94 / 94**, aucun état manquant

## Synthèse

Les libellés, valeurs et contrôles sont présents des deux côtés. Les écarts mesurés sont des écarts de rendu de texte (largeur/position), pas de contenu :

| Écart maximal | États |
|---|---:|
| 1–2 px | 0 |
| 3–5 px | 81 |
| > 5 px | 13 |

Les plus grands écarts :

| État | Texte | dtop | dbot | dx | dr |
|---|---|---:|---:|---:|---:|
| 82-web-on-page-haut | #f1f4f8 | 4 | -3 | 24 | 21 |
| 83-hover-publish | #f1f4f8 | 4 | -3 | 24 | 21 |
| 84-hover-publish-titre | #f1f4f8 | 4 | -3 | 24 | 21 |
| 85-hover-not-published | #f1f4f8 | 4 | -3 | 24 | 21 |
| 86-hover-lien-sous-domaine | #f1f4f8 | 4 | -3 | 24 | 21 |
| 01-page-haut | No issues | 0 | 0 | 19 | 14 |
| 02-page-bas | No issues | 0 | 0 | 19 | 14 |
| 03-page-bas | No issues | 0 | 0 | 19 | 14 |
| 05-custom-header-malforme-saisie | No issues | 0 | 0 | 19 | 14 |
| 13-domaine-dns-tableau | No issues | 0 | 0 | 19 | 14 |
| 14-also-www-off | No issues | 0 | 0 | 19 | 14 |
| 15-hover-copier-dns | No issues | 0 | 0 | 19 | 14 |

Les deux écarts > 5 px sont connus et globaux, pas propres à la page :
- `No issues` (barre du bas) : la barre de FullApp a des commandes supplémentaires (Build/Design/Screen, Comments, Suggestions) qui décalent le texte de 19 px.
- `#f1f4f8` (champ Status Bar Color) : le texte est 24 px plus à droite dans FullApp ; la valeur et le swatch sont identiques.

Les autres écarts (3–7 px) sont des largeurs de texte (`Branding`, `Options`, `Select asset`, `Issues`, `Warnings`) : la police/le rendu de texte diffère de quelques pixels, sans déplacement de bloc ni valeur manquante.

Conclusion : la page est **remesurée sur les 94 états**, sans échec de rendu et sans écart de contenu. Les écarts résiduels de 1–7 px de rendu de texte et les deux positions globales ci-dessus restent à traiter si l’on veut un pixel-perfect absolu.
