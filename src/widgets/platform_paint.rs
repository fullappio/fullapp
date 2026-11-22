//! What the canvas paints of the widgets whose real content only the running app has (conception § 3.18): a video's
//! frames and Chewie's controls, a YouTube player and a web view (web pages: no browser engine in the editor), a PDF
//! (no PDF engine), a Google map (tiles of an online service), a Lottie file's frames (`crate::lottie`), a shader
//! (`crate::shader_canvas`), a Media Display's video; and the editor's own placeholders (an unfilled Child Widget slot,
//! a missing component, an empty branch of a Conditional Builder, a custom widget it can't run). Each is a part a
//! widget paints itself in its box (`Special::Paint`, `widgets::paint_part`), with the node its `build` received
//! (bound values resolved in the runtime of its scope: a component instance's), the runtime's widget state by id.

use crate::model::*;
use crate::render::{bold_family, hsv, Renderer};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Shape, Stroke, StrokeKind, Vec2};

/// The part 0 of each kind; a Conditional Builder's part is its empty branch's index.
pub fn paint(r: &mut Renderer, n: &Node, part: u8, rect: Rect) {
    let s = r.s;
    let p = &n.props;
    let painter = r.painter.clone();
    let rt = r.rt.vals.get(&n.id).cloned().unwrap_or_default();
    let primary = r.tc("Primary");
    let text_col = r.tc("Primary Text");
    let sub = r.tc("Secondary Text");
    let alt = r.tc("Alternate");
    let card_bg = r.tc("Secondary Background");
    let _ = (&rt, primary, text_col, sub, alt, card_bg);
    match n.kind {
        // The editor's placeholders (Builder mode).
        Kind::CustomWidget => {
            // The original's builder: its own sentence, centred in Primary ("Placeholder for " … ". Compile & Preview in
            // the code editor to preview it." in its binary; VocoStar SettingsTicket capture, 2026-11-15).
            painter.rect_filled(rect, 0.0, BUILDER_PLACEHOLDER_BACKGROUND);
            let text = format!("Placeholder for {}. Compile & Preview in the code editor to preview it.", p.custom_name());
            let mut job = egui::text::LayoutJob::simple(text, FontId::new(13.0 * s, bold_family()), BUILDER_PLACEHOLDER_BLUE, (rect.width() - 16.0 * s).max(10.0));
            job.halign = egui::Align::Center;
            let g = painter.layout_job(job);
            painter.with_clip_rect(rect.intersect(painter.clip_rect())).galley(pos2(rect.center().x, rect.center().y - g.size().y / 2.0), g, Color32::WHITE);
        }
        Kind::ComponentRef => {
            painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, r.tc("Error")), StrokeKind::Inside);
            painter.text(rect.center(), Align2::CENTER_CENTER, "Missing component", FontId::proportional(12.0 * s), r.tc("Error"));
        }
        Kind::ChildSlot => {
            // FFChildSlotClass.internalBuild (0xb64fb0) outside an instance: a dotted box reading "Child Widget".
            let col = r.tc("Secondary Text");
            dashed_rect(&painter, rect, col, s);
            painter.text(rect.center(), Align2::CENTER_CENTER, "Child Widget", FontId::proportional(13.0 * s), col);
        }
        Kind::ConditionalBuilder => {
            // An empty branch shows its name, small and grey, centred at the top: "If", "Else If", "Else" (WidgetsTest
            // capture).
            let last = n.children.len().saturating_sub(1);
            let idx = part as usize;
            let name = if idx == 0 { "If" } else if idx == last { "Else" } else { "Else If" };
            painter.text(pos2(rect.center().x, rect.top() + 20.0 * s), Align2::CENTER_CENTER, name, FontId::proportional(12.0 * s), Color32::from_gray(0x9E));
        }
        Kind::LottieAnimation | Kind::RiveAnimation => {
            // FlutterFlow's canvas plays a Lottie with Auto Animate on (three captures of VocoStar's
            // onboard05 a second apart differ); the panel's "Preview Animations" (spec "preview")
            // plays it too. Animation Type Once stops after one run.
            let auto = crate::widget_specs::on(p, n.kind, "auto");
            let playing = auto || crate::widget_specs::on(p, Kind::RiveAnimation, "preview");
            let once = crate::widget_specs::text(p, n.kind, "type") == "Once";
            let run = r.time - if r.preview { r.anim_t0 } else { 0.0 };
            // The file's own frames when it can be read; nothing in its place otherwise (no
            // drawing of our own: the file is what the canvas shows).
            let path = crate::widget_specs::text(p, n.kind, "path");
            if let Some(anim) = (n.kind == Kind::LottieAnimation).then(|| crate::lottie::load(painter.ctx(), &path)).flatten() {
                let length = ((anim.op - anim.ip) / anim.fr.max(1.0)) as f64;
                let t = if !playing { 0.0 } else if once { run.min(length - 1e-3) } else { run };
                if playing && !(once && run >= length) { painter.ctx().request_repaint(); }
                crate::lottie::paint(&painter, &anim, rect, t, &crate::widget_specs::text(p, n.kind, "fit"));
            }
            if n.kind == Kind::RiveAnimation {
                // rive 0.13.20's RiveAnimation (`crate::rive_paint`): nothing while the file loads, then the artboard at
                // the first frame the app paints (its controllers applied at their start when they autoplay). It plays
                // in a preview of the app (the controllers' autoplay: Auto Animate) and, on the canvas, with Preview
                // Animations (all of them).
                use crate::widget_specs as ws;
                let preview_animations = ws::on(p, n.kind, "preview");
                let (artboard, animations) = (ws::text(p, n.kind, "artboard"), ws::text(p, n.kind, "animations"));
                let spec = crate::rive_paint::Spec {
                    artboard: &artboard,
                    animations: &animations,
                    once,
                    autoplay: auto || (preview_animations && !r.preview),
                    fit: crate::codegen::fit_dart(&ws::text(p, n.kind, "fit")),
                };
                // The export's path: the stored label of an old project while no Path is typed (animation.rs `path`).
                let source = if !p.spec.contains_key("path") && !p.label().is_empty() { p.label().to_string() } else { path };
                let elapsed = (r.preview || preview_animations).then_some(run);
                if crate::rive_paint::paint(&painter, rect, s, &source, &spec, elapsed) { painter.ctx().request_repaint(); }
            }
        }
        Kind::MediaDisplay => {
            use crate::widget_specs as ws;
            let k = Kind::MediaDisplay;
            // The sheet's Border Radius (8 until set, as the export), Media Path and UI Builder View (Image or Video) once set.
            let radius = ws::num(p, k, "radius");
            let path = if p.spec.contains_key("path") { ws::text(p, k, "path") } else { p.label().clone() };
            let seed = if p.spec.contains_key("path") { path.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619)) } else { p.image_seed() };
            let video = if p.spec.contains_key("view") { matches!(ws::text(p, k, "view").as_str(), "Video" | "Video Player") } else { path.ends_with(".mp4") };
            let hue = (seed.wrapping_mul(2654435761) >> 8) % 360;
            if video {
                painter.rect_filled(rect, rr(r, radius), Color32::from_rgb(0x12, 0x14, 0x18));
                // Auto Play (and Loop Video) in a preview.
                let playing = r.preview && rt.on.unwrap_or(ws::on(p, k, "autoplay"));
                let played = (r.time - r.anim_t0) * 0.05;
                let prog = if !playing { 0.0 } else if ws::on(p, k, "loop") { (played % 1.0) as f32 } else { played.min(1.0) as f32 };
                if playing { painter.ctx().request_repaint(); } else { play_button(r, rect.center(), 22.0, Color32::from_white_alpha(50)); }
                if ws::on(p, k, "controls") { video_controls(r, rect, playing, prog, ws::on(p, k, "speed"), ws::on(p, k, "fullscreen"), primary); }
            } else if !path.trim().is_empty() {
                // The photo itself (WidgetsTest capture: a picsum photo, 300 x 300).
                let _ = hue;
                // Its Box Fit (Cover until set), as the export.
                use crate::model::ImageFit as Fit;
                let fit_name = crate::codegen::fit_dart(&ws::text(p, k, "fit"));
                let fit = [Fit::Cover, Fit::Contain, Fit::Fill, Fit::FitWidth, Fit::FitHeight, Fit::None, Fit::ScaleDown].into_iter().find(|f| f.dart() == fit_name).unwrap_or(Fit::Cover);
                crate::media::paint_on_canvas(&painter, r.rt.resolve(&path).trim(), rect, fit, radius * s);
            }
        }
        Kind::ShaderFill if !p.shader().custom && crate::shaders::preset(&p.shader().preset).is_some_and(|pr| crate::shader_canvas::supported(pr.frag)) && {
            let sh = p.shader();
            let frag = crate::shaders::preset(&sh.preset).map(|pr| pr.frag).unwrap_or_default();
            let colors: Vec<(String, [f32; 4])> = sh.colors.iter().map(|(k, c)| {
                let c = r.color(c).to_srgba_unmultiplied();
                (k.clone(), [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0])
            }).collect();
            let time = if sh.animation_mode == crate::shaders::AnimationMode::Continuous { r.time as f32 } else { sh.time };
            let logical = rect.size() / s.max(0.01);
            let drawn = crate::shader_canvas::paint(&painter.with_clip_rect(painter.clip_rect().intersect(rect)), rect, frag, logical, time, &sh.values, &colors);
            if drawn && sh.animation_mode == crate::shaders::AnimationMode::Continuous { painter.ctx().request_repaint(); }
            drawn
        } => {}
        Kind::ShaderFill => {
            let (top, bottom) = (r.tc("Primary"), r.tc("Secondary"));
            let bands = 24;
            for i in 0..bands {
                let t = i as f32 / (bands - 1) as f32;
                let band = Rect::from_min_max(pos2(rect.left(), rect.top() + rect.height() * i as f32 / bands as f32), pos2(rect.right(), rect.top() + rect.height() * (i + 1) as f32 / bands as f32));
                painter.rect_filled(band, CornerRadius::ZERO, top.lerp_to_gamma(bottom, t));
            }
        }
        // The original's builder can't play YouTube on macOS: a white 16:9 box (WidgetsTest capture).
        Kind::YoutubePlayer if !r.preview => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::WHITE);
        }
        // Auto Play on: the builder shows « Video Player Placeholder » over the box's diagonals in Primary
        // (32-videoplayer/05-auto-play-bascule).
        Kind::VideoPlayer if !r.preview && crate::widget_specs::on(p, Kind::VideoPlayer, "autoplay") => {
            let primary = BUILDER_PLACEHOLDER_BLUE;
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            clip.line_segment([rect.left_top(), rect.right_bottom()], Stroke::new(1.5 * s, primary));
            clip.line_segment([rect.right_top(), rect.left_bottom()], Stroke::new(1.5 * s, primary));
            let g = painter.layout_no_wrap("Video Player Placeholder".into(), FontId::proportional(26.0 * s), primary);
            clip.rect_filled(Rect::from_center_size(rect.center(), g.size() + vec2(8.0 * s, 24.0 * s)), CornerRadius::ZERO, r.tc("Primary Background"));
            clip.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(1.5 * s, primary), StrokeKind::Inside);
            clip.galley(rect.center() - g.size() / 2.0, g, primary);
        }
        // The video itself (its first frame on the canvas, playing in a preview) under the
        // original's player controls (Chewie's desktop controls, WidgetsTest capture).
        Kind::VideoPlayer if matches!(crate::video::poster(painter.ctx(), &video_source(p)), crate::video::State::Ready(_)) => {
            use crate::widget_specs as ws;
            let k = Kind::VideoPlayer;
            let crate::video::State::Ready(poster) = crate::video::poster(painter.ctx(), &video_source(p)) else { return };
            let auto = ws::on(p, k, "autoplay");
            let playing = rt.on.unwrap_or(auto) && r.preview;
            let looping = ws::on(p, k, "loop");
            painter.rect_filled(rect, rr(r, p.radius()), Color32::BLACK);
            let (texture, played) = if playing {
                crate::video::playing_frame(painter.ctx(), n.id, &video_source(p), looping, &poster).unwrap_or((poster.texture.clone(), 0.0))
            } else { (poster.texture.clone(), 0.0) };
            // Fitted inside the box (BoxFit.contain on black), as the player shows it.
            let ratio = poster.size[0] as f32 / poster.size[1].max(1) as f32;
            let fit = if rect.width() / rect.height().max(1.0) > ratio { vec2(rect.height() * ratio, rect.height()) } else { vec2(rect.width(), rect.width() / ratio) };
            let pic = Rect::from_center_size(rect.center(), fit);
            painter.with_clip_rect(rect.intersect(painter.clip_rect())).image(texture.id(), pic, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            if ws::on(p, k, "controls") && !playing {
                // Paused: the picture dimmed, a play button in the middle, the bar and row below.
                painter.rect_filled(rect, rr(r, p.radius()), Color32::from_black_alpha(70));
                painter.circle_filled(rect.center(), 27.0 * s, Color32::from_black_alpha(120));
                painter.text(rect.center(), Align2::CENTER_CENTER, crate::render::icon_glyph("play_arrow"), crate::nav_icons::font(30.0 * s), Color32::WHITE);
            }
            if ws::on(p, k, "controls") {
                let white = Color32::WHITE;
                let bar_y = rect.bottom() - 58.0 * s;
                let (l, rgt) = (rect.left() + 12.0 * s, rect.right() - 12.0 * s);
                let track = Rect::from_min_max(pos2(l, bar_y - 5.0 * s), pos2(rgt, bar_y + 5.0 * s));
                painter.rect_filled(track, CornerRadius::same((5.0 * s) as u8), Color32::from_white_alpha(90));
                let progress = if poster.duration > 0.0 { (played / poster.duration).clamp(0.0, 1.0) } else { 0.0 };
                let knob = pos2(l + 6.0 * s + (rgt - l - 12.0 * s) * progress, bar_y);
                painter.circle_filled(knob, 6.0 * s, Color32::from_rgb(0x42, 0x8E, 0xF4));
                let row_y = rect.bottom() - 28.0 * s;
                let icon = |x: f32, name: &str, size: f32| { painter.text(pos2(x, row_y), Align2::CENTER_CENTER, crate::render::icon_glyph(name), crate::nav_icons::font(size * s), white); };
                icon(rect.left() + 31.0 * s, if playing { "pause" } else { "play_arrow" }, 24.0);
                icon(rect.left() + 70.0 * s, "volume_off", 22.0);
                painter.text(pos2(rect.left() + 97.0 * s, row_y), Align2::LEFT_CENTER, format!("{} / {}", crate::video::clock(played), crate::video::clock(poster.duration)), FontId::proportional(14.0 * s), white);
                icon(rect.right() - 18.0 * s, "settings", 22.0);
            }
            if playing { painter.ctx().request_repaint(); }
        }
        Kind::VideoPlayer | Kind::MuxBroadcast | Kind::YoutubePlayer => {
            use crate::widget_specs as ws;
            let k = n.kind;
            // While the video is read, or without ffmpeg, or for a stream that won't open: the
            // player's dark box (no picture of our own).
            if k == Kind::VideoPlayer { let _ = crate::video::poster(painter.ctx(), &video_source(p)); }
            painter.rect_filled(rect, rr(r, p.radius()), Color32::from_rgb(0x12, 0x14, 0x18));
            // Auto Play starts it in a preview; without Loop Video it stops at the end.
            let auto = k == Kind::VideoPlayer && ws::on(p, k, "autoplay");
            let playing = rt.on.unwrap_or(auto) && r.preview;
            let looping = k != Kind::VideoPlayer || ws::on(p, k, "loop");
            let played = (r.time - r.anim_t0) * 0.05;
            let prog = if !playing { 0.0 } else if looping { (played % 1.0) as f32 } else { played.min(1.0) as f32 };
            if playing && prog < 1.0 { painter.ctx().request_repaint(); }
            if n.kind == Kind::YoutubePlayer {
                let b = Rect::from_center_size(rect.center(), vec2(64.0 * s, 44.0 * s));
                painter.rect_filled(b, rr(r, 12.0), Color32::from_rgb(0xE6, 0x2B, 0x1E));
                let t = 11.0 * s;
                let c = b.center();
                painter.add(Shape::convex_polygon(vec![c + vec2(-t * 0.6, -t), c + vec2(t, 0.0), c + vec2(-t * 0.6, t)], Color32::WHITE, Stroke::NONE));
                // Show Controls: YouTube's bar with Mute Video's muted speaker and the full screen button.
                if ws::on(p, k, "controls") {
                    let bar_y = rect.bottom() - 14.0 * s;
                    painter.line_segment([pos2(rect.left() + 12.0 * s, bar_y - 12.0 * s), pos2(rect.right() - 12.0 * s, bar_y - 12.0 * s)], Stroke::new(3.0 * s, Color32::from_white_alpha(60)));
                    painter.line_segment([pos2(rect.left() + 12.0 * s, bar_y - 12.0 * s), pos2(rect.left() + 12.0 * s + (rect.width() - 24.0 * s) * prog, bar_y - 12.0 * s)], Stroke::new(3.0 * s, Color32::from_rgb(0xE6, 0x2B, 0x1E)));
                    let white = Color32::from_white_alpha(230);
                    painter.text(pos2(rect.left() + 20.0 * s, bar_y), Align2::CENTER_CENTER, "▶", FontId::proportional(11.0 * s), white);
                    let speaker = if ws::on(p, k, "mute") { "volume_off" } else { "volume_up" };
                    painter.text(pos2(rect.left() + 42.0 * s, bar_y), Align2::CENTER_CENTER, crate::render::icon_glyph(speaker), crate::icon_picker::font(speaker, 14.0 * s), white);
                    if ws::on(p, k, "fullscreen") { painter.text(pos2(rect.right() - 20.0 * s, bar_y), Align2::CENTER_CENTER, "⛶", FontId::proportional(13.0 * s), white); }
                }
            } else if k == Kind::VideoPlayer {
                // The player before its video is read (32-videoplayer/01-ajout without the network's first frame):
                // Chewie's controls as over the picture, the clock at 00:00 / 00:00.
                if ws::on(p, k, "controls") && !playing {
                    painter.circle_filled(rect.center(), 27.0 * s, Color32::from_black_alpha(120));
                    painter.text(rect.center(), Align2::CENTER_CENTER, crate::render::icon_glyph("play_arrow"), crate::nav_icons::font(30.0 * s), Color32::WHITE);
                }
                if ws::on(p, k, "controls") {
                    let white = Color32::WHITE;
                    let bar_y = rect.bottom() - 58.0 * s;
                    let (l, rgt) = (rect.left() + 12.0 * s, rect.right() - 12.0 * s);
                    let track = Rect::from_min_max(pos2(l, bar_y - 5.0 * s), pos2(rgt, bar_y + 5.0 * s));
                    painter.rect_filled(track, CornerRadius::same((5.0 * s) as u8), Color32::from_white_alpha(90));
                    painter.circle_filled(pos2(l + 6.0 * s + (rgt - l - 12.0 * s) * prog, bar_y), 6.0 * s, Color32::from_rgb(0x42, 0x8E, 0xF4));
                    let row_y = rect.bottom() - 28.0 * s;
                    let icon = |x: f32, name: &str, size: f32| { painter.text(pos2(x, row_y), Align2::CENTER_CENTER, crate::render::icon_glyph(name), crate::nav_icons::font(size * s), white); };
                    icon(rect.left() + 31.0 * s, if playing { "pause" } else { "play_arrow" }, 24.0);
                    icon(rect.left() + 70.0 * s, "volume_off", 22.0);
                    painter.text(pos2(rect.left() + 97.0 * s, row_y), Align2::LEFT_CENTER, "00:00 / 00:00", FontId::proportional(14.0 * s), white);
                    icon(rect.right() - 18.0 * s, "settings", 22.0);
                }
            } else {
                if !playing { play_button(r, rect.center(), 26.0, Color32::from_white_alpha(50)); }
                // Show Controls (on by default), with the speed menu and full screen buttons it allows.
                if k == Kind::MuxBroadcast || ws::on(p, k, "controls") {
                    let (speed, full) = if k == Kind::VideoPlayer { (ws::on(p, k, "speed"), ws::on(p, k, "fullscreen")) } else { (false, true) };
                    video_controls(r, rect, playing, prog, speed, full, primary);
                }
            }
            if n.kind == Kind::MuxBroadcast {
                let badge = Rect::from_min_size(rect.min + vec2(12.0 * s, 12.0 * s), vec2(62.0 * s, 24.0 * s));
                painter.rect_filled(badge, rr(r, 6.0), Color32::from_rgb(0xE5, 0x39, 0x35));
                painter.text(badge.center(), Align2::CENTER_CENTER, if playing { "● LIVE" } else { "● Ready" }, FontId::new(11.0 * s, bold_family()), Color32::WHITE);
            }
        }
        // The original's builder draws no page: a "WebView Placeholder" box at the top left, in
        // Primary with its diagonals (VocoStar PrivacyPolicy and TermsOfUse captures, 2026-11-15).
        Kind::WebView if !r.preview => {
            let primary = BUILDER_PLACEHOLDER_BLUE;
            let g = painter.layout_no_wrap("WebView Placeholder".into(), FontId::proportional(14.0 * s), primary);
            let b = Rect::from_min_size(rect.min, g.size() + vec2(24.0 * s, 24.0 * s)).intersect(rect);
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            clip.line_segment([b.left_top(), b.right_bottom()], Stroke::new(1.5 * s, primary));
            clip.line_segment([b.right_top(), b.left_bottom()], Stroke::new(1.5 * s, primary));
            clip.rect_filled(Rect::from_center_size(b.center(), g.size() + vec2(4.0 * s, 0.0)), CornerRadius::ZERO, r.tc("Primary Background"));
            clip.rect_stroke(b, CornerRadius::ZERO, Stroke::new(2.0 * s, primary), StrokeKind::Inside);
            clip.galley(b.center() - g.size() / 2.0, g, primary);
        }
        Kind::WebView => {
            painter.rect_filled(rect, rr(r, 8.0), card_bg);
            let bar = Rect::from_min_size(rect.min, vec2(rect.width(), 40.0 * s));
            painter.rect_filled(bar, rr(r, 8.0), r.tc("Primary Background"));
            let url = Rect::from_min_max(bar.min + vec2(40.0 * s, 8.0 * s), bar.max - vec2(12.0 * s, 8.0 * s));
            painter.rect_filled(url, rr(r, 12.0), card_bg);
            use crate::widget_specs as ws;
            let k = Kind::WebView;
            // Load content from HTML: its text shown (tags left out); else the Webview URL once set.
            let html = ws::on(p, k, "html_on");
            let address = if html { "about:blank".to_string() } else if p.spec.contains_key("url") { ws::text(p, k, "url") } else { p.label().clone() };
            painter.text(url.left_center() + vec2(10.0 * s, 0.0), Align2::LEFT_CENTER, format!("🔒 {address}"), FontId::proportional(12.0 * s), sub);
            painter.text(bar.left_center() + vec2(18.0 * s, 0.0), Align2::CENTER_CENTER, "⟳", FontId::proportional(14.0 * s), sub);
            let body = Rect::from_min_max(pos2(rect.left(), bar.bottom()), rect.max).shrink(16.0 * s);
            if html {
                let mut text = String::new();
                let mut in_tag = false;
                for c in ws::text(p, k, "html").chars() {
                    match c { '<' => { in_tag = true; text.push(' '); } '>' => in_tag = false, _ if !in_tag => text.push(c), _ => {} }
                }
                let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                let g = painter.layout(text, FontId::proportional(14.0 * s), text_col, body.width());
                painter.with_clip_rect(body.intersect(painter.clip_rect())).galley(body.min, g, text_col);
            } else {
                skeleton(&painter, body, alt, s);
            }
        }
        // The original renders the document; the editor has no PDF engine: the page (A4, fitted to
        // the height as the capture shows it), blank rather than with lines of its own.
        // The file's first page as tall as the viewer, centred (49-pdfviewer/01); a blank page while it loads.
        Kind::PdfViewer if !r.preview => {
            let source = crate::widget_specs::text(p, Kind::PdfViewer, "path");
            if !crate::pdf_page::paint(&painter, rect, r.rt.resolve(&source).trim()) {
                let page = Rect::from_center_size(rect.center(), vec2(rect.height() / 1.414, rect.height()));
                painter.rect_filled(page.intersect(rect), CornerRadius::ZERO, Color32::WHITE);
            }
        }
        Kind::PdfViewer => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_gray(0x52));
            let page = Rect::from_center_size(rect.center(), vec2(rect.width() * 0.7, rect.height() * 0.86));
            // Horizontal Scroll: pages side by side, the next one showing at the right edge.
            let horizontal = crate::widget_specs::on(p, Kind::PdfViewer, "horizontal");
            let page = if horizontal { page.translate(vec2(-rect.width() * 0.12, 0.0)) } else { page };
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            for i in 0..if horizontal { 2 } else { 1 } {
                let at = page.translate(vec2((page.width() + 12.0 * s) * i as f32, 0.0));
                clip.rect_filled(at, CornerRadius::ZERO, Color32::WHITE);
                skeleton(&clip, at.shrink(14.0 * s), Color32::from_gray(210), s);
            }
            let tag = Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 14.0 * s), vec2(50.0 * s, 18.0 * s));
            painter.rect_filled(tag, rr(r, 9.0), Color32::from_black_alpha(140));
            painter.text(tag.center(), Align2::CENTER_CENTER, format!("{} / 3", rt.sel.unwrap_or(0) + 1), FontId::proportional(11.0 * s), Color32::WHITE);
        }
        // The original's builder on macOS draws no map: the plugin's message (Google Map) or the
        // static map's missing-key message, as the WidgetsTest captures show them.
        Kind::GoogleMap if !r.preview => {
            let g = painter.layout("TargetPlatform.macOS is not yet supported by the maps plugin".into(), FontId::proportional(14.0 * s), Color32::from_gray(0x14), rect.width());
            painter.with_clip_rect(rect.intersect(painter.clip_rect())).galley(rect.min, g, Color32::from_gray(0x14));
        }
        Kind::StaticMap if !r.preview && crate::widget_specs::text(p, Kind::StaticMap, "key").trim().is_empty() => {
            let mut job = egui::text::LayoutJob::simple("Please\nenter\na valid\nAPI Key".into(), FontId::proportional(14.0 * s), Color32::from_gray(0x14), f32::INFINITY);
            job.halign = egui::Align::Center;
            let g = painter.layout_job(job);
            painter.galley(pos2(rect.center().x, rect.center().y - g.size().y / 2.0), g, Color32::from_gray(0x14));
        }
        Kind::GoogleMap | Kind::StaticMap => {
            use crate::widget_specs as ws;
            let k = n.kind;
            let google = k == Kind::GoogleMap;
            // The tiles' colours: Google's Map Type and Map Style (the styles of mapstyle.withgoogle.com),
            // or the Mapbox style of a static map. (land, park, water, road, main road)
            let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
            let style = if google {
                match ws::text(p, k, "map_type").as_str() {
                    "Satellite" | "Hybrid" => "Satellite".to_string(),
                    "Terrain" => "Terrain".to_string(),
                    _ => ws::text(p, k, "map_style"),
                }
            } else { ws::text(p, k, "style") };
            let [land, park, water, road, main] = match style.as_str() {
                "Silver" => [0xf5f5f5, 0xe5e5e5, 0xc9c9c9, 0xffffff, 0xdadada],
                "Retro" => [0xebe3cd, 0xa5b076, 0xb9d3c2, 0xf5f1e6, 0xf8c967],
                "Dark" => if google { [0x212121, 0x181818, 0x000000, 0x2c2c2c, 0x3c3c3c] } else { [0x343332, 0x2f3a2f, 0x191a1a, 0x454545, 0x565656] },
                "Night" => [0x242f3e, 0x263c3f, 0x17263c, 0x38414e, 0x746855],
                "Aubergine" => [0x1d2c4d, 0x023e58, 0x0e1626, 0x304a7d, 0x2c6675],
                "Satellite" => [0x4a5a3a, 0x3d5230, 0x1f3b4d, 0x8c8c7a, 0xb0a890],
                "Terrain" => [0xe8e4d8, 0xc9dfaf, 0xa3ccff, 0xffffff, 0xfdfcf8],
                "Light" => [0xf2f3f0, 0xe0e7dc, 0xcad2d3, 0xffffff, 0xffffff],
                "Streets" => [0xf8f4f0, 0xd8e8c8, 0xa0c8f0, 0xffffff, 0xfdd8a0],
                "Outdoors" => [0xefe9e1, 0xc8dfb0, 0x9fc8e8, 0xffffff, 0xf7c46c],
                _ => [0xece8df, 0xc8e6c0, 0xaad3f0, 0xffffff, 0xf6cf65],
            }.map(rgb);
            // A static map's own Border Radius once set.
            let radius = if !google && p.spec.contains_key("radius") { ws::num(p, k, "radius") } else { p.radius() };
            painter.rect_filled(rect, rr(r, radius), land);
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            // Where and how close: the centre moves the streets, the zoom spaces them, a static map's
            // Rotation turns them and its Tilt flattens them.
            let zoom = rt.num.unwrap_or_else(|| if p.spec.contains_key("zoom") || p.value() == 0.0 { ws::num(p, k, "zoom") } else { p.value() });
            let scale = 2f32.powf(((zoom - 12.0) * 0.5).clamp(-3.0, 3.0));
            let step = 46.0 * s * scale;
            let (lat, lng) = (ws::text(p, k, "lat").trim().parse::<f32>().unwrap_or(0.0), ws::text(p, k, "lng").trim().parse::<f32>().unwrap_or(0.0));
            let shift = vec2((lng * 997.0).rem_euclid(1.0), (lat * 991.0).rem_euclid(1.0)) * step;
            let angle = if google { 0.0 } else { ws::num(p, k, "rotation").to_radians() };
            let squash = if google { 1.0 } else { ws::num(p, k, "tilt").clamp(0.0, 60.0).to_radians().cos() };
            let rot = egui::emath::Rot2::from_angle(angle);
            let c = rect.center();
            let at = |q: Vec2| c + rot * vec2(q.x, q.y * squash);
            let reach = rect.size().length();
            clip.circle_filled(at(vec2(-rect.width() * 0.25, -rect.height() * 0.2) * scale + shift), rect.height() * 0.22 * scale, park);
            clip.add(Shape::convex_polygon([vec2(0.12, 0.08), vec2(0.62, 0.08), vec2(0.62, 0.58), vec2(0.12, 0.58)].iter().map(|q| at(vec2(q.x * rect.width(), q.y * rect.height()) * scale + shift)).collect(), water, Stroke::NONE));
            let mut x = -reach;
            while x < reach {
                clip.line_segment([at(vec2(x, -reach) + shift), at(vec2(x + 18.0 * s, reach) + shift)], Stroke::new(3.0 * s, road));
                x += step;
            }
            let mut y = -reach;
            while y < reach {
                clip.line_segment([at(vec2(-reach, y) + shift), at(vec2(reach, y - 10.0 * s) + shift)], Stroke::new(3.0 * s, road));
                y += step * 0.8;
            }
            let highway = [at(vec2(-reach, 20.0 * s) + shift * 0.5), at(vec2(reach, -30.0 * s) + shift * 0.5)];
            clip.line_segment(highway, Stroke::new(6.0 * s, main));
            // Show Traffic on Map: the highway in traffic colours.
            if google && ws::on(p, k, "traffic") {
                let traffic = [rgb(0x16e0a0), rgb(0xf5a623), rgb(0xe53935)];
                for (i, colour) in traffic.iter().enumerate() {
                    let a = highway[0] + (highway[1] - highway[0]) * (i as f32 / 3.0);
                    let b = highway[0] + (highway[1] - highway[0]) * ((i + 1) as f32 / 3.0);
                    clip.line_segment([a, b], Stroke::new(4.0 * s, *colour));
                }
            }
            // The marker: a static map's Map Marker Color; a Google map's Marker Color, shown once
            // it has markers.
            let marker = if google {
                (ws::text(p, k, "markers") != "None").then(|| {
                    let hue = match ws::text(p, k, "marker_color").as_str() {
                        "Red" => 0.0, "Orange" => 30.0, "Yellow" => 60.0, "Green" => 120.0, "Cyan" => 180.0,
                        "Azure" => 210.0, "Blue" => 240.0, "Magenta" => 300.0, "Rose" => 330.0, _ => 270.0,
                    };
                    hsv(hue, 0.85, 0.9)
                })
            } else {
                Some(match ws::color(p, k, "marker_color") { ColorRef::None => r.color(p.color()), colour => r.color(&colour) })
            };
            if let Some(col) = marker {
                let pin = rect.center();
                clip.circle_filled(pin - vec2(0.0, 14.0 * s), 10.0 * s, col);
                clip.add(Shape::convex_polygon(vec![pin - vec2(8.0 * s, 10.0 * s), pin + vec2(8.0 * s, -10.0 * s), pin], col, Stroke::NONE));
                clip.circle_filled(pin - vec2(0.0, 14.0 * s), 4.0 * s, Color32::WHITE);
            }
            if google {
                if ws::on(p, k, "zoom_buttons") {
                    for (i, g) in ["+", "−"].iter().enumerate() {
                        let b = Rect::from_min_size(pos2(rect.right() - 44.0 * s, rect.bottom() - 84.0 * s + i as f32 * 36.0 * s), vec2(32.0 * s, 32.0 * s));
                        clip.rect_filled(b, rr(r, 4.0), Color32::WHITE);
                        clip.text(b.center(), Align2::CENTER_CENTER, *g, FontId::proportional(18.0 * s), Color32::from_gray(60));
                    }
                }
                // Show User Location: the round "my location" button in the top-right corner.
                if ws::on(p, k, "user_location") {
                    let b = Rect::from_min_size(pos2(rect.right() - 44.0 * s, rect.top() + 12.0 * s), vec2(32.0 * s, 32.0 * s));
                    clip.rect_filled(b, rr(r, 4.0), Color32::WHITE);
                    clip.circle_stroke(b.center(), 6.0 * s, Stroke::new(2.0 * s, Color32::from_gray(90)));
                    clip.circle_filled(b.center(), 2.5 * s, Color32::from_gray(90));
                }
            }
        }
        _ => {}
    }
}

