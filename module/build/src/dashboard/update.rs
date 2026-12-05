//! La mise à jour de FullApp dans le tableau de bord : vérification au lancement,
//! carte en bas à gauche quand une version est publiée, téléchargement et
//! remplacement de l'application macOS.

use super::{bold, Palette};
use egui::{vec2, Align2, FontId, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::Role;
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

const KEY: &str = "updates";
const EVERY: u64 = 30 * 60;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Status {
    #[default]
    Idle,
    Checking,
    Downloading,
    Installing,
    Failed,
}

/// Ce que la carte demande à l'application après un clic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    None,
    Restart,
}

enum Message {
    Checked(Result<Option<fullapp_update::Release>, String>),
    Staged(Result<fullapp_update::Staged, String>),
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    last_check: u64,
    skip: Option<String>,
}

#[derive(Default)]
pub struct Update {
    pub status: Status,
    pub release: Option<fullapp_update::Release>,
    pub error: Option<String>,
    task: Option<Receiver<Message>>,
    checked: u64,
    skip: Option<String>,
    started: bool,
}

impl Update {
    /// La version de l'application, telle que publiée par la chaîne de livraison.
    pub fn version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    /// La version affichée : `0.0.3-dev` dans la version de travail.
    pub fn label() -> String {
        if crate::brand::DEV { format!("{}-dev", Self::version()) } else { Self::version().to_string() }
    }

    fn load() -> Saved {
        fullapp_store::preference::read_preferences::<Saved>(KEY).ok().flatten().unwrap_or_default()
    }

    fn save(&self) {
        let saved = Saved { last_check: self.checked, skip: self.skip.clone() };
        let _ = fullapp_store::preference::write_preferences(KEY, &saved);
    }

    /// La vérification est due : au lancement, puis toutes les six heures.
    pub fn due(&self) -> bool {
        if fullapp_update::disabled() {
            return false;
        }
        let saved = Self::load();
        crate::studio::now_secs_pub().saturating_sub(saved.last_check.max(self.checked)) >= EVERY
    }

    pub fn busy(&self) -> bool {
        matches!(self.status, Status::Checking | Status::Downloading | Status::Installing)
    }

    pub fn available(&self) -> Option<&fullapp_update::Release> {
        self.release.as_ref()
    }

    /// Lance la vérification une fois par lancement, sur demande du tableau de bord.
    pub fn auto_check(&mut self, ctx: &egui::Context) {
        if self.started {
            return;
        }
        self.started = true;
        if self.due() {
            self.start_check(ctx);
        }
    }

