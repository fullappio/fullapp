use super::raster;
use cosmic_text::{
    Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style, SwashCache, Weight,
};
use image::{Rgba, RgbaImage};

pub struct Typography {
    fonts: FontSystem,
    cache: SwashCache,
}
pub struct TextSpec<'a> {
    pub text: &'a str,
    pub family: &'a str,
    pub size: f32,
    pub weight: &'a str,
    pub italic: bool,
    pub color: Rgba<u8>,
    pub width: u32,
    pub line_height: f32,
    pub underline: bool,
    pub strike: bool,
}
impl Default for Typography {
    fn default() -> Self {
        let mut fonts = FontSystem::new();
        fonts
            .db_mut()
            .load_font_data(include_bytes!("../../assets/fonts/DejaVuSans.ttf").to_vec());
        fonts
            .db_mut()
            .load_font_data(include_bytes!("../../assets/fonts/NotoColorEmoji.ttf").to_vec());
        for bytes in [
            include_bytes!("../../assets/fonts/LiberationSans-Regular.ttf").as_slice(),
            include_bytes!("../../assets/fonts/LiberationSans-Bold.ttf").as_slice(),
            include_bytes!("../../assets/fonts/LiberationSans-Italic.ttf").as_slice(),
            include_bytes!("../../assets/fonts/LiberationSans-BoldItalic.ttf").as_slice(),
            include_bytes!("../../assets/fonts/LiberationSerif-Regular.ttf").as_slice(),
            include_bytes!("../../assets/fonts/LiberationSerif-Bold.ttf").as_slice(),
            include_bytes!("../../assets/fonts/LiberationSerif-Italic.ttf").as_slice(),
            include_bytes!("../../assets/fonts/LiberationSerif-BoldItalic.ttf").as_slice(),
        ] {
            fonts.db_mut().load_font_data(bytes.to_vec());
        }
        fonts.db_mut().set_sans_serif_family("Liberation Sans");
        fonts.db_mut().set_serif_family("Liberation Serif");
        let current = crate::storage::data_dir();
        let legacy = crate::storage::legacy_directory();
        fonts.db_mut().load_fonts_dir(current.join("fonts"));
        if current != legacy {
            fonts.db_mut().load_fonts_dir(legacy.join("fonts"));
        }
        Self {
            fonts,
            cache: SwashCache::new(),
        }
    }
}
impl Typography {
    pub fn families(&self) -> Vec<String> {
        let mut names: Vec<_> = self
            .fonts
            .db()
            .faces()
            .flat_map(|f| f.families.iter().map(|f| f.0.clone()))
            .collect();
        names.sort();
        names.dedup();
        names
    }
    fn buffer(&mut self, s: &TextSpec<'_>, align: Align) -> Buffer {
        let size = s.size.clamp(1., 2048.);
        let line = size * s.line_height.clamp(0.7, 3.);
        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(size, line));
        buffer.set_size(&mut self.fonts, Some(s.width.max(1) as f32), None);
        // Resolve the entire CSS family list, including the metric-compatible
        // families used by Chromium on systems without Apple's fonts.
        let families = self.families();
        let family_name = s
            .family
            .split(',')
            .find_map(|name| {
                let name = name.trim().trim_matches(['\'', '"']);
                if cfg!(target_os = "macos")
                    && matches!(name, "-apple-system" | "BlinkMacSystemFont")
                {
                    for candidate in ["SF Pro Display", "SF Pro Text", ".SF NS", ".SFNSDisplay"] {
                        if let Some(family) = families.iter().find(|f| f.as_str() == candidate) {
                            return Some(family.clone());
                        }
                    }
                }
                let alias = match name {
                    "Arial" | "Helvetica" | "Helvetica Neue" => "Liberation Sans",
                    "Times New Roman" => "Liberation Serif",
                    _ => name,
                };
                if matches!(alias, "serif" | "sans-serif" | "monospace") {
                    return Some(alias.to_owned());
                }
                families
                    .iter()
                    .find(|f| f.eq_ignore_ascii_case(name))
                    .or_else(|| families.iter().find(|f| f.eq_ignore_ascii_case(alias)))
                    .cloned()
            })
            .unwrap_or_else(|| "serif".into());
        let family = match family_name.as_str() {
            "sans-serif" => Family::SansSerif,
            "serif" => Family::Serif,
            "monospace" => Family::Monospace,
            _ => Family::Name(&family_name),
        };
        let attrs = Attrs::new()
            .family(family)
            .weight(Weight(s.weight.parse().unwrap_or(400)))
            .style(if s.italic {
                Style::Italic
            } else {
                Style::Normal
            });
        buffer.set_wrap(&mut self.fonts, cosmic_text::Wrap::Word);
        buffer.set_text(&mut self.fonts, s.text, &attrs, Shaping::Advanced);
        for line in &mut buffer.lines {
            line.set_align(Some(align));
        }
        buffer.shape_until_scroll(&mut self.fonts, false);
        buffer
    }
    pub fn measure(&mut self, s: &TextSpec<'_>) -> (f32, usize) {
        let buffer = self.buffer(s, Align::Center);
        (
            buffer.layout_runs().map(|r| r.line_w).fold(0., f32::max),
            buffer.layout_runs().count(),
        )
    }
    pub fn render(&mut self, s: &TextSpec<'_>) -> RgbaImage {
        self.render_aligned(s, Align::Center)
    }
    pub fn render_left(&mut self, s: &TextSpec<'_>) -> RgbaImage {
        self.render_aligned(s, Align::Left)
    }
    fn render_aligned(&mut self, s: &TextSpec<'_>, align: Align) -> RgbaImage {
        let size = s.size.clamp(1., 2048.);
        let line = size * s.line_height.clamp(0.7, 3.);
        let buffer = self.buffer(s, align);
        let height = buffer
            .layout_runs()
            .map(|r| r.line_top + r.line_height)
            .fold(line, f32::max)
            .ceil()
            .clamp(1., 16384.) as u32;
        let mut img = RgbaImage::new(s.width.max(1), height);
        let col = Color::rgba(s.color[0], s.color[1], s.color[2], s.color[3]);
        buffer.draw(&mut self.fonts, &mut self.cache, col, |x, y, w, h, c| {
            let (r, g, b, a) = c.as_rgba_tuple();
            // cosmic-text 0.14 supplies glyph coverage but omits the base alpha.
            let a = ((a as u16 * s.color[3] as u16 + 127) / 255) as u8;
            for py in y..y + h as i32 {
                for px in x..x + w as i32 {
                    if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height()
                    {
                        raster::blend(img.get_pixel_mut(px as u32, py as u32), Rgba([r, g, b, a]));
                    }
                }
            }
        });
        if s.underline || s.strike {
            for r in buffer.layout_runs() {
                let x = ((s.width as f32 - r.line_w) / 2.).max(0.) as u32;
                for y in [
                    if s.underline {
                        Some((r.line_y + size * 0.10) as u32)
                    } else {
                        None
                    },
                    if s.strike {
                        Some((r.line_y - size * 0.3) as u32)
                    } else {
                        None
                    },
                ]
                .into_iter()
                .flatten()
                {
                    for dy in 0..(size * 0.05).max(1.) as u32 {
                        for px in x..(x + r.line_w as u32).min(img.width()) {
                            if y + dy < img.height() {
                                raster::blend(img.get_pixel_mut(px, y + dy), s.color)
                            }
                        }
                    }
                }
            }
        }
        img
    }
}
