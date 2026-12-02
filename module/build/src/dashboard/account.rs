use super::{bold, AccountDialog, Dashboard, Page, Palette};
use crate::editor::Editor;
use egui::{pos2, vec2, Align2, FontId, Key, Rect, RichText, Sense, Stroke, Ui};
use fullapp_account::{Client, Config, Error, Saved, User, Vault};
use fullapp_i18n::t;
use fullapp_theme::Role;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Local,
    Checking,
    SignIn,
    Signed(User),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    SignIn,
    SignUp,
    Forgot,
}

type Apply = Box<dyn FnOnce(&mut Dashboard, &mut Editor) + Send>;

#[derive(Default)]
pub struct Account {
    pub mode: Mode,
    pub screen: Screen,
    pub name: String,
    pub email: String,
    pub password: String,
    pub confirm: String,
    pub link: String,
    pub error: Option<String>,
    pub notice: Option<String>,
    pub dialog_error: Option<String>,
    pub sent: bool,
    pub enabled: bool,
    focus: bool,
    dir: Option<PathBuf>,
    client: Option<Client>,
    vault: Option<Vault>,
    secret: Option<String>,
    task: Option<Receiver<Apply>>,
}

const WIDTH: f32 = 360.0;
const FIELD: f32 = 36.0;

fn remember_local(local: bool) {
    let mut saved = Saved::load();
    if saved.local != local {
        saved.local = local;
        let _ = saved.save();
    }
}

impl Account {
    pub fn launch(&mut self, dir: &Path, ctx: &egui::Context) {
        let config = Config::load();
        self.start(Client::new(config.clone()), Vault::new(&config, dir), Saved::load().local, ctx);
        self.dir = Some(dir.to_path_buf());
    }

    pub fn start(&mut self, client: Client, vault: Vault, local: bool, ctx: &egui::Context) {
        self.enabled = true;
        self.secret = vault.load();
        self.client = Some(client);
        self.vault = Some(vault);
        self.screen = Screen::SignIn;
        self.focus = true;
        self.mode = match (&self.secret, local) {
            (Some(_), _) => Mode::Checking,
            (None, true) => Mode::Local,
            (None, false) => Mode::SignIn,
        };
        self.restore(ctx);
    }

    pub fn reconfigure(&mut self, ctx: &egui::Context) {
        let Some(dir) = self.dir.clone().filter(|_| self.enabled) else { return };
        let local = self.mode == Mode::Local;
        let config = Config::load();
        self.task = None;
        self.error = None;
        self.start(Client::new(config.clone()), Vault::new(&config, &dir), local, ctx);
        if local {
            self.mode = Mode::Local;
        }
    }

    fn restore(&mut self, ctx: &egui::Context) {
        let Some(secret) = self.secret.clone().filter(|_| self.mode == Mode::Checking) else { return };
        self.run(ctx, move |client| {
            let result = client.account(&secret);
            Box::new(move |dashboard: &mut Dashboard, _: &mut Editor| match result {
                Ok(user) => signed(dashboard, user, None),
                Err(error) => {
                    let account = &mut dashboard.account;
                    if error.session_ended() {
                        account.forget();
                    }
                    account.mode = Mode::SignIn;
                    account.error = Some(error.message());
                }
            })
        });
    }

    pub fn gate(&self) -> bool {
        matches!(self.mode, Mode::Checking | Mode::SignIn)
    }

    pub fn user(&self) -> Option<&User> {
        match &self.mode {
            Mode::Signed(user) => Some(user),
            _ => None,
        }
    }

    pub fn signed(&self) -> bool {
        self.user().is_some()
    }

    pub fn client(&self) -> Option<&Client> {
        self.client.as_ref()
    }

    pub fn session(&self) -> Option<&str> {
        self.secret.as_deref().filter(|_| self.signed())
    }

    pub fn can_sign_in(&self) -> bool {
        self.enabled && self.mode == Mode::Local
    }

    pub fn busy(&self) -> bool {
        self.task.is_some()
    }

    pub fn host(&self) -> String {
        self.client.as_ref().map_or_else(|| Config::default().host(), |client| client.config().host())
    }

    fn forget(&mut self) {
        if let Some(vault) = &self.vault {
            vault.clear();
        }
        self.secret = None;
    }

