pub use fullapp_build_core::setting::integration::payment::fullrevenue::*;

use crate::core::model::Project;
use crate::core::project_setting::{fullrevenue, Key};
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use fullapp_ui::control::{self as k, icon};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

const PAD: f32 = 24.0;
const GAP: f32 = 16.0;
const FIELD_H: f32 = 32.0;
const LABEL_TO_FIELD: f32 = 14.0;
const ROW: f32 = 71.0;
const EYE: char = '\u{e0ba}';
const EYE_OFF: char = '\u{e0bb}';
const CARD_EDGE: Role = Role::BuildSettingPaymentCardEdge;
const VIEW_KEY: &str = "fullrevenue-connect-ui-view";

fn vault_identity(p: &Project) -> String {
    let base = instance_url(p);
    let host = base
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .replace(['/', ':', ' '], "_");
    let pkg = p.package_name.trim();
    let scope = if pkg.is_empty() { "default" } else { pkg };
    if host.is_empty() {
        format!("payment:fullrevenue:secret:{scope}")
    } else {
        format!("payment:fullrevenue:secret:{scope}:{host}")
    }
}

#[cfg(test)]
fn memory() -> &'static Mutex<BTreeMap<String, String>> {
    static MEMORY: OnceLock<Mutex<BTreeMap<String, String>>> = OnceLock::new();
    MEMORY.get_or_init(|| Mutex::new(BTreeMap::new()))
}

#[cfg(not(test))]
fn cache() -> &'static Mutex<BTreeMap<String, Option<String>>> {
    static CACHE: OnceLock<Mutex<BTreeMap<String, Option<String>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Reads the FullRevenue secret key (`sk_…`) from the OS keychain / vault (never from `Project.settings`).
pub fn load_secret(p: &Project) -> Option<String> {
    let key = vault_identity(p);
    #[cfg(test)]
    {
        return memory()
            .lock()
            .ok()
            .and_then(|m| m.get(&key).cloned())
            .filter(|v| !v.trim().is_empty());
    }
    #[cfg(not(test))]
    {
        if let Ok(c) = cache().lock() {
            if let Some(hit) = c.get(&key) {
                return hit.clone();
            }
        }
        let found = fullapp_account::Vault::secret(&key, &crate::brand::data_dir())
            .load()
            .filter(|v| !v.trim().is_empty());
        if let Ok(mut c) = cache().lock() {
            c.insert(key, found.clone());
        }
        found
    }
}

/// Saves the FullRevenue secret key (`sk_…`) in the OS keychain / vault only.
pub fn store_secret(p: &Project, secret: &str) -> Result<(), String> {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        clear_secret(p);
        return Ok(());
    }
    let key = vault_identity(p);
    #[cfg(test)]
    {
        if let Ok(mut m) = memory().lock() {
            m.insert(key, trimmed.to_string());
        }
        return Ok(());
    }
    #[cfg(not(test))]
    {
        fullapp_account::Vault::secret(&key, &crate::brand::data_dir())
            .store(trimmed)
            .map_err(|e| e.to_string())?;
        if let Ok(mut c) = cache().lock() {
            c.insert(key, Some(trimmed.to_string()));
        }
        Ok(())
    }
}

pub fn clear_secret(p: &Project) {
    let key = vault_identity(p);
    #[cfg(test)]
    {
        if let Ok(mut m) = memory().lock() {
            m.remove(&key);
        }
        return;
    }
    #[cfg(not(test))]
    {
        let _ = fullapp_account::Vault::secret(&key, &crate::brand::data_dir()).clear();
        if let Ok(mut c) = cache().lock() {
            c.insert(key, None);
        }
    }
}

#[derive(Clone, Debug)]
enum JobOutcome {
    Discovered { base_url: String, discovery: InstanceDiscovery },
    Projects(Vec<ConnectProject>),
    Manifest { manifest: ProjectManifest, bootstrapped: bool },
}

type JobSlot = Arc<Mutex<Option<Result<JobOutcome, String>>>>;

#[derive(Clone, Default)]
struct UiState {
    folded: Vec<String>,
    secret_draft: String,
    secret_shown: bool,
    job: Option<JobSlot>,
    discovery: Option<InstanceDiscovery>,
    projects: Vec<ConnectProject>,
    status_ok: Option<String>,
    status_err: Option<String>,
}

