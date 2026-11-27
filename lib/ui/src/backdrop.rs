use egui::{Color32, ColorImage, Context, Id, Rect, TextureHandle, TextureOptions, UserData};

const SIGMA: f32 = 5.0;
const SCALE: usize = 2;
const PATIENCE: u32 = 3;

#[derive(Debug)]
pub struct Tag(pub Id);

#[derive(Clone)]
enum Backdrop {
    Asked { frame: u64, size: [u32; 2] },
    Ready { texture: TextureHandle, size: [u32; 2] },
    Veil,
}

pub fn show(ctx: &Context, id: Id) -> bool {
    let screen = ctx.content_rect();
    let ppp = ctx.pixels_per_point();
    let size = [(screen.width() * ppp).round() as u32, (screen.height() * ppp).round() as u32];
    let key = id.with("backdrop");
    let frame = ctx.cumulative_frame_nr();
    let mut state = ctx.data(|d| d.get_temp::<Backdrop>(key));
    let shot = ctx.input(|i| i.raw.events.iter().find_map(|e| match e {
        egui::Event::Screenshot { image, user_data, .. } if user_data.data.as_ref().and_then(|d| d.downcast_ref::<Tag>()).is_some_and(|t| t.0 == id) => Some(image.clone()),
        _ => None,
    }));
    if let Some(image) = shot {
        let sigma = (SIGMA * SIGMA - (SCALE * SCALE) as f32 / 12.0).sqrt() / SCALE as f32;
        let small = blur(&shrink(&image, ppp), sigma);
        state = Some(Backdrop::Ready { texture: ctx.load_texture(format!("backdrop-{id:?}"), small, TextureOptions::LINEAR), size });
    }
    match &state {
        Some(Backdrop::Ready { size: s, .. }) | Some(Backdrop::Asked { size: s, .. }) if *s != size => state = None,
        Some(Backdrop::Asked { frame: asked, .. }) if frame > asked + PATIENCE as u64 => state = Some(Backdrop::Veil),
        _ => {}
    }
    if state.is_none() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(UserData::new(Tag(id))));
        state = Some(Backdrop::Asked { frame, size });
        ctx.request_repaint();
    }
    let state = state.unwrap();
    ctx.data_mut(|d| d.insert_temp(key, state.clone()));
    egui::Area::new(id.with("backdrop-area")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.allocate_rect(screen, egui::Sense::click());
        match &state {
            Backdrop::Ready { texture, .. } => {
                ui.painter().image(texture.id(), screen, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            }
            Backdrop::Veil => { ui.painter().rect_filled(screen, 0, Color32::from_rgba_unmultiplied(0x15, 0x18, 0x1A, 225)); }
            Backdrop::Asked { .. } => { ctx.request_repaint(); }
        }
    });
    !matches!(state, Backdrop::Asked { .. })
}

pub fn close(ctx: &Context, id: Id) {
    ctx.data_mut(|d| d.remove::<Backdrop>(id.with("backdrop")));
}

fn shrink(image: &ColorImage, ppp: f32) -> ColorImage {
    let [w, h] = image.size;
    let step = ((SCALE as f32 * ppp).round() as usize).max(1);
    let (sw, sh) = (w.div_ceil(step), h.div_ceil(step));
    let mut sum = vec![[0u32; 4]; sw * sh];
    for y in 0..h {
        let row = &image.pixels[y * w..(y + 1) * w];
        let out = &mut sum[(y / step) * sw..(y / step + 1) * sw];
        for (x, p) in row.iter().enumerate() {
            let s = &mut out[x / step];
            s[0] += p.r() as u32; s[1] += p.g() as u32; s[2] += p.b() as u32; s[3] += 1;
        }
    }
    let pixels = sum.iter().map(|s| { let n = s[3].max(1); Color32::from_rgb((s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8) }).collect();
    ColorImage { size: [sw, sh], source_size: egui::vec2(sw as f32, sh as f32), pixels }
}

pub fn blur(image: &ColorImage, sigma: f32) -> ColorImage {
    let [w, h] = image.size;
    let ideal = (12.0 * sigma * sigma / 3.0 + 1.0).sqrt();
    let mut lower = ideal.floor() as i32;
    if lower % 2 == 0 { lower -= 1; }
    let upper = lower + 2;
    let m = ((12.0 * sigma * sigma - 3.0 * (lower * lower) as f32 - 12.0 * lower as f32 - 9.0) / (-4.0 * lower as f32 - 4.0)).round() as i32;
    let radii: Vec<usize> = (0..3).map(|i| (((if i < m { lower } else { upper }) - 1) / 2).max(0) as usize).collect();
    let mut channels: Vec<Vec<f32>> = (0..3).map(|c| image.pixels.iter().map(|p| [p.r(), p.g(), p.b()][c] as f32).collect()).collect();
    let mut tmp = vec![0f32; w * h];
    for channel in &mut channels {
        for &r in &radii {
            box_pass(channel, &mut tmp, w, h, r, true);
            box_pass(&tmp, channel, w, h, r, false);
        }
    }
    let pixels = (0..w * h).map(|i| Color32::from_rgb(channels[0][i].round() as u8, channels[1][i].round() as u8, channels[2][i].round() as u8)).collect();
    ColorImage { size: [w, h], source_size: image.source_size, pixels }
}

fn box_pass(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize, rows: bool) {
    let (lines, len) = if rows { (h, w) } else { (w, h) };
    let at = |line: usize, i: usize| if rows { line * w + i } else { i * w + line };
    let norm = 1.0 / (2 * r + 1) as f32;
    for line in 0..lines {
        let get = |i: isize| src[at(line, i.clamp(0, len as isize - 1) as usize)];
        let mut acc: f32 = (-(r as isize)..=r as isize).map(get).sum();
        for i in 0..len {
            dst[at(line, i)] = acc * norm;
            acc += get(i as isize + r as isize + 1) - get(i as isize - r as isize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_blur_keeps_a_flat_colour_and_spreads_a_line() {
        let flat = ColorImage::new([20, 10], vec![Color32::from_rgb(0x16, 0x18, 0x1B); 200]);
        assert!(blur(&flat, 3.0).pixels.iter().all(|p| *p == Color32::from_rgb(0x16, 0x18, 0x1B)));
        let mut line = ColorImage::new([41, 1], vec![Color32::BLACK; 41]);
        line.pixels[20] = Color32::WHITE;
        let out = blur(&line, 3.0);
        assert!(out.pixels[20].r() < 255 && out.pixels[20].r() > 20);
        assert!(out.pixels[14].r() > 0 && out.pixels[26].r() > 0);
        assert_eq!(out.pixels[0].r(), 0);
        let total: u32 = out.pixels.iter().map(|p| p.r() as u32).sum();
        assert!((240..=270).contains(&total), "{total}");
    }

    #[test]
    fn shrinking_averages_the_pixels_a_point_covers() {
        let mut image = ColorImage::new([8, 4], vec![Color32::BLACK; 32]);
        for p in image.pixels.iter_mut().step_by(2) { *p = Color32::WHITE; }
        let small = shrink(&image, 1.0);
        assert_eq!(small.size, [8 / SCALE, 4 / SCALE]);
        assert_eq!(small.pixels[0], Color32::from_rgb(127, 127, 127));
    }
}
