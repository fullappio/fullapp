use crate::core::model::Project;
use crate::core::project_setting::algolia;

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/search/algolia-search/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=4IW6R6ON4kQ";

pub fn indexed(p: &Project) -> Vec<String> {
    algolia::INDEXES.rows(p).into_iter().filter_map(|r| r.first().cloned()).filter(|n| p.collections.iter().any(|c| c.name == *n)).collect()
}

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !algolia::ENABLED.on(p) || indexed(p).is_empty() { return v; }
    if algolia::APP_ID.is_blank(p) { v.push((2, "Algolia Config: Algolia has indexed collections configured but no Application ID.".into())); }
    if algolia::SEARCH_KEY.is_blank(p) { v.push((2, "Algolia Config: Algolia has indexed collections configured but no Search API Key.".into())); }
    v
}