/// The original's builder placeholders (extra.rs, ported).
const BUILDER_PLACEHOLDER_BLUE: Color32 = Color32::from_rgb(0x4B, 0x39, 0xEF);
const BUILDER_PLACEHOLDER_BACKGROUND: Color32 = Color32::from_rgb(0xF1, 0xF4, 0xF8);

fn rr(r: &Renderer, v: f32) -> CornerRadius {
    CornerRadius::same((v * r.s).clamp(0.0, 255.0) as u8)
}

/// A Material elevation's shadow under `rect`, as boxes draw theirs.
#[allow(dead_code)]
fn elevation_shadow(r: &Renderer, rect: Rect, radius: f32, elevation: f32) {
    if elevation <= 0.0 { return; }
    let s = r.s;
    let sh = egui::epaint::Shadow { offset: [0, (elevation * s).round().min(40.0) as i8], blur: (elevation * 3.0 * s).min(60.0) as u8, spread: 0, color: Color32::from_black_alpha(if r.dark { 90 } else { 30 }) };
    r.painter.add(sh.as_shape(rect, rr(r, radius)));
}

/// A video player's controls (Chewie's bar): play, progress, time, then the playback speed and
/// full screen buttons when allowed.
fn video_controls(r: &Renderer, rect: Rect, playing: bool, progress: f32, speed: bool, fullscreen: bool, accent: Color32) {
    let s = r.s;
    let painter = &r.painter;
    let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 34.0 * s), rect.max);
    painter.rect_filled(bar, CornerRadius::ZERO, Color32::from_black_alpha(90));
    let white = Color32::from_white_alpha(230);
    painter.text(pos2(bar.left() + 16.0 * s, bar.center().y), Align2::CENTER_CENTER, if playing { "❚❚" } else { "▶" }, FontId::proportional(12.0 * s), white);
    let mut right = bar.right() - 10.0 * s;
    if fullscreen {
        painter.text(pos2(right - 8.0 * s, bar.center().y), Align2::CENTER_CENTER, "⛶", FontId::proportional(14.0 * s), white);
        right -= 26.0 * s;
    }
    if speed {
        painter.text(pos2(right - 8.0 * s, bar.center().y), Align2::CENTER_CENTER, "1x", FontId::proportional(11.0 * s), white);
        right -= 26.0 * s;
    }
    let time = painter.layout_no_wrap("0:00".into(), FontId::proportional(11.0 * s), white);
    let tw = time.size().x;
    painter.galley(pos2(bar.left() + 32.0 * s, bar.center().y - time.size().y / 2.0), time, white);
    let (l, rgt) = (bar.left() + 40.0 * s + tw, right - 6.0 * s);
    if rgt > l {
        painter.line_segment([pos2(l, bar.center().y), pos2(rgt, bar.center().y)], Stroke::new(3.0 * s, Color32::from_white_alpha(60)));
        painter.line_segment([pos2(l, bar.center().y), pos2(l + (rgt - l) * progress, bar.center().y)], Stroke::new(3.0 * s, accent));
    }
}

