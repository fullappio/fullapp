use fullapp_theme::{color as hue, Role as Tone};
use fullapp_i18n::t;
use crate::{ai::{builder::Role, home::Generation}, studio::*};
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, RichText, Stroke, Ui};
use std::{path::PathBuf, time::Duration};

const SAMPLE: &str = "Aa";

pub struct Creation {
    kind: Generation,
    name: String,
    description: String,
    images: Vec<PathBuf>,
    pub visible: bool,
    pub imported: bool,
    stopping: bool,
    finished: Option<Duration>,
}

impl Creation {
    pub fn new(kind: Generation, name: String, description: String, images: Vec<PathBuf>) -> Self {
        Self { kind, name, description, images, visible: true, imported: false, stopping: false, finished: None }
    }

    fn noun(&self) -> &'static str {
        match self.kind {
            Generation::App => "app", Generation::Page => "page",
            Generation::Component => "component", Generation::Content => "content",
        }
    }
}

fn excerpt(text: &str, limit: usize) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = text.chars();
    let mut result: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() { result.push('…'); }
    result
}

pub fn show(app: &mut FlowApp, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || show_now(app, ctx));
}

fn show_now(app: &mut FlowApp, ctx: &egui::Context) {
    let Some(creation) = &mut app.home_ai.creation else { return };
    // Read running before chat: the worker publishes its final messages and
    // pending project before clearing running. Never hold either lock in UI.
    let running = *app.ai.running.lock().unwrap();
    let idle = app.ai.activity.lock().unwrap().map(|last| last.elapsed()).unwrap_or_default();
    let elapsed = app.ai.started.map(|start| start.elapsed()).unwrap_or_default();
    if !running && creation.finished.is_none() { creation.finished = Some(elapsed); }
    if !creation.visible { return; }
    let chat = app.ai.chat.lock().unwrap().clone();
    let blocked = chat.iter().any(|line| line.role == Role::Blocked);
    let error = chat.iter().rev().find(|line| line.role == Role::Error);
    let stopped = creation.stopping || chat.iter().any(|line| line.text == "Stopped.");
    let attention = stopped || blocked || error.is_some();
    let ready = !running && creation.imported && !attention;
    let title = if running {
        if creation.stopping { t!("build-ai-stopping-generation") }
        else { t!("build-ai-creating-your", kind = creation.noun()) }
    } else if stopped { t!("build-ai-generation-stopped") }
    else if blocked { t!("build-ai-your-ai-needs-permission") }
    else if error.is_some() { t!("build-ai-generation-needs-attention") }
    else if ready { t!("build-ai-your-kind-is-ready", kind = creation.noun()) }
    else { t!("build-ai-generation-finished") };
    let activity = if !running && error.is_some() {
        error.map(|line| excerpt(&line.text, 200)).unwrap_or_default()
    } else if blocked {
        t!("build-ai-review-permission-request")
    } else if stopped {
        t!("build-ai-changes-kept")
    } else if let Some(line) = chat.iter().rev().find(|line| matches!(line.role, Role::Agent | Role::Tool)) {
        excerpt(&line.text, 200)
    } else if running {
        t!("build-ai-working-on-your-idea")
    } else {
        t!("build-ai-open-builder-to-review")
    };
    let elapsed = creation.finished.unwrap_or(elapsed).as_secs();
    let mut details = false;
    let mut stop = false;
    let mut open = false;
    let mut retry = false;
    egui::Modal::new(egui::Id::new("home_ai_creation"))
        .backdrop_color(hue(ctx, Tone::BuildAiProgressBackdrop))
        .frame(egui::Frame::new().fill(hue(ctx, Tone::BuildAiProgressFill)).corner_radius(20)
            .stroke(Stroke::new(1.0, hue(ctx, Tone::BuildAiProgressEdge))).inner_margin(24))
        .show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 100.0).clamp(240.0, 680.0));
        let height = (ctx.content_rect().height() - 110.0).clamp(180.0, 520.0);
        ui.set_min_height(height);
        egui::ScrollArea::vertical().id_salt("home_ai_creation_scroll")
            .max_height(height).auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("build-ai-build-with-ai")).strong().color(hue(ui, Tone::AccentHover)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{} · {}:{:02}", crate::ai::builder::AGENTS[app.ai.sel].name(), elapsed / 60, elapsed % 60)).size(12.0).color(hue(ui, Tone::TextMuted)));
                });
            });
            illustration(ui, running, ready, attention, ctx.input(|input| input.time) as f32);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(&title).size(18.0).strong().color(hue(ui, Tone::Text)));
                ui.add_space(4.0);
                ui.label(RichText::new(&creation.name).size(14.0).strong().color(hue(ui, Tone::AccentHover)));
                ui.label(RichText::new(excerpt(&creation.description, 130)).size(13.0).color(hue(ui, Tone::TextMuted)));
            });
            ui.add_space(18.0);
            ui.columns(3, |columns| {
                let step = if ready { 2 } else { 1 };
                for (i, (ui, label)) in columns.iter_mut().zip([t!("build-ai-step-idea"), t!("build-ai-step-creating"), t!("build-ai-step-ready")]).enumerate() {
                    ui.vertical_centered(|ui| {
                        let color = if i < step || ready { hue(ui, Tone::Success) } else if i == step { hue(ui, Tone::AccentHover) } else { hue(ui, Tone::TextMuted) };
                        ui.horizontal(|ui| {
                            if running && i == step { ui.add(egui::Spinner::new().size(14.0).color(color)); }
                            else { ui.label(RichText::new(if i < step || ready { "✓" } else { "○" }).color(color)); }
                            ui.label(RichText::new(label).size(12.0).color(color));
                        });
                    });
                }
            });
            ui.add_space(14.0);
            egui::Frame::new().fill(hue(ui, Tone::BuildAiProgressCard)).corner_radius(10).inner_margin(12).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(if running { t!("build-ai-live-activity") } else { t!("build-ai-latest-activity") }).size(10.0).strong().color(hue(ui, Tone::AccentHover)));
                ui.label(RichText::new(&activity).size(12.5).color(hue(ui, Tone::Text)));
            });
            if !running && !creation.imported && !attention {
                ui.label(RichText::new(t!("build-ai-no-changes-have-been-applied")).size(12.0).color(hue(ui, Tone::BuildStudioYellow)));
            }
            if running && creation.imported {
                ui.label(RichText::new(t!("build-ai-changes-are-already-available-in")).size(12.0).color(hue(ui, Tone::Success)));
            }
            if running && idle >= Duration::from_secs(45) {
                ui.label(RichText::new(t!("build-ai-the-ai-has-not-sent")).size(12.0).color(hue(ui, Tone::BuildStudioYellow)));
            }
            ui.add_space(16.0);
            ui.horizontal_wrapped(|ui| {
                if running {
                    open = ui.add_enabled(creation.imported, egui::Button::new(t!("build-ai-open-in-builder")).fill(hue(ui, Tone::Accent)).min_size(vec2(150.0, 34.0))).clicked();
                    stop = ui.add_enabled(!creation.stopping, egui::Button::new(t!("build-ai-stop-generation")).min_size(vec2(130.0, 34.0))).clicked();
                    details = ui.button(t!("build-ai-view-ai-conversation")).clicked();
                } else {
                    open = ui.add(egui::Button::new(RichText::new(t!("build-ai-open-in-builder")).color(hue(ui, Tone::AccentText)).strong())
                        .fill(hue(ui, Tone::Accent)).min_size(vec2(150.0, 36.0))).clicked();
                    if attention { retry = ui.button(t!("build-ai-back-to-description")).clicked(); }
                    details = ui.button(t!("build-ai-view-ai-conversation")).clicked();
                }
            });
        });
    });
    if running { ctx.request_repaint_after(Duration::from_millis(16)); }
    if stop { creation.stopping = true; app.ai.stop(); }
    if details { creation.visible = false; app.view = View::Editor; app.ai.open = true; }
    if retry {
        app.home_ai.prompt = creation.description.clone();
        app.home_ai.images = creation.images.clone();
        app.home_ai.kind = creation.kind;
        app.view = View::Dashboard;
        app.dashboard.ai_open = true;
    }
    if open { app.view = View::Editor; app.ai.open = true; }
    if open && running { creation.visible = false; }
    else if open || retry { app.home_ai.creation = None; }
}

