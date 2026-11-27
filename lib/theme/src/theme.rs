use crate::Role;
use egui::Color32;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    name: String,
    dark: bool,
    colors: Vec<Color32>,
}

impl Theme {
    pub fn parse(source: &str) -> Result<Theme, String> {
        let table: toml::Table = source.parse().map_err(|error: toml::de::Error| error.to_string())?;
        let name = table.get("name").and_then(toml::Value::as_str).ok_or("the theme has no name")?.to_string();
        let dark = table.get("dark").and_then(toml::Value::as_bool).ok_or("the theme does not say whether it is dark")?;
        let entries = table.get("color").and_then(toml::Value::as_table).ok_or("the theme has no [color] table")?;
        let mut colors: Vec<Option<Color32>> = vec![None; Role::ALL.len()];
        let mut problems = Vec::new();
        for (key, value) in entries {
            let Some(role) = Role::named(key) else {
                problems.push(format!("unknown role {key}"));
                continue;
            };
            match value.as_str().and_then(hex) {
                Some(color) => colors[role as usize] = Some(color),
                None => problems.push(format!("{key}: not a colour #RRGGBB or #RRGGBBAA")),
            }
        }
        for role in Role::ALL {
            if colors[*role as usize].is_none() && !problems.iter().any(|p| p.starts_with(role.name())) {
                problems.push(format!("missing role {}", role.name()));
            }
        }
        if !problems.is_empty() {
            return Err(format!("{name}: {}", problems.join(", ")));
        }
        Ok(Theme { name, dark, colors: colors.into_iter().flatten().collect() })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_dark(&self) -> bool {
        self.dark
    }

    pub fn get(&self, role: Role) -> Color32 {
        self.colors[role as usize]
    }
}

fn hex(text: &str) -> Option<Color32> {
    let digits = text.strip_prefix('#')?;
    if !(digits.len() == 6 || digits.len() == 8) || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    let alpha = if digits.len() == 8 { byte(6)? } else { 255 };
    Some(Color32::from_rgba_unmultiplied(byte(0)?, byte(2)?, byte(4)?, alpha))
}

pub fn dark() -> &'static Theme {
    static DARK: OnceLock<Theme> = OnceLock::new();
    DARK.get_or_init(|| Theme::parse(include_str!("../preset/dark.toml")).expect("dark preset"))
}

pub fn light() -> &'static Theme {
    static LIGHT: OnceLock<Theme> = OnceLock::new();
    LIGHT.get_or_init(|| Theme::parse(include_str!("../preset/light.toml")).expect("light preset"))
}

pub fn of(dark_mode: bool) -> &'static Theme {
    if dark_mode {
        dark()
    } else {
        light()
    }
}
