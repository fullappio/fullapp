use super::{
    card_frame, color_picker_row, connection_creds, contrast_ink, draw_device_toolbar,
    draw_header, draw_studio_phone, parse_hex_color, status_pill, AppDesignTokens,
    StudioPhoneConfig,
};
use crate::core::model::{Kind, Node};
use crate::setting::integration::payment::fullrevenue as fr;
use crate::studio::FlowApp;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Id, Margin, Rect, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, Ui,
};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
enum PaywallJob {
    Synced(fr::ProjectManifest),
    AutoCreated(fr::AutoPaywallResult),
    TemplateLoaded(Value),
    TemplateSaved,
    Mutated { action: String, manifest: fr::ProjectManifest },
}

type JobSlot = Arc<Mutex<Option<Result<PaywallJob, String>>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LeftTab {
    Templates,
    Sections,
    Catalog,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InspectorTab {
    Content,
    Design,
    Publish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionKind {
    HeroBadge,
    Headline,
    TrialTimeline,
    Benefits,
    SocialProof,
    Countdown,
    Packages,
    PrimaryCta,
    LegalFooter,
}

impl SectionKind {
    const ALL: [Self; 9] = [
        Self::HeroBadge,
        Self::Headline,
        Self::TrialTimeline,
        Self::Benefits,
        Self::SocialProof,
        Self::Countdown,
        Self::Packages,
        Self::PrimaryCta,
        Self::LegalFooter,
    ];

    fn code(self) -> &'static str {
        match self {
            Self::HeroBadge => "hero_badge",
            Self::Headline => "headline",
            Self::TrialTimeline => "trial_timeline",
            Self::Benefits => "benefits",
            Self::SocialProof => "social_proof",
            Self::Countdown => "countdown",
            Self::Packages => "packages",
            Self::PrimaryCta => "primary_cta",
            Self::LegalFooter => "legal_footer",
        }
    }

    fn from_code(s: &str) -> Option<Self> {
        match s.trim() {
            "hero_badge" => Some(Self::HeroBadge),
            "headline" => Some(Self::Headline),
            "trial_timeline" => Some(Self::TrialTimeline),
            "benefits" => Some(Self::Benefits),
            "social_proof" => Some(Self::SocialProof),
            "countdown" => Some(Self::Countdown),
            "packages" => Some(Self::Packages),
            "primary_cta" => Some(Self::PrimaryCta),
            "legal_footer" => Some(Self::LegalFooter),
            _ => None,
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::HeroBadge => "✦",
            Self::Headline => "H",
            Self::TrialTimeline => "⏱",
            Self::Benefits => "✓",
            Self::SocialProof => "★",
            Self::Countdown => "🔥",
            Self::Packages => "▤",
            Self::PrimaryCta => "▶",
            Self::LegalFooter => "§",
        }
    }

    fn label(self) -> String {
        match self {
            Self::HeroBadge => t!("build-fullrevenue-pw-sec-hero"),
            Self::Headline => t!("build-fullrevenue-pw-sec-headline"),
            Self::TrialTimeline => t!("build-fullrevenue-pw-sec-timeline"),
            Self::Benefits => t!("build-fullrevenue-pw-sec-benefits"),
            Self::SocialProof => t!("build-fullrevenue-pw-sec-social"),
            Self::Countdown => t!("build-fullrevenue-pw-sec-countdown"),
            Self::Packages => t!("build-fullrevenue-pw-sec-packages"),
            Self::PrimaryCta => t!("build-fullrevenue-pw-sec-cta"),
            Self::LegalFooter => t!("build-fullrevenue-pw-sec-footer"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PaywallSection {
    kind: SectionKind,
    visible: bool,
}

#[derive(Clone, Debug)]
struct PaywallState {
    initialized: bool,
    left_tab: LeftTab,
    inspector_tab: InspectorTab,
    phone: StudioPhoneConfig,

    selected_paywall_id: Option<String>,
    selected_template_id: String,
    selected_section: Option<SectionKind>,
    selected_plan: usize, // 0 = Annual, 1 = Monthly, 2 = Ultra (for multi_tier)

    sections: Vec<PaywallSection>,

    // Content fields
    badge_text: String,
    headline: String,
    subtitle: String,
    benefits: Vec<String>,
    timeline_steps: [(String, String); 3],
    social_rating: String,
    social_quote: String,
    countdown_text: String,
    annual_label: String,
    annual_price: String,
    annual_sub: String,
    monthly_label: String,
    monthly_price: String,
    monthly_sub: String,
    cta_annual: String,
    cta_monthly: String,

    // Design fields
    accent_color: String,
    background_color: String,
    surface_color: String,
    text_color: String,
    muted_text_color: String,
    corner_radius: f32,
    font_scale: f32,

    // Catalog & publish fields
    name: String,
    offering_key: String,
    entitlement_key: String,
    app_name: String,
    terms_url: String,
    privacy_url: String,
    locale: String,
    publish: bool,
    replace_existing: bool,

    job: Option<JobSlot>,
    status_ok: Option<String>,
    status_err: Option<String>,
}

impl PaywallState {
    fn new_for_project(project: &crate::core::model::Project) -> Self {
        let phone = StudioPhoneConfig::default();
        let tokens = AppDesignTokens::from_project(project, phone.dark);
        let mut st = Self {
            initialized: true,
            left_tab: LeftTab::Templates,
            inspector_tab: InspectorTab::Content,
            phone,
            selected_paywall_id: None,
            selected_template_id: "trial_timeline".into(),
            selected_section: Some(SectionKind::Headline),
            selected_plan: 0,
            sections: vec![],
            badge_text: "7-DAY FREE TRIAL".into(),
            headline: format!("Unlock {} Pro", tokens.app_name),
            subtitle: "Everything you need to reach your goals faster — cancel anytime.".into(),
            benefits: vec![
                "Unlimited personalized plans & insights".into(),
                "Sync seamlessly across all your devices".into(),
                "Priority features & ad-free experience".into(),
            ],
            timeline_steps: [
                ("Today".into(), "Instant access to every Pro feature for $0".into()),
                ("Day 5".into(), "Friendly reminder before your trial ends".into()),
                ("Day 7".into(), "Annual plan starts — cancel in 1 tap anytime".into()),
            ],
            social_rating: "★★★★★  4.9 · 12,400+ ratings".into(),
            social_quote: "\"Worth every penny — I doubled my weekly streak in 10 days.\"".into(),
            countdown_text: "🔥 Limited Launch Offer · Save 40% ends in 14:59".into(),
            annual_label: "Annual Plan".into(),
            annual_price: "$49.99 / yr".into(),
            annual_sub: "Best value · $4.16/mo · Save 40%".into(),
            monthly_label: "Monthly Plan".into(),
            monthly_price: "$6.99 / mo".into(),
            monthly_sub: "Flexible monthly billing".into(),
            cta_annual: "Start 7-Day Free Trial".into(),
            cta_monthly: "Continue with Monthly".into(),
            accent_color: tokens.primary_hex(),
            background_color: tokens.background_hex(),
            surface_color: tokens.surface_hex(),
            text_color: tokens.text_hex(),
            muted_text_color: tokens.muted_text_hex(),
            corner_radius: tokens.corner_radius,
            font_scale: 1.0,
            name: format!("{} Pro Paywall", tokens.app_name),
            offering_key: "default".into(),
            entitlement_key: "pro".into(),
            app_name: tokens.app_name.clone(),
            terms_url: String::new(),
            privacy_url: String::new(),
            locale: "en_US".into(),
            publish: true,
            replace_existing: true,
            job: None,
            status_ok: None,
            status_err: None,
        };
        st.apply_template_preset("trial_timeline", &tokens);
        st
    }

    fn sync_app_theme(&mut self, tokens: &AppDesignTokens) {
        self.accent_color = tokens.primary_hex();
        self.background_color = tokens.background_hex();
        self.surface_color = tokens.surface_hex();
        self.text_color = tokens.text_hex();
        self.muted_text_color = tokens.muted_text_hex();
        self.corner_radius = tokens.corner_radius;
    }

    fn apply_template_preset(&mut self, tpl_id: &str, tokens: &AppDesignTokens) {
        self.selected_template_id = tpl_id.to_string();
        let app = &tokens.app_name;
        let vis = |kind: SectionKind, on: bool| PaywallSection { kind, visible: on };
        self.sections = match tpl_id {
            "trial_timeline" => {
                self.badge_text = "HOW YOUR FREE TRIAL WORKS".into();
                self.headline = format!("Try {app} Pro free for 7 days");
                self.subtitle = "Zero charges today. Cancel in 1 tap before Day 7.".into();
                self.cta_annual = "Start 7-Day Free Trial".into();
                vec![
                    vis(SectionKind::HeroBadge, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::TrialTimeline, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::Benefits, false),
                    vis(SectionKind::SocialProof, false),
                    vis(SectionKind::Countdown, false),
                ]
            }
            "annual_two_plan" => {
                self.badge_text = "BEST VALUE · SAVE 40%".into();
                self.headline = format!("Upgrade to {app} Pro");
                self.subtitle = "Unlock unlimited access and save big with the annual pass.".into();
                self.cta_annual = "Unlock Annual Pro".into();
                vec![
                    vis(SectionKind::HeroBadge, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::Benefits, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::TrialTimeline, false),
                    vis(SectionKind::SocialProof, false),
                    vis(SectionKind::Countdown, false),
                ]
            }
            "feature_hero" => {
                self.badge_text = "PRO UNLOCKED".into();
                self.headline = format!("Do more with {app} Pro");
                self.subtitle = "Built for power users who want every tool unlocked.".into();
                self.cta_annual = "Continue to Pro".into();
                vec![
                    vis(SectionKind::HeroBadge, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::Benefits, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::TrialTimeline, false),
                    vis(SectionKind::SocialProof, false),
                    vis(SectionKind::Countdown, false),
                ]
            }
            "carousel_value" => {
                self.badge_text = "DISCOVER PRO".into();
                self.headline = format!("Everything inside {app} Pro");
                self.subtitle = "Swipe highlights of what members unlock on Day 1.".into();
                self.cta_annual = "Start Free Trial".into();
                vec![
                    vis(SectionKind::HeroBadge, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::Benefits, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::TrialTimeline, false),
                    vis(SectionKind::SocialProof, false),
                    vis(SectionKind::Countdown, false),
                ]
            }
            "comparison_table" => {
                self.badge_text = "FREE VS PRO".into();
                self.headline = format!("Compare Free & {app} Pro");
                self.subtitle = "See everything included when you upgrade today.".into();
                self.cta_annual = "Upgrade to Pro".into();
                vec![
                    vis(SectionKind::HeroBadge, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::Benefits, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::TrialTimeline, false),
                    vis(SectionKind::SocialProof, false),
                    vis(SectionKind::Countdown, false),
                ]
            }
            "social_proof" => {
                self.badge_text = "RATED 4.9 ★ BY MEMBERS".into();
                self.headline = format!("Join 50,000+ {app} Pro members");
                self.subtitle = "Trusted worldwide for consistent, measurable results.".into();
                self.cta_annual = "Join Pro Today".into();
                vec![
                    vis(SectionKind::HeroBadge, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::SocialProof, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::TrialTimeline, false),
                    vis(SectionKind::Benefits, false),
                    vis(SectionKind::Countdown, false),
                ]
            }
            "countdown_offer" => {
                self.badge_text = "WELCOME OFFER · 40% OFF".into();
                self.headline = format!("Claim your {app} Pro welcome discount");
                self.subtitle = "Exclusive introductory pricing available right now.".into();
                self.cta_annual = "Claim 40% Off Now".into();
                vec![
                    vis(SectionKind::Countdown, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::Benefits, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::HeroBadge, false),
                    vis(SectionKind::TrialTimeline, false),
                    vis(SectionKind::SocialProof, false),
                ]
            }
            "minimal_sheet" => {
                self.badge_text = "PRO".into();
                self.headline = format!("Unlock {app} Pro");
                self.subtitle = "Simple pricing. Cancel anytime.".into();
                self.cta_annual = "Continue".into();
                vec![
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::HeroBadge, false),
                    vis(SectionKind::TrialTimeline, false),
                    vis(SectionKind::Benefits, false),
                    vis(SectionKind::SocialProof, false),
                    vis(SectionKind::Countdown, false),
                ]
            }
            "multi_tier" => {
                self.badge_text = "CHOOSE YOUR TIER".into();
                self.headline = format!("Pick the right {app} plan");
                self.subtitle = "Pro for individuals, Ultra for teams & power creators.".into();
                self.cta_annual = "Continue with Selected Tier".into();
                vec![
                    vis(SectionKind::HeroBadge, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::Benefits, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::TrialTimeline, false),
                    vis(SectionKind::SocialProof, false),
                    vis(SectionKind::Countdown, false),
                ]
            }
            "video_hero" => {
                self.badge_text = "▶ WATCH PRO IN ACTION".into();
                self.headline = format!("Experience {app} without limits");
                self.subtitle = "Immersive workflows powered by Pro.".into();
                self.cta_annual = "Start Free Trial".into();
                vec![
                    vis(SectionKind::HeroBadge, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::SocialProof, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                    vis(SectionKind::TrialTimeline, false),
                    vis(SectionKind::Benefits, false),
                    vis(SectionKind::Countdown, false),
                ]
            }
            _ => {
                vec![
                    vis(SectionKind::HeroBadge, true),
                    vis(SectionKind::Headline, true),
                    vis(SectionKind::Benefits, true),
                    vis(SectionKind::Packages, true),
                    vis(SectionKind::PrimaryCta, true),
                    vis(SectionKind::LegalFooter, true),
                ]
            }
        };
        if self.phone.auto_theme {
            self.sync_app_theme(tokens);
        }
    }

    fn to_template_state(&self) -> Value {
        let secs: Vec<Value> = self
            .sections
            .iter()
            .map(|s| json!({ "kind": s.kind.code(), "visible": s.visible }))
            .collect();
        json!({
            "template_id": self.selected_template_id,
            "sections": secs,
            "content": {
                "badge_text": self.badge_text,
                "headline": self.headline,
                "subtitle": self.subtitle,
                "benefits": self.benefits,
                "timeline_steps": self.timeline_steps.iter().map(|(a, b)| json!({ "title": a, "subtitle": b })).collect::<Vec<_>>(),
                "social_rating": self.social_rating,
                "social_quote": self.social_quote,
                "countdown_text": self.countdown_text,
                "annual_label": self.annual_label,
                "annual_price": self.annual_price,
                "annual_sub": self.annual_sub,
                "monthly_label": self.monthly_label,
                "monthly_price": self.monthly_price,
                "monthly_sub": self.monthly_sub,
                "cta_annual": self.cta_annual,
                "cta_monthly": self.cta_monthly,
            },
            "design": {
                "accent_color": self.accent_color,
                "background_color": self.background_color,
                "surface_color": self.surface_color,
                "text_color": self.text_color,
                "muted_text_color": self.muted_text_color,
                "corner_radius": self.corner_radius,
                "font_scale": self.font_scale,
                "dark": self.phone.dark,
            }
        })
    }

    fn apply_template_state(&mut self, val: &Value) {
        let root = val.get("template").unwrap_or(val);
        if let Some(tid) = root.get("template_id").and_then(|v| v.as_str()) {
            self.selected_template_id = tid.to_string();
        }
        if let Some(arr) = root.get("sections").and_then(|v| v.as_array()) {
            let parsed: Vec<PaywallSection> = arr
                .iter()
                .filter_map(|item| {
                    let k = item.get("kind").and_then(|v| v.as_str()).and_then(SectionKind::from_code)?;
                    let vis = item.get("visible").and_then(|v| v.as_bool()).unwrap_or(true);
                    Some(PaywallSection { kind: k, visible: vis })
                })
                .collect();
            if !parsed.is_empty() {
                self.sections = parsed;
            }
        }
        if let Some(c) = root.get("content").and_then(|v| v.as_object()) {
            let take = |k: &str, dst: &mut String| {
                if let Some(s) = c.get(k).and_then(|v| v.as_str()) {
                    *dst = s.to_string();
                }
            };
            take("badge_text", &mut self.badge_text);
            take("headline", &mut self.headline);
            take("subtitle", &mut self.subtitle);
            take("social_rating", &mut self.social_rating);
            take("social_quote", &mut self.social_quote);
            take("countdown_text", &mut self.countdown_text);
            take("annual_label", &mut self.annual_label);
            take("annual_price", &mut self.annual_price);
            take("annual_sub", &mut self.annual_sub);
            take("monthly_label", &mut self.monthly_label);
            take("monthly_price", &mut self.monthly_price);
            take("monthly_sub", &mut self.monthly_sub);
            take("cta_annual", &mut self.cta_annual);
            take("cta_monthly", &mut self.cta_monthly);
            if let Some(bs) = c.get("benefits").and_then(|v| v.as_array()) {
                let list: Vec<String> = bs.iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
                if !list.is_empty() {
                    self.benefits = list;
                }
            }
        }
        if let Some(d) = root.get("design").and_then(|v| v.as_object()) {
            let take = |k: &str, dst: &mut String| {
                if let Some(s) = d.get(k).and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
                    *dst = s.trim().to_string();
                }
            };
            if !self.phone.auto_theme {
                take("accent_color", &mut self.accent_color);
                take("background_color", &mut self.background_color);
                take("surface_color", &mut self.surface_color);
                take("text_color", &mut self.text_color);
                take("muted_text_color", &mut self.muted_text_color);
            }
            if let Some(r) = d.get("corner_radius").and_then(|v| v.as_f64()) {
                self.corner_radius = (r as f32).clamp(0.0, 24.0);
            }
            if let Some(fs) = d.get("font_scale").and_then(|v| v.as_f64()) {
                self.font_scale = (fs as f32).clamp(0.8, 1.3);
            }
        }
    }

    fn build_auto_request(&self, tokens: &AppDesignTokens, force_publish: Option<bool>) -> fr::AutoPaywallRequest {
        let opt = |s: &str| {
            let tr = s.trim();
            (!tr.is_empty()).then(|| tr.to_string())
        };
        fr::AutoPaywallRequest {
            template_id: opt(&self.selected_template_id),
            name: opt(&self.name),
            offering_lookup_key: opt(&self.offering_key),
            entitlement_lookup_key: opt(&self.entitlement_key),
            app_name: opt(&self.app_name),
            accent_color: opt(&self.accent_color),
            background_color: opt(&self.background_color),
            surface_color: opt(&self.surface_color),
            text_color: opt(&self.text_color),
            muted_text_color: opt(&self.muted_text_color),
            corner_radius: Some(self.corner_radius),
            font_family: Some(tokens.heading_font.clone()),
            terms_url: opt(&self.terms_url),
            privacy_url: opt(&self.privacy_url),
            locale: opt(&self.locale),
            template_state: Some(self.to_template_state()),
            components_config: None,
            components_localizations: None,
            publish: force_publish.unwrap_or(self.publish),
            replace_existing: self.replace_existing,
        }
    }
}

const STATE_ID: &str = "fullrevenue-paywall-studio-v2";
const DRAG_SECTION_ID: &str = "fr-pw-drag-section";

fn spawn(
    ctx: &egui::Context,
    st: &mut PaywallState,
    f: impl FnOnce() -> Result<PaywallJob, String> + Send + 'static,
) {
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

fn poll(app: &mut FlowApp, ctx: &egui::Context, st: &mut PaywallState) {
    let Some(slot) = st.job.clone() else { return };
    let done = slot.lock().ok().and_then(|mut g| g.take());
    match done {
        Some(Ok(PaywallJob::Synced(manifest))) => {
            st.job = None;
            st.status_err = None;
            let summary = fr::apply_manifest(app.project.scope(), &manifest);
            st.status_ok = Some(t!(
                "build-fullrevenue-pw-synced",
                paywalls = summary.paywalls,
                offerings = summary.offerings
            ));
            ctx.request_repaint();
        }
        Some(Ok(PaywallJob::AutoCreated(res))) => {
            st.job = None;
            st.status_err = None;
            if let Some(manifest) = &res.manifest {
                fr::apply_manifest(app.project.scope(), manifest);
            }
            if let Some(pw) = &res.paywall {
                st.selected_paywall_id = Some(pw.id.clone());
                if let Some(tpl) = &pw.template {
                    st.apply_template_state(tpl);
                }
            }
            st.status_ok = Some(t!(
                "build-fullrevenue-pw-autocreated",
                template = res.template_id.as_str(),
                packages = res.packages_created
            ));
            ctx.request_repaint();
        }
        Some(Ok(PaywallJob::TemplateLoaded(val))) => {
            st.job = None;
            st.status_err = None;
            st.apply_template_state(&val);
            st.status_ok = Some(t!("build-fullrevenue-pw-tpl-loaded"));
            ctx.request_repaint();
        }
        Some(Ok(PaywallJob::TemplateSaved)) => {
            st.job = None;
            st.status_err = None;
            st.status_ok = Some(t!("build-fullrevenue-pw-tpl-saved"));
            ctx.request_repaint();
        }
        Some(Ok(PaywallJob::Mutated { action, manifest })) => {
            st.job = None;
            st.status_err = None;
            fr::apply_manifest(app.project.scope(), &manifest);
            st.status_ok = Some(t!("build-fullrevenue-pw-mutated", action = action.as_str()));
            ctx.request_repaint();
        }
        Some(Err(err)) => {
            st.job = None;
            st.status_ok = None;
            st.status_err = Some(err);
            ctx.request_repaint();
        }
        None => {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }
}

fn insert_native_paywall_widget(app: &mut FlowApp, offering_lookup: &str) -> String {
    let page_idx = super::current_page_index(app);
    let mut node = Node::new(Kind::NativePaywall);
    if !offering_lookup.trim().is_empty() {
        node.props
            .spec
            .insert("offering".into(), offering_lookup.trim().to_string());
    }
    node.props
        .spec
        .insert("display_close_button".into(), "true".into());
    let id = node.id;
    let page_name = app.project.pages[page_idx].name.clone();
    app.project.edit(|p| {
        if let Some(page) = p.pages.get_mut(page_idx) {
            page.root.children.push(node);
        }
    });
    app.editor.selected = Some(id);
    page_name
}

/// Paints a distinct mini graphical preview for each of the 10 Paywall templates,
/// automatically colored with the active app design tokens.
fn draw_template_mini_preview(
    ui: &mut Ui,
    tpl_id: &str,
    accent: Color32,
    bg: Color32,
    surface: Color32,
    text: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(48.0, 74.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(7), bg);
    p.rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.0, accent.gamma_multiply(0.55)), StrokeKind::Inside);

    let x = rect.left() + 5.0;
    let w = rect.width() - 10.0;
    match tpl_id {
        "trial_timeline" => {
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 7.0), vec2(w, 6.0)), CornerRadius::same(2), text.gamma_multiply(0.75));
            // 3 vertical timeline dots + lines
            for i in 0..3 {
                let cy = rect.top() + 20.0 + i as f32 * 9.0;
                p.circle_filled(pos2(x + 4.0, cy), 2.5, accent);
                p.rect_filled(Rect::from_min_size(pos2(x + 10.0, cy - 2.0), vec2(w - 10.0, 4.0)), CornerRadius::same(1), surface);
            }
            p.rect_filled(Rect::from_min_size(pos2(x, rect.bottom() - 22.0), vec2(w, 8.0)), CornerRadius::same(2), accent.gamma_multiply(0.22));
        }
        "countdown_offer" => {
            p.rect_filled(Rect::from_min_size(pos2(rect.left() + 2.0, rect.top() + 3.0), vec2(rect.width() - 4.0, 10.0)), CornerRadius::same(3), accent);
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 18.0), vec2(w, 6.0)), CornerRadius::same(2), text.gamma_multiply(0.7));
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 29.0), vec2(w, 11.0)), CornerRadius::same(3), accent.gamma_multiply(0.25));
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 43.0), vec2(w, 9.0)), CornerRadius::same(3), surface);
        }
        "comparison_table" => {
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 7.0), vec2(w, 6.0)), CornerRadius::same(2), text.gamma_multiply(0.75));
            for i in 0..3 {
                let y = rect.top() + 18.0 + i as f32 * 8.0;
                p.rect_filled(Rect::from_min_size(pos2(x, y), vec2(w * 0.45, 5.0)), CornerRadius::same(1), surface);
                p.rect_filled(Rect::from_min_size(pos2(x + w * 0.52, y), vec2(w * 0.48, 5.0)), CornerRadius::same(1), accent.gamma_multiply(0.32));
            }
            p.rect_filled(Rect::from_min_size(pos2(x, rect.bottom() - 22.0), vec2(w, 8.0)), CornerRadius::same(2), surface);
        }
        "social_proof" => {
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 7.0), vec2(w, 6.0)), CornerRadius::same(2), accent.gamma_multiply(0.35));
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 17.0), vec2(w, 16.0)), CornerRadius::same(3), surface);
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 37.0), vec2(w, 11.0)), CornerRadius::same(3), accent.gamma_multiply(0.22));
        }
        "video_hero" => {
            let hero = Rect::from_min_size(pos2(rect.left() + 2.0, rect.top() + 2.0), vec2(rect.width() - 4.0, 28.0));
            p.rect_filled(hero, CornerRadius::same(5), accent.gamma_multiply(0.35));
            p.circle_filled(hero.center(), 6.0, accent);
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 35.0), vec2(w, 10.0)), CornerRadius::same(3), surface);
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 48.0), vec2(w, 8.0)), CornerRadius::same(3), accent.gamma_multiply(0.22));
        }
        "multi_tier" => {
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 7.0), vec2(w, 6.0)), CornerRadius::same(2), text.gamma_multiply(0.75));
            let half = (w - 3.0) * 0.5;
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 18.0), vec2(half, 28.0)), CornerRadius::same(3), accent.gamma_multiply(0.25));
            p.rect_filled(Rect::from_min_size(pos2(x + half + 3.0, rect.top() + 18.0), vec2(half, 28.0)), CornerRadius::same(3), surface);
        }
        "minimal_sheet" => {
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 22.0), vec2(w, 7.0)), CornerRadius::same(2), text.gamma_multiply(0.75));
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 34.0), vec2(w, 10.0)), CornerRadius::same(3), accent.gamma_multiply(0.22));
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 47.0), vec2(w, 8.0)), CornerRadius::same(3), surface);
        }
        "carousel_value" => {
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 7.0), vec2(w, 5.0)), CornerRadius::same(2), text.gamma_multiply(0.7));
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 16.0), vec2(w * 0.72, 20.0)), CornerRadius::same(4), accent.gamma_multiply(0.24));
            p.rect_filled(Rect::from_min_size(pos2(x + w * 0.78, rect.top() + 16.0), vec2(w * 0.22, 20.0)), CornerRadius::same(4), surface);
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 42.0), vec2(w, 10.0)), CornerRadius::same(3), surface);
        }
        _ => {
            // annual_two_plan / feature_hero
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 7.0), vec2(w, 14.0)), CornerRadius::same(4), accent.gamma_multiply(0.24));
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 26.0), vec2(w, 11.0)), CornerRadius::same(3), accent.gamma_multiply(0.18));
            p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 40.0), vec2(w, 11.0)), CornerRadius::same(3), surface);
        }
    }

    // Bottom primary CTA bar
    p.rect_filled(
        Rect::from_min_size(pos2(x, rect.bottom() - 10.0), vec2(w, 6.0)),
        CornerRadius::same(3),
        accent,
    );
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut st: PaywallState = ctx
        .data_mut(|d| d.get_temp::<PaywallState>(Id::new(STATE_ID)))
        .unwrap_or_else(|| PaywallState::new_for_project(&app.project));
    if !st.initialized {
        st = PaywallState::new_for_project(&app.project);
    }

    let tokens = AppDesignTokens::from_project(&app.project, st.phone.dark);
    if st.phone.auto_theme {
        st.sync_app_theme(&tokens);
    }

    poll(app, &ctx, &mut st);

    let busy = st.job.is_some();
    let paywalls = fr::stored_paywalls(&app.project);
    let offerings = fr::stored_offerings(&app.project);
    let entitlements = fr::stored_entitlements(&app.project);
    let templates = {
        let stored = fr::stored_paywall_templates(&app.project);
        if stored.len() >= 10 {
            stored
        } else {
            fr::default_paywall_templates()
        }
    };

    if st.selected_paywall_id.is_none() {
        st.selected_paywall_id = paywalls.first().map(|p| p.id.clone());
    }
    let selected_pw = st
        .selected_paywall_id
        .as_deref()
        .and_then(|id| paywalls.iter().find(|p| p.id == id))
        .cloned();

    let offering_for_widget = selected_pw
        .as_ref()
        .and_then(|pw| {
            pw.offering_id.as_deref().and_then(|oid| {
                offerings
                    .iter()
                    .find(|o| o.id == oid || o.lookup_key == oid)
                    .map(|o| o.lookup_key.clone())
            })
        })
        .unwrap_or_else(|| st.offering_key.clone());

    egui::Frame::new()
        .fill(color(ui, Role::BgWindow))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            let hdr = draw_header(
                app,
                ui,
                &t!("build-fullrevenue-pw-title"),
                &t!("build-fullrevenue-pw-subtitle"),
                busy,
            );
            if hdr.refresh {
                match connection_creds(app) {
                    Ok((base, pid, sk)) => spawn(&ctx, &mut st, move || {
                        let m = fr::fetch_manifest(&base, &pid, &sk)?;
                        Ok(PaywallJob::Synced(m))
                    }),
                    Err(e) => st.status_err = Some(e),
                }
            }

            if let Some(err) = &st.status_err {
                ui.add_space(4.0);
                ui.label(RichText::new(err).size(12.0).color(color(ui, Role::ErrorText)));
            } else if let Some(ok) = &st.status_ok {
                ui.add_space(4.0);
                ui.label(RichText::new(ok).size(12.0).color(color(ui, Role::SuccessMuted)));
            }

            ui.add_space(8.0);

            // TOP STUDIO TOOLBAR
            egui::Frame::new()
                .fill(color(ui, Role::FormCard))
                .stroke(Stroke::new(1.0, color(ui, Role::FormCardEdge)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        let pw_lbl = selected_pw
                            .as_ref()
                            .map(|p| if p.name.is_empty() { p.id.clone() } else { p.name.clone() })
                            .unwrap_or_else(|| st.name.clone());
                        egui::ComboBox::from_id_salt("fr-pw-top-selector")
                            .selected_text(RichText::new(pw_lbl).size(12.0).strong())
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                if paywalls.is_empty() {
                                    ui.label(RichText::new(t!("build-fullrevenue-pw-local-preview")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                }
                                for pw in &paywalls {
                                    let lbl = if pw.name.is_empty() { &pw.id } else { &pw.name };
                                    if ui
                                        .selectable_label(st.selected_paywall_id.as_deref() == Some(pw.id.as_str()), lbl)
                                        .clicked()
                                    {
                                        st.selected_paywall_id = Some(pw.id.clone());
                                        if let Some(tpl) = &pw.template {
                                            st.apply_template_state(tpl);
                                        }
                                    }
                                }
                            });

                        if let Some(pw) = &selected_pw {
                            let badge = if pw.is_published() {
                                t!("build-fullrevenue-published")
                            } else {
                                t!("build-fullrevenue-draft")
                            };
                            status_pill(ui, &badge, pw.is_published());
                        } else {
                            status_pill(ui, &t!("build-fullrevenue-preview-badge"), false);
                        }

                        // Offering & Locale
                        ui.label(RichText::new(t!("build-fullrevenue-pw-offering-short")).size(11.0).color(color(ui, Role::FormTextMuted)));
                        ui.add_sized([82.0, 24.0], egui::TextEdit::singleline(&mut st.offering_key).hint_text("default"));

                        egui::ComboBox::from_id_salt("fr-pw-locale")
                            .selected_text(RichText::new(&st.locale).size(11.5))
                            .width(66.0)
                            .show_ui(ui, |ui| {
                                for loc in ["en_US", "fr_FR", "es_ES", "de_DE"] {
                                    ui.selectable_value(&mut st.locale, loc.to_string(), loc);
                                }
                            });

                        ui.separator();

                        // FullApp Device + Zoom + Light/Dark + Auto-Align App Theme
                        let dev_out = draw_device_toolbar(ui, "fr-pw", &mut st.phone);
                        if dev_out.sync_app_theme || (dev_out.theme_mode_changed && st.phone.auto_theme) {
                            let refreshed = AppDesignTokens::from_project(&app.project, st.phone.dark);
                            st.sync_app_theme(&refreshed);
                        }

                        ui.separator();

                        // Save Template State (PUT .../template)
                        if ui
                            .add_enabled(
                                !busy && selected_pw.is_some(),
                                egui::Button::new(RichText::new(t!("build-fullrevenue-pw-save-sync")).size(11.5))
                                    .min_size(vec2(86.0, 26.0)),
                            )
                            .clicked()
                        {
                            if let Some(pw) = &selected_pw {
                                match connection_creds(app) {
                                    Ok((base, pid, sk)) => {
                                        let pwid = pw.id.clone();
                                        let tpl_state = st.to_template_state();
                                        spawn(&ctx, &mut st, move || {
                                            fr::put_paywall_template(&base, &pid, &pwid, &sk, tpl_state)?;
                                            Ok(PaywallJob::TemplateSaved)
                                        });
                                    }
                                    Err(e) => st.status_err = Some(e),
                                }
                            }
                        }

                        // Auto-Create / Publish Live
                        if ui
                            .add_enabled(
                                !busy,
                                egui::Button::new(
                                    RichText::new(t!("build-fullrevenue-pw-btn-autocreate"))
                                        .size(11.5)
                                        .strong()
                                        .color(color(ui, Role::BgWindow)),
                                )
                                .fill(color(ui, Role::FormAccent))
                                .min_size(vec2(138.0, 26.0)),
                            )
                            .clicked()
                        {
                            match connection_creds(app) {
                                Ok((base, pid, sk)) => {
                                    let req = st.build_auto_request(&tokens, None);
                                    spawn(&ctx, &mut st, move || {
                                        let res = fr::auto_create_paywall(&base, &pid, &sk, &req)?;
                                        Ok(PaywallJob::AutoCreated(res))
                                    });
                                }
                                Err(e) => st.status_err = Some(e),
                            }
                        }

                        // Insert NativePaywall on Page
                        if ui
                            .add(
                                egui::Button::new(RichText::new(t!("build-fullrevenue-pw-add-widget")).size(11.5))
                                    .min_size(vec2(150.0, 26.0)),
                            )
                            .clicked()
                        {
                            let page_name = insert_native_paywall_widget(app, &offering_for_widget);
                            st.status_err = None;
                            st.status_ok = Some(t!(
                                "build-fullrevenue-pw-widget-added",
                                page = page_name.as_str(),
                                offering = offering_for_widget.as_str()
                            ));
                        }
                    });
                });

            ui.add_space(10.0);

            // 3-COLUMN PAYWALL STUDIO
            let total_w = ui.available_width();
            let total_h = ui.available_height().max(460.0);
            let left_w = (total_w * 0.27).clamp(270.0, 340.0);
            let right_w = (total_w * 0.29).clamp(290.0, 410.0);
            let center_w = (total_w - left_w - right_w - 20.0).max(300.0);

            let pw_accent = parse_hex_color(&st.accent_color, tokens.primary);
            let pw_bg = parse_hex_color(&st.background_color, tokens.primary_background);
            let pw_surface = parse_hex_color(&st.surface_color, tokens.secondary_background);
            let pw_text = parse_hex_color(&st.text_color, tokens.primary_text);
            let pw_muted = parse_hex_color(&st.muted_text_color, tokens.secondary_text);
            let pw_rad = st.corner_radius.clamp(0.0, 24.0);
            let fs = st.font_scale.clamp(0.8, 1.3);

            ui.horizontal_top(|ui| {
                // =============================================================
                // LEFT PANEL: Templates (10) | Sections (D&D) | Live & Catalog
                // =============================================================
                ui.allocate_ui_with_layout(
                    vec2(left_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        card_frame(ui).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_min_height((total_h - 32.0).max(200.0));

                            ui.horizontal_wrapped(|ui| {
                                for (tab, lbl) in [
                                    (LeftTab::Templates, t!("build-fullrevenue-pw-tab-templates", count = templates.len())),
                                    (LeftTab::Sections, t!("build-fullrevenue-pw-tab-sections")),
                                    (LeftTab::Catalog, t!("build-fullrevenue-pw-tab-catalog")),
                                ] {
                                    if ui
                                        .selectable_label(st.left_tab == tab, RichText::new(lbl).size(12.0).strong())
                                        .clicked()
                                    {
                                        st.left_tab = tab;
                                    }
                                }
                            });
                            ui.separator();
                            ui.add_space(6.0);

                            ScrollArea::vertical().id_salt("fr-pw-left-scroll").show(ui, |ui| {
                                match st.left_tab {
                                    LeftTab::Templates => {
                                        for tpl in &templates {
                                            let is_sel = st.selected_template_id == tpl.id;
                                            let fill = if is_sel {
                                                color(ui, Role::FormAccent).gamma_multiply(0.15)
                                            } else {
                                                color(ui, Role::BgWindow)
                                            };
                                            let edge = if is_sel {
                                                color(ui, Role::FormAccent)
                                            } else {
                                                color(ui, Role::FormCardEdge)
                                            };

                                            let mut use_and_publish = false;
                                            let resp = egui::Frame::new()
                                                .fill(fill)
                                                .stroke(Stroke::new(if is_sel { 1.5 } else { 1.0 }, edge))
                                                .corner_radius(CornerRadius::same(9))
                                                .inner_margin(Margin::same(9))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal_top(|ui| {
                                                        draw_template_mini_preview(ui, &tpl.id, pw_accent, pw_bg, pw_surface, pw_text);
                                                        ui.add_space(4.0);
                                                        ui.vertical(|ui| {
                                                            ui.label(RichText::new(&tpl.name).size(12.5).strong().color(color(ui, Role::FormText)));
                                                            if let Some(ev) = &tpl.evidence {
                                                                ui.label(RichText::new(ev).size(10.5).strong().color(color(ui, Role::SuccessMuted)));
                                                            }
                                                            ui.label(RichText::new(&tpl.description).size(10.5).color(color(ui, Role::FormTextMuted)));
                                                            if !tpl.tags.is_empty() {
                                                                ui.add_space(3.0);
                                                                ui.horizontal_wrapped(|ui| {
                                                                    for tag in tpl.tags.iter().take(3) {
                                                                        egui::Frame::new()
                                                                            .fill(color(ui, Role::FormHover))
                                                                            .corner_radius(CornerRadius::same(4))
                                                                            .inner_margin(Margin::symmetric(5, 1))
                                                                            .show(ui, |ui| {
                                                                                ui.label(RichText::new(tag).size(9.5).color(color(ui, Role::FormTextMuted)));
                                                                            });
                                                                    }
                                                                });
                                                            }
                                                            ui.add_space(4.0);
                                                            if ui
                                                                .add_enabled(
                                                                    !busy,
                                                                    egui::Button::new(
                                                                        RichText::new(t!("build-fullrevenue-pw-use-publish"))
                                                                            .size(10.5)
                                                                            .strong()
                                                                            .color(color(ui, Role::FormAccent)),
                                                                    )
                                                                    .fill(color(ui, Role::FormAccent).gamma_multiply(0.12))
                                                                    .min_size(vec2(106.0, 22.0)),
                                                                )
                                                                .clicked()
                                                            {
                                                                use_and_publish = true;
                                                            }
                                                        });
                                                    });
                                                })
                                                .response
                                                .interact(Sense::click());

                                            if resp.clicked() || use_and_publish {
                                                st.apply_template_preset(&tpl.id, &tokens);
                                            }
                                            if use_and_publish {
                                                match connection_creds(app) {
                                                    Ok((base, pid, sk)) => {
                                                        let req = st.build_auto_request(&tokens, Some(true));
                                                        spawn(&ctx, &mut st, move || {
                                                            let res = fr::auto_create_paywall(&base, &pid, &sk, &req)?;
                                                            Ok(PaywallJob::AutoCreated(res))
                                                        });
                                                    }
                                                    Err(e) => st.status_err = Some(e),
                                                }
                                            }
                                            ui.add_space(7.0);
                                        }
                                    }

                                    LeftTab::Sections => {
                                        ui.horizontal(|ui| {
                                            ui.menu_button(
                                                RichText::new(t!("build-fullrevenue-pw-add-section"))
                                                    .size(11.5)
                                                    .strong()
                                                    .color(color(ui, Role::FormAccent)),
                                                |ui| {
                                                    for kind in SectionKind::ALL {
                                                        if ui.button(format!("{}  {}", kind.icon(), kind.label())).clicked() {
                                                            if let Some(sec) = st.sections.iter_mut().find(|s| s.kind == kind) {
                                                                sec.visible = true;
                                                            } else {
                                                                st.sections.push(PaywallSection { kind, visible: true });
                                                            }
                                                            st.selected_section = Some(kind);
                                                            ui.close();
                                                        }
                                                    }
                                                },
                                            );
                                            if ui.small_button(t!("build-fullrevenue-pw-reset-layout")).clicked() {
                                                let tid = st.selected_template_id.clone();
                                                st.apply_template_preset(&tid, &tokens);
                                            }
                                        });
                                        ui.add_space(8.0);

                                        // Drag & Drop Reorderable Sections List
                                        let drag_key = Id::new(DRAG_SECTION_ID);
                                        let mut dragging: Option<usize> = ctx.data(|d| d.get_temp::<usize>(drag_key));
                                        let pointer = ui.input(|i| i.pointer.interact_pos());
                                        let mut hovered: Option<usize> = None;

                                        let count = st.sections.len();
                                        for idx in 0..count {
                                            let kind = st.sections[idx].kind;
                                            let is_sel = st.selected_section == Some(kind);
                                            let resp = egui::Frame::new()
                                                .fill(if is_sel {
                                                    color(ui, Role::FormAccent).gamma_multiply(0.15)
                                                } else {
                                                    color(ui, Role::BgWindow)
                                                })
                                                .stroke(Stroke::new(
                                                    1.0,
                                                    if is_sel { color(ui, Role::FormAccent) } else { color(ui, Role::FormCardEdge) },
                                                ))
                                                .corner_radius(CornerRadius::same(7))
                                                .inner_margin(Margin::symmetric(8, 6))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal(|ui| {
                                                        let grip = ui.add(
                                                            egui::Label::new(RichText::new("⋮⋮").size(13.0).color(color(ui, Role::FormTextMuted)))
                                                                .sense(Sense::click_and_drag()),
                                                        );
                                                        if grip.drag_started() {
                                                            dragging = Some(idx);
                                                            ctx.data_mut(|d| d.insert_temp(drag_key, idx));
                                                        }
                                                        if grip.hovered() {
                                                            ctx.set_cursor_icon(egui::CursorIcon::Grab);
                                                        }
                                                        ui.checkbox(&mut st.sections[idx].visible, "");
                                                        ui.label(RichText::new(kind.icon()).size(12.5).color(color(ui, Role::FormAccent)));
                                                        ui.label(
                                                            RichText::new(kind.label())
                                                                .size(12.0)
                                                                .color(if st.sections[idx].visible {
                                                                    color(ui, Role::FormText)
                                                                } else {
                                                                    color(ui, Role::FormTextMuted)
                                                                }),
                                                        );
                                                    });
                                                });
                                            let rect = resp.response.rect;
                                            if ui.interact(rect, Id::new(("fr-pw-sec-row", idx)), Sense::click()).clicked() {
                                                st.selected_section = Some(kind);
                                                st.inspector_tab = InspectorTab::Content;
                                            }
                                            if dragging.is_some() && pointer.is_some_and(|p| rect.contains(p)) {
                                                hovered = Some(idx);
                                                if dragging != Some(idx) {
                                                    ui.painter().hline(
                                                        rect.left()..=rect.right(),
                                                        rect.top(),
                                                        Stroke::new(2.5, color(ui, Role::BuildCanvasDropTarget)),
                                                    );
                                                }
                                            }
                                            ui.add_space(5.0);
                                        }

                                        if let Some(from) = dragging {
                                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                                            if ui.input(|i| i.pointer.any_released()) {
                                                if let Some(to) = hovered.filter(|&to| to != from && to < st.sections.len()) {
                                                    let item = st.sections.remove(from);
                                                    st.sections.insert(to, item);
                                                }
                                                ctx.data_mut(|d| d.remove::<usize>(drag_key));
                                            }
                                        }
                                    }

                                    LeftTab::Catalog => {
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-pw-live-list", count = paywalls.len()))
                                                .size(12.5)
                                                .strong()
                                                .color(color(ui, Role::FormText)),
                                        );
                                        ui.add_space(6.0);
                                        if paywalls.is_empty() {
                                            ui.label(RichText::new(t!("build-fullrevenue-pw-empty")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                        } else {
                                            for pw in &paywalls {
                                                let is_sel = st.selected_paywall_id.as_deref() == Some(pw.id.as_str());
                                                let resp = egui::Frame::new()
                                                    .fill(if is_sel { color(ui, Role::FormAccent).gamma_multiply(0.16) } else { color(ui, Role::BgWindow) })
                                                    .stroke(Stroke::new(1.0, if is_sel { color(ui, Role::FormAccent) } else { color(ui, Role::FormCardEdge) }))
                                                    .corner_radius(CornerRadius::same(8))
                                                    .inner_margin(Margin::same(8))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.horizontal(|ui| {
                                                            let display = if pw.name.is_empty() { pw.id.as_str() } else { pw.name.as_str() };
                                                            ui.label(RichText::new(display).size(12.5).strong().color(color(ui, Role::FormText)));
                                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                let badge = if pw.is_published() { t!("build-fullrevenue-published") } else { t!("build-fullrevenue-draft") };
                                                                status_pill(ui, &badge, pw.is_published());
                                                            });
                                                        });
                                                        ui.label(
                                                            RichText::new(format!("v{} · {}", pw.revision.max(1), pw.offering_id.as_deref().unwrap_or("default")))
                                                                .size(10.5)
                                                                .color(color(ui, Role::FormTextMuted)),
                                                        );
                                                    })
                                                    .response
                                                    .interact(Sense::click());
                                                if resp.clicked() {
                                                    st.selected_paywall_id = Some(pw.id.clone());
                                                    if let Some(tpl) = &pw.template {
                                                        st.apply_template_state(tpl);
                                                    } else if let Ok((base, pid, sk)) = connection_creds(app) {
                                                        let pwid = pw.id.clone();
                                                        spawn(&ctx, &mut st, move || {
                                                            let val = fr::get_paywall_template(&base, &pid, &pwid, &sk)?;
                                                            Ok(PaywallJob::TemplateLoaded(val))
                                                        });
                                                    }
                                                }
                                                ui.add_space(5.0);
                                            }
                                        }

                                        if let Some(pw) = &selected_pw {
                                            ui.add_space(4.0);
                                            ui.horizontal_wrapped(|ui| {
                                                let run_action = |act: &'static str, st: &mut PaywallState| match connection_creds(app) {
                                                    Ok((base, pid, sk)) => {
                                                        let pwid = pw.id.clone();
                                                        spawn(&ctx, st, move || {
                                                            if act == "delete" {
                                                                fr::delete_paywall(&base, &pid, &pwid, &sk)?;
                                                            } else {
                                                                fr::paywall_action(&base, &pid, &pwid, &sk, act)?;
                                                            }
                                                            let m = fr::fetch_manifest(&base, &pid, &sk)?;
                                                            Ok(PaywallJob::Mutated { action: act.into(), manifest: m })
                                                        });
                                                    }
                                                    Err(e) => st.status_err = Some(e),
                                                };
                                                if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-publish"))).clicked() {
                                                    run_action("publish", &mut st);
                                                }
                                                if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-unpublish"))).clicked() {
                                                    run_action("unpublish", &mut st);
                                                }
                                                if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-duplicate"))).clicked() {
                                                    run_action("duplicate", &mut st);
                                                }
                                                if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-delete"))).clicked() {
                                                    run_action("delete", &mut st);
                                                }
                                            });
                                        }

                                        ui.add_space(10.0);
                                        ui.separator();
                                        ui.add_space(6.0);
                                        ui.label(RichText::new(t!("build-fullrevenue-pw-catalog-summary")).size(12.5).strong().color(color(ui, Role::FormText)));
                                        ui.label(
                                            RichText::new(t!(
                                                "build-fullrevenue-pw-counts",
                                                offerings = offerings.len(),
                                                entitlements = entitlements.len()
                                            ))
                                            .size(11.5)
                                            .color(color(ui, Role::FormTextMuted)),
                                        );
                                        for off in &offerings {
                                            let pkgs = off.packages.iter().map(|p| p.lookup_key.as_str()).collect::<Vec<_>>().join(", ");
                                            let line = if pkgs.is_empty() {
                                                format!("• {} ({})", off.lookup_key, off.id)
                                            } else {
                                                format!("• {} — {}", off.lookup_key, pkgs)
                                            };
                                            ui.label(RichText::new(line).size(11.0).color(color(ui, Role::FormText)));
                                        }
                                        for ent in &entitlements {
                                            ui.label(RichText::new(format!("• {} ({})", ent.lookup_key, ent.display_name)).size(11.0).color(color(ui, Role::FormTextMuted)));
                                        }
                                    }
                                }
                            });
                        });
                    },
                );

                ui.add_space(10.0);

                // =============================================================
                // CENTER CANVAS: Real FullApp Phone Bezel + Interactive Paywall
                // =============================================================
                ui.allocate_ui_with_layout(
                    vec2(center_w, total_h),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        let drag_key = Id::new(DRAG_SECTION_ID);
                        let mut dragging: Option<usize> = ctx.data(|d| d.get_temp::<usize>(drag_key));
                        let pointer = ui.input(|i| i.pointer.interact_pos());
                        let mut drop_target: Option<usize> = None;

                        let sections_snapshot = st.sections.clone();
                        let tpl_id = st.selected_template_id.clone();

                        draw_studio_phone(
                            ui,
                            &st.phone,
                            pw_bg,
                            "fr-pw-phone",
                            vec2(center_w, total_h),
                            |ui, s| {
                                let sf = s * fs;
                                let r_px = (pw_rad * s).round() as u8;

                                // Top close '×' button row
                                ui.horizontal(|ui| {
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let (cr, _) = ui.allocate_exact_size(vec2(24.0 * s, 24.0 * s), Sense::click());
                                        ui.painter().circle_filled(cr.center(), 11.0 * s, pw_muted.gamma_multiply(0.18));
                                        ui.painter().text(cr.center(), Align2::CENTER_CENTER, "×", FontId::proportional(14.0 * s), pw_text);
                                    });
                                });

                                for (sec_idx, sec) in sections_snapshot.iter().enumerate() {
                                    if !sec.visible {
                                        continue;
                                    }
                                    let is_sel = st.selected_section == Some(sec.kind);
                                    let resp = egui::Frame::new()
                                        .stroke(if is_sel { Stroke::new(1.5, pw_accent) } else { Stroke::NONE })
                                        .corner_radius(CornerRadius::same((8.0 * s).round() as u8))
                                        .inner_margin(Margin::same(if is_sel { 3 } else { 1 }))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            if is_sel {
                                                let grip = ui.add(
                                                    egui::Label::new(
                                                        RichText::new(format!("⋮⋮ {}", sec.kind.label()))
                                                            .size(9.5)
                                                            .strong()
                                                            .color(pw_accent),
                                                    )
                                                    .sense(Sense::click_and_drag()),
                                                );
                                                if grip.drag_started() {
                                                    dragging = Some(sec_idx);
                                                    ctx.data_mut(|d| d.insert_temp(drag_key, sec_idx));
                                                }
                                            }

                                            match sec.kind {
                                                SectionKind::HeroBadge => {
                                                    ui.vertical_centered(|ui| {
                                                        if tpl_id == "video_hero" || tpl_id == "feature_hero" {
                                                            let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 72.0 * s), Sense::hover());
                                                            let p = ui.painter();
                                                            p.rect_filled(hr, CornerRadius::same(r_px), pw_accent.gamma_multiply(0.16));
                                                            p.rect_stroke(hr, CornerRadius::same(r_px), Stroke::new(1.0, pw_accent.gamma_multiply(0.35)), StrokeKind::Inside);
                                                            p.circle_filled(hr.center(), 18.0 * s, pw_accent);
                                                            p.text(
                                                                hr.center(),
                                                                Align2::CENTER_CENTER,
                                                                if tpl_id == "video_hero" { "▶" } else { "✦" },
                                                                FontId::proportional(15.0 * s),
                                                                contrast_ink(pw_accent),
                                                            );
                                                            ui.add_space(6.0 * s);
                                                        }
                                                        egui::Frame::new()
                                                            .fill(pw_accent.gamma_multiply(0.16))
                                                            .corner_radius(CornerRadius::same(99))
                                                            .inner_margin(Margin::symmetric((10.0 * s).round() as i8, (3.0 * s).round() as i8))
                                                            .show(ui, |ui| {
                                                                ui.label(RichText::new(&st.badge_text).size(10.0 * sf).strong().color(pw_accent));
                                                            });
                                                    });
                                                }
                                                SectionKind::Headline => {
                                                    ui.vertical_centered(|ui| {
                                                        ui.label(RichText::new(&st.headline).size(19.0 * sf).strong().color(pw_text));
                                                        if !st.subtitle.trim().is_empty() {
                                                            ui.add_space(3.0 * s);
                                                            ui.label(RichText::new(&st.subtitle).size(11.5 * sf).color(pw_muted));
                                                        }
                                                    });
                                                }
                                                SectionKind::TrialTimeline => {
                                                    egui::Frame::new()
                                                        .fill(pw_surface)
                                                        .corner_radius(CornerRadius::same(r_px))
                                                        .inner_margin(Margin::same((10.0 * s).round() as i8))
                                                        .show(ui, |ui| {
                                                            ui.set_width(ui.available_width());
                                                            for (i, (day, desc)) in st.timeline_steps.iter().enumerate() {
                                                                ui.horizontal_top(|ui| {
                                                                    let (dot_r, _) = ui.allocate_exact_size(vec2(18.0 * s, 26.0 * s), Sense::hover());
                                                                    let c = pos2(dot_r.center().x, dot_r.top() + 8.0 * s);
                                                                    ui.painter().circle_filled(c, 6.0 * s, if i == 0 { pw_accent } else { pw_accent.gamma_multiply(0.45) });
                                                                    if i < 2 {
                                                                        ui.painter().line_segment(
                                                                            [pos2(c.x, c.y + 6.0 * s), pos2(c.x, dot_r.bottom() + 4.0 * s)],
                                                                            Stroke::new(2.0 * s, pw_accent.gamma_multiply(0.35)),
                                                                        );
                                                                    }
                                                                    ui.vertical(|ui| {
                                                                        ui.label(RichText::new(day).size(12.0 * sf).strong().color(pw_text));
                                                                        ui.label(RichText::new(desc).size(10.5 * sf).color(pw_muted));
                                                                    });
                                                                });
                                                                if i < 2 {
                                                                    ui.add_space(4.0 * s);
                                                                }
                                                            }
                                                        });
                                                }
                                                SectionKind::Benefits => {
                                                    if tpl_id == "comparison_table" {
                                                        egui::Frame::new()
                                                            .fill(pw_surface)
                                                            .corner_radius(CornerRadius::same(r_px))
                                                            .inner_margin(Margin::same((8.0 * s).round() as i8))
                                                            .show(ui, |ui| {
                                                                ui.set_width(ui.available_width());
                                                                ui.horizontal(|ui| {
                                                                    ui.label(RichText::new("Feature").size(10.5 * sf).strong().color(pw_muted));
                                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                        ui.label(RichText::new("Pro").size(10.5 * sf).strong().color(pw_accent));
                                                                        ui.add_space(10.0 * s);
                                                                        ui.label(RichText::new("Free").size(10.5 * sf).color(pw_muted));
                                                                    });
                                                                });
                                                                ui.separator();
                                                                for b in &st.benefits {
                                                                    ui.horizontal(|ui| {
                                                                        ui.label(RichText::new(b).size(10.5 * sf).color(pw_text));
                                                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                            ui.label(RichText::new("✓").size(11.5 * sf).strong().color(pw_accent));
                                                                            ui.add_space(16.0 * s);
                                                                            ui.label(RichText::new("—").size(11.0 * sf).color(pw_muted));
                                                                        });
                                                                    });
                                                                }
                                                            });
                                                    } else if tpl_id == "carousel_value" {
                                                        ui.horizontal_wrapped(|ui| {
                                                            for b in st.benefits.iter().take(3) {
                                                                egui::Frame::new()
                                                                    .fill(pw_surface)
                                                                    .stroke(Stroke::new(1.0, pw_accent.gamma_multiply(0.28)))
                                                                    .corner_radius(CornerRadius::same(r_px))
                                                                    .inner_margin(Margin::symmetric((8.0 * s).round() as i8, (6.0 * s).round() as i8))
                                                                    .show(ui, |ui| {
                                                                        ui.label(RichText::new(format!("✦ {b}")).size(10.5 * sf).color(pw_text));
                                                                    });
                                                            }
                                                        });
                                                    } else {
                                                        for b in &st.benefits {
                                                            ui.horizontal(|ui| {
                                                                ui.label(RichText::new("✓").size(12.5 * sf).strong().color(pw_accent));
                                                                ui.label(RichText::new(b).size(11.5 * sf).color(pw_text));
                                                            });
                                                            ui.add_space(3.0 * s);
                                                        }
                                                    }
                                                }
                                                SectionKind::SocialProof => {
                                                    egui::Frame::new()
                                                        .fill(pw_surface)
                                                        .stroke(Stroke::new(1.0, pw_accent.gamma_multiply(0.3)))
                                                        .corner_radius(CornerRadius::same(r_px))
                                                        .inner_margin(Margin::same((9.0 * s).round() as i8))
                                                        .show(ui, |ui| {
                                                            ui.set_width(ui.available_width());
                                                            ui.label(RichText::new(&st.social_rating).size(11.0 * sf).strong().color(pw_accent));
                                                            ui.add_space(2.0 * s);
                                                            ui.label(RichText::new(&st.social_quote).size(11.0 * sf).italics().color(pw_text));
                                                        });
                                                }
                                                SectionKind::Countdown => {
                                                    egui::Frame::new()
                                                        .fill(pw_accent)
                                                        .corner_radius(CornerRadius::same(r_px))
                                                        .inner_margin(Margin::symmetric((10.0 * s).round() as i8, (6.0 * s).round() as i8))
                                                        .show(ui, |ui| {
                                                            ui.set_width(ui.available_width());
                                                            ui.vertical_centered(|ui| {
                                                                ui.label(RichText::new(&st.countdown_text).size(11.0 * sf).strong().color(contrast_ink(pw_accent)));
                                                            });
                                                        });
                                                }
                                                SectionKind::Packages => {
                                                    let mut plans = vec![
                                                        (0usize, st.annual_label.clone(), st.annual_price.clone(), st.annual_sub.clone()),
                                                        (1usize, st.monthly_label.clone(), st.monthly_price.clone(), st.monthly_sub.clone()),
                                                    ];
                                                    if tpl_id == "multi_tier" {
                                                        plans.push((2, "Ultra Team".into(), "$99.99 / yr".into(), "Unlimited seats + API".into()));
                                                    }
                                                    for (pi, name, price, sub) in plans {
                                                        let active = st.selected_plan == pi;
                                                        let card_resp = egui::Frame::new()
                                                            .fill(if active { pw_accent.gamma_multiply(0.14) } else { pw_surface })
                                                            .stroke(Stroke::new(
                                                                if active { 1.8 } else { 1.0 },
                                                                if active { pw_accent } else { pw_muted.gamma_multiply(0.28) },
                                                            ))
                                                            .corner_radius(CornerRadius::same(r_px))
                                                            .inner_margin(Margin::symmetric((10.0 * s).round() as i8, (9.0 * s).round() as i8))
                                                            .show(ui, |ui| {
                                                                ui.set_width(ui.available_width());
                                                                ui.horizontal(|ui| {
                                                                    ui.label(
                                                                        RichText::new(if active { "●" } else { "○" })
                                                                            .size(13.0 * sf)
                                                                            .color(if active { pw_accent } else { pw_muted }),
                                                                    );
                                                                    ui.vertical(|ui| {
                                                                        ui.label(RichText::new(&name).size(12.5 * sf).strong().color(pw_text));
                                                                        ui.label(RichText::new(&sub).size(10.0 * sf).color(pw_muted));
                                                                    });
                                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                        ui.label(
                                                                            RichText::new(&price)
                                                                                .size(12.5 * sf)
                                                                                .strong()
                                                                                .color(if active { pw_accent } else { pw_text }),
                                                                        );
                                                                    });
                                                                });
                                                            })
                                                            .response
                                                            .interact(Sense::click());
                                                        if card_resp.clicked() {
                                                            st.selected_plan = pi;
                                                        }
                                                        ui.add_space(6.0 * s);
                                                    }
                                                }
                                                SectionKind::PrimaryCta => {
                                                    let cta_lbl = match st.selected_plan {
                                                        0 => st.cta_annual.as_str(),
                                                        1 => st.cta_monthly.as_str(),
                                                        _ => "Unlock Ultra Plan",
                                                    };
                                                    egui::Frame::new()
                                                        .fill(pw_accent)
                                                        .corner_radius(CornerRadius::same(r_px))
                                                        .inner_margin(Margin::symmetric((14.0 * s).round() as i8, (11.0 * s).round() as i8))
                                                        .show(ui, |ui| {
                                                            ui.set_width(ui.available_width());
                                                            ui.vertical_centered(|ui| {
                                                                ui.label(RichText::new(cta_lbl).size(13.5 * sf).strong().color(contrast_ink(pw_accent)));
                                                            });
                                                        });
                                                }
                                                SectionKind::LegalFooter => {
                                                    ui.vertical_centered(|ui| {
                                                        ui.label(
                                                            RichText::new(t!("build-fullrevenue-pw-preview-footer"))
                                                                .size(9.5 * sf)
                                                                .color(pw_muted),
                                                        );
                                                    });
                                                }
                                            }
                                        });

                                    let srect = resp.response.rect;
                                    if sec.kind != SectionKind::Packages {
                                        if ui.interact(srect, Id::new(("fr-pw-sec-hit", sec_idx)), Sense::click()).clicked() {
                                            st.selected_section = Some(sec.kind);
                                            st.inspector_tab = InspectorTab::Content;
                                        }
                                    }
                                    if dragging.is_some() && pointer.is_some_and(|p| srect.contains(p)) {
                                        drop_target = Some(sec_idx);
                                        if dragging != Some(sec_idx) {
                                            ui.painter().hline(
                                                srect.left()..=srect.right(),
                                                srect.top(),
                                                Stroke::new(2.5, color(ui, Role::BuildCanvasDropTarget)),
                                            );
                                        }
                                    }
                                    ui.add_space(8.0 * s);
                                }
                            },
                        );

                        if let Some(from) = dragging {
                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                            if ui.input(|i| i.pointer.any_released()) {
                                if let Some(to) = drop_target.filter(|&to| to != from && to < st.sections.len()) {
                                    let item = st.sections.remove(from);
                                    st.sections.insert(to, item);
                                }
                                ctx.data_mut(|d| d.remove::<usize>(drag_key));
                            }
                        }
                    },
                );

                ui.add_space(10.0);

                // =============================================================
                // RIGHT INSPECTOR: Content | Design & Auto-Theme | Catalog & Publish
                // =============================================================
                ui.allocate_ui_with_layout(
                    vec2(right_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        card_frame(ui).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_min_height((total_h - 32.0).max(200.0));

                            ui.horizontal_wrapped(|ui| {
                                for (tab, lbl) in [
                                    (InspectorTab::Content, t!("build-fullrevenue-pw-insp-content")),
                                    (InspectorTab::Design, t!("build-fullrevenue-pw-insp-design")),
                                    (InspectorTab::Publish, t!("build-fullrevenue-pw-insp-publish")),
                                ] {
                                    if ui
                                        .selectable_label(st.inspector_tab == tab, RichText::new(lbl).size(12.0).strong())
                                        .clicked()
                                    {
                                        st.inspector_tab = tab;
                                    }
                                }
                            });
                            ui.separator();
                            ui.add_space(8.0);

                            ScrollArea::vertical().id_salt("fr-pw-right-scroll").show(ui, |ui| {
                                let field = |ui: &mut Ui, label: String, val: &mut String, hint: &str| {
                                    ui.label(RichText::new(label).size(11.0).color(color(ui, Role::FormTextMuted)));
                                    ui.add_sized([ui.available_width(), 26.0], egui::TextEdit::singleline(val).hint_text(hint));
                                    ui.add_space(5.0);
                                };

                                match st.inspector_tab {
                                    InspectorTab::Content => {
                                        field(ui, t!("build-fullrevenue-pw-badge-label"), &mut st.badge_text, "7-DAY FREE TRIAL");
                                        field(ui, t!("build-fullrevenue-pw-headline-label"), &mut st.headline, "Unlock Pro Access");
                                        ui.label(RichText::new(t!("build-fullrevenue-pw-subtitle-label")).size(11.0).color(color(ui, Role::FormTextMuted)));
                                        ui.add_sized([ui.available_width(), 44.0], egui::TextEdit::multiline(&mut st.subtitle));
                                        ui.add_space(6.0);

                                        field(ui, t!("build-fullrevenue-pw-cta-annual"), &mut st.cta_annual, "Start Free Trial");
                                        field(ui, t!("build-fullrevenue-pw-cta-monthly"), &mut st.cta_monthly, "Continue with Monthly");

                                        // Benefits list editor
                                        ui.separator();
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(t!("build-fullrevenue-pw-sec-benefits")).size(12.0).strong().color(color(ui, Role::FormText)));
                                        let mut del_b: Option<usize> = None;
                                        let blen = st.benefits.len();
                                        for (i, b) in st.benefits.iter_mut().enumerate() {
                                            ui.horizontal(|ui| {
                                                ui.add_sized([(ui.available_width() - 28.0).max(80.0), 24.0], egui::TextEdit::singleline(b));
                                                if blen > 1 && ui.small_button("×").clicked() {
                                                    del_b = Some(i);
                                                }
                                            });
                                            ui.add_space(3.0);
                                        }
                                        if let Some(i) = del_b {
                                            st.benefits.remove(i);
                                        }
                                        if ui.small_button(t!("build-fullrevenue-pw-add-benefit")).clicked() {
                                            st.benefits.push("New Pro perk".into());
                                        }

                                        // Plans preview labels
                                        ui.add_space(6.0);
                                        ui.separator();
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(t!("build-fullrevenue-pw-sec-packages")).size(12.0).strong().color(color(ui, Role::FormText)));
                                        ui.horizontal(|ui| {
                                            ui.add_sized([110.0, 24.0], egui::TextEdit::singleline(&mut st.annual_label));
                                            ui.add_sized([90.0, 24.0], egui::TextEdit::singleline(&mut st.annual_price));
                                        });
                                        ui.add_sized([ui.available_width(), 24.0], egui::TextEdit::singleline(&mut st.annual_sub));
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.add_sized([110.0, 24.0], egui::TextEdit::singleline(&mut st.monthly_label));
                                            ui.add_sized([90.0, 24.0], egui::TextEdit::singleline(&mut st.monthly_price));
                                        });
                                        ui.add_sized([ui.available_width(), 24.0], egui::TextEdit::singleline(&mut st.monthly_sub));

                                        ui.add_space(6.0);
                                        field(ui, t!("build-fullrevenue-pw-field-terms"), &mut st.terms_url, &t!("build-fullrevenue-url-hint"));
                                        field(ui, t!("build-fullrevenue-pw-field-privacy"), &mut st.privacy_url, &t!("build-fullrevenue-url-hint"));
                                    }

                                    InspectorTab::Design => {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(t!("build-fullrevenue-sync-app-theme"))
                                                        .size(12.0)
                                                        .strong()
                                                        .color(color(ui, Role::BgWindow)),
                                                )
                                                .fill(color(ui, Role::FormAccent))
                                                .corner_radius(CornerRadius::same(7))
                                                .min_size(vec2(ui.available_width(), 30.0)),
                                            )
                                            .clicked()
                                        {
                                            st.phone.auto_theme = true;
                                            st.sync_app_theme(&tokens);
                                        }
                                        ui.add_space(6.0);
                                        ui.checkbox(&mut st.phone.auto_theme, t!("build-fullrevenue-auto-align-desc"));
                                        ui.add_space(8.0);

                                        let mut manual = false;
                                        manual |= color_picker_row(ui, "pw-acc", &t!("build-fullrevenue-pw-field-accent"), &mut st.accent_color, tokens.primary);
                                        ui.add_space(4.0);
                                        manual |= color_picker_row(ui, "pw-bg", &t!("build-fullrevenue-pw-field-bg"), &mut st.background_color, tokens.primary_background);
                                        ui.add_space(4.0);
                                        manual |= color_picker_row(ui, "pw-surf", &t!("build-fullrevenue-color-surface"), &mut st.surface_color, tokens.secondary_background);
                                        ui.add_space(4.0);
                                        manual |= color_picker_row(ui, "pw-txt", &t!("build-fullrevenue-pw-field-text"), &mut st.text_color, tokens.primary_text);
                                        ui.add_space(4.0);
                                        manual |= color_picker_row(ui, "pw-mut", &t!("build-fullrevenue-color-muted"), &mut st.muted_text_color, tokens.secondary_text);
                                        if manual {
                                            st.phone.auto_theme = false;
                                        }

                                        ui.add_space(10.0);
                                        ui.add(
                                            egui::Slider::new(&mut st.corner_radius, 0.0..=24.0)
                                                .text(t!("build-fullrevenue-corner-radius")),
                                        );
                                        ui.add_space(4.0);
                                        ui.add(
                                            egui::Slider::new(&mut st.font_scale, 0.85..=1.25)
                                                .text(t!("build-fullrevenue-font-scale")),
                                        );
                                    }

                                    InspectorTab::Publish => {
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-pw-autocreate-title"))
                                                .size(13.0)
                                                .strong()
                                                .color(color(ui, Role::FormText)),
                                        );
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-pw-autocreate-help"))
                                                .size(11.0)
                                                .color(color(ui, Role::FormTextMuted)),
                                        );
                                        ui.add_space(8.0);

                                        field(ui, t!("build-fullrevenue-pw-field-name"), &mut st.name, &t!("build-fullrevenue-pw-field-name-hint"));
                                        field(ui, t!("build-fullrevenue-pw-field-offering"), &mut st.offering_key, &t!("build-fullrevenue-pw-field-offering-hint"));
                                        field(ui, t!("build-fullrevenue-pw-field-entitlement"), &mut st.entitlement_key, &t!("build-fullrevenue-pw-field-entitlement-hint"));
                                        field(ui, t!("build-fullrevenue-pw-field-app-name"), &mut st.app_name, &t!("build-fullrevenue-pw-field-app-name-hint"));

                                        ui.checkbox(&mut st.publish, t!("build-fullrevenue-publish-now"));
                                        ui.checkbox(&mut st.replace_existing, t!("build-fullrevenue-replace-existing"));
                                        ui.add_space(8.0);

                                        if ui
                                            .add_enabled(
                                                !busy,
                                                egui::Button::new(
                                                    RichText::new(t!("build-fullrevenue-pw-btn-autocreate"))
                                                        .size(12.5)
                                                        .strong()
                                                        .color(color(ui, Role::BgWindow)),
                                                )
                                                .fill(color(ui, Role::FormAccent))
                                                .corner_radius(CornerRadius::same(8))
                                                .min_size(vec2(ui.available_width(), 32.0)),
                                            )
                                            .clicked()
                                        {
                                            match connection_creds(app) {
                                                Ok((base, pid, sk)) => {
                                                    let req = st.build_auto_request(&tokens, None);
                                                    spawn(&ctx, &mut st, move || {
                                                        let res = fr::auto_create_paywall(&base, &pid, &sk, &req)?;
                                                        Ok(PaywallJob::AutoCreated(res))
                                                    });
                                                }
                                                Err(e) => st.status_err = Some(e),
                                            }
                                        }

                                        ui.add_space(8.0);
                                        if ui
                                            .add(
                                                egui::Button::new(RichText::new(t!("build-fullrevenue-pw-add-widget")).size(12.0).strong())
                                                    .corner_radius(CornerRadius::same(8))
                                                    .min_size(vec2(ui.available_width(), 30.0)),
                                            )
                                            .clicked()
                                        {
                                            let page_name = insert_native_paywall_widget(app, &offering_for_widget);
                                            st.status_err = None;
                                            st.status_ok = Some(t!(
                                                "build-fullrevenue-pw-widget-added",
                                                page = page_name.as_str(),
                                                offering = offering_for_widget.as_str()
                                            ));
                                        }
                                    }
                                }
                            });
                        });
                    },
                );
            });
        });

    ctx.data_mut(|d| d.insert_temp(Id::new(STATE_ID), st));
}
