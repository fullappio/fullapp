use ecolor::Color32;

pub fn parse_hex(v: &str) -> Option<Color32> {
    let h = v.trim().trim_start_matches('#');
    if !(h.len() == 6 || h.len() == 8) || !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
    let n = u32::from_str_radix(h, 16).ok()?;
    let a = if h.len() == 8 { (n >> 24) as u8 } else { 255 };
    Some(Color32::from_rgba_unmultiplied((n >> 16) as u8, (n >> 8) as u8, n as u8, a))
}

pub fn named_color(theme: &[(String, [u8; 4])], value: &str) -> Option<Color32> {
    let v = value.trim();
    if v.is_empty() { return None; }
    if v == "Transparent" { return Some(Color32::TRANSPARENT); }
    if let Some((_, [r, g, b, a])) = theme.iter().find(|(n, _)| n == v) { return Some(Color32::from_rgba_unmultiplied(*r, *g, *b, *a)); }
    parse_hex(v)
}
