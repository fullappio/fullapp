//! INTEGRATIONS › Algolia as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations/04-algolia): without a Firestore collection, the empty card and Configure Firestore; with one,
//! « Enable Algolia », Application ID and Search API Key (in clear, with their « × »), and the folding « Indexed
//! Collections » card with a box per collection.
//!
//! The settings are `algolia.enabled`, `algolia.app_id`, `algolia.search_key` and `algolia.indexes` (the collections
//! checked); turning Algolia off keeps them, as the original. The exported app searches with them (the Algolia
//! search action and backend query, action_exports / inspector_export).
use crate::core::model::Project;
use crate::core::project_setting::algolia;

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/search/algolia-search/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=4IW6R6ON4kQ";

pub fn indexed(p: &Project) -> Vec<String> {
    algolia::INDEXES.rows(p).into_iter().filter_map(|r| r.first().cloned()).filter(|n| p.collections.iter().any(|c| c.name == *n)).collect()
}

/// The Issues panel's « Algolia Config » errors: a collection checked needs both keys.
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !algolia::ENABLED.on(p) || indexed(p).is_empty() { return v; }
    if algolia::APP_ID.is_blank(p) { v.push((2, "Algolia Config: Algolia has indexed collections configured but no Application ID.".into())); }
    if algolia::SEARCH_KEY.is_blank(p) { v.push((2, "Algolia Config: Algolia has indexed collections configured but no Search API Key.".into())); }
    v
}