    fn run(&mut self, ctx: &egui::Context, work: impl FnOnce(Client) -> Apply + Send + 'static) {
        let Some(client) = self.client.clone() else { return };
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(work(client));
            ctx.request_repaint();
        });
        self.task = Some(receiver);
        self.error = None;
        self.dialog_error = None;
    }

    fn with_session(&mut self, ctx: &egui::Context, work: impl FnOnce(Client, String) -> Result<User, Error> + Send + 'static, done: fn(&mut Dashboard, &mut Editor, User)) {
        let Some(secret) = self.secret.clone() else { return };
        self.run(ctx, move |client| {
            let result = work(client, secret);
            Box::new(move |dashboard: &mut Dashboard, editor: &mut Editor| match result {
                Ok(user) => {
                    dashboard.account.mode = Mode::Signed(user.clone());
                    done(dashboard, editor, user);
                }
                Err(error) if error.session_ended() => {
                    ended(dashboard);
                    dashboard.account.error = Some(error.message());
                }
                Err(error) => {
                    editor.toast(error.message());
                    dashboard.account.dialog_error = Some(error.message());
                }
            })
        });
    }

    pub fn rename(&mut self, name: &str, ctx: &egui::Context) {
        let name = name.trim().to_string();
        self.with_session(ctx, move |client, secret| client.update_name(&secret, &name), |dashboard, editor, user| {
            dashboard.profile_name = user.display_name();
            editor.toast(t!("build-account-name-saved"));
        });
    }

    pub fn change_email(&mut self, email: &str, password: &str, ctx: &egui::Context) {
        let (email, password) = (email.trim().to_string(), password.to_string());
        self.with_session(ctx, move |client, secret| client.update_email(&secret, &email, &password), |dashboard, editor, user| {
            dashboard.profile_email = user.email;
            dashboard.password_draft.clear();
            dashboard.account_dialog = AccountDialog::None;
            editor.toast(t!("build-dashboard-email-changed"));
        });
    }

    pub fn change_password(&mut self, password: &str, old: &str, ctx: &egui::Context) {
        let (password, old) = (password.to_string(), old.to_string());
        self.with_session(ctx, move |client, secret| client.update_password(&secret, &password, &old), |dashboard, editor, _| {
            dashboard.password_draft.clear();
            dashboard.password_confirm.clear();
            dashboard.password_old.clear();
            dashboard.account_dialog = AccountDialog::None;
            editor.toast(t!("build-account-password-changed"));
        });
    }

    fn submit(&mut self, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        self.notice = None;
        let (name, email, password, confirm, link) = (self.name.clone(), self.email.clone(), self.password.clone(), self.confirm.clone(), self.link.clone());
        match self.screen {
            Screen::SignIn => self.run(ctx, move |client| {
                let result = client.sign_in(&email, &password).and_then(|session| client.account(&session.secret).map(|user| (session.secret, user)));
                Box::new(move |dashboard: &mut Dashboard, _: &mut Editor| match result {
                    Ok((secret, user)) => signed(dashboard, user, Some(secret)),
                    Err(error) => dashboard.account.error = Some(error.message()),
                })
            }),
            Screen::SignUp => self.run(ctx, move |client| {
                let result = client.sign_up(&name, &email, &password).and_then(|_| client.sign_in(&email, &password)).and_then(|session| client.account(&session.secret).map(|user| (session.secret, user)));
                Box::new(move |dashboard: &mut Dashboard, _: &mut Editor| match result {
                    Ok((secret, user)) => signed(dashboard, user, Some(secret)),
                    Err(error) => dashboard.account.error = Some(error.message()),
                })
            }),
            Screen::Forgot if !self.sent => self.run(ctx, move |client| {
                let result = client.recover(&email);
                Box::new(move |dashboard: &mut Dashboard, _: &mut Editor| match result {
                    Ok(()) => {
                        dashboard.account.sent = true;
                        dashboard.account.focus = true;
                    }
                    Err(error) => dashboard.account.error = Some(error.message()),
                })
            }),
            Screen::Forgot if password != confirm => self.error = Some(t!("build-account-passwords-differ")),
            Screen::Forgot => self.run(ctx, move |client| {
                let result = client.finish_recovery(&link, &password);
                Box::new(move |dashboard: &mut Dashboard, _: &mut Editor| match result {
                    Ok(()) => {
                        let account = &mut dashboard.account;
                        account.go(Screen::SignIn);
                        account.notice = Some(t!("build-account-password-reset"));
                    }
                    Err(error) => dashboard.account.error = Some(error.message()),
                })
            }),
        }
    }

    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.error = None;
        self.notice = None;
        self.sent = false;
        self.password.clear();
        self.confirm.clear();
        self.link.clear();
        self.focus = true;
    }
}