fn poll_job(p: &mut Project, ctx: &egui::Context, st: &mut UiState) {
    let Some(slot) = st.job.clone() else { return };
    let done = slot.lock().ok().and_then(|mut g| g.take());
    match done {
        Some(Ok(JobOutcome::Discovered { base_url, discovery })) => {
            st.job = None;
            st.status_err = None;
            apply_discovery(p, &base_url, &discovery);
            let edition = if discovery.edition.is_empty() { "cloud" } else { discovery.edition.as_str() };
            st.status_ok = Some(t!(
                "build-setting-fullrevenue-discovered-ok",
                proxy = discovery.sdk_proxy_url.as_str(),
                edition = edition
            ));
            st.discovery = Some(discovery);
        }
        Some(Ok(JobOutcome::Projects(list))) => {
            st.job = None;
            st.status_err = None;
            let count = list.len();
            if fullrevenue::PROJECT_ID.is_blank(p) {
                if let Some(first) = list.first() {
                    fullrevenue::PROJECT_ID.set(p, &first.id);
                    fullrevenue::PROJECT_NAME.set(p, &first.name);
                }
            }
            st.projects = list;
            st.status_ok = Some(t!("build-setting-fullrevenue-projects-loaded", count = count));
        }
        Some(Ok(JobOutcome::Manifest { manifest, bootstrapped })) => {
            st.job = None;
            st.status_err = None;
            let summary = apply_manifest(p, &manifest);
            st.status_ok = Some(if bootstrapped {
                t!(
                    "build-setting-fullrevenue-bootstrapped-ok",
                    project = summary.project_name.as_str(),
                    apps = summary.apps,
                    offerings = summary.offerings,
                    onboardings = summary.onboardings
                )
            } else {
                t!(
                    "build-setting-fullrevenue-synced-ok",
                    project = summary.project_name.as_str(),
                    apps = summary.apps,
                    entitlements = summary.entitlements,
                    offerings = summary.offerings,
                    onboardings = summary.onboardings
                )
            });
        }
        Some(Err(err)) => {
            st.job = None;
            st.status_ok = None;
            st.status_err = Some(err);
        }
        None => {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }
}

fn spawn_job(ctx: &egui::Context, st: &mut UiState, f: impl FnOnce() -> Result<JobOutcome, String> + Send + 'static) {
    let slot: JobSlot = Arc::default();
    let slot_bg = slot.clone();
    let ctx_bg = ctx.clone();
    std::thread::spawn(move || {
        let res = f();
        if let Ok(mut g) = slot_bg.lock() {
            *g = Some(res);
        }
        ctx_bg.request_repaint();
    });
    st.job = Some(slot);
    st.status_ok = None;
    st.status_err = None;
}

fn card(
    ui: &mut Ui,
    st: &mut UiState,
    x: f32,
    right: f32,
    top: f32,
    id_key: &str,
    title: &str,
    help: Option<&str>,
    body: impl FnOnce(&mut Ui, &mut UiState, f32) -> f32,
) -> f32 {
    let folded = st.folded.iter().any(|t| t == id_key);
    let tcy = top + 26.0;
    let t = k::text_at(ui, x + PAD, tcy, title, k::semibold(13.7), color(ui, Role::FormText));
    let chevron = k::glyph(
        ui,
        pos2(t.right() + 13.5, tcy + 0.5),
        if folded { icon::CHEVRON_RIGHT } else { icon::CHEVRON_DOWN },
        12.0,
        color(ui, Role::FormTextMuted),
    );
    let hit = Rect::from_min_max(pos2(x + PAD - 4.0, tcy - 11.0), pos2(chevron.right() + 4.0, tcy + 11.0));
    let response = ui.interact(hit, ui.id().with(("fullrevenue-card", id_key)), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        if folded {
            st.folded.retain(|k| k != id_key);
        } else {
            st.folded.push(id_key.to_string());
        }
    }
    let bottom = if folded {
        top + 51.0
    } else {
        if let Some(help) = help {
            k::text_at(ui, x + PAD, top + 50.0, help, k::regular(k::BODY), color(ui, Role::FormTextMuted));
        }
        let first = top + if help.is_some() { 84.0 } else { 64.0 };
        body(ui, st, first) + 22.0
    };
    let rect = Rect::from_min_max(pos2(x, top), pos2(right, bottom));
    ui.painter()
        .rect_stroke(rect, 10, Stroke::new(1.0, color(ui, CARD_EDGE)), StrokeKind::Inside);
    bottom
}

fn text_field_setting(p: &mut Project, ui: &mut Ui, rect: Rect, key: &Key, hint: &str) {
    let id = Id::new(("fullrevenue-field", key.name()));
    let mut val = key.get(p);
    let focused = ui.memory(|m| m.has_focus(id));
    k::field_frame(ui, rect, focused, false);
    let right_pad = if val.is_empty() { 8 } else { 28 };
    let resp = k::line_edit(ui, rect, id, &mut val, Some(hint), (10, right_pad), false);
    if resp.changed() {
        key.set(p, val.clone());
    }
    if !val.is_empty() {
        let btn = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), vec2(20.0, 20.0));
        let r = ui.interact(btn, ui.id().with(("fullrevenue-clear", key.name())), Sense::click());
        if r.hovered() {
            ui.painter().rect_filled(btn, 4, color(ui, Role::BuildSettingPaymentButtonHover));
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        ui.painter().text(
            btn.center(),
            Align2::CENTER_CENTER,
            icon::X.to_string(),
            k::lucide_light(14.0),
            color(ui, if r.hovered() { Role::FormText } else { Role::FormTextMuted }),
        );
        if r.clicked() {
            key.set(p, "");
        }
    }
}

