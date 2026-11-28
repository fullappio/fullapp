use crate::studio::FlowApp;
use fullapp_ui::control::{self as kit, regular, icon, space, text, Border, FieldOptions, BODY, NOTE};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use egui::{pos2, vec2, Align2, Id, Rect, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/exporting/push-to-github/";
pub const APP_URL: &str = "https://github.com/apps/flutterflow-app";
pub const HINT: &str = "https://github.com/owner/repository";

pub fn valid_repository(url: &str) -> bool {
    let Some(path) = url.trim().strip_prefix("https://github.com/") else { return false };
    let parts: Vec<&str> = path.split('/').collect();
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    parts.len() == 2 && ok(parts[0]) && ok(parts[1].trim_end_matches(".git"))
}

fn emulated_repository(url: &str) -> Result<(), String> {
    let Ok(base) = std::env::var("FULLAPP_EMULATE") else { return Ok(()) };
    let base = base.trim_end_matches('/');
    let host = base.rsplit_once(':').map(|(h, _)| h).unwrap_or(base);
    let path = url.trim().trim_end_matches(".git").strip_prefix("https://github.com/").ok_or("not a GitHub URL")?;
    let api = format!("{host}:4001/repos/{path}");
    let token = std::env::var("FULLAPP_GITHUB_TOKEN").unwrap_or_else(|_| "test_token_fullapp".into());
    let auth = format!("Authorization: Bearer {token}");
    let out = std::process::Command::new("curl").args(["-fsS", "-H", &auth, &api]).output().map_err(|e| e.to_string())?;
    if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "github-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        let (docs, push, app_name, end) = (t!("build-setting-integration-docs"), t!("build-setting-github-push-this-projects-code"), t!("build-setting-github-fullapp-github-app"), t!("build-setting-github-push-end"));
        kit::header_chips(ui, x, "GitHub", &[(icon::BOOK_OPEN, docs.as_str(), DOCS)], &[
            (push.as_str(), None), (app_name.as_str(), Some(APP_URL)), (end.as_str(), None),
        ]);
        kit::goto(ui, o + 140.5);
        let right = x + fullapp_ui::control::WIDE;
        let p = app.project.scope();
        kit::fold_card(ui, Id::new("github-repository"), x, right, &t!("build-setting-github-repository"), None, |ui, top| {
            text(ui, pos2(x + 24.0, top + 67.0), Align2::LEFT_CENTER, &t!("build-setting-github-repository-url"), regular(NOTE), color(ui, Role::FormTextMuted));
            let field = Rect::from_min_max(pos2(x + 24.0, top + 77.0), pos2(right - 139.0, top + 108.5));
            let id = Id::new("github-url");
            let saved = crate::core::project_setting::github::REPO.get(p);
            let typed: String = ui.ctx().data(|d| d.get_temp::<String>(id.with("typed"))).unwrap_or(saved);
            let e = kit::field_with(ui, field, id, &typed, HINT, kit::any, Border::Normal, FieldOptions { filled: true, ..Default::default() });
            let value = e.text.clone();
            if e.changed || e.left { ui.ctx().data_mut(|d| d.insert_temp(id.with("typed"), value.clone())); }
            let valid = valid_repository(&value);
            let b = Rect::from_min_max(pos2(right - 129.0, top + 77.0), pos2(right - 24.0, top + 108.5));
            if kit::accent_button(ui, b, '\u{e103}', &t!("build-setting-github-connect"), Id::new("github-connect"), valid, regular(BODY)).clicked() {
                match emulated_repository(&value) {
                    Ok(()) => {
                        crate::core::project_setting::github::REPO.set(p, value.trim().to_string());
                        fullapp_ui::control::show_toast(ui.ctx(), &t!("build-setting-github-repository-connected-emulate"));
                    }
                    Err(error) => fullapp_ui::control::show_toast(ui.ctx(), &t!("build-setting-github-emulator-error", error = error)),
                }
            }
            if !value.trim().is_empty() && !valid {
                text(ui, pos2(x + 24.0, top + 126.5), Align2::LEFT_CENTER, &t!("build-setting-github-use-a-url-like"), regular(NOTE), color(ui, Role::ErrorText));
                kit::goto(ui, top + 157.5);
            } else {
                kit::goto(ui, top + 132.5);
            }
        });
        space(ui, 16.5);
        kit::fold_card(ui, Id::new("github-advanced"), x, right, &t!("build-setting-github-advanced-settings"), None, |ui, top| {
            let on = crate::core::project_setting::github::DART_FIX.on(p);
            let (l, nv) = kit::switch_label(ui, x + 24.0, top + 71.5, Id::new("github-dart-fix"), &t!("build-setting-github-run-dart-fix"), on, 38.0);
            if let Some(nv) = nv { crate::core::project_setting::github::DART_FIX.set(p, nv); }
            let info = pos2(l.right() + 9.5, top + 73.0);
            text(ui, info, Align2::CENTER_CENTER, &icon::INFO.to_string(), kit::lucide(12.5), color(ui, Role::FormTextMuted));
            kit::tip_below(ui, Id::new("github-dart-fix-tip"), Rect::from_center_size(info, vec2(14.0, 14.0)), &t!("build-setting-github-cleans-up-generated-code"));
            kit::goto(ui, top + 111.5);
        });
        space(ui, 30.0);
    });
    fullapp_ui::control::toasts(ui.ctx());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_emulated_repository_is_reachable() {
        if std::env::var("FULLAPP_EMULATE").is_err() { return; }
        assert!(emulated_repository("https://github.com/fullapp-test/fullapp-test").is_ok());
    }

    #[test]
    fn the_url_is_checked_as_the_original() {
        for bad in ["pas une url", "https://gitlab.com/owner/repo", "github.com/owner/repo", "https://github.com/owner", "git@github.com:owner/repo.git", ""] {
            assert!(!valid_repository(bad), "{bad}");
        }
        for good in ["https://github.com/fake-owner-test/fake-repo-test", "https://github.com/owner/repo.git", "https://github.com/owner/repo"] {
            assert!(valid_repository(good), "{good}");
        }
    }
}