/// The Video Player's source: its Path (the original's sample video for a new one), an asset
/// imported from a project, or the legacy label.
pub(crate) fn video_source(p: &WidgetProps) -> String {
    if p.spec.contains_key("path") { crate::widget_specs::text(p, Kind::VideoPlayer, "path") }
    else if (p.label().starts_with("http") || std::path::Path::new(p.label()).exists()) && !p.label().contains("example.com") { p.label().clone() }
    else { crate::widget_specs::text(p, Kind::VideoPlayer, "path") }
}

fn play_button(r: &Renderer, c: egui::Pos2, size: f32, bg: Color32) {
    let s = r.s;
    r.painter.circle_filled(c, size * s, bg);
    let t = size * 0.45 * s;
    r.painter.add(Shape::convex_polygon(vec![c + vec2(-t * 0.6, -t), c + vec2(t, 0.0), c + vec2(-t * 0.6, t)], Color32::WHITE, Stroke::NONE));
}

fn dashed_rect(painter: &egui::Painter, r: Rect, col: Color32, s: f32) {
    let dash = 6.0 * s;
    let stroke = Stroke::new(1.5 * s, col);
    let edges = [(r.left_top(), r.right_top()), (r.right_top(), r.right_bottom()), (r.right_bottom(), r.left_bottom()), (r.left_bottom(), r.left_top())];
    for (a, b) in edges {
        let len = (b - a).length();
        let dir = (b - a) / len.max(0.001);
        let mut t = 0.0;
        while t < len {
            painter.line_segment([a + dir * t, a + dir * (t + dash).min(len)], stroke);
            t += dash * 2.0;
        }
    }
}

fn skeleton(painter: &egui::Painter, area: Rect, col: Color32, s: f32) {
    let mut y = area.top();
    let widths = [0.6, 0.95, 0.9, 0.8, 0.95, 0.5, 0.85, 0.9, 0.7];
    for (i, w) in widths.iter().enumerate() {
        let h = if i == 0 { 16.0 } else { 9.0 } * s;
        if y + h > area.bottom() {
            break;
        }
        painter.rect_filled(Rect::from_min_size(pos2(area.left(), y), vec2(area.width() * w, h)), CornerRadius::same(3), col);
        y += h + if i == 0 { 16.0 } else { 9.0 } * s;
    }
}
