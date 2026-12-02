# Action Flow Editor — parité des panneaux avec FlutterFlow 7.2.44 (1er décembre 2026)

Référence : capture sombre de FlutterFlow 7.2.44, projet VocoStar, page `UserRecordText`, bouton `Generate`,
action `On Tap` (`evidence/parite/actions/flutterflow/06b-action-flow-editor.png`, 1342 × 1340). C'est le même
état que la capture du 20/11 (`evidence/vocostar-panels-20261120/flutterflow/06b-…`) : conditionnelle à deux
conditions (OR), action personnalisée `userCreditsCheck`, seconde conditionnelle `creditcheck == true`, branches
`Action Block initUp` / `Navigate To UserUpload` et `Play Sound` / `Action Block paywallR1`.

## Ce qui a été aligné

| Zone | FlutterFlow 7.2.44 | FullApp avant | FullApp après |
|---|---|---|---|
| Cadre | 1192 × 1240 dans 1342 × 1340, marges 75/50, rayon 12 | 1289 × 956, marges 80, hauteur plafonnée | 1192 × 1240, marges 75/50, rayon 12 |
| En-tête | 52 px, titre dans le panneau gauche, « No issues », bouton panneau 32, Close 63 | barre globale, « Changes save as you go », Close accent 82 | 52 px, titre à gauche, issues calculées, bouton panneau 32, Close 63 |
| Gauche | 300 px : en-tête, recherche, +, seul « On Tap » ajouté, corbeille | 190 px : TRIGGERS, tous les déclencheurs, On Tap bleu, ni recherche ni + | 300 px : en-tête, recherche, +, déclencheurs ajoutés, carte sélectionnée, corbeille |
| Toile | cartes 236 × 84 (3 lignes) / 236 × 62 (2 lignes), rayon 6, gaps 100 (séquences) / 92 (branches), connecteurs `#4237E6`, sélection `#ADA4FB`, fantôme 82 × 84, TRUE `#192426` / `#274C4A` / `#408F83`, FALSE `#23282E`, gros + 32 | cartes 235 × 78, gaps 46, connecteurs gris, FALSE rouge, TRUE vert vif, aucun fantôme | hauteurs 84/62, gaps 100/92, connecteurs indigo, sélection lavande, fantôme, étiquettes mesurées, gros + 32 |
| Droite | 338 px : « Set Condition for Action », « Conditional Action 1 », crayon/kebab, « Multiple conditions », récapitulatif « 2 Conditions (OR) » | titre d'action + catégorie, rangée Duplicate/Change/Delete, éditeur déplié | en-tête et rangée mesurés, interrupteur, récapitulatif, éditeur derrière le récapitulatif |
| Ouverture | 100 %, pas de barre d'outils ni d'aide visibles | ajustement 46 %, barre + aide toujours visibles | 100 %, premier nœud centré, barre/aide seulement au survol |
| Déclencheurs | + ajoute, corbeille retire, seuls les ajoutés sont listés | liste complète, pas d'ajout/retrait | +, corbeille, liste des ajoutés ; les flux vides restent (comme FlutterFlow) |

Les couleurs de thème mesurées sont dans `lib/theme/preset/dark.toml` (`build.action.*`) et `lib/theme/src/legacy.rs`.
Le rendu est un état de la même capture, produit par la scène de capture :

```sh
./target/debug/fullapp --screenshot evidence/parite/actions/fullapp/apres/06b-action-flow-editor.png \
  --window-size 1342x1340 --project golden/project/vocostar.json --page UserRecordText \
  --flow-widget Generate --flow-index 0
```

`--flow-widget` / `--flow-index` sont de nouvelles options de la scène `--screenshot` : elles ouvrent le flux d'un
widget par son texte et sélectionnent l'action de premier niveau. `FULLAPP_FF_REWRITES` désactive la boîte des
réécritures de code qui masquerait le canevas (elle n'est pas ouverte par cette scène).

## Preuves

| Fichier | Contenu |
|---|---|
| `evidence/parite/actions/pairs/06b-modal.png` | FlutterFlow à gauche, FullApp à droite, panneau 1192 × 1240 |
| `evidence/parite/actions/pairs/06b-action-flow-editor.png` | même paire sur la fenêtre entière |
| `evidence/parite/actions/pairs/06b-left.png` | détail du panneau gauche (×2) |
| `evidence/parite/actions/pairs/06b-right.png` | détail du panneau droit (×2) |
| `evidence/parite/actions/fullapp/avant/06b-action-flow-editor.png` | rendu du 20/11 (même état, avant) |
| `evidence/parite/actions/fullapp/apres/06b-action-flow-editor.png` | rendu après |
| `evidence/parite/actions/SPEC.md` | spécification mesurée de la capture de référence |
| `evidence/parite/actions/ecarts/action-flow-editor.json` | écarts et corrections |

## Écarts restants

Aucun écart ouvert sur les éléments mesurés. Ne sont pas mesurables sur cette capture (voir `SPEC.md` §5) :
les états de survol/focus, la sémantique exacte de l'interrupteur « Multiple conditions » (le bouton est à gauche
alors que « 2 Conditions (OR) » s'affiche), le panneau « Define Action » de la 7.2.44 (seule la documentation
antérieure est disponible), le contenu sous y=1288 et la partie droite des cartes coupées à x=927.

## Vérifications

```sh
cargo test --workspace --no-fail-fast
```

Le test `action::tests::a_widget_trigger_survives_while_empty_and_leaves_with_its_flow` couvre le maintien d'un
déclencheur vidé et sa suppression par la corbeille. Les exports ignorent les flux vides (YAML, code Flutter,
DSL de l'agent) pour qu'un déclencheur ajouté sans action ne produise pas de code.