fn illustration(ui: &mut Ui, running: bool, ready: bool, attention: bool, time: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 186.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let pulse = if running { (time * 2.0).sin() * 0.5 + 0.5 } else { 0.5 };
    for (radius, alpha) in [(80.0, 9), (64.0, 14), (48.0, 20)] {
        let [r, g, b, _] = hue(ui, Tone::BuildAiProgressPulse).to_srgba_unmultiplied();
        painter.circle_filled(center, radius + pulse * 4.0, Color32::from_rgba_unmultiplied(r, g, b, alpha));
    }
    if !running {
        let color = if attention { hue(ui, Tone::BuildStudioYellow) } else if ready { hue(ui, Tone::Success) } else { hue(ui, Tone::AccentHover) };
        painter.circle_stroke(center, 44.0, Stroke::new(2.0, color));
        painter.text(center, Align2::CENTER_CENTER, if attention { "!" } else { "✓" }, FontId::proportional(44.0), color);
        return;
    }
    let phone = Rect::from_center_size(center + vec2(0.0, (time * 1.7).sin() * 3.0), vec2(84.0, 144.0));
    painter.rect_filled(phone, 14, hue(ui, Tone::BuildAiProgressPhone));
    painter.rect_stroke(phone, 14, Stroke::new(1.5, hue(ui, Tone::AccentHover)), egui::StrokeKind::Inside);
    let card = phone.shrink2(vec2(10.0, 20.0));
    painter.rect_filled(Rect::from_min_size(card.min, vec2(64.0, 38.0)), 6, hue(ui, Tone::BuildAiProgressHeader));
    for (y, width) in [(48.0, 48.0), (60.0, 64.0), (72.0, 54.0), (94.0, 64.0)] {
        painter.rect_filled(Rect::from_min_size(card.min + vec2(0.0, y), vec2(width, 6.0)), 3, hue(ui, Tone::BuildAiProgressLine));
    }
    let scan = phone.top() + 12.0 + (time * 35.0).rem_euclid(120.0);
    let clipped = painter.with_clip_rect(phone.shrink(3.0));
    let ring = hue(ui, Tone::BuildAiProgressRing).to_srgba_unmultiplied();
    for offset in 0..14 {
        clipped.line_segment([pos2(phone.left(), scan - offset as f32), pos2(phone.right(), scan - offset as f32)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(ring[0], ring[1], ring[2], (70 - offset * 5) as u8)));
    }
    for (i, x) in [-100.0, 100.0].into_iter().enumerate() {
        let float = (time * 1.6 + i as f32 * 2.0).sin() * 7.0;
        let tile = Rect::from_center_size(center + vec2(x, float + if i == 0 { -22.0 } else { 24.0 }), vec2(66.0, 48.0));
        painter.rect_filled(tile, 9, hue(ui, Tone::BuildAiProgressTile));
        painter.rect_stroke(tile, 9, Stroke::new(1.0, hue(ui, Tone::BuildAiProgressTileEdge)), egui::StrokeKind::Inside);
        painter.text(tile.center(), Align2::CENTER_CENTER, if i == 0 { SAMPLE } else { "+" }, FontId::proportional(23.0), hue(ui, Tone::AccentHover));
    }
    for i in 0..4 {
        let angle = time * 0.65 + i as f32 * std::f32::consts::TAU / 4.0;
        let point = center + vec2(angle.cos() * 80.0, angle.sin() * 72.0);
        painter.circle_filled(point, 2.0 + pulse, hue(ui, Tone::AccentHover));
    }
    let star = center + vec2(32.0, -52.0);
    let radius = 10.0 + pulse * 2.0;
    for points in [vec![star + vec2(0.0, -radius), star + vec2(3.0, 0.0), star + vec2(0.0, radius), star + vec2(-3.0, 0.0)],
        vec![star + vec2(-radius, 0.0), star + vec2(0.0, -3.0), star + vec2(radius, 0.0), star + vec2(0.0, 3.0)]] {
        painter.add(egui::Shape::convex_polygon(points, hue(ui, Tone::BuildStudioTextBright), Stroke::NONE));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test;

    fn fixture(kind: Generation) -> (egui::Context, FlowApp) {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.ai.checked = true;
        app.view = View::Dashboard;
        app.home_ai.creation = Some(Creation::new(kind, "My idea".into(), "A helpful app for travellers".into(), vec!["reference.png".into()]));
        *app.ai.running.lock().unwrap() = true;
        app.ai.started = Some(std::time::Instant::now());
        (ctx, app)
    }

    fn has_text(output: &egui::FullOutput, text: &str) -> bool {
        fn matches(shape: &egui::Shape, text: &str) -> bool {
            match shape {
                egui::Shape::Text(shape) => shape.galley.job.text == text,
                egui::Shape::Vec(shapes) => shapes.iter().any(|shape| matches(shape, text)),
                _ => false,
            }
        }
        output.shapes.iter().any(|shape| matches(&shape.shape, text))
    }

    #[test]
    fn generated_changes_can_be_opened_while_the_agent_keeps_running() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let (ctx, mut app) = fixture(Generation::App);
            app.home_ai.creation.as_mut().unwrap().imported = true;
            ui_test::click(&ctx, &mut app, size, "Open in builder");
            assert!(app.view == View::Editor);
            assert!(app.ai.open && *app.ai.running.lock().unwrap());
            assert!(!app.home_ai.creation.as_ref().unwrap().visible);
        }
    }

    #[test]
    fn creation_keeps_animating_until_the_agent_finishes_then_opens_the_result() {
        for (kind, noun) in [(Generation::App, "app"), (Generation::Page, "page"), (Generation::Component, "component"), (Generation::Content, "content")] {
            let (ctx, mut app) = fixture(kind);
            let frame = |app: &mut FlowApp, time| ctx.run(egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1100.0, 700.0))),
                time: Some(time), ..Default::default()
            }, |ctx| app.draw_ui(ctx));
            for i in 0..4 { frame(&mut app, i as f64 * 0.01); }
            let first = frame(&mut app, 0.5);
            let later = frame(&mut app, 1.2);
            let phone = |output: &egui::FullOutput| output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Rect(shape) if (shape.rect.width() - 84.0).abs() < 0.01 && (shape.rect.height() - 144.0).abs() < 0.01 => Some(shape.rect),
                _ => None,
            }).expect("Animated app preview must be drawn");
            assert_ne!(phone(&first), phone(&later), "The app preview must move between frames");
            assert!(later.viewport_output.values().any(|viewport| viewport.repaint_delay <= Duration::from_millis(16)));
            assert!(has_text(&frame(&mut app, 90.0), &format!("Creating your {noun}")), "Elapsed time must not manufacture a completed result");
            *app.ai.running.lock().unwrap() = false;
            app.home_ai.creation.as_mut().unwrap().imported = true;
            assert!(has_text(&frame(&mut app, 91.0), &format!("Your {noun} is ready")));
            ui_test::click(&ctx, &mut app, [1100.0, 700.0], "Open in builder");
            assert!(app.home_ai.creation.is_none());
            assert!(app.view == View::Editor);
        }
    }

    #[test]
    fn failure_and_stop_restore_the_description_and_references() {
        for stop in [false, true] {
            let (ctx, mut app) = fixture(Generation::App);
            if stop {
                ui_test::click(&ctx, &mut app, [1100.0, 700.0], "Stop generation");
            } else {
                app.ai.chat.lock().unwrap().push(crate::ai::builder::line(Role::Error, "Connection interrupted"));
            }
            *app.ai.running.lock().unwrap() = false;
            for _ in 0..4 { ui_test::frame(&ctx, &mut app, [1100.0, 700.0], vec![]); }
            let output = ui_test::frame(&ctx, &mut app, [1100.0, 700.0], vec![]);
            assert!(has_text(&output, if stop { "Generation stopped" } else { "Generation needs attention" }));
            assert!(!has_text(&output, "Your app is ready"));
            ui_test::click(&ctx, &mut app, [1100.0, 700.0], "Back to description");
            assert_eq!(app.home_ai.prompt, "A helpful app for travellers");
            assert_eq!(app.home_ai.images, vec![PathBuf::from("reference.png")]);
            assert!(app.home_ai.creation.is_none());
            assert!(app.view == View::Dashboard && app.dashboard.ai_open);
        }
    }

    #[test]
    fn conversation_can_be_opened_without_stopping_generation() {
        let (ctx, mut app) = fixture(Generation::App);
        ui_test::click(&ctx, &mut app, [1100.0, 700.0], "View AI conversation");
        assert!(*app.ai.running.lock().unwrap());
        assert!(!app.home_ai.creation.as_ref().unwrap().visible);
        assert!(app.view == View::Editor && app.ai.open);
    }
}
