//! APP SETTINGS › Authentication, Push Notifications, Live Activities, Mobile Deployment, Web Deployment and Publish
//! as Library as FlutterFlow Studio 7.2.44 draws them (evidence/settings-parite-20261121/flutterflow/03-app-settings):
//! one module per page (src/auth_page.rs, push_page.rs, live_activities.rs, mobile_deployment.rs, web_deployment.rs,
//! library_page.rs), their shared pieces in src/setup_kit/app.rs.

/// The problems these pages' settings make, as the original's issues panel lists them: (severity: 2 error,
/// 1 warning; message).
pub fn issues(p: &crate::model::Project) -> Vec<(u8, String)> {
    let mut v = crate::auth_page::issues(p);
    v.extend(crate::push_page::issues(p));
    v.extend(crate::live_activities::issues(p));
    v.extend(crate::mobile_deployment::issues(p));
    v.extend(crate::web_deployment::issues(p));
    v.extend(crate::library_page::issues(p));
    v
}