fn signed(dashboard: &mut Dashboard, user: User, secret: Option<String>) {
    let account = &mut dashboard.account;
    if let Some(secret) = secret {
        if let Some(vault) = &account.vault {
            let _ = vault.store(&secret);
        }
        account.secret = Some(secret);
    }
    if account.enabled {
        remember_local(false);
    }
    account.password.clear();
    account.confirm.clear();
    account.error = None;
    account.notice = None;
    dashboard.profile_name = user.display_name();
    dashboard.profile_email = user.email.clone();
    account.mode = Mode::Signed(user);
    dashboard.page = Page::Projects;
    dashboard.cloud.reset();
}

fn ended(dashboard: &mut Dashboard) {
    let account = &mut dashboard.account;
    account.forget();
    account.mode = Mode::SignIn;
    account.go(Screen::SignIn);
    dashboard.account_dialog = AccountDialog::None;
    dashboard.page = Page::Projects;
    dashboard.user_menu = false;
    dashboard.profile_name = super::user_name();
    dashboard.profile_email.clear();
    dashboard.cloud.reset();
}

pub fn poll(dashboard: &mut Dashboard, editor: &mut Editor) {
    let Some(receiver) = &dashboard.account.task else { return };
    match receiver.try_recv() {
        Ok(apply) => {
            dashboard.account.task = None;
            apply(dashboard, editor);
        }
        Err(TryRecvError::Disconnected) => {
            dashboard.account.task = None;
            dashboard.account.error = Some(Error::Unreachable.message());
        }
        Err(TryRecvError::Empty) => {}
    }
}

pub fn sign_out(dashboard: &mut Dashboard, editor: &mut Editor) {
    if let (Some(client), Some(secret)) = (dashboard.account.client.clone(), dashboard.account.secret.clone()) {
        std::thread::spawn(move || {
            let _ = client.sign_out(&secret);
        });
    }
    let email = std::mem::take(&mut dashboard.profile_email);
    ended(dashboard);
    dashboard.account.email = email;
    editor.toast(t!("build-dashboard-signed-out"));
}

pub fn sign_in_again(dashboard: &mut Dashboard) {
    let account = &mut dashboard.account;
    remember_local(false);
    account.mode = Mode::SignIn;
    account.go(Screen::SignIn);
    dashboard.account_dialog = AccountDialog::None;
    dashboard.user_menu = false;
    dashboard.page = Page::Projects;
    dashboard.cloud.reset();
}

fn continue_local(dashboard: &mut Dashboard) {
    let account = &mut dashboard.account;
    remember_local(true);
    account.task = None;
    account.mode = Mode::Local;
    account.go(Screen::SignIn);
    dashboard.profile_name = super::user_name();
    dashboard.profile_email.clear();
    dashboard.page = Page::Projects;
    dashboard.cloud.reset();
}

fn field(ui: &mut Ui, label: &str, value: &mut String, password: bool, hint: Option<String>, p: Palette) -> egui::Response {
    ui.label(RichText::new(label).size(12.0).color(p.muted));
    ui.add_space(-4.0);
    let mut edit = egui::TextEdit::singleline(value).password(password).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(10, 0));
    if let Some(hint) = hint {
        edit = edit.hint_text(hint);
    }
    let response = ui.add_sized([WIDTH, FIELD], edit);
    ui.add_space(6.0);
    response
}

fn link(ui: &mut Ui, label: &str, p: Palette) -> bool {
    ui.add(egui::Button::new(RichText::new(label).size(13.0).color(p.get(Role::Accent))).frame(false)).clicked()
}

fn primary(ui: &mut Ui, label: &str, busy: bool, p: Palette) -> bool {
    let fill = if busy { p.get(Role::Accent).gamma_multiply(0.6) } else { p.get(Role::Accent) };
    let response = ui.add_sized([WIDTH, FIELD], egui::Button::new(RichText::new(label).size(14.0).strong().color(p.get(Role::AccentText))).fill(fill).corner_radius(8));
    if busy {
        let spinner = Rect::from_center_size(pos2(response.rect.right() - 20.0, response.rect.center().y), vec2(16.0, 16.0));
        ui.put(spinner, egui::Spinner::new().size(16.0).color(p.get(Role::AccentText)));
    }
    response.clicked() && !busy
}