    pub fn start_check(&mut self, ctx: &egui::Context) {
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(Message::Checked(fullapp_update::check_available()));
            ctx.request_repaint();
        });
        self.task = Some(receiver);
        self.status = Status::Checking;
        self.error = None;
    }

    /// Télécharge la version publiée, puis prépare son installation.
    pub fn install(&mut self, ctx: &egui::Context) {
        let Some(release) = self.release.clone() else { return };
        if self.task.is_some() {
            return;
        }
        let dir = crate::brand::data_dir().join("updates");
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let staged = fullapp_update::download(&release, &dir).map_err(|error| error.to_string());
            let _ = sender.send(Message::Staged(staged));
            ctx.request_repaint();
        });
        self.task = Some(receiver);
        self.status = Status::Downloading;
        self.error = None;
    }

    /// Fait avancer une tâche en cours. Rend [`Action::Restart`] quand l'application
    /// doit se fermer pour laisser le script d'installation la remplacer.
    pub fn poll(&mut self, ctx: &egui::Context) -> Action {
        let Some(receiver) = &self.task else { return Action::None };
        let message = match receiver.try_recv() {
            Ok(message) => message,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return Action::None;
            }
            Err(TryRecvError::Disconnected) => {
                self.task = None;
                self.status = Status::Failed;
                self.error = Some(t!("build-dashboard-update-failed", error = "tâche interrompue"));
                return Action::None;
            }
        };
        self.task = None;
        match message {
            Message::Checked(Ok(release)) => {
                self.status = Status::Idle;
                self.checked = crate::studio::now_secs_pub();
                self.skip = Self::load().skip;
                let fresh = release.filter(|release| release.newer_than(Self::version()) && self.skip.as_deref() != Some(release.version.as_str()));
                self.release = fresh;
                self.save();
            }
            Message::Checked(Err(error)) => {
                self.status = Status::Failed;
                self.error = Some(error);
            }
            Message::Staged(Ok(staged)) => {
                #[cfg(target_os = "macos")]
                {
                    let log = crate::brand::data_dir().join("updates").join("install.log");
                    match fullapp_update::apply_macos(&staged, &log) {
                        Ok(()) => {
                            self.status = Status::Installing;
                            return Action::Restart;
                        }
                        Err(error) => {
                            self.status = Status::Failed;
                            self.error = Some(error);
                        }
                    }
                }
                #[cfg(not(target_os = "macos"))]
                {
                    let _ = &staged;
                    self.status = Status::Failed;
                    self.error = Some(t!("build-dashboard-update-macos-only"));
                }
            }
            Message::Staged(Err(error)) => {
                self.status = Status::Failed;
                self.error = Some(error);
            }
        }
        Action::None
    }

    fn subtitle(&self) -> String {
        match self.status {
            Status::Checking => t!("build-dashboard-update-checking"),
            Status::Downloading => t!("build-dashboard-update-downloading"),
            Status::Installing => t!("build-dashboard-update-installing"),
            Status::Failed => t!("build-dashboard-update-failed", error = self.error.clone().unwrap_or_default()),
            Status::Idle => self
                .release
                .as_ref()
                .map(|release| release.notes.lines().next().unwrap_or_default().trim().to_string())
                .filter(|notes| !notes.is_empty())
                .unwrap_or_else(|| t!("build-dashboard-update-available-now")),
        }
    }

    /// La carte de mise à jour, dessinée au-dessus de la carte du forfait.
    pub(crate) fn card(&mut self, ui: &mut Ui, p: Palette) {
        let Some(version) = self.release.as_ref().map(|release| release.version.clone()) else { return };
        let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), 86.0), Sense::hover());
        ui.painter().rect(card, 10, p.get(Role::BuildDashboardMenuFill), Stroke::new(1.0, p.get(Role::Accent)), StrokeKind::Inside);
        let title = t!("build-dashboard-update-available", version = version);
        ui.painter().text(card.min + vec2(12.0, 20.0), Align2::LEFT_CENTER, &title, bold(12.0), p.text);
        let subtitle = self.subtitle();
        let job = egui::text::LayoutJob::simple(subtitle, FontId::proportional(11.0), p.muted, card.width() - 24.0);
        ui.painter().galley(card.min + vec2(12.0, 31.0), ui.painter().layout_job(job), p.muted);
        let busy = self.busy();
        if busy {
            let done = match self.status {
                Status::Downloading => 0.5,
                Status::Installing => 0.95,
                _ => 0.1,
            };
            let bar = Rect::from_min_size(card.min + vec2(13.0, 64.0), vec2((card.width() - 26.0) * done, 3.0));
            ui.painter().rect_filled(Rect::from_min_size(card.min + vec2(13.0, 64.0), vec2(card.width() - 26.0, 3.0)), 2, p.selected);
            ui.painter().rect_filled(bar, 2, p.get(Role::Accent));
            return;
        }
        let button = Rect::from_min_size(card.min + vec2(8.0, 52.0), vec2(card.width() - 16.0, 26.0));
        let install = ui.interact(button, egui::Id::new("dashboard_update_install"), Sense::click());
        ui.painter().rect(button, 6, p.get(Role::Accent), Stroke::new(1.0, p.get(Role::Accent)), StrokeKind::Inside);
        let label = if self.status == Status::Failed { t!("build-dashboard-update-retry") } else { t!("build-dashboard-update-install") };
        ui.painter().text(button.center(), Align2::CENTER_CENTER, label, FontId::proportional(11.5), p.get(Role::AccentText));
        if install.on_hover_text(t!("build-dashboard-update-install-hint")).clicked() {
            self.install(ui.ctx());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_published_version_above_the_running_one_is_offered() {
        let next = fullapp_update::Release::parse(r#"{"version":"99.0.0","notes":"corrige le menu"}"#).unwrap();
        assert!(next.newer_than(Update::version()));
        let mut update = Update::default();
        update.release = Some(next).filter(|release| release.newer_than(Update::version()));
        assert!(update.available().is_some());
        let same = fullapp_update::Release::parse(&format!(r#"{{"version":"{}"}}"#, Update::version())).unwrap();
        assert!(!same.newer_than(Update::version()));
    }

    #[test]
    fn the_card_reads_french_and_english() {
        let french = |key: &str| fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::French, key, Vec::new());
        assert_eq!(french("build-dashboard-update-available"), "Mise à jour {$version} disponible");
        assert_eq!(french("build-dashboard-update-install"), "Installer");
    }

    #[test]
    fn a_failed_download_shows_its_reason() {
        let mut update = Update { status: Status::Failed, error: Some("serveur injoignable".into()), ..Default::default() };
        assert!(update.subtitle().contains("serveur injoignable"));
        update.status = Status::Downloading;
        assert_eq!(update.subtitle(), crate::dashboard::tr("build-dashboard-update-downloading"));
    }
}