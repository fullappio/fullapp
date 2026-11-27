#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Appearance {
    Dark,
    Light,
    #[default]
    System,
}

impl Appearance {
    pub const ALL: [Appearance; 3] = [Appearance::Dark, Appearance::Light, Appearance::System];

    pub fn key(self) -> &'static str {
        match self {
            Appearance::Dark => "dark",
            Appearance::Light => "light",
            Appearance::System => "system",
        }
    }

    pub fn from_key(key: &str) -> Option<Appearance> {
        Appearance::ALL.into_iter().find(|appearance| appearance.key() == key.trim().to_ascii_lowercase())
    }

    pub fn light(self, system: Option<egui::Theme>) -> bool {
        match self {
            Appearance::Dark => false,
            Appearance::Light => true,
            Appearance::System => system == Some(egui::Theme::Light),
        }
    }

    pub fn light_in(self, ctx: &egui::Context) -> bool {
        self.light(ctx.input(|input| input.raw.system_theme))
    }
}