fn heading(ui: &mut Ui, title: &str, intro: &str, p: Palette) {
    let (mark, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
    ui.painter().rect_filled(mark, 10, p.get(Role::Accent));
    crate::brand::paint_mark(ui.painter(), mark.shrink(11.0), p.get(Role::AccentText));
    ui.add_space(16.0);
    ui.label(RichText::new(title).font(bold(24.0)).color(p.text));
    ui.add_space(2.0);
    ui.add(egui::Label::new(RichText::new(intro).size(14.0).color(p.muted)).wrap());
    ui.add_space(20.0);
}

fn title_band(ctx: &egui::Context) {
    let band = Rect::from_min_size(pos2(0.0, 0.0), vec2(ctx.content_rect().width(), 48.0));
    egui::Area::new(egui::Id::new("account_title_band")).order(egui::Order::Background).fixed_pos(band.min).show(ctx, |ui| {
        let drag = ui.interact(band, egui::Id::new("account_title_drag"), Sense::click_and_drag());
        if drag.double_clicked() {
            fullapp_platform::native_window::title_double_click(ctx);
        } else if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
    });
}

pub fn show(dashboard: &mut Dashboard, ctx: &egui::Context) {
    let p = Palette::new(dashboard.light);
    let light = dashboard.light;
    egui::CentralPanel::default().frame(egui::Frame::new().fill(p.background)).show(ctx, |ui| {
        p.style(ui, light);
        let area = ui.max_rect();
        egui::ScrollArea::vertical().id_salt("account_sign_in").show(ui, |ui| {
            let height = if dashboard.account.mode == Mode::Checking { 160.0 } else { 560.0 };
            let top = ((area.height() - height) / 2.0).max(56.0);
            let column = Rect::from_min_size(pos2(area.center().x - WIDTH / 2.0, area.top() + top), vec2(WIDTH, height));
            ui.allocate_rect(Rect::from_min_size(area.min, vec2(area.width(), top + height + 24.0)), Sense::hover());
            ui.scope_builder(egui::UiBuilder::new().max_rect(column).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                if dashboard.account.mode == Mode::Checking {
                    checking(dashboard, ui, p);
                } else {
                    form(dashboard, ui, p);
                }
            });
        });
    });
    title_band(ctx);
}

fn checking(dashboard: &mut Dashboard, ui: &mut Ui, p: Palette) {
    let host = dashboard.account.host();
    heading(ui, &t!("build-account-sign-in-title"), &t!("build-account-checking", host = host), p);
    ui.horizontal(|ui| {
        ui.add(egui::Spinner::new().size(18.0).color(p.get(Role::Accent)));
    });
}

