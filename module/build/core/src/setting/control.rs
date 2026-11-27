use ecolor::Color32;

pub fn theme_colors(p: &crate::core::model::Project) -> Vec<(String, [u8; 4])> {
    const ORDER: [&str; 16] = ["Primary", "Secondary", "Tertiary", "Alternate", "Primary Text", "Secondary Text", "Primary Background",
        "Secondary Background", "Accent 1", "Accent 2", "Accent 3", "Accent 4", "Success", "Warning", "Error", "Info"];
    let mut out: Vec<(String, [u8; 4])> = ORDER.iter().filter_map(|n| p.theme.colors.iter().find(|c| c.name == *n)).map(|c| (c.name.clone(), c.light)).collect();
    for c in &p.theme.colors { if !ORDER.contains(&c.name.as_str()) { out.push((c.name.clone(), c.light)); } }
    out
}

pub fn color_of(p: &crate::core::model::Project, value: &str) -> Option<Color32> {
    let v = value.trim();
    if v.is_empty() { return None; }
    if v == "Transparent" { return Some(Color32::TRANSPARENT); }
    if let Some((_, [r, g, b, a])) = theme_colors(p).into_iter().find(|(n, _)| n == v) { return Some(Color32::from_rgba_unmultiplied(r, g, b, a)); }
    let h = v.trim_start_matches('#');
    if !(h.len() == 6 || h.len() == 8) || !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
    let n = u32::from_str_radix(h, 16).ok()?;
    let a = if h.len() == 8 { (n >> 24) as u8 } else { 255 };
    Some(Color32::from_rgba_unmultiplied((n >> 16) as u8, (n >> 8) as u8, n as u8, a))
}
