use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub fn id() -> String {
    uuid::Uuid::new_v4().to_string()
}
pub const LANGUAGES: &[(&str, &str)] = &[
    ("en", "English (US)"),
    ("en-gb", "English (UK)"),
    ("de", "German"),
    ("fr", "French"),
    ("es", "Spanish"),
    ("it", "Italian"),
    ("pt", "Portuguese"),
    ("pt-br", "Portuguese (BR)"),
    ("nl", "Dutch"),
    ("ru", "Russian"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("zh", "Chinese (Simplified)"),
    ("zh-tw", "Chinese (Traditional)"),
    ("ar", "Arabic"),
    ("hi", "Hindi"),
    ("tr", "Turkish"),
    ("pl", "Polish"),
    ("sv", "Swedish"),
    ("da", "Danish"),
    ("no", "Norwegian"),
    ("fi", "Finnish"),
    ("th", "Thai"),
    ("vi", "Vietnamese"),
    ("id", "Indonesian"),
    ("uk", "Ukrainian"),
];
pub const OUTPUTS: &[(&str, &str, u32, u32)] = &[
    ("iphone-6.9", "iPhone 6.9\"", 1320, 2868),
    ("iphone-6.7", "iPhone 6.7\"", 1290, 2796),
    ("iphone-6.5", "iPhone 6.5\"", 1284, 2778),
    ("iphone-5.5", "iPhone 5.5\"", 1242, 2208),
    ("ipad-12.9", "iPad 12.9\"", 2048, 2732),
    ("ipad-11", "iPad 11\"", 1668, 2388),
    ("android-phone", "Android Phone", 1080, 1920),
    ("android-phone-hd", "Android Phone HD", 1440, 2560),
    ("android-tablet-7", "Android Tablet 7\"", 1200, 1920),
    ("android-tablet-10", "Android Tablet 10\"", 1600, 2560),
    ("web-og", "Open Graph", 1200, 630),
    ("web-twitter", "Twitter/X Card", 1200, 675),
    ("web-hero", "Website Hero", 1920, 1080),
    ("web-feature", "Feature Graphic", 1024, 500),
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Asset {
    pub name: String,
    pub src: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Stop {
    pub color: String,
    pub position: f32,
}
impl Default for Stop {
    fn default() -> Self {
        Self {
            color: "#ffffff".into(),
            position: 50.,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Gradient {
    pub angle: f32,
    pub stops: Vec<Stop>,
}
impl Default for Gradient {
    fn default() -> Self {
        Self {
            angle: 135.,
            stops: vec![
                Stop {
                    color: "#667eea".into(),
                    position: 0.,
                },
                Stop {
                    color: "#764ba2".into(),
                    position: 100.,
                },
            ],
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Background {
    #[serde(rename = "type")]
    pub kind: String,
    pub gradient: Gradient,
    pub solid: String,
    pub image_src: Option<String>,
    pub image_fit: String,
    pub image_blur: f32,
    pub overlay_color: String,
    pub overlay_opacity: f32,
    pub noise: bool,
    pub noise_intensity: f32,
}
impl Default for Background {
    fn default() -> Self {
        Self {
            kind: "gradient".into(),
            gradient: Gradient::default(),
            solid: "#1a1a2e".into(),
            image_src: None,
            image_fit: "cover".into(),
            image_blur: 0.,
            overlay_color: "#000000".into(),
            overlay_opacity: 0.,
            noise: false,
            noise_intensity: 10.,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Shadow {
    pub enabled: bool,
    pub color: String,
    pub blur: f32,
    pub opacity: f32,
    pub x: f32,
    pub y: f32,
}
impl Default for Shadow {
    fn default() -> Self {
        Self {
            enabled: true,
            color: "#000000".into(),
            blur: 40.,
            opacity: 30.,
            x: 0.,
            y: 20.,
        }
    }
}
impl Shadow {
    pub fn icon() -> Self {
        Self {
            enabled: false,
            blur: 20.,
            opacity: 40.,
            y: 10.,
            ..Default::default()
        }
    }
    pub fn popout() -> Self {
        Self {
            blur: 30.,
            opacity: 40.,
            y: 15.,
            ..Default::default()
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Border {
    pub enabled: bool,
    pub color: String,
    pub width: f32,
    pub opacity: f32,
}
impl Default for Border {
    fn default() -> Self {
        Self {
            enabled: false,
            color: "#1d1d1f".into(),
            width: 12.,
            opacity: 100.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Rotation {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Device {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub perspective: f32,
    pub corner_radius: f32,
    #[serde(rename = "use3D")]
    pub use_3d: bool,
    #[serde(rename = "device3D")]
    pub device_3d: String,
    #[serde(rename = "rotation3D")]
    pub rotation_3d: Rotation,
    #[serde(rename = "frameColor", alias = "frameColor3D")]
    pub frame_color_3d: Option<String>,
    pub shadow: Shadow,
    pub frame: Border,
}
impl Default for Device {
    fn default() -> Self {
        Self {
            scale: 70.,
            x: 50.,
            y: 60.,
            rotation: 0.,
            perspective: 0.,
            corner_radius: 24.,
            use_3d: false,
            device_3d: "iphone".into(),
            rotation_3d: Rotation::default(),
            frame_color_3d: None,
            shadow: Shadow::default(),
            frame: Border::default(),
        }
    }
}
impl Device {
    pub fn preset(&mut self, name: &str) {
        let (s, x, y, r, p) = match name {
            "bleed-bottom" => (85., 50., 120., 0., 0.),
            "bleed-top" => (85., 50., -20., 0., 0.),
            "float-center" => (60., 50., 50., 0., 0.),
            "tilt-left" => (65., 50., 60., -8., 0.),
            "tilt-right" => (65., 50., 60., 8., 0.),
            "perspective" => (65., 50., 50., 0., 15.),
            "float-bottom" => (55., 50., 70., 0., 0.),
            _ => (70., 50., 50., 0., 0.),
        };
        self.scale = s;
        self.x = x;
        self.y = y;
        self.rotation = r;
        self.perspective = p;
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TextLayout {
    pub headline_size: f32,
    pub subheadline_size: f32,
    pub position: String,
    pub offset_y: f32,
    pub line_height: f32,
}
impl Default for TextLayout {
    fn default() -> Self {
        Self {
            headline_size: 100.,
            subheadline_size: 50.,
            position: "top".into(),
            offset_y: 12.,
            line_height: 110.,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Text {
    pub headline_enabled: bool,
    pub headlines: BTreeMap<String, String>,
    pub headline_font: String,
    pub headline_size: f32,
    pub headline_weight: String,
    pub headline_italic: bool,
    pub headline_underline: bool,
    pub headline_strikethrough: bool,
    pub headline_color: String,
    pub subheadline_enabled: bool,
    pub subheadlines: BTreeMap<String, String>,
    pub subheadline_font: String,
    pub subheadline_size: f32,
    pub subheadline_weight: String,
    pub subheadline_italic: bool,
    pub subheadline_underline: bool,
    pub subheadline_strikethrough: bool,
    pub subheadline_color: String,
    pub subheadline_opacity: f32,
    pub per_language_layout: bool,
    pub language_settings: BTreeMap<String, TextLayout>,
    pub position: String,
    pub offset_y: f32,
    pub line_height: f32,
}
impl Default for Text {
    fn default() -> Self {
        Self {
            headline_enabled: true,
            headlines: BTreeMap::new(),
            headline_font: "-apple-system, BlinkMacSystemFont, 'SF Pro Display'".into(),
            headline_size: 100.,
            headline_weight: "600".into(),
            headline_italic: false,
            headline_underline: false,
            headline_strikethrough: false,
            headline_color: "#ffffff".into(),
            subheadline_enabled: false,
            subheadlines: BTreeMap::new(),
            subheadline_font: "-apple-system, BlinkMacSystemFont, 'SF Pro Display'".into(),
            subheadline_size: 50.,
            subheadline_weight: "400".into(),
            subheadline_italic: false,
            subheadline_underline: false,
            subheadline_strikethrough: false,
            subheadline_color: "#ffffff".into(),
            subheadline_opacity: 70.,
            per_language_layout: false,
            language_settings: BTreeMap::new(),
            position: "top".into(),
            offset_y: 12.,
            line_height: 110.,
        }
    }
}
impl Text {
    pub fn layout(&self, lang: &str) -> TextLayout {
        if self.per_language_layout
            && let Some(l) = self.language_settings.get(lang)
        {
            return l.clone();
        }
        TextLayout {
            headline_size: self.headline_size,
            subheadline_size: self.subheadline_size,
            position: self.position.clone(),
            offset_y: self.offset_y,
            line_height: self.line_height,
        }
    }
}
pub fn localized<'a>(values: &'a BTreeMap<String, String>, lang: &str) -> &'a str {
    values
        .get(lang)
        .or_else(|| values.get("en"))
        .or_else(|| values.values().next())
        .map(String::as_str)
        .unwrap_or("")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Element {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub rotation: f32,
    pub opacity: f32,
    pub layer: String,
    pub src: Option<String>,
    pub text: String,
    pub texts: BTreeMap<String, String>,
    pub emoji: String,
    pub icon_name: String,
    pub icon_color: String,
    pub icon_stroke_width: f32,
    pub icon_shadow: Shadow,
    pub font: String,
    pub font_size: f32,
    pub font_weight: String,
    pub font_color: String,
    pub italic: bool,
    pub frame: String,
    pub frame_color: String,
    pub frame_scale: f32,
}
impl Default for Element {
    fn default() -> Self {
        Self {
            id: id(),
            kind: "text".into(),
            name: "Text".into(),
            x: 50.,
            y: 50.,
            width: 40.,
            rotation: 0.,
            opacity: 100.,
            layer: "above-text".into(),
            src: None,
            text: "Your Text".into(),
            texts: BTreeMap::new(),
            emoji: "⭐".into(),
            icon_name: "star".into(),
            icon_color: "#ffffff".into(),
            icon_stroke_width: 2.,
            icon_shadow: Shadow::icon(),
            font: "-apple-system, BlinkMacSystemFont, 'SF Pro Display'".into(),
            font_size: 60.,
            font_weight: "600".into(),
            font_color: "#ffffff".into(),
            italic: false,
            frame: "none".into(),
            frame_color: "#ffffff".into(),
            frame_scale: 100.,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Popout {
    pub id: String,
    pub crop_x: f32,
    pub crop_y: f32,
    pub crop_width: f32,
    pub crop_height: f32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub rotation: f32,
    pub opacity: f32,
    pub corner_radius: f32,
    pub shadow: Shadow,
    pub border: Border,
}
impl Default for Popout {
    fn default() -> Self {
        Self {
            id: id(),
            crop_x: 25.,
            crop_y: 25.,
            crop_width: 30.,
            crop_height: 30.,
            x: 70.,
            y: 30.,
            width: 30.,
            rotation: 0.,
            opacity: 100.,
            corner_radius: 12.,
            shadow: Shadow::popout(),
            border: Border {
                enabled: true,
                color: "#ffffff".into(),
                width: 3.,
                opacity: 100.,
            },
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    pub background: Background,
    pub screenshot: Device,
    pub text: Text,
    pub elements: Vec<Element>,
    pub popouts: Vec<Popout>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Screenshot {
    pub id: String,
    pub name: String,
    pub device_type: String,
    pub localized_images: BTreeMap<String, Asset>,
    pub background: Background,
    pub screenshot: Device,
    pub text: Text,
    pub elements: Vec<Element>,
    pub popouts: Vec<Popout>,
}
impl Default for Screenshot {
    fn default() -> Self {
        Self {
            id: id(),
            name: "Blank Screen".into(),
            device_type: "iphone".into(),
            localized_images: BTreeMap::new(),
            background: Background::default(),
            screenshot: Device::default(),
            text: Text::default(),
            elements: vec![],
            popouts: vec![],
        }
    }
}
impl Screenshot {
    pub fn duplicate(&self) -> Self {
        let mut copy = self.clone();
        copy.regenerate_ids();
        copy
    }
    fn regenerate_ids(&mut self) {
        self.id = id();
        for element in &mut self.elements {
            element.id = id();
        }
        for popout in &mut self.popouts {
            popout.id = id();
        }
    }
    pub fn asset(&self, lang: &str, order: &[String]) -> Option<&Asset> {
        self.localized_images
            .get(lang)
            .or_else(|| order.iter().find_map(|l| self.localized_images.get(l)))
            .or_else(|| self.localized_images.values().next())
    }
    pub fn style(&self) -> Style {
        Style {
            background: self.background.clone(),
            screenshot: self.screenshot.clone(),
            text: self.text.clone(),
            elements: self.elements.clone(),
            popouts: self.popouts.clone(),
        }
    }
    pub fn apply_style(&mut self, s: &Style) {
        self.background = s.background.clone();
        self.screenshot = s.screenshot.clone();
        let headlines = self.text.headlines.clone();
        let subheadlines = self.text.subheadlines.clone();
        self.text = s.text.clone();
        self.text.headlines = headlines;
        self.text.subheadlines = subheadlines;
        self.elements = s.elements.clone();
        // Source crops belong to the target image; upstream never transfers popouts.

        for e in &mut self.elements {
            e.id = id()
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub format_version: u32,
    pub screenshots: Vec<Screenshot>,
    pub selected_index: usize,
    pub output_device: String,
    pub custom_width: u32,
    pub custom_height: u32,
    pub current_language: String,
    pub project_languages: Vec<String>,
    pub defaults: Style,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            id: id(),
            name: "Default Project".into(),
            format_version: 3,
            screenshots: vec![],
            selected_index: 0,
            output_device: "iphone-6.9".into(),
            custom_width: 1290,
            custom_height: 2796,
            current_language: "en".into(),
            project_languages: vec!["en".into()],
            defaults: Style::default(),
        }
    }
}
impl Project {
    pub fn duplicate(&self, name: impl Into<String>) -> Self {
        let mut copy = self.clone();
        copy.name = name.into();
        copy.regenerate_ids();
        copy
    }
    pub(crate) fn regenerate_ids(&mut self) {
        self.id = id();
        for screenshot in &mut self.screenshots {
            screenshot.regenerate_ids();
        }
        for element in &mut self.defaults.elements {
            element.id = id();
        }
        for popout in &mut self.defaults.popouts {
            popout.id = id();
        }
    }
    pub fn dimensions(&self) -> (u32, u32) {
        OUTPUTS
            .iter()
            .find(|d| d.0 == self.output_device)
            .map(|d| (d.2, d.3))
            .unwrap_or((
                self.custom_width.clamp(64, 8192),
                self.custom_height.clamp(64, 8192),
            ))
    }
    pub fn current(&self) -> Option<&Screenshot> {
        self.screenshots.get(self.selected_index)
    }
    pub fn current_mut(&mut self) -> Option<&mut Screenshot> {
        self.screenshots.get_mut(self.selected_index)
    }
    pub fn add_blank(&mut self) {
        let mut s = Screenshot::default();
        s.apply_style(&self.defaults);
        s.device_type = self.output_device.clone();
        self.screenshots.push(s);
        self.selected_index = self.screenshots.len() - 1;
    }
    pub fn normalize(&mut self) {
        self.selected_index = self
            .selected_index
            .min(self.screenshots.len().saturating_sub(1));
        self.custom_width = self.custom_width.clamp(64, 8192);
        self.custom_height = self.custom_height.clamp(64, 8192);
        let mut seen = HashSet::new();
        self.project_languages
            .retain(|l| valid_language(l) && seen.insert(l.clone()));
        if self.project_languages.is_empty() {
            self.project_languages.push("en".into())
        }
        if !self.project_languages.contains(&self.current_language) {
            self.current_language = self.project_languages[0].clone()
        }
        self.format_version = 3;
    }
}
pub fn valid_language(s: &str) -> bool {
    !s.is_empty() && s.len() <= 20 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}
pub fn filename_language(name: &str) -> (String, String) {
    let stem = std::path::Path::new(name)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let normalized = stem.to_ascii_lowercase().replace('_', "-");
    for (lang, _) in LANGUAGES.iter().filter(|(l, _)| l.contains('-')) {
        let suffix = format!("-{lang}");
        if normalized.ends_with(&suffix) {
            return (stem[..stem.len() - suffix.len()].into(), (*lang).into());
        }
    }
    if let Some((prefix, region)) = normalized.rsplit_once('-')
        && region.len() == 2
    {
        for (lang, _) in LANGUAGES.iter().filter(|(l, _)| !l.contains('-')) {
            let suffix = format!("-{lang}");
            if prefix.ends_with(&suffix) {
                return (stem[..prefix.len() - suffix.len()].into(), (*lang).into());
            }
        }
    }
    for (lang, _) in LANGUAGES {
        let suffix = format!("-{lang}");
        if normalized.ends_with(&suffix) {
            return (stem[..stem.len() - suffix.len()].into(), (*lang).into());
        }
    }
    (stem, "en".into())
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub tab: String,
    pub provider: String,
    pub model: String,
    pub api_key: String,
    pub source_language: String,
    pub title_context: String,
    pub provider_credentials: BTreeMap<String, ProviderCredential>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderCredential {
    pub api_key: String,
    pub model: String,
}
impl Settings {
    pub fn select_provider(&mut self, provider: &str, default_model: &str) {
        self.provider_credentials.insert(
            self.provider.clone(),
            ProviderCredential {
                api_key: self.api_key.clone(),
                model: self.model.clone(),
            },
        );
        let credentials = self
            .provider_credentials
            .get(provider)
            .cloned()
            .unwrap_or_default();
        self.provider = provider.into();
        self.api_key = credentials.api_key;
        self.model = if credentials.model.is_empty() {
            default_model.into()
        } else {
            credentials.model
        };
    }
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            tab: "Background".into(),
            provider: "anthropic".into(),
            model: "claude-sonnet-4-5-20250929".into(),
            api_key: String::new(),
            source_language: "en".into(),
            title_context: String::new(),
            provider_credentials: BTreeMap::new(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Workspace {
    pub version: u32,
    pub projects: Vec<Project>,
    pub selected: usize,
    pub settings: Settings,
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            version: 3,
            projects: vec![Project::default()],
            selected: 0,
            settings: Settings::default(),
        }
    }
}
impl Workspace {
    pub fn normalize(&mut self) {
        if self.projects.is_empty() {
            self.projects.push(Project::default())
        }
        self.selected = self.selected.min(self.projects.len() - 1);
        for p in &mut self.projects {
            p.normalize()
        }
    }
    pub fn project(&self) -> &Project {
        &self.projects[self.selected]
    }
    pub fn project_mut(&mut self) -> &mut Project {
        &mut self.projects[self.selected]
    }
}