fn form(dashboard: &mut Dashboard, ui: &mut Ui, p: Palette) {
    let ctx = ui.ctx().clone();
    let account = &mut dashboard.account;
    let host = account.host();
    let busy = account.busy();
    let screen = account.screen;
    let (title, intro) = match screen {
        Screen::SignIn => (t!("build-account-sign-in-title"), t!("build-account-sign-in-intro", host = host.clone())),
        Screen::SignUp => (t!("build-account-sign-up-title"), t!("build-account-sign-up-intro", host = host.clone())),
        Screen::Forgot => (t!("build-account-forgot-title"), t!("build-account-forgot-intro")),
    };
    heading(ui, &title, &intro, p);
    let focus = std::mem::take(&mut account.focus);
    let mut first = None;
    if screen == Screen::SignUp {
        first = Some(field(ui, &t!("build-account-name"), &mut account.name, false, None, p));
    }
    let email = field(ui, &t!("build-account-email"), &mut account.email, false, None, p);
    if screen != Screen::Forgot || !account.sent {
        first = first.or(Some(email));
    }
    match screen {
        Screen::SignIn => {
            field(ui, &t!("build-account-password"), &mut account.password, true, None, p);
        }
        Screen::SignUp => {
            field(ui, &t!("build-account-password"), &mut account.password, true, Some(t!("build-account-password-hint")), p);
        }
        Screen::Forgot if account.sent => {
            ui.add(egui::Label::new(RichText::new(t!("build-account-link-sent", email = account.email.trim().to_string())).size(13.0).color(p.muted)).wrap());
            ui.add_space(4.0);
            first = Some(field(ui, &t!("build-account-link"), &mut account.link, false, Some(t!("build-account-link-hint")), p));
            field(ui, &t!("build-account-new-password"), &mut account.password, true, Some(t!("build-account-password-hint")), p);
            field(ui, &t!("build-account-confirm-password"), &mut account.confirm, true, None, p);
        }
        Screen::Forgot => {}
    }
    if focus {
        if let Some(response) = &first {
            response.request_focus();
        }
    }
    if let Some(error) = &account.error {
        ui.add(egui::Label::new(RichText::new(error).size(13.0).color(p.get(Role::Danger))).wrap());
    }
    if let Some(notice) = &account.notice {
        ui.add(egui::Label::new(RichText::new(notice).size(13.0).color(p.get(Role::Success))).wrap());
    }
    ui.add_space(6.0);
    let label = match screen {
        Screen::SignIn => t!("build-account-sign-in"),
        Screen::SignUp => t!("build-account-create"),
        Screen::Forgot if account.sent => t!("build-account-set-password"),
        Screen::Forgot => t!("build-account-send-link"),
    };
    let enter = ui.input(|i| i.key_pressed(Key::Enter));
    if primary(ui, &label, busy, p) || (enter && !busy) {
        account.submit(&ctx);
    }
    ui.add_space(8.0);
    match screen {
        Screen::SignIn => {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("build-account-no-account")).size(13.0).color(p.muted));
                if link(ui, &t!("build-account-create-one"), p) {
                    account.go(Screen::SignUp);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if link(ui, &t!("build-account-forgot"), p) {
                        account.go(Screen::Forgot);
                    }
                });
            });
        }
        Screen::SignUp => {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("build-account-have-account")).size(13.0).color(p.muted));
                if link(ui, &t!("build-account-sign-in"), p) {
                    account.go(Screen::SignIn);
                }
            });
        }
        Screen::Forgot => {
            if link(ui, &t!("build-account-back"), p) {
                account.go(Screen::SignIn);
            }
        }
    }
    ui.add_space(14.0);
    let (rule, _) = ui.allocate_exact_size(vec2(WIDTH, 1.0), Sense::hover());
    ui.painter().hline(rule.x_range(), rule.center().y, Stroke::new(1.0, p.border));
    ui.add_space(10.0);
    let local = link(ui, &t!("build-account-continue-local"), p);
    ui.add_space(-4.0);
    ui.label(RichText::new(t!("build-account-continue-local-note")).size(12.0).color(p.muted));
    let (row, _) = ui.allocate_exact_size(vec2(WIDTH, 18.0), Sense::hover());
    ui.painter().text(row.left_center(), Align2::LEFT_CENTER, t!("build-account-server", host = host), FontId::proportional(11.5), p.muted);
    if local {
        continue_local(dashboard);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test;
    use crate::studio::FlowApp;
    use fullapp_account::{Recorded, Response};

    fn fixture(name: &str) -> String {
        std::fs::read_to_string(crate::repo::root().join("lib/account/fixture").join(name)).unwrap()
    }

    fn app(ctx: &egui::Context, replies: Vec<Result<Response, Error>>, dir: &Path, local: bool) -> (FlowApp, std::sync::Arc<Recorded>) {
        let mut app = FlowApp::for_test_sample(ctx);
        app.view = crate::studio::View::Dashboard;
        app.dashboard.store = Some(super::super::Store::default());
        let recorded = Recorded::new(replies);
        let client = Client::with_transport(Config::default(), recorded.clone());
        app.dashboard.account.start(client, Vault::file_only(&Config::default(), dir), local, ctx);
        (app, recorded)
    }

    fn settle(ctx: &egui::Context, app: &mut FlowApp, size: [f32; 2]) {
        for _ in 0..400 {
            ui_test::frame(ctx, app, size, vec![]);
            if !app.dashboard.account.busy() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        ui_test::frame(ctx, app, size, vec![]);
    }

    fn texts(ctx: &egui::Context, app: &mut FlowApp, size: [f32; 2]) -> Vec<String> {
        let out = ui_test::frame(ctx, app, size, vec![]);
        out.shapes.iter().filter_map(|s| match &s.shape { egui::Shape::Text(t) => Some(t.galley.job.text.clone()), _ => None }).collect()
    }

    #[test]
    fn the_studio_asks_for_an_account_and_can_go_on_without_one() {
        let size = [1440.0, 868.0];
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let (mut app, recorded) = app(&ctx, vec![], dir.path(), false);
        assert!(app.dashboard.account.gate());
        let shown = texts(&ctx, &mut app, size);
        assert!(shown.iter().any(|t| t == "Sign in to FullApp"), "{shown:?}");
        assert!(!shown.iter().any(|t| t == "What should we build?"));
        ui_test::click(&ctx, &mut app, size, "Create one");
        assert_eq!(app.dashboard.account.screen, Screen::SignUp);
        ui_test::click(&ctx, &mut app, size, "Continue without an account");
        assert_eq!(app.dashboard.account.mode, Mode::Local);
        assert!(app.dashboard.account.can_sign_in());
        assert!(texts(&ctx, &mut app, size).iter().any(|t| t == "What should we build?"));
        assert!(recorded.requests().is_empty());
        let (later, _) = self::app(&ctx, vec![], dir.path(), true);
        assert_eq!(later.dashboard.account.mode, Mode::Local);
    }

    #[test]
    fn signing_in_fills_the_profile_keeps_the_session_and_signing_out_forgets_it() {
        let size = [1440.0, 868.0];
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let user = fixture("user.json");
        let session = Response::json(201, &fixture("session.json")).with_header("X-Fallback-Cookies", &format!(r#"{{"a_session_{}":"kept-secret"}}"#, fullapp_account::DEFAULT_PROJECT));
        let (mut app, recorded) = app(&ctx, vec![Ok(Response::json(401, &fixture("error_credentials.json"))), Ok(session), Ok(Response::json(200, &user))], dir.path(), false);
        app.dashboard.account.email = "fullapp-probe-1795916527@example.com".into();
        app.dashboard.account.password = "wrong-pass".into();
        ui_test::click(&ctx, &mut app, size, "Sign in");
        settle(&ctx, &mut app, size);
        assert_eq!(app.dashboard.account.error.as_deref(), Some("Wrong email or password."));
        assert!(texts(&ctx, &mut app, size).iter().any(|t| t == "Wrong email or password."));
        app.dashboard.account.password = "probe-pass-1234".into();
        ui_test::click(&ctx, &mut app, size, "Sign in");
        settle(&ctx, &mut app, size);
        assert!(app.dashboard.account.signed());
        assert_eq!(app.dashboard.profile_name, "Probe");
        assert_eq!(app.dashboard.profile_email, "fullapp-probe-1795916527@example.com");
        assert!(app.dashboard.account.password.is_empty());
        let vault = Vault::file_only(&Config::default(), dir.path());
        assert_eq!(vault.load().as_deref(), Some("kept-secret"));
        assert_eq!(recorded.requests().last().unwrap().session.as_deref(), Some("kept-secret"));

        let (mut restored, again) = self::app(&ctx, vec![Ok(Response::json(200, &user))], dir.path(), false);
        assert_eq!(restored.dashboard.account.mode, Mode::Checking);
        settle(&ctx, &mut restored, size);
        assert!(restored.dashboard.account.signed());
        assert_eq!(again.requests()[0].path, "/account");
        let mut editor = crate::editor::Editor::new(crate::core::model::Project::blank("x"));
        sign_out(&mut restored.dashboard, &mut editor);
        assert_eq!(restored.dashboard.account.mode, Mode::SignIn);
        assert_eq!(vault.load(), None);
    }

    #[test]
    fn an_ended_session_brings_the_sign_in_back_and_the_screen_reads_french() {
        let size = [1440.0, 868.0];
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        Vault::file_only(&Config::default(), dir.path()).store("old-secret").unwrap();
        let (mut app, _) = app(&ctx, vec![Ok(Response::json(401, &fixture("error_guest.json")))], dir.path(), false);
        settle(&ctx, &mut app, size);
        assert_eq!(app.dashboard.account.mode, Mode::SignIn);
        assert_eq!(app.dashboard.account.error.as_deref(), Some("Your session has ended: sign in again."));
        assert_eq!(Vault::file_only(&Config::default(), dir.path()).load(), None);
        let french = |key: &str| fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::French, key, Vec::new());
        assert_eq!(french("build-account-sign-in-title"), "Connexion à FullApp");
        assert_eq!(french("build-account-continue-local"), "Continuer sans compte");
        assert_eq!(french("build-account-forgot"), "Mot de passe oublié ?");
    }
}
