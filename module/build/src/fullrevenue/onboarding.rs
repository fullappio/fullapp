use super::{
    card_frame, color_picker_row, connection_creds, contrast_ink, draw_device_toolbar,
    draw_header, draw_studio_phone, parse_hex_color, status_pill, AppDesignTokens,
    StudioPhoneConfig,
};
use crate::core::model::Action;
use crate::setting::integration::payment::fullrevenue as fr;
use crate::studio::FlowApp;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Id, Margin, Rect, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, Ui,
};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
enum OnboardingJob {
    Synced(fr::ProjectManifest),
    AutoCreated(fr::AutoOnboardingResult),
    Loaded {
        detail: fr::OnboardingDetail,
        analytics: Option<fr::OnboardingAnalytics>,
    },
    Saved {
        detail: fr::OnboardingDetail,
        manifest: fr::ProjectManifest,
    },
    Mutated {
        action: String,
        manifest: fr::ProjectManifest,
    },
}

type JobSlot = Arc<Mutex<Option<Result<OnboardingJob, String>>>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum LeftPanelTab {
    Screens,
    Blocks,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CanvasMode {
    Edit,
    Preview,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InspectorTab {
    Element,
    Screen,
    Theme,
    Analytics,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenKind {
    Welcome,
    QuizSingle,
    QuizMulti,
    InputSlider,
    Loader,
    Permission,
    SocialProof,
    PaywallHandoff,
}

impl ScreenKind {
    const ALL: [Self; 8] = [
        Self::Welcome,
        Self::QuizSingle,
        Self::QuizMulti,
        Self::InputSlider,
        Self::Loader,
        Self::Permission,
        Self::SocialProof,
        Self::PaywallHandoff,
    ];

    fn code(self) -> &'static str {
        match self {
            Self::Welcome => "welcome",
            Self::QuizSingle => "quiz_single",
            Self::QuizMulti => "quiz_multi",
            Self::InputSlider => "input_slider",
            Self::Loader => "loader",
            Self::Permission => "permission",
            Self::SocialProof => "social_proof",
            Self::PaywallHandoff => "paywall_handoff",
        }
    }

    fn from_code(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "welcome" | "intro" => Self::Welcome,
            "quiz" | "quiz_single" | "single_choice" => Self::QuizSingle,
            "quiz_multi" | "multi_choice" => Self::QuizMulti,
            "slider" | "input" | "input_slider" => Self::InputSlider,
            "loader" | "progress" | "plan_builder" => Self::Loader,
            "permission" | "notifications" => Self::Permission,
            "social_proof" | "testimonial" => Self::SocialProof,
            "paywall" | "paywall_handoff" | "handoff" => Self::PaywallHandoff,
            _ => Self::QuizSingle,
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Welcome => "✦",
            Self::QuizSingle => "◉",
            Self::QuizMulti => "☑",
            Self::InputSlider => "sliders",
            Self::Loader => "◌",
            Self::Permission => "🔔",
            Self::SocialProof => "★",
            Self::PaywallHandoff => "💎",
        }
    }

    fn badge_icon(self) -> &'static str {
        match self {
            Self::InputSlider => "≡",
            other => other.icon(),
        }
    }

    fn label(self) -> String {
        match self {
            Self::Welcome => t!("build-fullrevenue-onb-kind-welcome"),
            Self::QuizSingle => t!("build-fullrevenue-onb-kind-quiz-single"),
            Self::QuizMulti => t!("build-fullrevenue-onb-kind-quiz-multi"),
            Self::InputSlider => t!("build-fullrevenue-onb-kind-slider"),
            Self::Loader => t!("build-fullrevenue-onb-kind-loader"),
            Self::Permission => t!("build-fullrevenue-onb-kind-permission"),
            Self::SocialProof => t!("build-fullrevenue-onb-kind-social"),
            Self::PaywallHandoff => t!("build-fullrevenue-onb-kind-paywall"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Heading,
    Subtitle,
    Image,
    SingleChoice,
    MultiChoice,
    TextInput,
    Slider,
    Checklist,
    Testimonial,
    Loader,
    PermissionPrompt,
    Spacer,
}

impl BlockKind {
    const ALL: [Self; 12] = [
        Self::Heading,
        Self::Subtitle,
        Self::Image,
        Self::SingleChoice,
        Self::MultiChoice,
        Self::TextInput,
        Self::Slider,
        Self::Checklist,
        Self::Testimonial,
        Self::Loader,
        Self::PermissionPrompt,
        Self::Spacer,
    ];

    fn code(self) -> &'static str {
        match self {
            Self::Heading => "heading",
            Self::Subtitle => "subtitle",
            Self::Image => "image",
            Self::SingleChoice => "single_choice",
            Self::MultiChoice => "multi_choice",
            Self::TextInput => "text_input",
            Self::Slider => "slider",
            Self::Checklist => "checklist",
            Self::Testimonial => "testimonial",
            Self::Loader => "loader",
            Self::PermissionPrompt => "permission_prompt",
            Self::Spacer => "spacer",
        }
    }

    fn from_code(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "heading" | "title" => Self::Heading,
            "subtitle" | "text" | "body" => Self::Subtitle,
            "image" | "media" => Self::Image,
            "single_choice" | "quiz" | "options" => Self::SingleChoice,
            "multi_choice" | "multiselect" => Self::MultiChoice,
            "text_input" | "input" => Self::TextInput,
            "slider" | "range" => Self::Slider,
            "checklist" | "bullets" => Self::Checklist,
            "testimonial" | "review" | "social_proof" => Self::Testimonial,
            "loader" | "progress" => Self::Loader,
            "permission" | "permission_prompt" => Self::PermissionPrompt,
            "spacer" => Self::Spacer,
            _ => Self::Subtitle,
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Heading => "H",
            Self::Subtitle => "T",
            Self::Image => "▣",
            Self::SingleChoice => "◉",
            Self::MultiChoice => "☑",
            Self::TextInput => "✎",
            Self::Slider => "━",
            Self::Checklist => "✓",
            Self::Testimonial => "★",
            Self::Loader => "◌",
            Self::PermissionPrompt => "🔔",
            Self::Spacer => "↕",
        }
    }

    fn label(self) -> String {
        match self {
            Self::Heading => t!("build-fullrevenue-onb-blk-heading"),
            Self::Subtitle => t!("build-fullrevenue-onb-blk-subtitle"),
            Self::Image => t!("build-fullrevenue-onb-blk-image"),
            Self::SingleChoice => t!("build-fullrevenue-onb-blk-single"),
            Self::MultiChoice => t!("build-fullrevenue-onb-blk-multi"),
            Self::TextInput => t!("build-fullrevenue-onb-blk-input"),
            Self::Slider => t!("build-fullrevenue-onb-blk-slider"),
            Self::Checklist => t!("build-fullrevenue-onb-blk-checklist"),
            Self::Testimonial => t!("build-fullrevenue-onb-blk-testimonial"),
            Self::Loader => t!("build-fullrevenue-onb-blk-loader"),
            Self::PermissionPrompt => t!("build-fullrevenue-onb-blk-permission"),
            Self::Spacer => t!("build-fullrevenue-onb-blk-spacer"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ChoiceOption {
    id: String,
    emoji: String,
    label: String,
    value: String,
}

#[derive(Clone, Debug, PartialEq)]
struct OnboardingBlock {
    id: String,
    kind: BlockKind,
    texts: BTreeMap<String, String>,
    answer_key: String,
    attribute_key: String,
    options: Vec<ChoiceOption>,
    slider_min: f32,
    slider_max: f32,
    slider_step: f32,
    slider_unit: String,
    image_url: String,
    permission_type: String,
    spacer_h: f32,
}

impl OnboardingBlock {
    fn text_for<'a>(&'a self, locale: &str) -> &'a str {
        self.texts
            .get(locale)
            .or_else(|| self.texts.get("en_US"))
            .or_else(|| self.texts.values().next())
            .map(String::as_str)
            .unwrap_or("")
    }

    fn text_mut(&mut self, locale: &str) -> &mut String {
        if !self.texts.contains_key(locale) {
            let fallback = self.text_for(locale).to_string();
            self.texts.insert(locale.to_string(), fallback);
        }
        self.texts.get_mut(locale).unwrap()
    }

    fn new_default(kind: BlockKind, seq: usize) -> Self {
        let mut texts = BTreeMap::new();
        let default_text = match kind {
            BlockKind::Heading => "Personalize your experience",
            BlockKind::Subtitle => "Answer a quick question so we tailor everything for you.",
            BlockKind::Image => "Hero artwork",
            BlockKind::SingleChoice => "Choose one option",
            BlockKind::MultiChoice => "Select all that apply",
            BlockKind::TextInput => "What should we call you?",
            BlockKind::Slider => "Daily goal",
            BlockKind::Checklist => "Built around your goals\nInstant progress tracking\nCancel anytime",
            BlockKind::Testimonial => "\"This app transformed my daily routine in just one week!\" — Alex M.",
            BlockKind::Loader => "Building your personalized plan…",
            BlockKind::PermissionPrompt => "Stay on track with gentle daily reminders",
            BlockKind::Spacer => "",
        };
        texts.insert("en_US".into(), default_text.into());
        let options = match kind {
            BlockKind::SingleChoice => vec![
                ChoiceOption { id: format!("opt_{seq}_1"), emoji: "🚀".into(), label: "Fast results".into(), value: "fast".into() },
                ChoiceOption { id: format!("opt_{seq}_2"), emoji: "🎯".into(), label: "Steady consistency".into(), value: "steady".into() },
                ChoiceOption { id: format!("opt_{seq}_3"), emoji: "✨".into(), label: "Explore everything".into(), value: "explore".into() },
            ],
            BlockKind::MultiChoice => vec![
                ChoiceOption { id: format!("opt_{seq}_1"), emoji: "☀️".into(), label: "Morning routine".into(), value: "morning".into() },
                ChoiceOption { id: format!("opt_{seq}_2"), emoji: "⚡".into(), label: "Deep focus blocks".into(), value: "focus".into() },
                ChoiceOption { id: format!("opt_{seq}_3"), emoji: "🌙".into(), label: "Evening wind-down".into(), value: "evening".into() },
            ],
            _ => vec![],
        };
        Self {
            id: format!("blk_{seq}"),
            kind,
            texts,
            answer_key: match kind {
                BlockKind::SingleChoice => format!("goal_{seq}"),
                BlockKind::MultiChoice => format!("habits_{seq}"),
                BlockKind::TextInput => "first_name".into(),
                BlockKind::Slider => "daily_minutes".into(),
                BlockKind::PermissionPrompt => "notifications_opt_in".into(),
                _ => String::new(),
            },
            attribute_key: match kind {
                BlockKind::SingleChoice | BlockKind::MultiChoice | BlockKind::Slider => format!("onb_attr_{seq}"),
                _ => String::new(),
            },
            options,
            slider_min: 5.0,
            slider_max: 60.0,
            slider_step: 5.0,
            slider_unit: "min/day".into(),
            image_url: String::new(),
            permission_type: "push_notifications".into(),
            spacer_h: 14.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BranchOp {
    Eq,
    Neq,
    In,
    Contains,
    Gt,
    Lt,
}

impl BranchOp {
    const ALL: [Self; 6] = [
        Self::Eq,
        Self::Neq,
        Self::In,
        Self::Contains,
        Self::Gt,
        Self::Lt,
    ];

    fn code(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Neq => "neq",
            Self::In => "in",
            Self::Contains => "contains",
            Self::Gt => "gt",
            Self::Lt => "lt",
        }
    }

    fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "neq" | "!=" => Self::Neq,
            "in" => Self::In,
            "contains" => Self::Contains,
            "gt" | ">" => Self::Gt,
            "lt" | "<" => Self::Lt,
            _ => Self::Eq,
        }
    }

    fn eval(self, actual: &str, expected: &str) -> bool {
        let a = actual.trim();
        let e = expected.trim();
        match self {
            Self::Eq => a.eq_ignore_ascii_case(e),
            Self::Neq => !a.eq_ignore_ascii_case(e),
            Self::In => e
                .split(',')
                .map(str::trim)
                .any(|item| !item.is_empty() && a.eq_ignore_ascii_case(item)),
            Self::Contains => a.to_ascii_lowercase().contains(&e.to_ascii_lowercase()),
            Self::Gt => a.parse::<f64>().ok().zip(e.parse::<f64>().ok()).is_some_and(|(x, y)| x > y),
            Self::Lt => a.parse::<f64>().ok().zip(e.parse::<f64>().ok()).is_some_and(|(x, y)| x < y),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct BranchRule {
    answer_key: String,
    op: BranchOp,
    value: String,
    target_screen_id: String,
}

#[derive(Clone, Debug, PartialEq)]
struct OnboardingScreen {
    id: String,
    kind: ScreenKind,
    title: BTreeMap<String, String>,
    subtitle: BTreeMap<String, String>,
    cta: BTreeMap<String, String>,
    allow_skip: bool,
    auto_advance_ms: u32,
    blocks: Vec<OnboardingBlock>,
    rules: Vec<BranchRule>,
}

impl OnboardingScreen {
    fn get_loc<'a>(map: &'a BTreeMap<String, String>, locale: &str) -> &'a str {
        map.get(locale)
            .or_else(|| map.get("en_US"))
            .or_else(|| map.values().next())
            .map(String::as_str)
            .unwrap_or("")
    }

    fn set_loc_mut<'a>(map: &'a mut BTreeMap<String, String>, locale: &str) -> &'a mut String {
        if !map.contains_key(locale) {
            let fallback = Self::get_loc(map, locale).to_string();
            map.insert(locale.to_string(), fallback);
        }
        map.get_mut(locale).unwrap()
    }

    fn title_for<'a>(&'a self, locale: &str) -> &'a str {
        Self::get_loc(&self.title, locale)
    }

    fn subtitle_for<'a>(&'a self, locale: &str) -> &'a str {
        Self::get_loc(&self.subtitle, locale)
    }

    fn cta_for<'a>(&'a self, locale: &str) -> &'a str {
        Self::get_loc(&self.cta, locale)
    }

    fn new_preset(kind: ScreenKind, seq: usize, app_name: &str) -> Self {
        let mut title = BTreeMap::new();
        let mut subtitle = BTreeMap::new();
        let mut cta = BTreeMap::new();
        let (ti, sub, btn, skip, auto_ms, blocks) = match kind {
            ScreenKind::Welcome => (
                format!("Welcome to {app_name}"),
                "Let's tailor your experience in under 60 seconds.".to_string(),
                "Get Started".to_string(),
                false,
                0,
                vec![
                    OnboardingBlock::new_default(BlockKind::Image, seq * 10 + 1),
                    OnboardingBlock::new_default(BlockKind::Checklist, seq * 10 + 2),
                ],
            ),
            ScreenKind::QuizSingle => (
                "What's your main goal?".to_string(),
                "We'll customize your plan around what matters most.".to_string(),
                "Continue".to_string(),
                true,
                0,
                vec![OnboardingBlock::new_default(BlockKind::SingleChoice, seq * 10 + 1)],
            ),
            ScreenKind::QuizMulti => (
                "Pick your favorite focus areas".to_string(),
                "Select as many as you'd like — you can change anytime.".to_string(),
                "Continue".to_string(),
                true,
                0,
                vec![OnboardingBlock::new_default(BlockKind::MultiChoice, seq * 10 + 1)],
            ),
            ScreenKind::InputSlider => (
                "How much time can you commit?".to_string(),
                "Even 10 minutes a day creates lasting momentum.".to_string(),
                "Set My Goal".to_string(),
                true,
                0,
                vec![OnboardingBlock::new_default(BlockKind::Slider, seq * 10 + 1)],
            ),
            ScreenKind::Loader => (
                "Crafting your custom plan".to_string(),
                "Analyzing your preferences and setting up recommendations…".to_string(),
                "See My Plan".to_string(),
                false,
                2200,
                vec![OnboardingBlock::new_default(BlockKind::Loader, seq * 10 + 1)],
            ),
            ScreenKind::Permission => (
                "Stay consistent with reminders".to_string(),
                "Users with daily nudges reach their goals 3× faster.".to_string(),
                "Enable Notifications".to_string(),
                true,
                0,
                vec![OnboardingBlock::new_default(BlockKind::PermissionPrompt, seq * 10 + 1)],
            ),
            ScreenKind::SocialProof => (
                "Loved by 50,000+ members".to_string(),
                "Real stories from people who hit their targets.".to_string(),
                "Continue".to_string(),
                true,
                0,
                vec![OnboardingBlock::new_default(BlockKind::Testimonial, seq * 10 + 1)],
            ),
            ScreenKind::PaywallHandoff => (
                "Your personalized plan is ready!".to_string(),
                "Unlock full Pro access with a 7-day free trial.".to_string(),
                "Unlock Pro Access".to_string(),
                false,
                0,
                vec![OnboardingBlock::new_default(BlockKind::Checklist, seq * 10 + 1)],
            ),
        };
        title.insert("en_US".into(), ti);
        subtitle.insert("en_US".into(), sub);
        cta.insert("en_US".into(), btn);
        Self {
            id: format!("scr_{seq}"),
            kind,
            title,
            subtitle,
            cta,
            allow_skip: skip,
            auto_advance_ms: auto_ms,
            blocks,
            rules: vec![],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct OnboardingTheme {
    background: String,
    surface: String,
    primary: String,
    accent: String,
    text: String,
    muted_text: String,
    corner_radius: f32,
    font_family: String,
}

impl OnboardingTheme {
    fn from_tokens(t: &AppDesignTokens) -> Self {
        Self {
            background: t.background_hex(),
            surface: t.surface_hex(),
            primary: t.primary_hex(),
            accent: t.secondary_hex(),
            text: t.text_hex(),
            muted_text: t.muted_text_hex(),
            corner_radius: t.corner_radius,
            font_family: t.heading_font.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct OnboardingDoc {
    theme: OnboardingTheme,
    screens: Vec<OnboardingScreen>,
}

impl OnboardingDoc {
    fn from_template(template_id: &str, tokens: &AppDesignTokens) -> Self {
        let app = &tokens.app_name;
        let theme = OnboardingTheme::from_tokens(tokens);
        let mk_map = |en: &str, fr: &str| {
            let mut m = BTreeMap::new();
            m.insert("en_US".into(), en.into());
            m.insert("fr_FR".into(), fr.into());
            m
        };
        let screens = match template_id {
            "productivity_goals" => {
                let mut s1 = OnboardingScreen::new_preset(ScreenKind::Welcome, 1, app);
                s1.title = mk_map(&format!("Master your day with {app}"), &format!("Maîtrisez vos journées avec {app}"));
                let mut s2 = OnboardingScreen::new_preset(ScreenKind::QuizMulti, 2, app);
                s2.title = mk_map("Where do you lose the most focus?", "Où perdez-vous le plus de concentration ?");
                let mut s3 = OnboardingScreen::new_preset(ScreenKind::Permission, 3, app);
                s3.title = mk_map("Protect your focus blocks", "Protégez vos créneaux de focus");
                let mut s4 = OnboardingScreen::new_preset(ScreenKind::PaywallHandoff, 4, app);
                s4.title = mk_map("Your Focus Blueprint is Ready", "Votre plan Focus est prêt");
                vec![s1, s2, s3, s4]
            }
            "learning_path" => {
                let mut s1 = OnboardingScreen::new_preset(ScreenKind::Welcome, 1, app);
                s1.title = mk_map(&format!("Learn faster with {app}"), &format!("Apprenez plus vite avec {app}"));
                let mut s2 = OnboardingScreen::new_preset(ScreenKind::QuizSingle, 2, app);
                s2.title = mk_map("What's your current skill level?", "Quel est votre niveau actuel ?");
                if let Some(b) = s2.blocks.first_mut() {
                    b.answer_key = "skill_level".into();
                    b.options = vec![
                        ChoiceOption { id: "lvl_1".into(), emoji: "🌱".into(), label: "Beginner".into(), value: "beginner".into() },
                        ChoiceOption { id: "lvl_2".into(), emoji: "📈".into(), label: "Intermediate".into(), value: "intermediate".into() },
                        ChoiceOption { id: "lvl_3".into(), emoji: "🏆".into(), label: "Advanced".into(), value: "advanced".into() },
                    ];
                }
                s2.rules.push(BranchRule {
                    answer_key: "skill_level".into(),
                    op: BranchOp::Eq,
                    value: "advanced".into(),
                    target_screen_id: "scr_4".into(),
                });
                let mut s3 = OnboardingScreen::new_preset(ScreenKind::InputSlider, 3, app);
                s3.title = mk_map("Set your daily study streak", "Fixez votre objectif quotidien");
                let s4 = OnboardingScreen::new_preset(ScreenKind::SocialProof, 4, app);
                let s5 = OnboardingScreen::new_preset(ScreenKind::PaywallHandoff, 5, app);
                vec![s1, s2, s3, s4, s5]
            }
            "wellness_personalization" => {
                let mut s1 = OnboardingScreen::new_preset(ScreenKind::Welcome, 1, app);
                s1.title = mk_map(&format!("Breathe easier with {app}"), &format!("Respirez mieux avec {app}"));
                let mut s2 = OnboardingScreen::new_preset(ScreenKind::QuizSingle, 2, app);
                s2.title = mk_map("How have you been feeling lately?", "Comment vous sentez-vous ces derniers temps ?");
                if let Some(b) = s2.blocks.first_mut() {
                    b.answer_key = "mood".into();
                    b.options = vec![
                        ChoiceOption { id: "m1".into(), emoji: "😌".into(), label: "Calm & curious".into(), value: "calm".into() },
                        ChoiceOption { id: "m2".into(), emoji: "⚡".into(), label: "Stressed & busy".into(), value: "stressed".into() },
                        ChoiceOption { id: "m3".into(), emoji: "🌙".into(), label: "Need better sleep".into(), value: "sleep".into() },
                    ];
                }
                let mut s3 = OnboardingScreen::new_preset(ScreenKind::QuizMulti, 3, app);
                s3.title = mk_map("Pick your calming rituals", "Choisissez vos rituels apaisants");
                let s4 = OnboardingScreen::new_preset(ScreenKind::PaywallHandoff, 4, app);
                vec![s1, s2, s3, s4]
            }
            "simple_welcome" => {
                let s1 = OnboardingScreen::new_preset(ScreenKind::Welcome, 1, app);
                let s2 = OnboardingScreen::new_preset(ScreenKind::SocialProof, 2, app);
                let s3 = OnboardingScreen::new_preset(ScreenKind::PaywallHandoff, 3, app);
                vec![s1, s2, s3]
            }
            _ => {
                // fitness_quiz (default 5-screen Adapty showcase with live branching)
                let mut s1 = OnboardingScreen::new_preset(ScreenKind::Welcome, 1, app);
                s1.title = mk_map(&format!("Welcome to {app}"), &format!("Bienvenue sur {app}"));
                s1.subtitle = mk_map(
                    "Answer 3 quick questions to build your custom training roadmap.",
                    "Répondez à 3 questions rapides pour créer votre programme sur mesure.",
                );
                let mut s2 = OnboardingScreen::new_preset(ScreenKind::QuizSingle, 2, app);
                s2.title = mk_map("What's your primary fitness goal?", "Quel est votre objectif principal ?");
                if let Some(b) = s2.blocks.first_mut() {
                    b.answer_key = "fitness_goal".into();
                    b.attribute_key = "goal".into();
                    b.options = vec![
                        ChoiceOption { id: "fg_1".into(), emoji: "🔥".into(), label: "Burn fat & get lean".into(), value: "burn_fat".into() },
                        ChoiceOption { id: "fg_2".into(), emoji: "💪".into(), label: "Build lean muscle".into(), value: "build_muscle".into() },
                        ChoiceOption { id: "fg_3".into(), emoji: "🏃".into(), label: "Boost stamina & energy".into(), value: "stamina".into() },
                    ];
                }
                // Branch directly to Loader if user picks "stamina" (demonstrates live branching!)
                s2.rules.push(BranchRule {
                    answer_key: "fitness_goal".into(),
                    op: BranchOp::Eq,
                    value: "stamina".into(),
                    target_screen_id: "scr_4".into(),
                });
                let mut s3 = OnboardingScreen::new_preset(ScreenKind::InputSlider, 3, app);
                s3.title = mk_map("Daily workout commitment", "Temps d'entraînement quotidien");
                let s4 = OnboardingScreen::new_preset(ScreenKind::Loader, 4, app);
                let mut s5 = OnboardingScreen::new_preset(ScreenKind::PaywallHandoff, 5, app);
                s5.title = mk_map("Your Personalized Plan is Ready", "Votre programme personnalisé est prêt");
                vec![s1, s2, s3, s4, s5]
            }
        };
        Self { theme, screens }
    }

    fn from_value(doc: &Value, fallback_tokens: &AppDesignTokens) -> Option<Self> {
        let arr = doc
            .get("screens")
            .and_then(|v| v.as_array())
            .or_else(|| doc.as_array())?;
        if arr.is_empty() {
            return None;
        }
        let mut theme = OnboardingTheme::from_tokens(fallback_tokens);
        if let Some(th) = doc.get("theme").and_then(|v| v.as_object()) {
            let pick = |k: &str, cur: &mut String| {
                if let Some(s) = th.get(k).and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
                    *cur = s.trim().to_string();
                }
            };
            pick("background_color", &mut theme.background);
            pick("background", &mut theme.background);
            pick("surface_color", &mut theme.surface);
            pick("surface", &mut theme.surface);
            pick("primary_color", &mut theme.primary);
            pick("primary", &mut theme.primary);
            pick("accent_color", &mut theme.accent);
            pick("accent", &mut theme.accent);
            pick("text_color", &mut theme.text);
            pick("text", &mut theme.text);
            pick("muted_text_color", &mut theme.muted_text);
            if let Some(r) = th.get("corner_radius").and_then(|v| v.as_f64()) {
                theme.corner_radius = (r as f32).clamp(0.0, 28.0);
            }
            pick("font_family", &mut theme.font_family);
        }

        let parse_loc = |v: Option<&Value>, def: &str| -> BTreeMap<String, String> {
            let mut m = BTreeMap::new();
            match v {
                Some(Value::String(s)) => {
                    m.insert("en_US".into(), s.clone());
                }
                Some(Value::Object(obj)) => {
                    for (k, val) in obj {
                        if let Some(s) = val.as_str() {
                            m.insert(k.clone(), s.to_string());
                        }
                    }
                }
                _ => {}
            }
            if m.is_empty() && !def.is_empty() {
                m.insert("en_US".into(), def.to_string());
            }
            m
        };

        let mut screens = Vec::new();
        for (idx, s) in arr.iter().enumerate() {
            let sid = s
                .get("id")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .unwrap_or_else(|| format!("scr_{}", idx + 1));
            let kind = s
                .get("type")
                .or_else(|| s.get("kind"))
                .and_then(|v| v.as_str())
                .map(ScreenKind::from_code)
                .unwrap_or(if idx == 0 {
                    ScreenKind::Welcome
                } else if idx + 1 == arr.len() {
                    ScreenKind::PaywallHandoff
                } else {
                    ScreenKind::QuizSingle
                });
            let title = parse_loc(
                s.get("title").or_else(|| s.get("heading")).or_else(|| s.get("name")),
                &format!("Screen {}", idx + 1),
            );
            let subtitle = parse_loc(s.get("subtitle").or_else(|| s.get("description")), "");
            let cta = parse_loc(
                s.get("cta_text").or_else(|| s.get("cta")).or_else(|| s.get("button_label")),
                "Continue",
            );
            let allow_skip = s.get("allow_skip").and_then(|v| v.as_bool()).unwrap_or(idx > 0);
            let auto_advance_ms = s.get("auto_advance_ms").and_then(|v| v.as_u64()).unwrap_or(0) as u32;

            let mut blocks = Vec::new();
            if let Some(b_arr) = s.get("blocks").and_then(|v| v.as_array()) {
                for (bi, b) in b_arr.iter().enumerate() {
                    let bkind = b
                        .get("type")
                        .or_else(|| b.get("kind"))
                        .and_then(|v| v.as_str())
                        .map(BlockKind::from_code)
                        .unwrap_or(BlockKind::Subtitle);
                    let mut blk = OnboardingBlock::new_default(bkind, idx * 20 + bi + 1);
                    if let Some(id) = b.get("id").and_then(|v| v.as_str()) {
                        blk.id = id.to_string();
                    }
                    let txt = parse_loc(
                        b.get("text").or_else(|| b.get("title")).or_else(|| b.get("label")),
                        "",
                    );
                    if !txt.is_empty() {
                        blk.texts = txt;
                    }
                    if let Some(ak) = b.get("answer_key").and_then(|v| v.as_str()) {
                        blk.answer_key = ak.to_string();
                    }
                    if let Some(at) = b.get("attribute_key").and_then(|v| v.as_str()) {
                        blk.attribute_key = at.to_string();
                    }
                    if let Some(opts) = b.get("options").or_else(|| b.get("choices")).and_then(|v| v.as_array()) {
                        blk.options = opts
                            .iter()
                            .enumerate()
                            .map(|(oi, o)| {
                                if let Some(st) = o.as_str() {
                                    ChoiceOption {
                                        id: format!("opt_{oi}"),
                                        emoji: "•".into(),
                                        label: st.to_string(),
                                        value: st.to_lowercase().replace(' ', "_"),
                                    }
                                } else {
                                    let lbl = o.get("label").or_else(|| o.get("title")).and_then(|v| v.as_str()).unwrap_or("Option");
                                    ChoiceOption {
                                        id: o.get("id").and_then(|v| v.as_str()).map(str::to_string).unwrap_or_else(|| format!("opt_{oi}")),
                                        emoji: o.get("emoji").or_else(|| o.get("icon")).and_then(|v| v.as_str()).unwrap_or("✦").to_string(),
                                        label: lbl.to_string(),
                                        value: o.get("value").and_then(|v| v.as_str()).map(str::to_string).unwrap_or_else(|| lbl.to_lowercase().replace(' ', "_")),
                                    }
                                }
                            })
                            .collect();
                    }
                    if let Some(v) = b.get("min").and_then(|x| x.as_f64()) { blk.slider_min = v as f32; }
                    if let Some(v) = b.get("max").and_then(|x| x.as_f64()) { blk.slider_max = v as f32; }
                    if let Some(v) = b.get("step").and_then(|x| x.as_f64()) { blk.slider_step = v as f32; }
                    if let Some(v) = b.get("unit").and_then(|x| x.as_str()) { blk.slider_unit = v.to_string(); }
                    if let Some(v) = b.get("image_url").and_then(|x| x.as_str()) { blk.image_url = v.to_string(); }
                    if let Some(v) = b.get("permission_type").and_then(|x| x.as_str()) { blk.permission_type = v.to_string(); }
                    blocks.push(blk);
                }
            } else if let Some(opts) = s.get("options").or_else(|| s.get("choices")).and_then(|v| v.as_array()) {
                let mut blk = OnboardingBlock::new_default(
                    if kind == ScreenKind::QuizMulti { BlockKind::MultiChoice } else { BlockKind::SingleChoice },
                    idx * 20 + 1,
                );
                blk.options = opts
                    .iter()
                    .enumerate()
                    .map(|(oi, o)| {
                        let lbl = o
                            .as_str()
                            .or_else(|| o.get("label").and_then(|v| v.as_str()))
                            .or_else(|| o.get("title").and_then(|v| v.as_str()))
                            .unwrap_or("Option");
                        ChoiceOption {
                            id: format!("opt_{oi}"),
                            emoji: o.get("emoji").and_then(|v| v.as_str()).unwrap_or("✦").to_string(),
                            label: lbl.to_string(),
                            value: o.get("value").and_then(|v| v.as_str()).map(str::to_string).unwrap_or_else(|| lbl.to_lowercase().replace(' ', "_")),
                        }
                    })
                    .collect();
                blocks.push(blk);
            }

            let mut rules = Vec::new();
            if let Some(r_arr) = s.get("rules").or_else(|| s.get("branching")).and_then(|v| v.as_array()) {
                for r in r_arr {
                    rules.push(BranchRule {
                        answer_key: r.get("answer_key").or_else(|| r.get("key")).and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        op: r.get("op").or_else(|| r.get("operator")).and_then(|v| v.as_str()).map(BranchOp::from_code).unwrap_or(BranchOp::Eq),
                        value: r.get("value").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        target_screen_id: r.get("target_screen_id").or_else(|| r.get("target")).and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    });
                }
            }

            screens.push(OnboardingScreen {
                id: sid,
                kind,
                title,
                subtitle,
                cta,
                allow_skip,
                auto_advance_ms,
                blocks,
                rules,
            });
        }
        Some(Self { theme, screens })
    }

    fn to_value(&self) -> Value {
        let screens: Vec<Value> = self
            .screens
            .iter()
            .map(|s| {
                let blocks: Vec<Value> = s
                    .blocks
                    .iter()
                    .map(|b| {
                        let opts: Vec<Value> = b
                            .options
                            .iter()
                            .map(|o| {
                                json!({
                                    "id": o.id,
                                    "emoji": o.emoji,
                                    "label": o.label,
                                    "value": o.value,
                                })
                            })
                            .collect();
                        json!({
                            "id": b.id,
                            "type": b.kind.code(),
                            "text": b.texts,
                            "answer_key": b.answer_key,
                            "attribute_key": b.attribute_key,
                            "options": opts,
                            "min": b.slider_min,
                            "max": b.slider_max,
                            "step": b.slider_step,
                            "unit": b.slider_unit,
                            "image_url": b.image_url,
                            "permission_type": b.permission_type,
                            "height": b.spacer_h,
                        })
                    })
                    .collect();
                let rules: Vec<Value> = s
                    .rules
                    .iter()
                    .map(|r| {
                        json!({
                            "answer_key": r.answer_key,
                            "op": r.op.code(),
                            "value": r.value,
                            "target_screen_id": r.target_screen_id,
                        })
                    })
                    .collect();
                json!({
                    "id": s.id,
                    "type": s.kind.code(),
                    "title": s.title,
                    "subtitle": s.subtitle,
                    "cta_text": s.cta,
                    "allow_skip": s.allow_skip,
                    "auto_advance_ms": s.auto_advance_ms,
                    "blocks": blocks,
                    "rules": rules,
                })
            })
            .collect();
        json!({
            "version": 2,
            "theme": {
                "background_color": self.theme.background,
                "surface_color": self.theme.surface,
                "primary_color": self.theme.primary,
                "accent_color": self.theme.accent,
                "text_color": self.theme.text,
                "muted_text_color": self.theme.muted_text,
                "corner_radius": self.theme.corner_radius,
                "font_family": self.theme.font_family,
            },
            "screens": screens,
        })
    }
}

#[derive(Clone)]
struct OnboardingState {
    initialized: bool,
    selected_id: Option<String>,
    loaded_id: Option<String>,
    left_tab: LeftPanelTab,
    canvas_mode: CanvasMode,
    inspector_tab: InspectorTab,
    phone: StudioPhoneConfig,
    locale: String,
    placement: String,
    edit_name: String,
    doc: OnboardingDoc,
    screen_index: usize,
    selected_block_idx: Option<usize>,
    next_seq: usize,

    // Interactive preview state
    preview_answers: BTreeMap<String, String>,
    preview_history: Vec<usize>,
    preview_completed: bool,

    // Template gallery modal / drawer state
    show_template_gallery: bool,
    selected_template_id: String,
    exit_offering_id: String,
    publish_on_create: bool,
    replace_existing: bool,
    show_raw_json: bool,

    detail: Option<fr::OnboardingDetail>,
    analytics: Option<fr::OnboardingAnalytics>,
    job: Option<JobSlot>,
    status_ok: Option<String>,
    status_err: Option<String>,
}

impl OnboardingState {
    fn new_for_project(project: &crate::core::model::Project) -> Self {
        let phone = StudioPhoneConfig::default();
        let tokens = AppDesignTokens::from_project(project, phone.dark);
        let doc = OnboardingDoc::from_template("fitness_quiz", &tokens);
        Self {
            initialized: true,
            selected_id: None,
            loaded_id: None,
            left_tab: LeftPanelTab::Screens,
            canvas_mode: CanvasMode::Edit,
            inspector_tab: InspectorTab::Element,
            phone,
            locale: "en_US".into(),
            placement: "app_launch".into(),
            edit_name: format!("{} Launch Flow", tokens.app_name),
            doc,
            screen_index: 0,
            selected_block_idx: Some(0),
            next_seq: 100,
            preview_answers: BTreeMap::new(),
            preview_history: vec![],
            preview_completed: false,
            show_template_gallery: false,
            selected_template_id: "fitness_quiz".into(),
            exit_offering_id: String::new(),
            publish_on_create: true,
            replace_existing: true,
            show_raw_json: false,
            detail: None,
            analytics: None,
            job: None,
            status_ok: None,
            status_err: None,
        }
    }

    fn apply_app_theme(&mut self, tokens: &AppDesignTokens) {
        self.doc.theme = OnboardingTheme::from_tokens(tokens);
    }

    fn next_id(&mut self) -> usize {
        self.next_seq += 1;
        self.next_seq
    }
}

const STATE_ID: &str = "fullrevenue-onboarding-studio-v2";
const DRAG_SCREEN_ID: &str = "fr-onb-drag-screen";
const DRAG_BLOCK_ID: &str = "fr-onb-drag-block";
const DRAG_PALETTE_ID: &str = "fr-onb-drag-palette";

fn spawn(
    ctx: &egui::Context,
    st: &mut OnboardingState,
    f: impl FnOnce() -> Result<OnboardingJob, String> + Send + 'static,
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

fn load_detail_into_studio(
    st: &mut OnboardingState,
    detail: fr::OnboardingDetail,
    tokens: &AppDesignTokens,
) {
    st.loaded_id = Some(detail.id.clone());
    if !detail.name.trim().is_empty() {
        st.edit_name = detail.name.clone();
    }
    if let Some(pl) = detail.placement.as_deref().filter(|s| !s.trim().is_empty()) {
        st.placement = pl.to_string();
    }
    if let Some(parsed) = OnboardingDoc::from_value(&detail.document, tokens) {
        st.doc = parsed;
        if st.phone.auto_theme {
            st.apply_app_theme(tokens);
        }
    }
    st.screen_index = 0;
    st.selected_block_idx = st.doc.screens.first().and_then(|s| (!s.blocks.is_empty()).then_some(0));
    st.detail = Some(detail);
}

fn poll(app: &mut FlowApp, ctx: &egui::Context, st: &mut OnboardingState, tokens: &AppDesignTokens) {
    let Some(slot) = st.job.clone() else { return };
    let done = slot.lock().ok().and_then(|mut g| g.take());
    match done {
        Some(Ok(OnboardingJob::Synced(manifest))) => {
            st.job = None;
            st.status_err = None;
            let summary = fr::apply_manifest(app.project.scope(), &manifest);
            st.status_ok = Some(t!("build-fullrevenue-onb-synced", count = summary.onboardings));
            ctx.request_repaint();
        }
        Some(Ok(OnboardingJob::AutoCreated(res))) => {
            st.job = None;
            st.status_err = None;
            st.show_template_gallery = false;
            if let Some(manifest) = &res.manifest {
                fr::apply_manifest(app.project.scope(), manifest);
            }
            if let Some(onb) = &res.onboarding {
                st.selected_id = Some(onb.id.clone());
                st.loaded_id = Some(onb.id.clone());
                if !onb.name.is_empty() {
                    st.edit_name = onb.name.clone();
                }
                if let Some(pl) = &onb.placement {
                    st.placement = pl.clone();
                }
                if let Some(doc_val) = &onb.document {
                    if let Some(parsed) = OnboardingDoc::from_value(doc_val, tokens) {
                        st.doc = parsed;
                        if st.phone.auto_theme {
                            st.apply_app_theme(tokens);
                        }
                        st.screen_index = 0;
                    }
                }
            }
            st.status_ok = Some(t!(
                "build-fullrevenue-onb-autocreated",
                template = res.template_id.as_str()
            ));
            ctx.request_repaint();
        }
        Some(Ok(OnboardingJob::Loaded { detail, analytics })) => {
            st.job = None;
            st.status_err = None;
            load_detail_into_studio(st, detail, tokens);
            st.analytics = analytics;
            ctx.request_repaint();
        }
        Some(Ok(OnboardingJob::Saved { detail, manifest })) => {
            st.job = None;
            st.status_err = None;
            fr::apply_manifest(app.project.scope(), &manifest);
            load_detail_into_studio(st, detail, tokens);
            st.status_ok = Some(t!("build-fullrevenue-onb-saved"));
            ctx.request_repaint();
        }
        Some(Ok(OnboardingJob::Mutated { action, manifest })) => {
            st.job = None;
            st.status_err = None;
            fr::apply_manifest(app.project.scope(), &manifest);
            st.status_ok = Some(t!("build-fullrevenue-onb-mutated", action = action.as_str()));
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

fn wire_present_onboarding_on_page(app: &mut FlowApp, placement: &str) -> String {
    let page_idx = super::current_page_index(app);
    let mut call = crate::action::new_call(crate::action::def("fullrevenue_present_onboarding").unwrap());
    let pl = if placement.trim().is_empty() {
        "app_launch"
    } else {
        placement.trim()
    };
    call.params.insert("placement".into(), pl.to_string());
    call.params.insert("auto_present_paywall".into(), "true".into());
    let page_name = app.project.pages[page_idx].name.clone();
    app.project.edit(|p| {
        if let Some(page) = p.pages.get_mut(page_idx) {
            page.on_load.push(Action::Do(call));
        }
    });
    page_name
}

fn evaluate_next_screen(st: &OnboardingState) -> Option<usize> {
    let cur = st.doc.screens.get(st.screen_index)?;
    for rule in &cur.rules {
        if rule.answer_key.trim().is_empty() || rule.target_screen_id.trim().is_empty() {
            continue;
        }
        if let Some(actual) = st.preview_answers.get(rule.answer_key.trim()) {
            if rule.op.eval(actual, &rule.value) {
                if let Some(target_idx) = st
                    .doc
                    .screens
                    .iter()
                    .position(|s| s.id == rule.target_screen_id)
                {
                    return Some(target_idx);
                }
            }
        }
    }
    if st.screen_index + 1 < st.doc.screens.len() {
        Some(st.screen_index + 1)
    } else {
        None
    }
}

fn draw_screen_mini_thumb(ui: &mut Ui, screen: &OnboardingScreen, bg: Color32, primary: Color32, surface: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(26.0, 42.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(5), bg);
    p.rect_stroke(rect, CornerRadius::same(5), Stroke::new(1.0, primary.gamma_multiply(0.55)), StrokeKind::Inside);
    // Progress bar dot
    p.rect_filled(
        Rect::from_min_size(pos2(rect.left() + 4.0, rect.top() + 4.0), vec2(rect.width() - 8.0, 2.0)),
        CornerRadius::same(1),
        primary,
    );
    // Mini blocks
    let rows = match screen.kind {
        ScreenKind::QuizSingle | ScreenKind::QuizMulti => 3,
        ScreenKind::Loader => 1,
        _ => 2,
    };
    for i in 0..rows {
        let y = rect.top() + 11.0 + i as f32 * 7.0;
        let fill = if i == 0 { primary.gamma_multiply(0.28) } else { surface };
        p.rect_filled(
            Rect::from_min_size(pos2(rect.left() + 4.0, y), vec2(rect.width() - 8.0, 5.0)),
            CornerRadius::same(2),
            fill,
        );
    }
    // Mini CTA
    p.rect_filled(
        Rect::from_min_size(pos2(rect.left() + 4.0, rect.bottom() - 7.0), vec2(rect.width() - 8.0, 4.0)),
        CornerRadius::same(2),
        primary,
    );
}

fn auto_create_request(st: &OnboardingState, tpl_id: &str) -> fr::AutoOnboardingRequest {
    let opt = |s: &str| {
        let tr = s.trim();
        (!tr.is_empty()).then(|| tr.to_string())
    };
    fr::AutoOnboardingRequest {
        template_id: Some(tpl_id.to_string()),
        name: opt(&st.edit_name),
        identifier: None,
        placement: opt(&st.placement),
        exit_offering_id: opt(&st.exit_offering_id),
        primary_color: opt(&st.doc.theme.primary),
        accent_color: opt(&st.doc.theme.primary),
        secondary_accent: opt(&st.doc.theme.accent),
        background_color: opt(&st.doc.theme.background),
        surface_color: opt(&st.doc.theme.surface),
        text_color: opt(&st.doc.theme.text),
        muted_text_color: opt(&st.doc.theme.muted_text),
        corner_radius: Some(st.doc.theme.corner_radius),
        font_family: opt(&st.doc.theme.font_family),
        publish: st.publish_on_create,
        replace_existing: st.replace_existing,
    }
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut st: OnboardingState = ctx
        .data_mut(|d| d.get_temp::<OnboardingState>(Id::new(STATE_ID)))
        .unwrap_or_else(|| OnboardingState::new_for_project(&app.project));
    if !st.initialized {
        st = OnboardingState::new_for_project(&app.project);
    }

    let tokens = AppDesignTokens::from_project(&app.project, st.phone.dark);
    if st.phone.auto_theme {
        st.apply_app_theme(&tokens);
    }

    poll(app, &ctx, &mut st, &tokens);

    let busy = st.job.is_some();
    let onboardings = fr::stored_onboardings(&app.project);
    let offerings = fr::stored_offerings(&app.project);
    let templates = fr::stored_onboarding_templates(&app.project);

    if st.selected_id.is_none() {
        st.selected_id = onboardings.first().map(|o| o.id.clone());
    }
    if st.exit_offering_id.is_empty() {
        if let Some(off) = offerings.first() {
            st.exit_offering_id = off.id.clone();
        }
    }
    if st.doc.screens.is_empty() {
        st.doc = OnboardingDoc::from_template(&st.selected_template_id, &tokens);
    }
    if st.screen_index >= st.doc.screens.len() {
        st.screen_index = 0;
    }

    let selected_onb = st
        .selected_id
        .as_deref()
        .and_then(|id| onboardings.iter().find(|o| o.id == id))
        .cloned();

    egui::Frame::new()
        .fill(color(ui, Role::BgWindow))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            let hdr = draw_header(
                app,
                ui,
                &t!("build-fullrevenue-onb-title"),
                &t!("build-fullrevenue-onb-subtitle"),
                busy,
            );
            if hdr.refresh {
                match connection_creds(app) {
                    Ok((base, pid, sk)) => spawn(&ctx, &mut st, move || {
                        let m = fr::fetch_manifest(&base, &pid, &sk)?;
                        Ok(OnboardingJob::Synced(m))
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

            // TOP STUDIO TOOLBAR (Adapty-style)
            egui::Frame::new()
                .fill(color(ui, Role::FormCard))
                .stroke(Stroke::new(1.0, color(ui, Role::FormCardEdge)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        // Onboarding Selector
                        let cur_label = selected_onb
                            .as_ref()
                            .map(|o| {
                                if o.name.is_empty() {
                                    o.identifier.clone()
                                } else {
                                    o.name.clone()
                                }
                            })
                            .unwrap_or_else(|| st.edit_name.clone());
                        egui::ComboBox::from_id_salt("fr-onb-top-selector")
                            .selected_text(RichText::new(cur_label).size(12.0).strong())
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                if onboardings.is_empty() {
                                    ui.label(RichText::new(t!("build-fullrevenue-onb-local-draft")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                }
                                for o in &onboardings {
                                    let lbl = if o.name.is_empty() { &o.identifier } else { &o.name };
                                    let is_sel = st.selected_id.as_deref() == Some(o.id.as_str());
                                    if ui.selectable_label(is_sel, lbl).clicked() {
                                        st.selected_id = Some(o.id.clone());
                                        if let Ok((base, pid, sk)) = connection_creds(app) {
                                            let oid = o.id.clone();
                                            spawn(&ctx, &mut st, move || {
                                                let detail = fr::get_onboarding(&base, &pid, &oid, &sk)?;
                                                let analytics = fr::get_onboarding_analytics(&base, &pid, &oid, &sk).ok();
                                                Ok(OnboardingJob::Loaded { detail, analytics })
                                            });
                                        }
                                    }
                                }
                            });

                        // + New from Template button
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(t!("build-fullrevenue-onb-new-template"))
                                        .size(11.5)
                                        .strong()
                                        .color(color(ui, Role::FormAccent)),
                                )
                                .fill(color(ui, Role::FormAccent).gamma_multiply(0.14))
                                .stroke(Stroke::new(1.0, color(ui, Role::FormAccent).gamma_multiply(0.5)))
                                .min_size(vec2(128.0, 26.0)),
                            )
                            .clicked()
                        {
                            st.show_template_gallery = !st.show_template_gallery;
                        }

                        // Editable Placement pill
                        ui.label(RichText::new(t!("build-fullrevenue-onb-field-placement")).size(11.0).color(color(ui, Role::FormTextMuted)));
                        ui.add_sized(
                            [96.0, 24.0],
                            egui::TextEdit::singleline(&mut st.placement).hint_text("app_launch"),
                        );

                        // Locale selector
                        egui::ComboBox::from_id_salt("fr-onb-locale")
                            .selected_text(RichText::new(&st.locale).size(11.5))
                            .width(66.0)
                            .show_ui(ui, |ui| {
                                for loc in ["en_US", "fr_FR", "es_ES", "de_DE"] {
                                    ui.selectable_value(&mut st.locale, loc.to_string(), loc);
                                }
                            });

                        ui.separator();

                        // FullApp Device + Zoom + Light/Dark + Auto-Theme
                        let dev_out = draw_device_toolbar(ui, "fr-onb", &mut st.phone);
                        if dev_out.sync_app_theme || (dev_out.theme_mode_changed && st.phone.auto_theme) {
                            let refreshed = AppDesignTokens::from_project(&app.project, st.phone.dark);
                            st.apply_app_theme(&refreshed);
                        }

                        ui.separator();

                        // Mode toggle: Edit | Interactive Preview
                        let edit_active = st.canvas_mode == CanvasMode::Edit;
                        if ui
                            .selectable_label(edit_active, RichText::new(t!("build-fullrevenue-onb-mode-edit")).size(12.0).strong())
                            .clicked()
                        {
                            st.canvas_mode = CanvasMode::Edit;
                        }
                        if ui
                            .selectable_label(!edit_active, RichText::new(t!("build-fullrevenue-onb-mode-preview")).size(12.0).strong())
                            .clicked()
                        {
                            st.canvas_mode = CanvasMode::Preview;
                            st.preview_completed = false;
                            st.preview_history.clear();
                        }

                        ui.separator();

                        // Save Draft (PATCH)
                        if ui
                            .add_enabled(
                                !busy,
                                egui::Button::new(RichText::new(t!("build-fullrevenue-onb-save-draft")).size(11.5))
                                    .min_size(vec2(78.0, 26.0)),
                            )
                            .clicked()
                        {
                            if let Some(onb) = &selected_onb {
                                match connection_creds(app) {
                                    Ok((base, pid, sk)) => {
                                        let oid = onb.id.clone();
                                        let patch = json!({
                                            "name": st.edit_name.trim(),
                                            "placement": st.placement.trim(),
                                            "document": st.doc.to_value(),
                                        });
                                        spawn(&ctx, &mut st, move || {
                                            let detail = fr::patch_onboarding(&base, &pid, &oid, &sk, patch)?;
                                            let manifest = fr::fetch_manifest(&base, &pid, &sk)?;
                                            Ok(OnboardingJob::Saved { detail, manifest })
                                        });
                                    }
                                    Err(e) => st.status_err = Some(e),
                                }
                            } else {
                                // Create new draft from current studio doc/template
                                match connection_creds(app) {
                                    Ok((base, pid, sk)) => {
                                        let mut req = auto_create_request(&st, &st.selected_template_id);
                                        req.publish = false;
                                        spawn(&ctx, &mut st, move || {
                                            let res = fr::auto_create_onboarding(&base, &pid, &sk, &req)?;
                                            Ok(OnboardingJob::AutoCreated(res))
                                        });
                                    }
                                    Err(e) => st.status_err = Some(e),
                                }
                            }
                        }

                        // Publish Live
                        if ui
                            .add_enabled(
                                !busy,
                                egui::Button::new(
                                    RichText::new(t!("build-fullrevenue-onb-publish-live"))
                                        .size(11.5)
                                        .strong()
                                        .color(color(ui, Role::BgWindow)),
                                )
                                .fill(color(ui, Role::FormAccent))
                                .min_size(vec2(86.0, 26.0)),
                            )
                            .clicked()
                        {
                            match connection_creds(app) {
                                Ok((base, pid, sk)) => {
                                    if let Some(onb) = &selected_onb {
                                        let oid = onb.id.clone();
                                        let patch = json!({
                                            "name": st.edit_name.trim(),
                                            "placement": st.placement.trim(),
                                            "document": st.doc.to_value(),
                                        });
                                        spawn(&ctx, &mut st, move || {
                                            let _ = fr::patch_onboarding(&base, &pid, &oid, &sk, patch)?;
                                            fr::onboarding_action(&base, &pid, &oid, &sk, "publish")?;
                                            let m = fr::fetch_manifest(&base, &pid, &sk)?;
                                            Ok(OnboardingJob::Mutated { action: "publish".into(), manifest: m })
                                        });
                                    } else {
                                        let mut req = auto_create_request(&st, &st.selected_template_id);
                                        req.publish = true;
                                        spawn(&ctx, &mut st, move || {
                                            let res = fr::auto_create_onboarding(&base, &pid, &sk, &req)?;
                                            Ok(OnboardingJob::AutoCreated(res))
                                        });
                                    }
                                }
                                Err(e) => st.status_err = Some(e),
                            }
                        }

                        // Insert Action on Page
                        if ui
                            .add(
                                egui::Button::new(RichText::new(t!("build-fullrevenue-onb-add-action")).size(11.5))
                                    .min_size(vec2(126.0, 26.0)),
                            )
                            .clicked()
                        {
                            let placement_to_wire = selected_onb
                                .as_ref()
                                .and_then(|o| o.placement.clone())
                                .filter(|s| !s.trim().is_empty())
                                .unwrap_or_else(|| st.placement.clone());
                            let page_name = wire_present_onboarding_on_page(app, &placement_to_wire);
                            st.status_err = None;
                            st.status_ok = Some(t!(
                                "build-fullrevenue-onb-action-added",
                                page = page_name.as_str(),
                                placement = placement_to_wire.as_str()
                            ));
                        }
                    });
                });

            // Optional Visual Template Gallery Drawer (5 auto-themed Adapty templates)
            if st.show_template_gallery {
                ui.add_space(8.0);
                card_frame(ui).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(t!("build-fullrevenue-onb-autocreate-title"))
                                .size(13.5)
                                .strong()
                                .color(color(ui, Role::FormText)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                st.show_template_gallery = false;
                            }
                        });
                    });
                    ui.label(
                        RichText::new(t!("build-fullrevenue-onb-autocreate-help"))
                            .size(11.5)
                            .color(color(ui, Role::FormTextMuted)),
                    );
                    ui.add_space(8.0);

                    let primary_c = parse_hex_color(&st.doc.theme.primary, tokens.primary);
                    let bg_c = parse_hex_color(&st.doc.theme.background, tokens.primary_background);
                    let surf_c = parse_hex_color(&st.doc.theme.surface, tokens.secondary_background);

                    ui.horizontal_wrapped(|ui| {
                        for tpl in &templates {
                            let is_sel = st.selected_template_id == tpl.id;
                            let resp = egui::Frame::new()
                                .fill(if is_sel {
                                    color(ui, Role::FormAccent).gamma_multiply(0.14)
                                } else {
                                    color(ui, Role::BgWindow)
                                })
                                .stroke(Stroke::new(
                                    if is_sel { 1.5 } else { 1.0 },
                                    if is_sel {
                                        color(ui, Role::FormAccent)
                                    } else {
                                        color(ui, Role::FormCardEdge)
                                    },
                                ))
                                .corner_radius(CornerRadius::same(9))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_width(210.0);
                                    ui.horizontal(|ui| {
                                        // Mini auto-themed preview card
                                        let (r, _) = ui.allocate_exact_size(vec2(34.0, 52.0), Sense::hover());
                                        let p = ui.painter();
                                        p.rect_filled(r, CornerRadius::same(6), bg_c);
                                        p.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, primary_c), StrokeKind::Inside);
                                        p.rect_filled(Rect::from_min_size(pos2(r.left() + 5.0, r.top() + 7.0), vec2(24.0, 4.0)), CornerRadius::same(2), primary_c);
                                        for k in 0..3 {
                                            p.rect_filled(
                                                Rect::from_min_size(pos2(r.left() + 5.0, r.top() + 15.0 + k as f32 * 8.0), vec2(24.0, 6.0)),
                                                CornerRadius::same(2),
                                                if k == 0 { primary_c.gamma_multiply(0.25) } else { surf_c },
                                            );
                                        }
                                        p.rect_filled(Rect::from_min_size(pos2(r.left() + 5.0, r.bottom() - 9.0), vec2(24.0, 5.0)), CornerRadius::same(2), primary_c);

                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(&tpl.name).size(12.5).strong().color(color(ui, Role::FormText)));
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {}",
                                                    tpl.category,
                                                    t!("build-fullrevenue-onb-screens-count", count = tpl.screen_count)
                                                ))
                                                .size(10.5)
                                                .color(color(ui, Role::FormAccent)),
                                            );
                                            ui.label(RichText::new(&tpl.description).size(10.5).color(color(ui, Role::FormTextMuted)));
                                        });
                                    });
                                })
                                .response
                                .interact(Sense::click());
                            if resp.clicked() {
                                st.selected_template_id = tpl.id.clone();
                                st.doc = OnboardingDoc::from_template(&tpl.id, &tokens);
                                st.screen_index = 0;
                                st.selected_block_idx = Some(0);
                                st.preview_answers.clear();
                                st.preview_completed = false;
                            }
                        }
                    });

                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t!("build-fullrevenue-onb-field-name")).size(11.5).color(color(ui, Role::FormTextMuted)));
                        ui.add_sized([160.0, 26.0], egui::TextEdit::singleline(&mut st.edit_name));

                        ui.label(RichText::new(t!("build-fullrevenue-onb-field-exit-offering")).size(11.5).color(color(ui, Role::FormTextMuted)));
                        if offerings.is_empty() {
                            ui.add_sized([120.0, 26.0], egui::TextEdit::singleline(&mut st.exit_offering_id).hint_text("default"));
                        } else {
                            let cur_off = offerings
                                .iter()
                                .find(|o| o.id == st.exit_offering_id || o.lookup_key == st.exit_offering_id)
                                .map(|o| format!("{} ({})", o.lookup_key, o.id))
                                .unwrap_or_else(|| st.exit_offering_id.clone());
                            egui::ComboBox::from_id_salt("fr-onb-gallery-exit-off")
                                .selected_text(cur_off)
                                .width(150.0)
                                .show_ui(ui, |ui| {
                                    for off in &offerings {
                                        ui.selectable_value(&mut st.exit_offering_id, off.id.clone(), format!("{} ({})", off.lookup_key, off.id));
                                    }
                                });
                        }

                        ui.checkbox(&mut st.publish_on_create, t!("build-fullrevenue-publish-now"));
                        ui.checkbox(&mut st.replace_existing, t!("build-fullrevenue-replace-existing"));

                        if ui
                            .add_enabled(
                                !busy,
                                egui::Button::new(
                                    RichText::new(t!("build-fullrevenue-onb-btn-autocreate"))
                                        .size(12.0)
                                        .strong()
                                        .color(color(ui, Role::BgWindow)),
                                )
                                .fill(color(ui, Role::FormAccent))
                                .min_size(vec2(165.0, 28.0)),
                            )
                            .clicked()
                        {
                            match connection_creds(app) {
                                Ok((base, pid, sk)) => {
                                    let req = auto_create_request(&st, &st.selected_template_id);
                                    spawn(&ctx, &mut st, move || {
                                        let res = fr::auto_create_onboarding(&base, &pid, &sk, &req)?;
                                        Ok(OnboardingJob::AutoCreated(res))
                                    });
                                }
                                Err(e) => st.status_err = Some(e),
                            }
                        }
                    });
                });
            }

            ui.add_space(10.0);

            // 3-COLUMN ADAPTY STUDIO WORKSPACE
            let total_w = ui.available_width();
            let total_h = ui.available_height().max(460.0);
            let left_w = (total_w * 0.23).clamp(240.0, 310.0);
            let right_w = (total_w * 0.29).clamp(290.0, 410.0);
            let center_w = (total_w - left_w - right_w - 20.0).max(300.0);

            let th_bg = parse_hex_color(&st.doc.theme.background, tokens.primary_background);
            let th_surface = parse_hex_color(&st.doc.theme.surface, tokens.secondary_background);
            let th_primary = parse_hex_color(&st.doc.theme.primary, tokens.primary);
            let th_accent = parse_hex_color(&st.doc.theme.accent, tokens.secondary);
            let th_text = parse_hex_color(&st.doc.theme.text, tokens.primary_text);
            let th_muted = parse_hex_color(&st.doc.theme.muted_text, tokens.secondary_text);
            let th_rad = st.doc.theme.corner_radius.clamp(0.0, 24.0);

            ui.horizontal_top(|ui| {
                // =============================================================
                // LEFT PANEL: Screens (D&D) | Blocks (Draggable Palette)
                // =============================================================
                ui.allocate_ui_with_layout(
                    vec2(left_w, total_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        card_frame(ui).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_min_height((total_h - 32.0).max(200.0));

                            ui.horizontal(|ui| {
                                for (tab, lbl) in [
                                    (LeftPanelTab::Screens, t!("build-fullrevenue-onb-left-screens")),
                                    (LeftPanelTab::Blocks, t!("build-fullrevenue-onb-left-blocks")),
                                ] {
                                    if ui
                                        .selectable_label(st.left_tab == tab, RichText::new(lbl).size(12.5).strong())
                                        .clicked()
                                    {
                                        st.left_tab = tab;
                                    }
                                }
                            });
                            ui.separator();
                            ui.add_space(6.0);

                            ScrollArea::vertical().id_salt("fr-onb-left-scroll").show(ui, |ui| {
                                match st.left_tab {
                                    LeftPanelTab::Screens => {
                                        // + Add Screen menu
                                        ui.menu_button(
                                            RichText::new(t!("build-fullrevenue-onb-add-screen"))
                                                .size(12.0)
                                                .strong()
                                                .color(color(ui, Role::FormAccent)),
                                            |ui| {
                                                for kind in ScreenKind::ALL {
                                                    let lbl = format!("{}  {}", kind.badge_icon(), kind.label());
                                                    if ui.button(lbl).clicked() {
                                                        let seq = st.next_id();
                                                        let new_scr = OnboardingScreen::new_preset(kind, seq, &tokens.app_name);
                                                        let insert_at = (st.screen_index + 1).min(st.doc.screens.len());
                                                        st.doc.screens.insert(insert_at, new_scr);
                                                        st.screen_index = insert_at;
                                                        st.selected_block_idx = Some(0);
                                                        ui.close();
                                                    }
                                                }
                                            },
                                        );
                                        ui.add_space(8.0);

                                        // Drag & Drop Screens List
                                        let drag_key = Id::new(DRAG_SCREEN_ID);
                                        let mut dragging: Option<usize> = ctx.data(|d| d.get_temp::<usize>(drag_key));
                                        let pointer = ui.input(|i| i.pointer.interact_pos());
                                        let mut hovered_idx: Option<usize> = None;
                                        let mut action_dup: Option<usize> = None;
                                        let mut action_del: Option<usize> = None;
                                        let mut action_sel: Option<usize> = None;

                                        let count = st.doc.screens.len();
                                        for idx in 0..count {
                                            let scr = &st.doc.screens[idx];
                                            let is_sel = st.screen_index == idx;
                                            let fill = if is_sel {
                                                color(ui, Role::FormAccent).gamma_multiply(0.16)
                                            } else {
                                                color(ui, Role::BgWindow)
                                            };
                                            let edge = if is_sel {
                                                color(ui, Role::FormAccent)
                                            } else {
                                                color(ui, Role::FormCardEdge)
                                            };

                                            let frame_resp = egui::Frame::new()
                                                .fill(fill)
                                                .stroke(Stroke::new(1.0, edge))
                                                .corner_radius(CornerRadius::same(8))
                                                .inner_margin(Margin::same(8))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal(|ui| {
                                                        let grip = ui.add(
                                                            egui::Label::new(
                                                                RichText::new("⋮⋮")
                                                                    .size(13.0)
                                                                    .color(color(ui, Role::FormTextMuted)),
                                                            )
                                                            .sense(Sense::click_and_drag()),
                                                        );
                                                        if grip.drag_started() {
                                                            dragging = Some(idx);
                                                            ctx.data_mut(|d| d.insert_temp(drag_key, idx));
                                                        }
                                                        if grip.hovered() {
                                                            ctx.set_cursor_icon(egui::CursorIcon::Grab);
                                                        }

                                                        draw_screen_mini_thumb(ui, scr, th_bg, th_primary, th_surface);

                                                        ui.vertical(|ui| {
                                                            ui.horizontal(|ui| {
                                                                ui.label(
                                                                    RichText::new(format!("{}. {}", idx + 1, scr.kind.badge_icon()))
                                                                        .size(11.0)
                                                                        .strong()
                                                                        .color(color(ui, Role::FormAccent)),
                                                                );
                                                                if !scr.rules.is_empty() {
                                                                    ui.label(
                                                                        RichText::new(format!("⚡{}", scr.rules.len()))
                                                                            .size(10.5)
                                                                            .strong()
                                                                            .color(color(ui, Role::Warning)),
                                                                    );
                                                                }
                                                            });
                                                            let title_txt = scr.title_for(&st.locale);
                                                            let short = if title_txt.chars().count() > 22 {
                                                                format!("{}…", title_txt.chars().take(21).collect::<String>())
                                                            } else {
                                                                title_txt.to_string()
                                                            };
                                                            ui.label(RichText::new(short).size(12.0).strong().color(color(ui, Role::FormText)));
                                                            ui.horizontal(|ui| {
                                                                ui.label(RichText::new(scr.kind.label()).size(10.0).color(color(ui, Role::FormTextMuted)));
                                                                if ui.small_button("⧉").on_hover_text(t!("build-fullrevenue-btn-duplicate")).clicked() {
                                                                    action_dup = Some(idx);
                                                                }
                                                                if count > 1 && ui.small_button("×").on_hover_text(t!("build-fullrevenue-btn-delete")).clicked() {
                                                                    action_del = Some(idx);
                                                                }
                                                            });
                                                        });
                                                    });
                                                });

                                            let rect = frame_resp.response.rect;
                                            let click_r = ui.interact(rect, Id::new(("fr-onb-scr-row", idx)), Sense::click());
                                            if click_r.clicked() {
                                                action_sel = Some(idx);
                                            }
                                            if dragging.is_some() && pointer.is_some_and(|p| rect.contains(p)) {
                                                hovered_idx = Some(idx);
                                                if dragging != Some(idx) {
                                                    ui.painter().hline(
                                                        rect.left()..=rect.right(),
                                                        rect.top(),
                                                        Stroke::new(2.5, color(ui, Role::BuildCanvasDropTarget)),
                                                    );
                                                }
                                            }
                                            ui.add_space(6.0);
                                        }

                                        if let Some(sel) = action_sel {
                                            st.screen_index = sel;
                                            st.selected_block_idx = st.doc.screens[sel].blocks.first().map(|_| 0);
                                        }
                                        if let Some(dup_i) = action_dup {
                                            let seq = st.next_id();
                                            let mut copy = st.doc.screens[dup_i].clone();
                                            copy.id = format!("scr_{seq}");
                                            st.doc.screens.insert(dup_i + 1, copy);
                                            st.screen_index = dup_i + 1;
                                        }
                                        if let Some(del_i) = action_del {
                                            if st.doc.screens.len() > 1 {
                                                st.doc.screens.remove(del_i);
                                                st.screen_index = st.screen_index.min(st.doc.screens.len() - 1);
                                            }
                                        }
                                        if let Some(from) = dragging {
                                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                                            if ui.input(|i| i.pointer.any_released()) {
                                                if let Some(to) = hovered_idx.filter(|&to| to != from && to < st.doc.screens.len()) {
                                                    let item = st.doc.screens.remove(from);
                                                    st.doc.screens.insert(to, item);
                                                    st.screen_index = to;
                                                }
                                                ctx.data_mut(|d| d.remove::<usize>(drag_key));
                                            }
                                        }

                                        // Synced live onboardings management strip
                                        if !onboardings.is_empty() {
                                            ui.add_space(8.0);
                                            ui.separator();
                                            ui.add_space(6.0);
                                            ui.label(
                                                RichText::new(t!("build-fullrevenue-onb-live-list", count = onboardings.len()))
                                                    .size(11.5)
                                                    .strong()
                                                    .color(color(ui, Role::FormTextMuted)),
                                            );
                                            ui.add_space(4.0);
                                            if let Some(onb) = &selected_onb {
                                                ui.horizontal_wrapped(|ui| {
                                                    let badge = if onb.is_published() {
                                                        t!("build-fullrevenue-published")
                                                    } else {
                                                        t!("build-fullrevenue-draft")
                                                    };
                                                    status_pill(ui, &badge, onb.is_published());
                                                    let run_act = |act: &'static str, st: &mut OnboardingState| {
                                                        match connection_creds(app) {
                                                            Ok((base, pid, sk)) => {
                                                                let oid = onb.id.clone();
                                                                spawn(&ctx, st, move || {
                                                                    if act == "delete" {
                                                                        fr::delete_onboarding(&base, &pid, &oid, &sk)?;
                                                                    } else {
                                                                        fr::onboarding_action(&base, &pid, &oid, &sk, act)?;
                                                                    }
                                                                    let m = fr::fetch_manifest(&base, &pid, &sk)?;
                                                                    Ok(OnboardingJob::Mutated { action: act.into(), manifest: m })
                                                                });
                                                            }
                                                            Err(e) => st.status_err = Some(e),
                                                        }
                                                    };
                                                    if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-unpublish"))).clicked() {
                                                        run_act("unpublish", &mut st);
                                                    }
                                                    if ui.add_enabled(!busy, egui::Button::new(t!("build-fullrevenue-btn-delete"))).clicked() {
                                                        run_act("delete", &mut st);
                                                    }
                                                });
                                            }
                                        }
                                    }
                                    LeftPanelTab::Blocks => {
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-onb-blocks-hint"))
                                                .size(11.0)
                                                .color(color(ui, Role::FormTextMuted)),
                                        );
                                        ui.add_space(6.0);
                                        let pal_key = Id::new(DRAG_PALETTE_ID);
                                        for bkind in BlockKind::ALL {
                                            let resp = egui::Frame::new()
                                                .fill(color(ui, Role::BgWindow))
                                                .stroke(Stroke::new(1.0, color(ui, Role::FormCardEdge)))
                                                .corner_radius(CornerRadius::same(7))
                                                .inner_margin(Margin::symmetric(10, 7))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            RichText::new(bkind.icon())
                                                                .size(13.0)
                                                                .strong()
                                                                .color(color(ui, Role::FormAccent)),
                                                        );
                                                        ui.label(
                                                            RichText::new(bkind.label())
                                                                .size(12.0)
                                                                .color(color(ui, Role::FormText)),
                                                        );
                                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                            ui.label(RichText::new("+").size(12.0).color(color(ui, Role::FormTextMuted)));
                                                        });
                                                    });
                                                })
                                                .response
                                                .interact(Sense::click_and_drag());
                                            if resp.hovered() {
                                                ctx.set_cursor_icon(egui::CursorIcon::Grab);
                                            }
                                            if resp.drag_started() {
                                                ctx.data_mut(|d| d.insert_temp(pal_key, bkind.code().to_string()));
                                            }
                                            if resp.clicked() {
                                                let seq = st.next_id();
                                                let blk = OnboardingBlock::new_default(bkind, seq);
                                                if let Some(scr) = st.doc.screens.get_mut(st.screen_index) {
                                                    scr.blocks.push(blk);
                                                    st.selected_block_idx = Some(scr.blocks.len() - 1);
                                                    st.inspector_tab = InspectorTab::Element;
                                                }
                                            }
                                            ui.add_space(5.0);
                                        }
                                    }
                                }
                            });
                        });
                    },
                );

                ui.add_space(10.0);

                // =============================================================
                // CENTER CANVAS: Real FullApp Phone Frame (Edit & Interactive Preview)
                // =============================================================
                ui.allocate_ui_with_layout(
                    vec2(center_w, total_h),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        let phone_h = (total_h - 44.0).max(380.0);
                        let drag_blk_key = Id::new(DRAG_BLOCK_ID);
                        let drag_pal_key = Id::new(DRAG_PALETTE_ID);
                        let mut dragging_blk: Option<usize> = ctx.data(|d| d.get_temp::<usize>(drag_blk_key));
                        let dragging_pal: Option<BlockKind> = ctx
                            .data(|d| d.get_temp::<String>(drag_pal_key))
                            .map(|s| BlockKind::from_code(&s));
                        let pointer = ui.input(|i| i.pointer.interact_pos());
                        let mut drop_slot: Option<usize> = None;

                        let mut blk_move_up: Option<usize> = None;
                        let mut blk_move_dn: Option<usize> = None;
                        let mut blk_dup: Option<usize> = None;
                        let mut blk_del: Option<usize> = None;
                        let mut trigger_cta = false;
                        let mut trigger_back = false;
                        let mut trigger_skip = false;
                        let mut trigger_restart = false;

                        let screen_count = st.doc.screens.len().max(1);
                        let cur_idx = st.screen_index;
                        let locale = st.locale.clone();
                        let mode = st.canvas_mode;

                        let phone_out = draw_studio_phone(
                            ui,
                            &st.phone,
                            th_bg,
                            "fr-onb-phone",
                            vec2(center_w, phone_h),
                            |ui, s| {
                                let scr = &st.doc.screens[cur_idx];
                                // Top nav row inside phone: Back / Progress Bar / Skip
                                ui.horizontal(|ui| {
                                    if cur_idx > 0 {
                                        if ui
                                            .add(
                                                egui::Button::new(RichText::new("‹").size(16.0 * s).strong().color(th_text))
                                                    .frame(false),
                                            )
                                            .clicked()
                                        {
                                            trigger_back = true;
                                        }
                                    }
                                    let bar_w = (ui.available_width() - if scr.allow_skip { 44.0 * s } else { 8.0 }).max(40.0);
                                    let (bar_r, _) = ui.allocate_exact_size(vec2(bar_w, 5.0 * s), Sense::hover());
                                    let pct = ((cur_idx + 1) as f32 / screen_count as f32).clamp(0.05, 1.0);
                                    ui.painter().rect_filled(bar_r, CornerRadius::same(3), th_muted.gamma_multiply(0.22));
                                    ui.painter().rect_filled(
                                        Rect::from_min_size(bar_r.min, vec2(bar_r.width() * pct, bar_r.height())),
                                        CornerRadius::same(3),
                                        th_primary,
                                    );
                                    if scr.allow_skip {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(t!("build-fullrevenue-onb-skip"))
                                                        .size(11.0 * s)
                                                        .color(th_muted),
                                                )
                                                .frame(false),
                                            )
                                            .clicked()
                                        {
                                            trigger_skip = true;
                                        }
                                    }
                                });

                                ui.add_space(10.0 * s);

                                if mode == CanvasMode::Preview && st.preview_completed {
                                    // Completed Paywall Handoff summary in Interactive Preview
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(16.0 * s);
                                        ui.label(RichText::new("💎").size(34.0 * s));
                                        ui.add_space(6.0 * s);
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-onb-preview-handoff-title"))
                                                .size(17.0 * s)
                                                .strong()
                                                .color(th_text),
                                        );
                                        ui.add_space(4.0 * s);
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-onb-preview-handoff-sub"))
                                                .size(11.5 * s)
                                                .color(th_muted),
                                        );
                                        ui.add_space(12.0 * s);
                                        egui::Frame::new()
                                            .fill(th_surface)
                                            .stroke(Stroke::new(1.0, th_primary.gamma_multiply(0.35)))
                                            .corner_radius(CornerRadius::same((th_rad * s).round() as u8))
                                            .inner_margin(Margin::same((10.0 * s).round() as i8))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                if st.preview_answers.is_empty() {
                                                    ui.label(RichText::new("No answers recorded").size(11.0 * s).color(th_muted));
                                                } else {
                                                    for (k, v) in &st.preview_answers {
                                                        ui.label(RichText::new(format!("{k}: {v}")).size(11.5 * s).strong().color(th_text));
                                                    }
                                                }
                                            });
                                        ui.add_space(14.0 * s);
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(t!("build-fullrevenue-onb-preview-restart"))
                                                        .size(12.5 * s)
                                                        .strong()
                                                        .color(contrast_ink(th_primary)),
                                                )
                                                .fill(th_primary)
                                                .corner_radius(CornerRadius::same((th_rad * s).round() as u8))
                                                .min_size(vec2(ui.available_width(), 38.0 * s)),
                                            )
                                            .clicked()
                                        {
                                            trigger_restart = true;
                                        }
                                    });
                                    return;
                                }

                                // Screen Title & Subtitle
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new(scr.title_for(&locale))
                                            .size(19.0 * s)
                                            .strong()
                                            .color(th_text),
                                    );
                                    let sub = scr.subtitle_for(&locale);
                                    if !sub.is_empty() {
                                        ui.add_space(4.0 * s);
                                        ui.label(RichText::new(sub).size(12.0 * s).color(th_muted));
                                    }
                                });
                                ui.add_space(12.0 * s);

                                // Render Blocks inside Phone Screen
                                let blk_count = st.doc.screens[cur_idx].blocks.len();
                                for bi in 0..blk_count {
                                    let is_selected = mode == CanvasMode::Edit && st.selected_block_idx == Some(bi);
                                    let blk = st.doc.screens[cur_idx].blocks[bi].clone();

                                    let block_frame = egui::Frame::new()
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(if is_selected {
                                            Stroke::new(1.5, th_primary)
                                        } else {
                                            Stroke::NONE
                                        })
                                        .corner_radius(CornerRadius::same((8.0 * s).round() as u8))
                                        .inner_margin(Margin::same(if is_selected { 4 } else { 1 }));

                                    let resp = block_frame.show(ui, |ui| {
                                        ui.set_width(ui.available_width());

                                        // Floating toolbar in Edit mode when block is selected
                                        if is_selected {
                                            ui.horizontal(|ui| {
                                                let grip = ui.add(
                                                    egui::Label::new(
                                                        RichText::new(format!("⋮⋮ {}", blk.kind.label()))
                                                            .size(10.0)
                                                            .strong()
                                                            .color(th_primary),
                                                    )
                                                    .sense(Sense::click_and_drag()),
                                                );
                                                if grip.drag_started() {
                                                    dragging_blk = Some(bi);
                                                    ctx.data_mut(|d| d.insert_temp(drag_blk_key, bi));
                                                }
                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    if ui.small_button("×").clicked() { blk_del = Some(bi); }
                                                    if ui.small_button("⧉").clicked() { blk_dup = Some(bi); }
                                                    if bi + 1 < blk_count && ui.small_button("↓").clicked() { blk_move_dn = Some(bi); }
                                                    if bi > 0 && ui.small_button("↑").clicked() { blk_move_up = Some(bi); }
                                                });
                                            });
                                        }

                                        let r_px = (th_rad * s).round() as u8;
                                        match blk.kind {
                                            BlockKind::Heading => {
                                                ui.vertical_centered(|ui| {
                                                    ui.label(RichText::new(blk.text_for(&locale)).size(16.0 * s).strong().color(th_text));
                                                });
                                            }
                                            BlockKind::Subtitle => {
                                                ui.vertical_centered(|ui| {
                                                    ui.label(RichText::new(blk.text_for(&locale)).size(12.0 * s).color(th_muted));
                                                });
                                            }
                                            BlockKind::Image => {
                                                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 86.0 * s), Sense::hover());
                                                let p = ui.painter();
                                                p.rect_filled(r, CornerRadius::same(r_px), th_primary.gamma_multiply(0.14));
                                                p.rect_stroke(r, CornerRadius::same(r_px), Stroke::new(1.0, th_primary.gamma_multiply(0.35)), StrokeKind::Inside);
                                                p.circle_filled(r.center(), 20.0 * s, th_primary.gamma_multiply(0.28));
                                                p.text(r.center(), Align2::CENTER_CENTER, "✦", FontId::proportional(20.0 * s), th_primary);
                                            }
                                            BlockKind::SingleChoice => {
                                                let key = blk.answer_key.clone();
                                                let current_val = st.preview_answers.get(&key).cloned().unwrap_or_default();
                                                for opt in &blk.options {
                                                    let chosen = mode == CanvasMode::Preview && current_val == opt.value;
                                                    let card_r = egui::Frame::new()
                                                        .fill(if chosen { th_primary.gamma_multiply(0.18) } else { th_surface })
                                                        .stroke(Stroke::new(
                                                            if chosen { 1.8 } else { 1.0 },
                                                            if chosen { th_primary } else { th_muted.gamma_multiply(0.28) },
                                                        ))
                                                        .corner_radius(CornerRadius::same(r_px))
                                                        .inner_margin(Margin::symmetric((10.0 * s).round() as i8, (9.0 * s).round() as i8))
                                                        .show(ui, |ui| {
                                                            ui.set_width(ui.available_width());
                                                            ui.horizontal(|ui| {
                                                                ui.label(RichText::new(&opt.emoji).size(15.0 * s));
                                                                ui.label(RichText::new(&opt.label).size(12.5 * s).strong().color(th_text));
                                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                    ui.label(
                                                                        RichText::new(if chosen { "●" } else { "○" })
                                                                            .size(13.0 * s)
                                                                            .color(if chosen { th_primary } else { th_muted }),
                                                                    );
                                                                });
                                                            });
                                                        })
                                                        .response
                                                        .interact(Sense::click());
                                                    if card_r.clicked() && mode == CanvasMode::Preview && !key.is_empty() {
                                                        st.preview_answers.insert(key.clone(), opt.value.clone());
                                                    }
                                                    ui.add_space(6.0 * s);
                                                }
                                            }
                                            BlockKind::MultiChoice => {
                                                let key = blk.answer_key.clone();
                                                let current_csv = st.preview_answers.get(&key).cloned().unwrap_or_default();
                                                let mut selected_set: Vec<String> = current_csv
                                                    .split(',')
                                                    .map(str::trim)
                                                    .filter(|v| !v.is_empty())
                                                    .map(str::to_string)
                                                    .collect();
                                                for opt in &blk.options {
                                                    let chosen = mode == CanvasMode::Preview && selected_set.iter().any(|v| v == &opt.value);
                                                    let card_r = egui::Frame::new()
                                                        .fill(if chosen { th_primary.gamma_multiply(0.18) } else { th_surface })
                                                        .stroke(Stroke::new(
                                                            if chosen { 1.8 } else { 1.0 },
                                                            if chosen { th_primary } else { th_muted.gamma_multiply(0.28) },
                                                        ))
                                                        .corner_radius(CornerRadius::same(r_px))
                                                        .inner_margin(Margin::symmetric((10.0 * s).round() as i8, (9.0 * s).round() as i8))
                                                        .show(ui, |ui| {
                                                            ui.set_width(ui.available_width());
                                                            ui.horizontal(|ui| {
                                                                ui.label(RichText::new(&opt.emoji).size(15.0 * s));
                                                                ui.label(RichText::new(&opt.label).size(12.5 * s).strong().color(th_text));
                                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                    ui.label(
                                                                        RichText::new(if chosen { "☑" } else { "☐" })
                                                                            .size(13.0 * s)
                                                                            .color(if chosen { th_primary } else { th_muted }),
                                                                    );
                                                                });
                                                            });
                                                        })
                                                        .response
                                                        .interact(Sense::click());
                                                    if card_r.clicked() && mode == CanvasMode::Preview && !key.is_empty() {
                                                        if let Some(pos) = selected_set.iter().position(|v| v == &opt.value) {
                                                            selected_set.remove(pos);
                                                        } else {
                                                            selected_set.push(opt.value.clone());
                                                        }
                                                        st.preview_answers.insert(key.clone(), selected_set.join(","));
                                                    }
                                                    ui.add_space(6.0 * s);
                                                }
                                            }
                                            BlockKind::TextInput => {
                                                let key = blk.answer_key.clone();
                                                let entry = st.preview_answers.entry(key).or_default();
                                                ui.label(RichText::new(blk.text_for(&locale)).size(11.5 * s).color(th_muted));
                                                ui.add_sized(
                                                    [ui.available_width(), 32.0 * s],
                                                    egui::TextEdit::singleline(entry).hint_text("Type here…"),
                                                );
                                            }
                                            BlockKind::Slider => {
                                                let key = blk.answer_key.clone();
                                                let mut val: f32 = st
                                                    .preview_answers
                                                    .get(&key)
                                                    .and_then(|v| v.parse::<f32>().ok())
                                                    .unwrap_or(((blk.slider_min + blk.slider_max) * 0.5).round());
                                                egui::Frame::new()
                                                    .fill(th_surface)
                                                    .corner_radius(CornerRadius::same(r_px))
                                                    .inner_margin(Margin::same((10.0 * s).round() as i8))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.vertical_centered(|ui| {
                                                            ui.label(
                                                                RichText::new(format!("{} {}", val.round() as i32, blk.slider_unit))
                                                                    .size(20.0 * s)
                                                                    .strong()
                                                                    .color(th_primary),
                                                            );
                                                            let sl = egui::Slider::new(&mut val, blk.slider_min..=blk.slider_max)
                                                                .step_by(blk.slider_step.max(1.0) as f64)
                                                                .show_value(false);
                                                            if ui.add(sl).changed() && !key.is_empty() {
                                                                st.preview_answers.insert(key, (val.round() as i32).to_string());
                                                            }
                                                        });
                                                    });
                                            }
                                            BlockKind::Checklist => {
                                                for line in blk.text_for(&locale).lines().filter(|l| !l.trim().is_empty()) {
                                                    ui.horizontal(|ui| {
                                                        ui.label(RichText::new("✓").size(12.5 * s).strong().color(th_primary));
                                                        ui.label(RichText::new(line.trim()).size(12.0 * s).color(th_text));
                                                    });
                                                    ui.add_space(3.0 * s);
                                                }
                                            }
                                            BlockKind::Testimonial => {
                                                egui::Frame::new()
                                                    .fill(th_surface)
                                                    .stroke(Stroke::new(1.0, th_accent.gamma_multiply(0.35)))
                                                    .corner_radius(CornerRadius::same(r_px))
                                                    .inner_margin(Margin::same((10.0 * s).round() as i8))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.label(RichText::new("★★★★★").size(12.5 * s).color(th_accent));
                                                        ui.add_space(3.0 * s);
                                                        ui.label(RichText::new(blk.text_for(&locale)).size(11.5 * s).italics().color(th_text));
                                                    });
                                            }
                                            BlockKind::Loader => {
                                                egui::Frame::new()
                                                    .fill(th_surface)
                                                    .corner_radius(CornerRadius::same(r_px))
                                                    .inner_margin(Margin::same((14.0 * s).round() as i8))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.vertical_centered(|ui| {
                                                            ui.label(RichText::new("84%").size(24.0 * s).strong().color(th_primary));
                                                            ui.add_space(4.0 * s);
                                                            let (pr, _) = ui.allocate_exact_size(vec2(ui.available_width() - 16.0, 7.0 * s), Sense::hover());
                                                            ui.painter().rect_filled(pr, CornerRadius::same(4), th_muted.gamma_multiply(0.2));
                                                            ui.painter().rect_filled(Rect::from_min_size(pr.min, vec2(pr.width() * 0.84, pr.height())), CornerRadius::same(4), th_primary);
                                                            ui.add_space(6.0 * s);
                                                            ui.label(RichText::new(blk.text_for(&locale)).size(11.5 * s).color(th_muted));
                                                        });
                                                    });
                                            }
                                            BlockKind::PermissionPrompt => {
                                                let key = blk.answer_key.clone();
                                                let enabled = st.preview_answers.get(&key).is_some_and(|v| v == "true");
                                                egui::Frame::new()
                                                    .fill(th_surface)
                                                    .stroke(Stroke::new(1.0, th_primary.gamma_multiply(0.35)))
                                                    .corner_radius(CornerRadius::same(r_px))
                                                    .inner_margin(Margin::same((12.0 * s).round() as i8))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.vertical_centered(|ui| {
                                                            ui.label(RichText::new("🔔").size(24.0 * s));
                                                            ui.add_space(4.0 * s);
                                                            ui.label(RichText::new(blk.text_for(&locale)).size(12.0 * s).color(th_text));
                                                            ui.add_space(6.0 * s);
                                                            if mode == CanvasMode::Preview {
                                                                let lbl = if enabled { "Allowed ✓" } else { "Allow Notifications" };
                                                                if ui.button(lbl).clicked() && !key.is_empty() {
                                                                    st.preview_answers.insert(key, "true".into());
                                                                }
                                                            }
                                                        });
                                                    });
                                            }
                                            BlockKind::Spacer => {
                                                ui.add_space(blk.spacer_h * s);
                                            }
                                        }
                                    });

                                    let brect = resp.response.rect;
                                    if mode == CanvasMode::Edit {
                                        let hit = ui.interact(brect, Id::new(("fr-onb-blk-hit", cur_idx, bi)), Sense::click());
                                        if hit.clicked() {
                                            st.selected_block_idx = Some(bi);
                                            st.inspector_tab = InspectorTab::Element;
                                        }
                                        if (dragging_blk.is_some() || dragging_pal.is_some())
                                            && pointer.is_some_and(|p| brect.contains(p))
                                        {
                                            drop_slot = Some(bi);
                                            ui.painter().hline(
                                                brect.left()..=brect.right(),
                                                brect.top(),
                                                Stroke::new(2.5, color(ui, Role::BuildCanvasDropTarget)),
                                            );
                                        }
                                    }
                                    ui.add_space(8.0 * s);
                                }

                                // Primary CTA button at bottom of phone screen
                                ui.add_space(6.0 * s);
                                let cta_lbl = st.doc.screens[cur_idx].cta_for(&locale).to_string();
                                let cta_resp = ui.add(
                                    egui::Button::new(
                                        RichText::new(cta_lbl)
                                            .size(13.5 * s)
                                            .strong()
                                            .color(contrast_ink(th_primary)),
                                    )
                                    .fill(th_primary)
                                    .corner_radius(CornerRadius::same((th_rad * s).round() as u8))
                                    .min_size(vec2(ui.available_width(), 40.0 * s)),
                                );
                                if cta_resp.clicked() && mode == CanvasMode::Preview {
                                    trigger_cta = true;
                                }
                            },
                        );

                        // Apply block edits & D&D drops
                        if let Some(scr) = st.doc.screens.get_mut(cur_idx) {
                            if let Some(i) = blk_move_up.filter(|&i| i > 0) {
                                scr.blocks.swap(i, i - 1);
                                st.selected_block_idx = Some(i - 1);
                            }
                            if let Some(i) = blk_move_dn.filter(|&i| i + 1 < scr.blocks.len()) {
                                scr.blocks.swap(i, i + 1);
                                st.selected_block_idx = Some(i + 1);
                            }
                            if let Some(i) = blk_dup {
                                let seq = st.next_seq + 1;
                                st.next_seq = seq;
                                let mut c = scr.blocks[i].clone();
                                c.id = format!("blk_{seq}");
                                scr.blocks.insert(i + 1, c);
                                st.selected_block_idx = Some(i + 1);
                            }
                            if let Some(i) = blk_del {
                                scr.blocks.remove(i);
                                st.selected_block_idx = if scr.blocks.is_empty() {
                                    None
                                } else {
                                    Some(i.min(scr.blocks.len() - 1))
                                };
                            }
                        }

                        // Handle D&D release for block reorder
                        if let Some(from) = dragging_blk {
                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                            if ui.input(|i| i.pointer.any_released()) {
                                if let Some(to) = drop_slot {
                                    if let Some(scr) = st.doc.screens.get_mut(cur_idx) {
                                        if from < scr.blocks.len() && to < scr.blocks.len() && from != to {
                                            let item = scr.blocks.remove(from);
                                            scr.blocks.insert(to, item);
                                            st.selected_block_idx = Some(to);
                                        }
                                    }
                                }
                                ctx.data_mut(|d| d.remove::<usize>(drag_blk_key));
                            }
                        }

                        // Handle D&D release from Blocks palette → Phone canvas
                        if let Some(pkind) = dragging_pal {
                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                            let over_phone = pointer.is_some_and(|p| phone_out.screen_rect.contains(p));
                            if over_phone {
                                ui.painter().rect_stroke(
                                    phone_out.content_rect,
                                    CornerRadius::same(12),
                                    Stroke::new(2.0, color(ui, Role::BuildCanvasDropTarget)),
                                    StrokeKind::Inside,
                                );
                            }
                            if ui.input(|i| i.pointer.any_released()) {
                                if over_phone {
                                    let seq = st.next_id();
                                    let new_blk = OnboardingBlock::new_default(pkind, seq);
                                    if let Some(scr) = st.doc.screens.get_mut(cur_idx) {
                                        let pos = drop_slot.unwrap_or(scr.blocks.len()).min(scr.blocks.len());
                                        scr.blocks.insert(pos, new_blk);
                                        st.selected_block_idx = Some(pos);
                                        st.inspector_tab = InspectorTab::Element;
                                    }
                                }
                                ctx.data_mut(|d| d.remove::<String>(drag_pal_key));
                            }
                        }

                        // Interactive preview navigation (with conditional branching!)
                        if trigger_restart {
                            st.preview_answers.clear();
                            st.preview_history.clear();
                            st.preview_completed = false;
                            st.screen_index = 0;
                        } else if trigger_back {
                            if let Some(prev) = st.preview_history.pop() {
                                st.screen_index = prev;
                            } else if st.screen_index > 0 {
                                st.screen_index -= 1;
                            }
                            st.preview_completed = false;
                        } else if trigger_skip || trigger_cta {
                            if trigger_cta {
                                if let Some(next_i) = evaluate_next_screen(&st) {
                                    st.preview_history.push(st.screen_index);
                                    st.screen_index = next_i;
                                } else {
                                    st.preview_completed = true;
                                }
                            } else if st.screen_index + 1 < st.doc.screens.len() {
                                st.preview_history.push(st.screen_index);
                                st.screen_index += 1;
                            } else {
                                st.preview_completed = true;
                            }
                        }

                        // Compact bottom screen stepper
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(st.screen_index > 0, egui::Button::new(t!("build-fullrevenue-onb-prev")))
                                .clicked()
                            {
                                st.screen_index -= 1;
                                st.selected_block_idx = st.doc.screens[st.screen_index].blocks.first().map(|_| 0);
                                st.preview_completed = false;
                            }
                            let step_lbl = t!(
                                "build-fullrevenue-onb-screen-step",
                                current = st.screen_index + 1,
                                total = st.doc.screens.len().max(1)
                            );
                            ui.label(RichText::new(step_lbl).size(12.0).strong().color(color(ui, Role::FormText)));
                            if ui
                                .add_enabled(
                                    st.screen_index + 1 < st.doc.screens.len(),
                                    egui::Button::new(t!("build-fullrevenue-onb-next")),
                                )
                                .clicked()
                            {
                                st.screen_index += 1;
                                st.selected_block_idx = st.doc.screens[st.screen_index].blocks.first().map(|_| 0);
                                st.preview_completed = false;
                            }
                        });
                    },
                );

                ui.add_space(10.0);

                // =============================================================
                // RIGHT INSPECTOR: Element | Screen | Theme | Analytics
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
                                    (InspectorTab::Element, t!("build-fullrevenue-onb-insp-element")),
                                    (InspectorTab::Screen, t!("build-fullrevenue-onb-insp-screen")),
                                    (InspectorTab::Theme, t!("build-fullrevenue-onb-insp-theme")),
                                    (InspectorTab::Analytics, t!("build-fullrevenue-onb-tab-analytics")),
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

                            ScrollArea::vertical().id_salt("fr-onb-right-scroll").show(ui, |ui| {
                                let loc = st.locale.clone();
                                match st.inspector_tab {
                                    InspectorTab::Element => {
                                        let Some(bi) = st.selected_block_idx else {
                                            ui.label(RichText::new(t!("build-fullrevenue-onb-select-block-hint")).size(12.0).color(color(ui, Role::FormTextMuted)));
                                            return;
                                        };
                                        let Some(blk) = st.doc.screens.get_mut(st.screen_index).and_then(|s| s.blocks.get_mut(bi)) else {
                                            ui.label(RichText::new(t!("build-fullrevenue-onb-select-block-hint")).size(12.0).color(color(ui, Role::FormTextMuted)));
                                            return;
                                        };

                                        ui.label(
                                            RichText::new(format!("{} {}", blk.kind.icon(), blk.kind.label()))
                                                .size(13.5)
                                                .strong()
                                                .color(color(ui, Role::FormText)),
                                        );
                                        ui.add_space(6.0);

                                        if blk.kind != BlockKind::Spacer {
                                            let bkind = blk.kind;
                                            ui.label(
                                                RichText::new(format!("{} ({})", t!("build-fullrevenue-onb-text-label"), loc))
                                                    .size(11.5)
                                                    .color(color(ui, Role::FormTextMuted)),
                                            );
                                            let txt = blk.text_mut(&loc);
                                            if matches!(bkind, BlockKind::Checklist | BlockKind::Testimonial | BlockKind::Subtitle) {
                                                ui.add_sized([ui.available_width(), 64.0], egui::TextEdit::multiline(txt));
                                            } else {
                                                ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(txt));
                                            }
                                            ui.add_space(8.0);
                                        }

                                        if matches!(
                                            blk.kind,
                                            BlockKind::SingleChoice
                                                | BlockKind::MultiChoice
                                                | BlockKind::TextInput
                                                | BlockKind::Slider
                                                | BlockKind::PermissionPrompt
                                        ) {
                                            ui.label(RichText::new("answer_key").size(11.0).color(color(ui, Role::FormTextMuted)));
                                            ui.add_sized([ui.available_width(), 26.0], egui::TextEdit::singleline(&mut blk.answer_key));
                                            ui.add_space(4.0);
                                            ui.label(RichText::new("attribute_key").size(11.0).color(color(ui, Role::FormTextMuted)));
                                            ui.add_sized([ui.available_width(), 26.0], egui::TextEdit::singleline(&mut blk.attribute_key));
                                            ui.add_space(8.0);
                                        }

                                        // Visual Quiz Option Editor (Emoji + Label + Value + Reorder + Add/Delete)
                                        if matches!(blk.kind, BlockKind::SingleChoice | BlockKind::MultiChoice) {
                                            ui.label(RichText::new(t!("build-fullrevenue-onb-options-title")).size(12.0).strong().color(color(ui, Role::FormText)));
                                            ui.add_space(4.0);
                                            let mut swap: Option<(usize, usize)> = None;
                                            let mut remove_i: Option<usize> = None;
                                            let olen = blk.options.len();
                                            for (oi, opt) in blk.options.iter_mut().enumerate() {
                                                ui.horizontal(|ui| {
                                                    ui.add_sized([34.0, 24.0], egui::TextEdit::singleline(&mut opt.emoji));
                                                    ui.add_sized([(ui.available_width() - 135.0).max(70.0), 24.0], egui::TextEdit::singleline(&mut opt.label));
                                                    ui.add_sized([62.0, 24.0], egui::TextEdit::singleline(&mut opt.value));
                                                    if oi > 0 && ui.small_button("↑").clicked() { swap = Some((oi, oi - 1)); }
                                                    if oi + 1 < olen && ui.small_button("↓").clicked() { swap = Some((oi, oi + 1)); }
                                                    if olen > 1 && ui.small_button("×").clicked() { remove_i = Some(oi); }
                                                });
                                                ui.add_space(3.0);
                                            }
                                            if let Some((a, b)) = swap {
                                                blk.options.swap(a, b);
                                            }
                                            if let Some(ri) = remove_i {
                                                blk.options.remove(ri);
                                            }
                                            if ui.button(t!("build-fullrevenue-onb-add-option")).clicked() {
                                                let n = blk.options.len() + 1;
                                                blk.options.push(ChoiceOption {
                                                    id: format!("opt_new_{n}"),
                                                    emoji: "✨".into(),
                                                    label: format!("Option {n}"),
                                                    value: format!("option_{n}"),
                                                });
                                            }
                                        }

                                        if blk.kind == BlockKind::Slider {
                                            ui.horizontal(|ui| {
                                                ui.label("Min");
                                                ui.add(egui::DragValue::new(&mut blk.slider_min));
                                                ui.label("Max");
                                                ui.add(egui::DragValue::new(&mut blk.slider_max));
                                                ui.label("Step");
                                                ui.add(egui::DragValue::new(&mut blk.slider_step).range(1.0..=50.0));
                                            });
                                            ui.add_space(4.0);
                                            ui.label(RichText::new("Unit").size(11.0).color(color(ui, Role::FormTextMuted)));
                                            ui.add_sized([ui.available_width(), 26.0], egui::TextEdit::singleline(&mut blk.slider_unit));
                                        }

                                        if blk.kind == BlockKind::Image {
                                            ui.label(RichText::new("Image URL").size(11.0).color(color(ui, Role::FormTextMuted)));
                                            ui.add_sized([ui.available_width(), 26.0], egui::TextEdit::singleline(&mut blk.image_url).hint_text("https://…"));
                                        }

                                        if blk.kind == BlockKind::PermissionPrompt {
                                            ui.label(RichText::new("Permission Type").size(11.0).color(color(ui, Role::FormTextMuted)));
                                            egui::ComboBox::from_id_salt("fr-onb-perm-type")
                                                .selected_text(&blk.permission_type)
                                                .width(ui.available_width())
                                                .show_ui(ui, |ui| {
                                                    for pt in ["push_notifications", "app_tracking", "location", "health_kit"] {
                                                        ui.selectable_value(&mut blk.permission_type, pt.to_string(), pt);
                                                    }
                                                });
                                        }

                                        if blk.kind == BlockKind::Spacer {
                                            ui.add(egui::Slider::new(&mut blk.spacer_h, 4.0..=64.0).text("Height"));
                                        }
                                    }

                                    InspectorTab::Screen => {
                                        let screen_targets: Vec<(String, String)> = st
                                            .doc
                                            .screens
                                            .iter()
                                            .enumerate()
                                            .map(|(i, s)| (s.id.clone(), format!("{}. {}", i + 1, s.title_for(&loc))))
                                            .collect();

                                        let scr = &mut st.doc.screens[st.screen_index];
                                        ui.label(RichText::new(t!("build-fullrevenue-onb-screen-type")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                        egui::ComboBox::from_id_salt("fr-onb-scr-kind")
                                            .selected_text(scr.kind.label())
                                            .width(ui.available_width())
                                            .show_ui(ui, |ui| {
                                                for k in ScreenKind::ALL {
                                                    ui.selectable_value(&mut scr.kind, k, k.label());
                                                }
                                            });
                                        ui.add_space(6.0);

                                        ui.label(RichText::new(format!("Title ({loc})")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                        ui.add_sized([ui.available_width(), 26.0], egui::TextEdit::singleline(OnboardingScreen::set_loc_mut(&mut scr.title, &loc)));
                                        ui.add_space(6.0);

                                        ui.label(RichText::new(format!("Subtitle ({loc})")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                        ui.add_sized([ui.available_width(), 44.0], egui::TextEdit::multiline(OnboardingScreen::set_loc_mut(&mut scr.subtitle, &loc)));
                                        ui.add_space(6.0);

                                        ui.label(RichText::new(format!("CTA ({loc})")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                        ui.add_sized([ui.available_width(), 26.0], egui::TextEdit::singleline(OnboardingScreen::set_loc_mut(&mut scr.cta, &loc)));
                                        ui.add_space(6.0);

                                        ui.checkbox(&mut scr.allow_skip, t!("build-fullrevenue-onb-allow-skip"));
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new("Auto-advance (ms)").size(11.5).color(color(ui, Role::FormTextMuted)));
                                            ui.add(egui::DragValue::new(&mut scr.auto_advance_ms).speed(100).range(0..=15000));
                                        });

                                        ui.add_space(10.0);
                                        ui.separator();
                                        ui.add_space(6.0);

                                        // Visual Branching Rules Editor
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-onb-branching-title"))
                                                .size(12.5)
                                                .strong()
                                                .color(color(ui, Role::FormText)),
                                        );
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-onb-branching-help"))
                                                .size(11.0)
                                                .color(color(ui, Role::FormTextMuted)),
                                        );
                                        ui.add_space(6.0);

                                        let mut del_rule: Option<usize> = None;
                                        for (ri, rule) in scr.rules.iter_mut().enumerate() {
                                            egui::Frame::new()
                                                .fill(color(ui, Role::BgWindow))
                                                .stroke(Stroke::new(1.0, color(ui, Role::FormCardEdge)))
                                                .corner_radius(CornerRadius::same(7))
                                                .inner_margin(Margin::same(8))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal(|ui| {
                                                        ui.label(RichText::new("IF").size(11.0).strong().color(color(ui, Role::FormAccent)));
                                                        ui.add_sized([90.0, 22.0], egui::TextEdit::singleline(&mut rule.answer_key).hint_text("answer_key"));
                                                        egui::ComboBox::from_id_salt(("fr-onb-rule-op", ri))
                                                            .selected_text(rule.op.code())
                                                            .width(64.0)
                                                            .show_ui(ui, |ui| {
                                                                for op in BranchOp::ALL {
                                                                    ui.selectable_value(&mut rule.op, op, op.code());
                                                                }
                                                            });
                                                        if ui.small_button("×").clicked() {
                                                            del_rule = Some(ri);
                                                        }
                                                    });
                                                    ui.add_space(4.0);
                                                    ui.horizontal(|ui| {
                                                        ui.add_sized([92.0, 22.0], egui::TextEdit::singleline(&mut rule.value).hint_text("value"));
                                                        ui.label("→");
                                                        let target_lbl = screen_targets
                                                            .iter()
                                                            .find(|(id, _)| id == &rule.target_screen_id)
                                                            .map(|(_, l)| l.as_str())
                                                            .unwrap_or("Target");
                                                        egui::ComboBox::from_id_salt(("fr-onb-rule-target", ri))
                                                            .selected_text(target_lbl)
                                                            .width((ui.available_width() - 10.0).max(90.0))
                                                            .show_ui(ui, |ui| {
                                                                for (id, label) in &screen_targets {
                                                                    ui.selectable_value(&mut rule.target_screen_id, id.clone(), label);
                                                                }
                                                            });
                                                    });
                                                });
                                            ui.add_space(5.0);
                                        }
                                        if let Some(di) = del_rule {
                                            scr.rules.remove(di);
                                        }
                                        if ui.button(t!("build-fullrevenue-onb-add-rule")).clicked() {
                                            let default_key = scr
                                                .blocks
                                                .iter()
                                                .find(|b| !b.answer_key.is_empty())
                                                .map(|b| b.answer_key.clone())
                                                .unwrap_or_else(|| "fitness_goal".into());
                                            let default_target = screen_targets
                                                .last()
                                                .map(|(id, _)| id.clone())
                                                .unwrap_or_default();
                                            scr.rules.push(BranchRule {
                                                answer_key: default_key,
                                                op: BranchOp::Eq,
                                                value: String::new(),
                                                target_screen_id: default_target,
                                            });
                                        }

                                        ui.add_space(10.0);
                                        ui.checkbox(&mut st.show_raw_json, t!("build-fullrevenue-onb-edit-json"));
                                        if st.show_raw_json {
                                            let mut json_preview = serde_json::to_string_pretty(&st.doc.to_value()).unwrap_or_default();
                                            ui.add_sized(
                                                [ui.available_width(), 140.0],
                                                egui::TextEdit::multiline(&mut json_preview).code_editor(),
                                            );
                                        }
                                    }

                                    InspectorTab::Theme => {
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
                                            st.apply_app_theme(&tokens);
                                        }
                                        ui.add_space(6.0);
                                        ui.checkbox(&mut st.phone.auto_theme, t!("build-fullrevenue-auto-align-desc"));
                                        ui.add_space(8.0);

                                        let mut manual_edit = false;
                                        manual_edit |= color_picker_row(ui, "onb-bg", &t!("build-fullrevenue-pw-field-bg"), &mut st.doc.theme.background, tokens.primary_background);
                                        ui.add_space(4.0);
                                        manual_edit |= color_picker_row(ui, "onb-surf", &t!("build-fullrevenue-color-surface"), &mut st.doc.theme.surface, tokens.secondary_background);
                                        ui.add_space(4.0);
                                        manual_edit |= color_picker_row(ui, "onb-prim", &t!("build-fullrevenue-color-primary"), &mut st.doc.theme.primary, tokens.primary);
                                        ui.add_space(4.0);
                                        manual_edit |= color_picker_row(ui, "onb-acc", &t!("build-fullrevenue-pw-field-accent"), &mut st.doc.theme.accent, tokens.secondary);
                                        ui.add_space(4.0);
                                        manual_edit |= color_picker_row(ui, "onb-txt", &t!("build-fullrevenue-pw-field-text"), &mut st.doc.theme.text, tokens.primary_text);
                                        ui.add_space(4.0);
                                        manual_edit |= color_picker_row(ui, "onb-mut", &t!("build-fullrevenue-color-muted"), &mut st.doc.theme.muted_text, tokens.secondary_text);
                                        if manual_edit {
                                            st.phone.auto_theme = false;
                                        }

                                        ui.add_space(10.0);
                                        ui.add(
                                            egui::Slider::new(&mut st.doc.theme.corner_radius, 0.0..=24.0)
                                                .text(t!("build-fullrevenue-corner-radius")),
                                        );
                                        ui.add_space(6.0);
                                        ui.label(RichText::new(t!("build-fullrevenue-font-family")).size(11.5).color(color(ui, Role::FormTextMuted)));
                                        ui.add_sized([ui.available_width(), 26.0], egui::TextEdit::singleline(&mut st.doc.theme.font_family));
                                    }

                                    InspectorTab::Analytics => {
                                        ui.label(
                                            RichText::new(t!("build-fullrevenue-onb-analytics-title"))
                                                .size(13.0)
                                                .strong()
                                                .color(color(ui, Role::FormText)),
                                        );
                                        ui.add_space(8.0);
                                        let an = st.analytics.clone().unwrap_or_default();
                                        ui.horizontal_wrapped(|ui| {
                                            for (lbl, val) in [
                                                (t!("build-fullrevenue-onb-kpi-started"), an.started),
                                                (t!("build-fullrevenue-onb-kpi-completed"), an.completed),
                                                (t!("build-fullrevenue-onb-kpi-paywall"), an.paywall_shown),
                                                (t!("build-fullrevenue-onb-kpi-converted"), an.converted),
                                            ] {
                                                egui::Frame::new()
                                                    .fill(color(ui, Role::BgWindow))
                                                    .stroke(Stroke::new(1.0, color(ui, Role::FormCardEdge)))
                                                    .corner_radius(CornerRadius::same(8))
                                                    .inner_margin(Margin::symmetric(10, 7))
                                                    .show(ui, |ui| {
                                                        ui.set_min_width(115.0);
                                                        ui.label(RichText::new(lbl).size(10.5).color(color(ui, Role::FormTextMuted)));
                                                        ui.label(RichText::new(val.to_string()).size(17.0).strong().color(color(ui, Role::FormText)));
                                                    });
                                            }
                                        });

                                        ui.add_space(10.0);
                                        if an.screens.is_empty() {
                                            ui.label(
                                                RichText::new(t!("build-fullrevenue-onb-analytics-empty"))
                                                    .size(11.5)
                                                    .color(color(ui, Role::FormTextMuted)),
                                            );
                                        } else {
                                            for sc in &an.screens {
                                                let keep = 100u32.saturating_sub(sc.drop_off_pct);
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new(&sc.title).size(11.5).strong().color(color(ui, Role::FormText)));
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        ui.label(
                                                            RichText::new(format!("{}/{} (-{}%)", sc.completions, sc.views, sc.drop_off_pct))
                                                                .size(10.5)
                                                                .color(color(ui, Role::FormTextMuted)),
                                                        );
                                                    });
                                                });
                                                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
                                                ui.painter().rect_filled(bar, CornerRadius::same(3), color(ui, Role::FormHover));
                                                ui.painter().rect_filled(
                                                    Rect::from_min_size(bar.min, vec2(bar.width() * (keep as f32 / 100.0), bar.height())),
                                                    CornerRadius::same(3),
                                                    color(ui, Role::FormAccent),
                                                );
                                                ui.add_space(6.0);
                                            }
                                        }

                                        if let Some(answers) = an.raw.get("answers").and_then(|v| v.as_object()) {
                                            ui.add_space(8.0);
                                            ui.separator();
                                            ui.add_space(4.0);
                                            ui.label(RichText::new(t!("build-fullrevenue-onb-answer-dist")).size(12.0).strong().color(color(ui, Role::FormText)));
                                            for (k, v) in answers {
                                                ui.label(RichText::new(format!("• {k}: {v}")).size(11.0).color(color(ui, Role::FormTextMuted)));
                                            }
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
