/// The problems these pages' settings make, as the original's issues panel lists them: (severity: 2 error,
/// 1 warning; message).
pub fn issues(p: &crate::core::model::Project) -> Vec<(u8, String)> {
    let mut v = crate::setting::app_setting::auth::issues(p);
    v.extend(crate::setting::app_setting::push::issues(p));
    v.extend(crate::setting::app_setting::live_activity::issues(p));
    v.extend(crate::setting::app_setting::mobile_deployment::issues(p));
    v.extend(crate::setting::app_setting::web_deployment::issues(p));
    v.extend(crate::setting::app_setting::library::issues(p));
    v
}

pub mod auth;
pub mod library;
pub mod live_activity;
pub mod mobile_deployment;
pub mod push;
pub mod web_deployment;
