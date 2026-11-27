# module/build/src/setting/integration/algolia.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{FlowApp, LeftTab};`

```text
INTEGRATIONS › Algolia as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
06-integrations/04-algolia): without a Firestore collection, the empty card and Configure Firestore; with one,
« Enable Algolia », Application ID and Search API Key (in clear, with their « × »), and the folding « Indexed
Collections » card with a box per collection.

The settings are `algolia.enabled`, `algolia.app_id`, `algolia.search_key` and `algolia.indexes` (the collections
checked); turning Algolia off keeps them, as the original. The exported app searches with them (the Algolia
search action and backend query, action_exports / inspector_export).
```
