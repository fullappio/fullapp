pub fn issues(p: &crate::core::model::Project) -> Vec<(u8, String)> {
    let mut v = crate::setting::app_setting::auth::issues(p);
    v.extend(crate::setting::app_setting::push::issues(p));
    v.extend(crate::setting::app_setting::live_activity::issues(p));
    v.extend(crate::setting::app_setting::mobile_deployment::issues(p));
    v.extend(crate::setting::app_setting::library::issues(p));
    v
}

pub mod admin_access;
pub mod agents_providers;
pub mod auth;
pub mod backend;
pub mod backend_order;
pub mod in_app_purchase;
pub mod integrations;
pub mod library;
pub mod live_activity;
pub mod mobile_deployment;
pub mod push;