fn two_fields(p: &mut Project, ui: &mut Ui, left: f32, col: f32, cy: f32, pair: [(&Key, String, String); 2]) -> f32 {
    for (i, (key, label, hint)) in pair.iter().enumerate() {
        let fx = left + i as f32 * (col + GAP);
        k::label(ui, fx, cy, label, false);
        let rect = Rect::from_min_size(pos2(fx, cy + LABEL_TO_FIELD), vec2(col, FIELD_H));
        text_field_setting(p, ui, rect, key, hint);
    }
    cy + ROW
}

fn action_button(ui: &mut Ui, x: f32, y: f32, text: &str, id: &str, primary: bool, enabled: bool) -> (f32, bool) {
    let w = (k::width(ui, text, k::semibold(12.5)) + 28.0).max(110.0);
    let rect = Rect::from_min_size(pos2(x, y), vec2(w, 32.0));
    let clicked = if primary {
        k::primary(ui, rect, None, text, enabled, ("fullrevenue-btn", id)).clicked()
    } else {
        let r = k::secondary(ui, rect, text, ("fullrevenue-btn", id));
        enabled && r.clicked()
    };
    (x + w + 10.0, clicked)
}

/// Renders the FullRevenue Dynamic Connect and Paywalls & Deep Links cards inside RevenueCat settings.
/// Returns the bottom y coordinate.
pub fn draw_cards(p: &mut Project, ui: &mut Ui, x: f32, right: f32, top: f32) -> f32 {
    let ctx = ui.ctx().clone();
    let mut st: UiState = k::get(&ctx, VIEW_KEY);
    poll_job(p, &ctx, &mut st);

    let left = x + PAD;
    let width = (right - x - 2.0 * PAD).max(260.0);
    let col = ((width - GAP) / 2.0).max(160.0);

    let y = card(
        ui,
        &mut st,
        x,
        right,
        top,
        "connect",
        &t!("build-setting-fullrevenue-title"),
        Some(t!("build-setting-fullrevenue-subtitle").as_str()),
        |ui, st, mut y| {
            // Enable switch
            let mut fr_on = fullrevenue::ENABLED.on(p);
            if k::switch_row_gap(
                ui,
                left,
                y,
                &mut fr_on,
                &t!("build-setting-fullrevenue-enable"),
                k::BODY,
                color(ui, Role::FormText),
                42.0,
            ) {
                fullrevenue::ENABLED.set(p, fr_on);
            }
            y += 28.0;

            // Instance URL + Preset chips
            k::label(ui, left, y, &t!("build-setting-fullrevenue-instance-url"), false);
            let url_rect = Rect::from_min_size(pos2(left, y + LABEL_TO_FIELD), vec2(width, FIELD_H));
            text_field_setting(p, ui, url_rect, &fullrevenue::INSTANCE_URL, &t!("build-setting-fullrevenue-instance-hint"));
            y += LABEL_TO_FIELD + FIELD_H + 10.0;

            let preset_labels = [
                (t!("build-setting-fullrevenue-preset-fullapp"), PRESETS[0].1),
                (t!("build-setting-fullrevenue-preset-vocostar"), PRESETS[1].1),
                (t!("build-setting-fullrevenue-preset-dev"), PRESETS[2].1),
            ];
            let mut px = left;
            let current_url = instance_url(p);
            for (idx, (label, url)) in preset_labels.iter().enumerate() {
                let w = k::width(ui, label, k::regular(12.0)) + 20.0;
                if px + w > left + width && px > left {
                    px = left;
                    y += 30.0;
                }
                let r = Rect::from_min_size(pos2(px, y), vec2(w, 24.0));
                let active_preset = current_url.eq_ignore_ascii_case(url);
                let resp = ui.interact(r, ui.id().with(("fullrevenue-preset", idx)), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let fill = if active_preset {
                    color(ui, Role::FormAccent).gamma_multiply(0.18)
                } else if resp.hovered() {
                    color(ui, Role::FormHover)
                } else {
                    color(ui, Role::FormCard)
                };
                let edge = if active_preset { color(ui, Role::FormAccent) } else { color(ui, Role::FormChipEdge) };
                ui.painter().rect(r, 12, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
                k::text_at(
                    ui,
                    r.left() + 10.0,
                    r.center().y,
                    label,
                    k::regular(12.0),
                    color(ui, if active_preset { Role::FormText } else { Role::FormTextMuted }),
                );
                if resp.clicked() {
                    fullrevenue::INSTANCE_URL.set(p, *url);
                    fullrevenue::ENABLED.set(p, true);
                }
                px += w + 8.0;
            }
            y += 36.0;

            // Secret key (stored ONLY in keychain/vault, never in Project.settings or Flutter export)
            let saved_secret = load_secret(p);
            let secret_label = if saved_secret.is_some() {
                t!("build-setting-fullrevenue-secret-saved")
            } else {
                t!("build-setting-fullrevenue-secret-label")
            };
            k::label(ui, left, y, &secret_label, false);
            let save_w = 88.0;
            let clear_w = if saved_secret.is_some() { 76.0 } else { 0.0 };
            let field_w = (width - save_w - clear_w - if clear_w > 0.0 { 16.0 } else { 8.0 }).max(160.0);
            let srect = Rect::from_min_size(pos2(left, y + LABEL_TO_FIELD), vec2(field_w, FIELD_H));
            let sid = Id::new("fullrevenue-secret-input");
            let sfocused = ui.memory(|m| m.has_focus(sid));
            k::field_frame(ui, srect, sfocused, false);
            let shint = t!("build-setting-fullrevenue-secret-hint");
            let _ = k::line_edit(ui, srect, sid, &mut st.secret_draft, Some(&shint), (10, 30), !st.secret_shown);
            let eye_rect = Rect::from_center_size(pos2(srect.right() - 16.0, srect.center().y), vec2(20.0, 20.0));
            let eye_resp = ui.interact(eye_rect, ui.id().with("fullrevenue-secret-eye"), Sense::click());
            if eye_resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            ui.painter().text(
                eye_rect.center(),
                Align2::CENTER_CENTER,
                (if st.secret_shown { EYE_OFF } else { EYE }).to_string(),
                k::lucide_light(14.0),
                color(ui, Role::FormTextMuted),
            );
            if eye_resp.clicked() {
                st.secret_shown = !st.secret_shown;
            }
            let save_rect = Rect::from_min_size(pos2(srect.right() + 8.0, srect.top()), vec2(save_w, FIELD_H));
            if k::secondary(ui, save_rect, &t!("build-setting-fullrevenue-save-key"), "fullrevenue-save-key").clicked()
                && !st.secret_draft.trim().is_empty()
            {
                match store_secret(p, &st.secret_draft) {
                    Ok(()) => {
                        st.secret_draft.clear();
                        st.status_err = None;
                        st.status_ok = Some(t!("build-setting-fullrevenue-key-stored"));
                    }
                    Err(e) => st.status_err = Some(e),
                }
            }
            if saved_secret.is_some() {
                let clear_rect = Rect::from_min_size(pos2(save_rect.right() + 8.0, srect.top()), vec2(clear_w, FIELD_H));
                if k::secondary(ui, clear_rect, &t!("build-setting-fullrevenue-clear-key"), "fullrevenue-clear-key").clicked() {
                    clear_secret(p);
                    st.secret_draft.clear();
                    st.status_ok = Some(t!("build-setting-fullrevenue-key-cleared"));
                }
            }
            y += LABEL_TO_FIELD + FIELD_H + 16.0;

            // Project ID field
            k::label(ui, left, y, &t!("build-setting-fullrevenue-project-id"), false);
            let pid_rect = Rect::from_min_size(pos2(left, y + LABEL_TO_FIELD), vec2(col, FIELD_H));
            text_field_setting(p, ui, pid_rect, &fullrevenue::PROJECT_ID, &t!("build-setting-fullrevenue-project-id-hint"));

            // Project Name (read-only display or editable label)
            let pname = fullrevenue::PROJECT_NAME.get(p);
            if !pname.is_empty() {
                k::label(ui, left + col + GAP, y, &t!("build-setting-fullrevenue-project-name"), false);
                k::text_at(
                    ui,
                    left + col + GAP,
                    y + LABEL_TO_FIELD + FIELD_H * 0.5,
                    &pname,
                    k::semibold(13.0),
                    color(ui, Role::FormText),
                );
            }
            y += LABEL_TO_FIELD + FIELD_H + 14.0;

            // Loaded project selector pills (when projects were fetched from /v2/connect/projects)
            if !st.projects.is_empty() {
                k::label(ui, left, y, &t!("build-setting-fullrevenue-select-project"), false);
                y += 18.0;
                let selected_id = fullrevenue::PROJECT_ID.get(p);
                let mut sx = left;
                for proj in st.projects.clone() {
                    let chip_text = format!("{} ({})", proj.name, proj.id);
                    let w = (k::width(ui, &chip_text, k::regular(12.0)) + 22.0).min(width);
                    if sx + w > left + width && sx > left {
                        sx = left;
                        y += 30.0;
                    }
                    let r = Rect::from_min_size(pos2(sx, y), vec2(w, 24.0));
                    let sel = selected_id == proj.id;
                    let resp = ui.interact(r, ui.id().with(("fullrevenue-proj", proj.id.as_str())), Sense::click());
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let fill = if sel {
                        color(ui, Role::FormAccent).gamma_multiply(0.2)
                    } else if resp.hovered() {
                        color(ui, Role::FormHover)
                    } else {
                        color(ui, Role::FormCard)
                    };
                    let edge = if sel { color(ui, Role::FormAccent) } else { color(ui, Role::FormChipEdge) };
                    ui.painter().rect(r, 8, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
                    k::text_at(ui, r.left() + 10.0, r.center().y, &chip_text, k::regular(12.0), color(ui, Role::FormText));
                    if resp.clicked() {
                        fullrevenue::PROJECT_ID.set(p, &proj.id);
                        fullrevenue::PROJECT_NAME.set(p, &proj.name);
                        if let Some(d) = &proj.deep_link_domain {
                            if !d.trim().is_empty() {
                                fullrevenue::DEEP_LINK_DOMAIN.set(p, d);
                            }
                        }
                    }
                    sx += w + 8.0;
                }
                y += 34.0;
            }

            // Action buttons row
            let busy = st.job.is_some();
            let effective_secret = if !st.secret_draft.trim().is_empty() {
                Some(st.secret_draft.trim().to_string())
            } else {
                saved_secret
            };
            let current_base = instance_url(p);
            let current_pid = fullrevenue::PROJECT_ID.get(p);

            let mut bx = left;
            let (nx, discover_clicked) = action_button(
                ui,
                bx,
                y,
                &t!("build-setting-fullrevenue-btn-discover"),
                "discover",
                false,
                !busy,
            );
            bx = nx;
            let projects_lbl = t!("build-setting-fullrevenue-btn-projects");
            let projects_w = (k::width(ui, &projects_lbl, k::semibold(12.5)) + 28.0).max(110.0);
            if bx + projects_w > left + width && bx > left {
                bx = left;
                y += 40.0;
            }
            let (nx, projects_clicked) = action_button(ui, bx, y, &projects_lbl, "projects", false, !busy);
            bx = nx;
            let sync_lbl = t!("build-setting-fullrevenue-btn-sync");
            let sync_w = (k::width(ui, &sync_lbl, k::semibold(12.5)) + 28.0).max(110.0);
            if bx + sync_w > left + width && bx > left {
                bx = left;
                y += 40.0;
            }
            let (nx, sync_clicked) = action_button(ui, bx, y, &sync_lbl, "sync", true, !busy);
            bx = nx;
            let boot_lbl = t!("build-setting-fullrevenue-btn-bootstrap");
            let boot_w = (k::width(ui, &boot_lbl, k::semibold(12.5)) + 28.0).max(110.0);
            if bx + boot_w > left + width && bx > left {
                bx = left;
                y += 40.0;
            }
            let (_, boot_clicked) = action_button(ui, bx, y, &boot_lbl, "bootstrap", false, !busy);
            y += 42.0;

            if discover_clicked {
                let base = current_base.clone();
                spawn_job(&ctx, st, move || {
                    let discovery = discover_instance(&base)?;
                    Ok(JobOutcome::Discovered { base_url: base, discovery })
                });
            } else if projects_clicked {
                if !st.secret_draft.trim().is_empty() {
                    let _ = store_secret(p, &st.secret_draft);
                }
                let base = current_base.clone();
                let sk = effective_secret.clone().unwrap_or_default();
                spawn_job(&ctx, st, move || {
                    let list = list_projects(&base, &sk)?;
                    Ok(JobOutcome::Projects(list))
                });
            } else if sync_clicked {
                if !st.secret_draft.trim().is_empty() {
                    let _ = store_secret(p, &st.secret_draft);
                }
                let base = current_base.clone();
                let pid = current_pid.clone();
                let sk = effective_secret.clone().unwrap_or_default();
                spawn_job(&ctx, st, move || {
                    let manifest = fetch_manifest(&base, &pid, &sk)?;
                    Ok(JobOutcome::Manifest { manifest, bootstrapped: false })
                });
            } else if boot_clicked {
                if !st.secret_draft.trim().is_empty() {
                    let _ = store_secret(p, &st.secret_draft);
                }
                let base = current_base.clone();
                let pid = current_pid.clone();
                let sk = effective_secret.clone().unwrap_or_default();
                let payload = bootstrap_payload(p);
                spawn_job(&ctx, st, move || {
                    let manifest = bootstrap_project(&base, &pid, &sk, Some(payload))?;
                    Ok(JobOutcome::Manifest { manifest, bootstrapped: true })
                });
            }

            // Status line (busy / ok / error)
            if busy {
                let msg = t!("build-setting-fullrevenue-working");
                k::text_at(ui, left, y + 8.0, &msg, k::regular(k::BODY), color(ui, Role::FormTextMuted));
                y += 22.0;
            } else if let Some(err) = &st.status_err {
                let h = k::paragraph_height(ui, err, k::regular(k::BODY), width, 18.0).max(18.0);
                k::paragraph(ui, pos2(left, y), err, k::regular(k::BODY), color(ui, Role::ErrorText), width, 18.0);
                y += h + 6.0;
            } else if let Some(ok) = &st.status_ok {
                let h = k::paragraph_height(ui, ok, k::regular(k::BODY), width, 18.0).max(18.0);
                k::paragraph(ui, pos2(left, y), ok, k::regular(k::BODY), color(ui, Role::SuccessMuted), width, 18.0);
                y += h + 6.0;
            }

            // Stored snapshot summary (entitlements, offerings/paywalls, onboardings, features)
            let entitlements = stored_entitlements(p);
            let offerings = stored_offerings(p);
            let onboardings = stored_onboardings(p);
            if !entitlements.is_empty() || !offerings.is_empty() || !onboardings.is_empty() {
                let paywalls = offerings.iter().filter(|o| o.has_paywall).count();
                let summary = t!(
                    "build-setting-fullrevenue-snapshot-summary",
                    entitlements = entitlements.len(),
                    offerings = offerings.len(),
                    paywalls = paywalls,
                    onboardings = onboardings.len()
                );
                let h = k::paragraph_height(ui, &summary, k::regular(12.0), width, 17.0).max(17.0);
                k::paragraph(ui, pos2(left, y), &summary, k::regular(12.0), color(ui, Role::FormTextMuted), width, 17.0);
                y += h + 4.0;
            }

            y
        },
    ) + 17.0;

    let y = card(
        ui,
        &mut st,
        x,
        right,
        y,
        "paywalls-links",
        &t!("build-setting-fullrevenue-paywalls-links-title"),
        Some(t!("build-setting-fullrevenue-paywalls-links-subtitle").as_str()),
        |ui, _, mut y| {
            let mut np = fullrevenue::NATIVE_PAYWALLS.on(p);
            if k::switch_row_gap(
                ui,
                left,
                y,
                &mut np,
                &t!("build-setting-fullrevenue-native-paywalls"),
                k::BODY,
                color(ui, Role::FormText),
                42.0,
            ) {
                fullrevenue::NATIVE_PAYWALLS.set(p, np);
            }
            y += 28.0;

            let mut consent = fullrevenue::CONSENT_DEFAULT.on(p);
            if k::switch_row_gap(
                ui,
                left,
                y,
                &mut consent,
                &t!("build-setting-fullrevenue-consent-default"),
                k::BODY,
                color(ui, Role::FormText),
                42.0,
            ) {
                fullrevenue::CONSENT_DEFAULT.set(p, consent);
            }
            y += 28.0;

            let mut prob = fullrevenue::DEEP_LINK_PROBABILISTIC.on(p);
            if k::switch_row_gap(
                ui,
                left,
                y,
                &mut prob,
                &t!("build-setting-fullrevenue-probabilistic"),
                k::BODY,
                color(ui, Role::FormText),
                42.0,
            ) {
                fullrevenue::DEEP_LINK_PROBABILISTIC.set(p, prob);
            }
            y += 32.0;

            y = two_fields(
                p,
                ui,
                left,
                col,
                y,
                [
                    (
                        &fullrevenue::DEEP_LINK_DOMAIN,
                        t!("build-setting-fullrevenue-dl-domain"),
                        t!("build-setting-fullrevenue-dl-domain-hint"),
                    ),
                    (
                        &fullrevenue::DEEP_LINK_SCHEME,
                        t!("build-setting-fullrevenue-dl-scheme"),
                        t!("build-setting-fullrevenue-dl-scheme-hint"),
                    ),
                ],
            );
            y = two_fields(
                p,
                ui,
                left,
                col,
                y,
                [
                    (
                        &fullrevenue::DEEP_LINK_APPLE_TEAM_ID,
                        t!("build-setting-fullrevenue-dl-apple-team"),
                        t!("build-setting-fullrevenue-dl-apple-team-hint"),
                    ),
                    (
                        &fullrevenue::DEEP_LINK_ANDROID_SHA256,
                        t!("build-setting-fullrevenue-dl-android-sha256"),
                        t!("build-setting-fullrevenue-dl-android-sha256-hint"),
                    ),
                ],
            );
            y = two_fields(
                p,
                ui,
                left,
                col,
                y,
                [
                    (
                        &fullrevenue::DEEP_LINK_FALLBACK_URL,
                        t!("build-setting-fullrevenue-dl-fallback"),
                        t!("build-setting-fullrevenue-dl-fallback-hint"),
                    ),
                    (
                        &fullrevenue::DEEP_LINK_WINDOW_MINUTES,
                        t!("build-setting-fullrevenue-dl-window"),
                        t!("build-setting-fullrevenue-dl-window-hint"),
                    ),
                ],
            );
            y - 12.0
        },
    ) + 17.0;

    k::set(&ctx, VIEW_KEY, st);
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_key_stays_in_vault_and_never_enters_project_json() {
        let mut p = Project::blank("SecretCheck");
        fullrevenue::INSTANCE_URL.set(&mut p, "https://up.mabza.dev");
        store_secret(&p, "sk_live_super_secret_123").unwrap();
        assert_eq!(load_secret(&p).as_deref(), Some("sk_live_super_secret_123"));

        let json = serde_json::to_string(&p).unwrap();
        assert!(!json.contains("sk_live_super_secret_123"), "secret key leaked into project JSON");

        let dart = service_dart(&p);
        assert!(!dart.contains("sk_live_super_secret_123"), "secret key leaked into Dart service");

        clear_secret(&p);
        assert!(load_secret(&p).is_none());
    }
}
