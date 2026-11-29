use egui::{Id, RichText, Ui};
use fullapp_account::{Config, Saved, DEFAULT_ENDPOINT, DEFAULT_PROJECT, ENDPOINT_VAR, PROJECT_VAR};
use fullapp_build::dashboard::account::{Account, Mode};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

#[derive(Clone, Default)]
struct Draft {
    endpoint: String,
    project: String,
}

fn kept(value: &str, default: &str) -> Option<String> {
    let value = value.trim().trim_end_matches('/');
    (!value.is_empty() && value != default).then(|| value.to_string())
}

fn line(ui: &mut Ui, label: &str, value: &mut String, var: &str) {
    let muted = color(ui, Role::TextMuted);
    ui.label(RichText::new(label).size(fullapp_ui::LABEL_SIZE).color(muted));
    let forced = Config::overridden(var);
    ui.add_enabled(!forced, egui::TextEdit::singleline(value).desired_width(f32::INFINITY));
    if forced {
        fullapp_ui::control::note_size(ui, &t!("preferences-account-set-by", var = var), fullapp_ui::SMALL_SIZE);
    }
    ui.add_space(8.0);
}

pub(crate) fn section(ui: &mut Ui, account: &mut Account) {
    super::window::section_head(ui, &t!("preferences-account"), &t!("preferences-account-help"));
    let status = match &account.mode {
        Mode::Signed(user) => t!("preferences-account-signed-in", name = user.display_name(), email = user.email.clone()),
        Mode::Local => t!("preferences-account-local"),
        Mode::Checking | Mode::SignIn => t!("preferences-account-signed-out"),
    };
    ui.label(RichText::new(status).size(fullapp_ui::LABEL_SIZE).color(color(ui, Role::Text)));
    ui.add_space(10.0);
    let id = Id::new("preferences-account-draft");
    let mut draft: Draft = ui.data(|data| data.get_temp(id)).unwrap_or_else(|| {
        let config = Config::load();
        Draft { endpoint: config.endpoint, project: config.project }
    });
    line(ui, &t!("preferences-account-endpoint"), &mut draft.endpoint, ENDPOINT_VAR);
    line(ui, &t!("preferences-account-project"), &mut draft.project, PROJECT_VAR);
    let mut apply = false;
    let mut reset = false;
    ui.horizontal(|ui| {
        apply = fullapp_ui::control::filled_button(ui, None, &t!("preferences-account-apply")).clicked();
        reset = ui.button(t!("preferences-account-default")).clicked();
    });
    if reset {
        draft = Draft { endpoint: DEFAULT_ENDPOINT.into(), project: DEFAULT_PROJECT.into() };
    }
    ui.add_space(6.0);
    fullapp_ui::control::note_size(ui, &t!("preferences-account-note"), fullapp_ui::SMALL_SIZE);
    if apply {
        let mut saved = Saved::load();
        saved.endpoint = kept(&draft.endpoint, DEFAULT_ENDPOINT);
        saved.project = kept(&draft.project, DEFAULT_PROJECT);
        let _ = saved.save();
        account.reconfigure(ui.ctx());
        ui.data_mut(|data| data.remove::<Draft>(id));
    } else {
        ui.data_mut(|data| data.insert_temp(id, draft));
    }
}
