//! APP SETTINGS › Authentication, Push Notifications, Live Activities, Mobile Deployment, Web Deployment and Publish
//! as Library as FlutterFlow Studio 7.2.44 draws them (evidence/settings-parite-20261121/flutterflow/03-app-settings):
//! one module per page (src/auth_page.rs, push_page.rs, live_activities.rs, mobile_deployment.rs, web_deployment.rs,
//! library_page.rs), their shared pieces in src/control/.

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
