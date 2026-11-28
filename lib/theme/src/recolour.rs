use egui::Color32;

const GREYS: [(f32, f32); 13] = [
    (0x00 as f32, 0xEC as f32),
    (0x13 as f32, 0xF4 as f32),
    (0x17 as f32, 0xFF as f32),
    (0x1A as f32, 0xFF as f32),
    (0x21 as f32, 0xF8 as f32),
    (0x2B as f32, 0xEC as f32),
    (0x33 as f32, 0xE4 as f32),
    (0x45 as f32, 0xCF as f32),
    (0x7B as f32, 0x80 as f32),
    (0x98 as f32, 0x62 as f32),
    (0xC0 as f32, 0x34 as f32),
    (0xE7 as f32, 0x0E as f32),
    (0xF6 as f32, 0x0E as f32),
];

const SELECTED_ROW: (u8, u8, u8) = (0x0D, 0x28, 0x23);
const SELECTED_ROW_LIGHT: (u8, u8, u8) = (0xED, 0xF8, 0xF6);
const ERRORS: [(u8, u8, u8); 2] = [(0xD6, 0x62, 0x54), (0xF0, 0x5A, 0x63)];
const ERROR_LIGHT: (u8, u8, u8) = (0xD2, 0x30, 0x2E);

pub fn recolour(c: Color32) -> Color32 {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 0 {
        return c;
    }
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let rgba = |(r, g, b): (u8, u8, u8)| Color32::from_rgba_unmultiplied(r, g, b, a);
    if (r, g, b) == SELECTED_ROW {
        return rgba(SELECTED_ROW_LIGHT);
    }
    if ERRORS.contains(&(r, g, b)) {
        return rgba(ERROR_LIGHT);
    }
    if max - min > 26 || min >= 0xF8 {
        return c;
    }
    let mean = (r as f32 + g as f32 + b as f32) / 3.0;
    let grey = GREYS
        .windows(2)
        .find(|w| mean >= w[0].0 && mean <= w[1].0)
        .map(|w| w[0].1 + (mean - w[0].0) / (w[1].0 - w[0].0) * (w[1].1 - w[0].1))
        .unwrap_or(0x0C as f32);
    let k = if grey >= 248.0 { 0.0 } else { 0.5 };
    let tint = |v: u8| (grey + (v as f32 - mean) * k).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(tint(r), tint(g), tint(b), a)
}
