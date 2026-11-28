use ecolor::Color32;

pub fn theme_colors(p: &crate::core::model::Project) -> Vec<(String, [u8; 4])> {
    const ORDER: [&str; 16] = ["Primary", "Secondary", "Tertiary", "Alternate", "Primary Text", "Secondary Text", "Primary Background",
        "Secondary Background", "Accent 1", "Accent 2", "Accent 3", "Accent 4", "Success", "Warning", "Error", "Info"];
    let mut out: Vec<(String, [u8; 4])> = ORDER.iter().filter_map(|n| p.theme.colors.iter().find(|c| c.name == *n)).map(|c| (c.name.clone(), c.light)).collect();
    for c in &p.theme.colors { if !ORDER.contains(&c.name.as_str()) { out.push((c.name.clone(), c.light)); } }
    out
}

pub fn color_of(p: &crate::core::model::Project, value: &str) -> Option<Color32> {
    fullapp_module::color::named_color(&theme_colors(p), value)
}
