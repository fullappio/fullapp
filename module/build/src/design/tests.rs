use egui::vec2;

use crate::design::generator;
use crate::design::layout::{self, Cx};
use crate::design::model::*;
use crate::design::theme;

fn with_painter<R>(f: impl FnOnce(&egui::Painter) -> R) -> R {
    let ctx = egui::Context::default();
    let mut fonts = egui::FontDefinitions::default();
    crate::design::register_fonts(&mut fonts);
    ctx.set_fonts(fonts);
    let _ = ctx.run(Default::default(), |_| {});
    let mut f = Some(f);
    let mut out = None;
    let _ = ctx.run(Default::default(), |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        if let Some(f) = f.take() {
            out = Some(f(&painter));
        }
    });
    out.unwrap()
}

fn fixed(w: f32, h: f32) -> Node {
    Node::new(Kind::Spacer).with(|p| {
        p.width = Size::Fixed(w);
        p.height = Size::Fixed(h);
    })
}

#[test]
fn row_and_column_defaults_follow_the_original() {
    assert_eq!(Node::new(Kind::Row).props.width, Size::Fill);
    assert_eq!(Node::new(Kind::Column).props.height, Size::Hug);
}

#[test]
fn fill_children_share_free_space() {
    let th = theme::default_theme();
    let row = Node::new(Kind::Row)
        .with(|p| {
            p.width = Size::Fixed(300.0);
            p.gap = 10.0;
        })
        .children(vec![fixed(10.0, 10.0).with(|p| p.width = Size::Fill), fixed(10.0, 10.0).with(|p| p.width = Size::Fill)]);
    let rects = with_painter(|painter| {
        let cx = Cx { painter, theme: &th };
        let laid = layout::layout(&row, vec2(300.0, 100.0), &cx);
        laid.iter().map(|l| l.rect).collect::<Vec<_>>()
    });
    assert!((rects[1].width() - 145.0).abs() < 0.01, "{:?}", rects);
    assert!((rects[2].min.x - 155.0).abs() < 0.01, "{:?}", rects);
}

#[test]
fn space_between_pushes_last_child_to_the_end() {
    let th = theme::default_theme();
    let row = Node::new(Kind::Row)
        .with(|p| {
            p.width = Size::Fixed(300.0);
            p.main_align = MainAlign::SpaceBetween;
        })
        .children(vec![fixed(50.0, 10.0), fixed(50.0, 10.0)]);
    let x = with_painter(|painter| {
        let cx = Cx { painter, theme: &th };
        let laid = layout::layout(&row, vec2(300.0, 100.0), &cx);
        laid[2].rect.min.x
    });
    assert!((x - 250.0).abs() < 0.01);
}

#[test]
fn hugging_column_measures_children_and_gaps() {
    let th = theme::default_theme();
    let col = Node::new(Kind::Column)
        .with(|p| {
            p.gap = 8.0;
            p.padding = [4.0; 4];
        })
        .children(vec![fixed(10.0, 20.0), fixed(30.0, 20.0)]);
    let s = with_painter(|painter| {
        let cx = Cx { painter, theme: &th };
        layout::intrinsic(&col, 500.0, &cx)
    });
    assert!((s.y - (20.0 + 8.0 + 20.0 + 8.0)).abs() < 0.01, "{:?}", s);
}

#[test]
fn hugging_parent_treats_fill_child_as_hug() {
    let th = theme::default_theme();
    let row = Node::new(Kind::Row)
        .with(|p| p.width = Size::Hug)
        .children(vec![fixed(40.0, 10.0).with(|p| p.width = Size::Fill)]);
    let s = with_painter(|painter| {
        let cx = Cx { painter, theme: &th };
        layout::intrinsic(&row, 500.0, &cx)
    });
    assert!(s.x < 100.0);
}

#[test]
fn variant_overrides_apply_only_to_their_option() {
    let c = generator::sample_component();
    let base = c.resolve(&c.default_choice(), &[]);
    let neg = c.resolve(&[0, 1], &[]);
    let mut base_badge = None;
    let mut neg_badge = None;
    base.walk(0, &mut |n, _| {
        if n.kind == Kind::Badge {
            base_badge = Some(n.props.fill.clone());
        }
    });
    neg.walk(0, &mut |n, _| {
        if n.kind == Kind::Badge {
            neg_badge = Some(n.props.fill.clone());
        }
    });
    assert_eq!(base_badge.as_deref(), Some("success"));
    assert_eq!(neg_badge.as_deref(), Some("error"));
    let mut texts = Vec::new();
    base.walk(0, &mut |n, _| {
        if n.kind == Kind::Text {
            texts.push(n.props.text.clone());
        }
    });
    assert!(texts.contains(&"NWND".to_string()), "{:?}", texts);
}

#[test]
fn ai_reply_gets_kind_defaults() {
    let r = crate::design::ai::parse_reply(
        "Here you go:\n{\"name\":\"Login\",\"root\":{\"type\":\"Column\",\"children\":[{\"type\":\"Button\",\"text\":\"Go\"},{\"type\":\"Text\",\"text\":\"Hi\",\"width\":\"fill\"}]}}",
    )
    .unwrap();
    assert_eq!(r.name, "Login");
    let b = &r.root.children[0];
    assert_eq!(b.kind, Kind::Button);
    assert_eq!(b.props.text, "Go");
    assert_eq!(b.props.fill, "primary");
    assert_eq!(r.root.children[1].props.width, Size::Fill);
    assert_ne!(r.root.id, 0);
}

#[test]
fn prompts_pick_templates_and_split_screens() {
    let f = generator::frames_for_prompt("a login and settings", false);
    assert_eq!(f.len(), 2, "{:?}", f.iter().map(|x| &x.0).collect::<Vec<_>>());
    assert_eq!(generator::pick_template("dark music player").unwrap().key, "music");
    assert_eq!(generator::frames_for_prompt("something unusual", false).len(), 1);
}

#[test]
fn edit_prompts_change_the_design() {
    let mut th = theme::default_theme();
    let mut dark = false;
    let mut f = Frame::new("D", "phone", generator::dashboard());
    let note = generator::edit_frame("make it darker and rounder", &mut f, &mut th, &mut dark, None);
    assert!(dark, "{}", note);
    let before = generator::dashboard().count();
    generator::edit_frame("add a button", &mut f, &mut th, &mut dark, None);
    assert_eq!(f.root.count(), before + 1);
}

#[test]
fn sizes_round_trip_through_json() {
    let n = Node::new(Kind::Image).with(|p| p.height = Size::Fixed(120.0));
    let s = serde_json::to_string(&n).unwrap();
    let back: Node = serde_json::from_str(&s).unwrap();
    assert_eq!(back.props.height, Size::Fixed(120.0));
    assert_eq!(back.props.width, Size::Fill);
}

#[test]
fn theme_tokens_and_scales_match_the_schema() {
    assert_eq!(theme::COLOR_TOKENS.len(), 34);
    assert_eq!(theme::TEXT_STYLES.len(), 15);
    assert_eq!(theme::spacing_token(16.0), Some("md"));
    assert_eq!(theme::RADII.iter().find(|r| r.0 == "full").unwrap().1, 9999.0);
    let th = theme::default_theme();
    for t in theme::COLOR_TOKENS {
        assert!(th.color(t, false).is_some(), "{}", t);
        assert!(th.color(t, true).is_some(), "{}", t);
    }
}

#[test]
fn fit_follows_the_original_padding_and_caps() {
    use crate::design::app::fit_camera;
    let r = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), vec2(100.0, 100.0));
    let (z, _) = fit_camera(vec2(1000.0, 800.0), r, 0.3, vec2(0.0, 0.0)).unwrap();
    assert!((z - 1.05).abs() < 1e-6, "small content is capped at 105 %: {}", z);
    let big = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), vec2(4040.0, 1000.0));
    let (z, pan) = fit_camera(vec2(1000.0, 800.0), big, 1.0, vec2(0.0, 0.0)).unwrap();
    assert!((z - 808.0 / 4040.0).abs() < 1e-6, "{}", z);
    assert!((pan.x - (500.0 - 2020.0 * z)).abs() < 1e-3);
    let huge = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), vec2(1e6, 1e6));
    let (z, _) = fit_camera(vec2(1000.0, 800.0), huge, 1.0, vec2(0.0, 0.0)).unwrap();
    assert!((z - 0.05).abs() < 1e-6, "zoom never goes under 5 %");
}

#[test]
fn fit_ignores_tiny_camera_changes() {
    use crate::design::app::fit_camera;
    let r = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), vec2(100.0, 100.0));
    let view = vec2(1000.0, 800.0);
    let pan = view / 2.0 - r.center().to_vec2() * 1.05;
    assert!(fit_camera(view, r, 1.05, pan).is_none());
    let (z, _) = fit_camera(view, r, 1.04, vec2(0.0, 0.0)).unwrap();
    assert!((z - 1.04).abs() < 1e-6);
}

#[test]
fn readable_colours_reach_wcag_aa() {
    let mut th = theme::default_theme();
    th.tint(52.0);
    for dark in [false, true] {
        let p = th.color("primary", dark).unwrap();
        let on = th.color("on_primary", dark).unwrap();
        assert!(theme::contrast(p, on) >= 4.5, "{:?} on {:?}", on, p);
    }
    assert!((theme::contrast(egui::Color32::WHITE, egui::Color32::BLACK) - 21.0).abs() < 0.01);
}

#[test]
fn default_phone_frame_is_440_by_956() {
    let f = Frame::new("x", DEFAULT_PHONE, generator::blank());
    assert_eq!((f.w, f.h), (440.0, 956.0));
    let g = Frame::new("y", "unknown-device", generator::blank());
    assert_eq!((g.w, g.h), (440.0, 956.0));
}

#[test]
fn bundled_project_is_the_originals_mediconnect() {
    let d = generator::mediconnect_design();
    let names: Vec<&str> = d.frames.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["Connexion", "Tableau de bord", "Dossier Patient", "Consultation", "Ordonnances", "Calendrier", "Paramètres"]);
    assert_eq!(d.components.len(), 18);
    for (i, f) in d.frames.iter().enumerate() {
        assert_eq!(f.x, i as f32 * (440.0 + FRAME_GAP));
    }
    let dp = d.frames.iter().find(|f| f.name == "Dossier Patient").unwrap();
    assert_eq!((dp.w, dp.h), (440.0, 1281.0));
    assert_eq!(d.theme.color("primary", false), theme::parse_hex("#228B22"));
    assert_eq!(d.theme.color("background", false), theme::parse_hex("#FEFEF8"));
    assert_eq!((d.theme.font_primary.as_str(), d.theme.font_secondary.as_str(), d.theme.font_mono.as_str()), ("Source Sans 3", "Cabin", "JetBrains Mono"));
    assert_eq!(d.generated_theme.as_ref(), Some(&d.theme));
}

#[test]
fn the_fifteen_presets_are_the_originals() {
    let p = theme::presets();
    let names: Vec<&str> = p.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Bold & Vibrant", "Soft & Organic", "Sharp & Professional", "Playful & Chunky", "Luxe & Editorial", "Retro & Nostalgic", "Clean & Technical", "Warm & Cozy",
            "Futuristic & Immersive", "Scandinavian & Functional", "Brutalist & Raw", "Pastel & Dreamy", "Industrial & Utilitarian", "Art Deco & Elegant", "Nature & Grounded"
        ]
    );
    for t in &p {
        assert_eq!(t.light.len(), 34, "{}", t.name);
        assert_eq!(t.dark.len(), 34, "{}", t.name);
        assert_eq!(t.text_styles.len(), 15, "{}", t.name);
        assert_eq!(t.spacing.len(), 8, "{}", t.name);
        assert_eq!(t.radii.len(), 8, "{}", t.name);
        assert_eq!(t.shadows.len(), 7, "{}", t.name);
    }
    let bold = &p[0];
    assert_eq!((bold.font_primary.as_str(), bold.font_secondary.as_str()), ("Poppins", "Urbanist"));
    assert_eq!(bold.color("primary", false), theme::parse_hex("#0066FF"));
    assert_eq!(bold.color("secondary", false), theme::parse_hex("#FF2D87"));
    let sharp = &p[2];
    assert_eq!(theme::step_label(sharp.radius_value, true), "Sharp");
    assert_eq!(theme::step_label(sharp.spacing_value(), false), "Tight");
    let brutal = &p[10];
    let s = brutal.shadow("md");
    assert_eq!((s.dx, s.dy, s.color.a()), (4.0, 4.0, 255));
    let mut old: theme::Theme = serde_json::from_str(r#"{"name":"Fern","font_primary":"Sans","font_secondary":"Serif","light":[],"dark":[],"text_styles":[["body_medium",{"size":15.0,"weight":400,"height":1.5}]]}"#).unwrap();
    theme::upgrade(&mut old);
    assert_eq!((old.font_primary.as_str(), old.font_secondary.as_str(), old.font_mono.as_str()), ("Inter", "Lora", "JetBrains Mono"));
    assert_eq!(old.text_style("body_medium").font, theme::FontRole::Primary);
    assert_eq!(old.radius_value, 0.25);
}

#[test]
fn theme_sliders_follow_the_originals_rules() {
    let mut t = theme::presets()[14].clone();
    t.set_spacing_value(0.5);
    assert_eq!(t.spacing.iter().find(|(k, _)| k == "md").unwrap().1, 32.0);
    assert_eq!(theme::step_label(t.spacing_value(), false), "Default");
    t.set_spacing_value(0.125);
    assert_eq!(t.spacing.iter().map(|(_, v)| *v).collect::<Vec<_>>(), vec![0.0, 2.0, 4.0, 8.0, 12.0, 16.0, 24.0, 32.0]);
    assert_eq!(theme::step_label(t.spacing_value(), false), "Compact");
    t.set_radius_value(0.5);
    assert_eq!(t.radii.iter().map(|(_, v)| *v).collect::<Vec<_>>(), vec![0.0, 4.0, 8.0, 16.0, 24.0, 32.0, 48.0, 9999.0]);
    assert_eq!(theme::step_label(0.87, true), "Pill");
    assert_eq!(theme::step_label(0.299, true), "Subtle");
    assert!((theme::text_slider_pos(1.0) - 1.0 / 3.0).abs() < 1e-6);
    let before = t.text_style("display_large").size;
    t.set_text_scale(2.0);
    assert_eq!(t.text_style("display_large").size, (before * 2.0).round());
    assert_eq!(crate::design::ui_theme::rgba_of("#228B221A"), [0x22, 0x8B, 0x22, 0x1A]);
    assert_eq!(crate::design::ui_theme::hex_of([0x22, 0x8B, 0x22, 0x1A]), "#228B221A");
    assert_eq!(crate::design::ui_theme::token_title("on_primary_container"), "On Primary Container");
    let mut d = generator::mediconnect_design();
    assert_eq!(crate::design::ui_theme::preset_label(&d), "Generated Theme");
    d.theme = theme::presets()[0].clone();
    assert_eq!(crate::design::ui_theme::preset_label(&d), "Bold & Vibrant");
    d.theme.set_color("primary", false, "#123456".into());
    assert_eq!(crate::design::ui_theme::preset_label(&d), "Custom");
}

#[test]
fn variant_overrides_add_up_and_params_bind() {
    let d = generator::mediconnect_design();
    let button = d.components.iter().find(|c| c.name == "Button").unwrap();
    let r = button.resolve(&[2, 2, 1, 0, 0], &[("content".into(), "VALIDER".into())]);
    assert!(r.props.fill.is_empty());
    assert_eq!(r.props.border_width, 1.0);
    assert_eq!(r.props.padding[1], 9.0);
    let mut texts = Vec::new();
    r.walk_mut_ref(&mut |n| if n.kind == Kind::Text { texts.push(n.props.text.clone()) });
    assert_eq!(texts, ["VALIDER"]);
    let med = d.components.iter().find(|c| c.name == "Med Item").unwrap();
    let urgent = med.resolve(&[1], &[]);
    let mut fills = Vec::new();
    urgent.walk_mut_ref(&mut |n| if n.props.width == Size::Fixed(4.0) { fills.push(n.props.fill.clone()) });
    assert_eq!(fills, ["error"]);
}

#[test]
fn slot_children_land_inside_the_component() {
    let d = generator::mediconnect_design();
    let f = d.frames.iter().find(|f| f.name == "Ordonnances").unwrap();
    let ex = layout::expand(&f.root, &d.components);
    let mut nav_labels = Vec::new();
    ex.walk_mut_ref(&mut |n| {
        if n.kind == Kind::Text && ["Dashboard", "Patients", "Prescrire", "Planning", "Réglages"].contains(&n.props.text.as_str()) {
            nav_labels.push(n.props.text.clone());
        }
    });
    assert_eq!(nav_labels, ["Dashboard", "Patients", "Prescrire", "Planning", "Réglages"]);
}

#[test]
fn dropping_a_layer_between_two_others_finds_the_slot() {
    let col = Node::new(Kind::Column).children(vec![
        Node::new(Kind::Text).with(|p| p.text = "A".into()),
        Node::new(Kind::Text).with(|p| p.text = "B".into()),
        Node::new(Kind::Text).with(|p| p.text = "C".into()),
    ]);
    let (b, c) = (col.children[1].id, col.children[2].id);
    let root = Node::new(Kind::Container).with(|p| p.padding = [0.0; 4]).child(col.clone());
    let nodes: Vec<(u64, u64, egui::Rect)> = with_painter(|painter| {
        let th = theme::default_theme();
        let cx = Cx { painter, theme: &th };
        layout::layout(&root, vec2(300.0, 600.0), &cx).iter().map(|l| (l.pick, l.node.id, l.rect)).collect()
    });
    let rect_of = |id: u64| nodes.iter().find(|n| n.1 == id).unwrap().2;
    let between = egui::pos2(10.0, (rect_of(col.children[0].id).max.y + rect_of(b).min.y) / 2.0);
    let hit = crate::design::ui_canvas::Hit {
        frame: 1,
        frame_rect: egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(300.0, 600.0)),
        title_rect: egui::Rect::NOTHING,
        origin: egui::Pos2::ZERO,
        nodes,
        cell: None,
    };
    let (spot, _, line) = crate::design::ui_canvas::canvas_drop_spot(&root, &hit, between, c).unwrap();
    assert_eq!(spot.parent, col.id);
    assert_eq!(spot.index, 1);
    assert!(line.is_some());
    assert!(crate::design::ui_canvas::canvas_drop_spot(&root, &hit, between, col.id).map(|s| s.0.parent) != Some(col.id));
}

#[test]
fn aligning_and_spreading_frames() {
    let mut a = Frame::new("a", DEFAULT_PHONE, generator::blank());
    let mut b = Frame::new("b", DEFAULT_PHONE, generator::blank());
    let mut c = Frame::new("c", DEFAULT_PHONE, generator::blank());
    (a.x, a.y, b.x, b.y, c.x, c.y) = (0.0, 0.0, 600.0, 80.0, 2000.0, 40.0);
    {
        let mut fs = vec![&mut a, &mut b, &mut c];
        crate::design::ui_panels::arrange_frames(&mut fs, 3);
    }
    assert_eq!((a.y, b.y, c.y), (0.0, 0.0, 0.0));
    {
        let mut fs = vec![&mut a, &mut b, &mut c];
        crate::design::ui_panels::arrange_frames(&mut fs, 6);
    }
    assert_eq!(b.x - (a.x + a.w), c.x - (b.x + b.w));
}

#[test]
fn picking_a_frame_fits_it_with_a_short_glide() {
    use crate::design::app::{fit_camera_chrome, glide_at, CameraGlide, CAM_GLIDE_SECS, FIT_CHROME_Y};
    let f956 = egui::Rect::from_min_size(egui::pos2(1880.0, 0.0), vec2(440.0, 956.0));
    let f1281 = egui::Rect::from_min_size(egui::pos2(940.0, 0.0), vec2(440.0, 1281.0));
    for (view, r, want) in [(vec2(910.0, 900.0), f956, 56.0), (vec2(910.0, 816.0), f956, 48.0), (vec2(910.0, 844.0), f1281, 38.0)] {
        let (z, pan) = fit_camera_chrome(view, r, 0.2, vec2(0.0, 0.0), FIT_CHROME_Y).unwrap();
        assert_eq!((z * 100.0).round(), want, "{view:?}");
        let c = pan + r.center().to_vec2() * z;
        assert!((c - view / 2.0).length() < 0.5);
    }
    let g = CameraGlide { zoom: 0.56, pan: vec2(-800.0, 180.0), from_zoom: 0.56, from_pan: vec2(-534.0, 180.0), start: Some(0.0) };
    let (_, p1, _) = glide_at(&g, 2.0 / 60.0);
    let moved = (p1.x - g.from_pan.x) / (g.pan.x - g.from_pan.x);
    assert!(moved > 0.25 && moved < 0.32, "after two frames: {moved}");
    let (_, half, _) = glide_at(&g, CAM_GLIDE_SECS / 2.0);
    assert!(((half.x - g.from_pan.x) / (g.pan.x - g.from_pan.x) - 0.875).abs() < 1e-3);
    let (z, p, done) = glide_at(&g, CAM_GLIDE_SECS);
    assert!(done && z == g.zoom && p == g.pan);
}

#[test]
fn layer_counts_match_the_original() {
    let d = generator::mediconnect_design();
    for (name, want) in [("Connexion", 38), ("Tableau de bord", 49), ("Dossier Patient", 66), ("Ordonnances", 45), ("Calendrier", 39)] {
        let f = d.frames.iter().find(|f| f.name == name).unwrap();
        assert_eq!(crate::design::ui_left::listed_count(&f.root), want, "{name}");
    }
}

#[test]
fn ai_replies_become_screens_with_the_designs_components() {
    let d = generator::mediconnect_design();
    let reply = r#"Voici: {"screens":[{"name":"Profil","root":{"type":"Column","children":[
        {"type":"Text","content":"Bonjour"},
        {"type":"Icon","name":"calendar_today_rounded","size":20},
        {"type":"Component","component":"Med Item","params":{"name":"Doliprane"},"variant":{"Urgent":"true"}},
        {"type":"Component","component":"Unknown Thing"}
    ]}}]}"#;
    let req = crate::design::ai::Request::NewScreens { prompt: "x".into(), desktop: false };
    let crate::design::ai::Reply::Screens(s) = crate::design::ai::parse_for_test(&req, reply, &d.components).unwrap() else { panic!() };
    let root = &s[0].1;
    assert_eq!(s[0].0, "Profil");
    assert_eq!(root.children[0].props.text, "Bonjour");
    assert_eq!(root.children[1].props.icon, "calendar_today_rounded");
    assert_eq!(root.children[1].props.font_size, 20.0);
    let med = d.components.iter().find(|c| c.name == "Med Item").unwrap();
    let inst = &root.children[2];
    assert_eq!(inst.kind, Kind::Instance);
    assert_eq!(inst.props.component, med.id);
    assert!(inst.props.params.iter().any(|(k, v)| k == "name" && v == "Doliprane"));
    assert_eq!(inst.props.variant, vec![1]);
    assert_eq!(root.children[3].kind, Kind::Container);
    assert!(crate::design::render::material_lucide("calendar_today_rounded").is_some());
}

#[test]
fn skeleton_animation_follows_the_filmed_original() {
    use crate::design::ui_canvas::{skeleton_blocks, skeleton_entry, skeleton_pulse};
    let (s0, a0) = skeleton_entry(0.0);
    assert!((s0 - 0.9).abs() < 1e-6 && a0 == 0.0);
    let (s1, a1) = skeleton_entry(0.133);
    assert!(s1 > 0.95 && s1 < 0.96 && (a1 - 0.37).abs() < 0.02, "{s1} {a1}");
    assert_eq!(skeleton_entry(0.5), (1.0, 1.0));
    assert_eq!(skeleton_pulse(0.5), 1.0);
    assert!((skeleton_pulse(2.2) - 0.3).abs() < 1e-3);
    assert!((skeleton_pulse(3.7) - 1.0).abs() < 1e-3);
    assert!((skeleton_pulse(5.2) - 0.3).abs() < 1e-3);
    let b = skeleton_blocks(440.0, 956.0);
    assert_eq!(b.len(), 7);
    assert_eq!(b[1].height(), 178.0);
    assert_eq!(b[4].width(), b[5].width());
    assert_eq!(b[6].max.y, 956.0 - 35.0);
}

#[test]
fn generated_screens_are_brought_onto_the_designs_system() {
    let d = generator::mediconnect_design();
    let mut root = Node::new(Kind::Column);
    root.props.padding = [23.0; 4];
    root.props.gap = 13.0;
    let mut card = Node::new(Kind::Container);
    card.props.fill = "#FFFFFF".into();
    card.props.radius = 11.0;
    card.props.shadow = "md".into();
    let mut title = Node::new(Kind::Text);
    title.props.text = "Profil".into();
    title.props.font_size = 22.0;
    title.props.color = "muted".into();
    let mut button = Node::new(Kind::Button);
    button.props.text = "Prendre rendez-vous".into();
    button.props.width = Size::Fill;
    button.props.fill = "primary".into();
    card.children = vec![title, button];
    root.children.push(card);
    crate::design::style::conform(&mut root, &d);
    let used = crate::design::style::profile(&d);
    let mut scale: Vec<f32> = d.theme.spacing_scale().iter().map(|(_, v)| *v).collect();
    scale.extend(used.spacing.iter().copied());
    assert!(scale.contains(&root.props.gap) && scale.contains(&root.props.padding[0]), "{:?}", root.props.padding);
    let card = &root.children[0];
    let white = d.theme.light.iter().find(|(k, _)| *k == card.props.fill).map(|(_, v)| v.to_uppercase()).unwrap();
    assert!(white.starts_with("#FFFFFF"), "{} {}", card.props.fill, white);
    assert!(card.props.shadow.is_empty() || card.props.shadow == "none" || used.uses_shadow);
    assert!(d.theme.radius_scale().iter().any(|(_, v)| *v == card.props.radius) || used.radii.contains(&card.props.radius));
    let t = &card.children[0];
    assert_eq!(t.props.font_size, 0.0);
    assert!(d.theme.text_styles.iter().any(|(k, _)| *k == t.props.text_style));
    assert_eq!(t.props.color, "secondary_text");
    let b = &card.children[1];
    let bc = d.components.iter().find(|c| c.name == "Button").unwrap();
    assert_eq!(b.kind, Kind::Instance);
    assert_eq!(b.props.component, bc.id);
    let fw = bc.axes.iter().position(|a| a.name == "Full Width").unwrap();
    assert_eq!(bc.axes[fw].options[b.props.variant[fw]], "true");
    assert!(b.props.params.iter().any(|(k, v)| k == "content" && v == "Prendre rendez-vous"));
}

#[test]
fn a_new_screen_shows_a_skeleton_named_like_the_originals() {
    let mut d = generator::mediconnect_design();
    let mut f = Frame::new("New Screen 1", "iphone16promax", generator::blank());
    f.pending = false;
    d.add_frame(f);
    let n = d.frames.iter().filter_map(|f| f.name.strip_prefix("New Screen ").and_then(|k| k.parse::<u32>().ok())).max().unwrap_or(0);
    assert_eq!(n + 1, 2);
    let mut sk = Frame::new("New Screen 2", "iphone16promax", generator::blank());
    sk.pending = true;
    let j = serde_json::to_string(&sk).unwrap();
    assert!(j.contains("\"pending\":true"));
    let j2 = serde_json::to_string(&d.frames[0]).unwrap();
    assert!(!j2.contains("pending"));
}

#[test]
fn ai_screens_are_read_leniently() {
    let reply = r#"{"name":"Zen","root":{"type":"Column","padding":"lg","gap":"md","children":[
        {"type":"Container","radius":"full","width":"full","padding":[8,16],"children":[{"type":"Text","text":"Hi","max_lines":2.0}]},
        {"type":"Row","gap":"12px","height":"48px","children":[]}]}}"#;
    let req = crate::design::ai::Request::Variant { idea: "x".into(), desktop: false, direction: "d".into(), theme: theme::default_theme(), base: None, change: None, refs: vec![] };
    let crate::design::ai::Reply::Variant { name, root } = crate::design::ai::parse_for_test(&req, reply, &[]).unwrap() else { panic!() };
    assert_eq!(name, "Zen");
    assert_eq!(root.props.padding, [24.0; 4]);
    assert_eq!(root.props.gap, 16.0);
    let c = &root.children[0];
    assert_eq!(c.props.radius, 9999.0);
    assert_eq!(c.props.width, Size::Fill);
    assert_eq!(c.props.padding, [16.0, 8.0, 16.0, 8.0]);
    assert_eq!(c.children[0].props.max_lines, 2);
    let r = &root.children[1];
    assert_eq!((r.props.gap, r.props.height), (12.0, Size::Fixed(48.0)));
}

#[test]
fn broken_ai_json_is_mended() {
    let v = crate::design::ai::repair_json(r#"{"a":[{"x":1}{"x":2}],"b":"c"}"#).unwrap();
    assert_eq!(v["a"].as_array().unwrap().len(), 2);
    assert!(crate::design::ai::repair_json(r#"{"a":[1,2,],}"#).is_some());
    let v = crate::design::ai::repair_json(r#"{"name":"S","root":{"type":"Column","children":[{"type":"Text","text":"ok"},{"type":"Text","te"#).unwrap();
    assert_eq!(v["root"]["children"][0]["text"], "ok");
}

#[test]
fn a_plan_names_the_app_and_its_screens() {
    let reply = r#"{"name":"Souffle","style":"Warm & Cozy","navigation":[{"label":"Explorer","icon":"search_rounded"},{"label":"Profil","icon":"person_rounded"}],
        "screens":[{"name":"Accueil","brief":"Les cours du jour"},{"name":"Détail","brief":"Un cours"},{"name":"Réserver","brief":"Payer"}]}"#;
    let req = crate::design::ai::Request::Plan { prompt: "yoga".into(), desktop: false, style: None, first: None, refs: vec![] };
    let crate::design::ai::Reply::Plan { name, style, nav, screens } = crate::design::ai::parse_for_test(&req, reply, &[]).unwrap() else { panic!() };
    assert_eq!(name, "Souffle");
    assert_eq!(style.as_deref(), Some("Warm & Cozy"));
    assert_eq!(nav.len(), 2);
    assert_eq!(screens.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), ["Accueil", "Détail", "Réserver"]);
    let presets = theme::presets();
    for (_, preset, _) in crate::design::prompts::DIRECTIONS {
        assert!(presets.iter().any(|p| p.name == preset), "{preset}");
    }
    let first = crate::design::prompts::pick_directions(0, crate::design::ui_explorer::FIRST_BATCH);
    assert_eq!(first.len(), 8);
    let names: std::collections::HashSet<_> = first.iter().map(|d| d.0).collect();
    assert_eq!(names.len(), 8);
    for req in [&req] {
        assert!(crate::design::ai::system_for(req).contains("screens"));
    }
    assert!(crate::design::prompts::screen().contains("A Container holds ONE child"));
    assert!(crate::design::prompts::variant().contains("style direction"));
}

#[test]
fn image_layers_search_pixabay_with_their_words() {
    use crate::design::images::{cover_uv, lang_of, orientation_of, query_of};
    assert_eq!(query_of("Hero image: yoga class sunrise").as_deref(), Some("yoga class sunrise"));
    assert_eq!(query_of("Photo").as_deref(), None);
    assert_eq!(query_of("Image").as_deref(), None);
    assert_eq!(query_of("Woman stretching on a mat").as_deref(), Some("woman stretching on a mat"));
    assert_eq!(lang_of("cours de yoga au lever du soleil"), "fr");
    assert_eq!(lang_of("yoga class sunrise"), "en");
    assert_eq!(orientation_of(egui::vec2(400.0, 180.0)), "horizontal");
    assert_eq!(orientation_of(egui::vec2(120.0, 200.0)), "vertical");
    assert_eq!(orientation_of(egui::vec2(100.0, 100.0)), "all");
    let uv = cover_uv([640, 427], egui::vec2(100.0, 100.0));
    assert!((uv.height() - 1.0).abs() < 1e-6 && (uv.width() - 427.0 / 640.0).abs() < 1e-3 && (uv.center().x - 0.5).abs() < 1e-6);
    let uv = cover_uv([640, 427], egui::vec2(400.0, 100.0));
    assert!((uv.width() - 1.0).abs() < 1e-6 && (uv.center().y - 0.5).abs() < 1e-6);
    let s: crate::design::storage::Settings = serde_json::from_str(
        r#"{"ai_key":"sk-ant-legacy","ai_model":"claude-sonnet-5-5","provider":"Claude","claude_model":"opus","codex_model":"gpt-5","dark_ui":false}"#,
    )
    .unwrap();
    assert!(s.pixabay_key.is_empty());
}

#[test]
fn attached_pictures_go_to_the_ai() {
    use std::path::Path;
    assert_eq!(crate::design::ai::media_type(Path::new("a/shot.PNG")), Some("image/png"));
    assert_eq!(crate::design::ai::media_type(Path::new("b.jpeg")), Some("image/jpeg"));
    assert_eq!(crate::design::ai::media_type(Path::new("c.webp")), Some("image/webp"));
    assert_eq!(crate::design::ai::media_type(Path::new("d.heic")), None);
    assert_eq!(crate::design::ai::media_type(Path::new("e.pdf")), None);
    let pic = std::path::PathBuf::from("/tmp/ref.png");
    let plan = crate::design::ai::Request::Plan { prompt: "x".into(), desktop: false, style: None, first: None, refs: vec![pic.clone()] };
    let crate::design::ai::Request::Plan { refs, .. } = &plan else { panic!() };
    assert_eq!(refs, &vec![pic]);
}

#[test]
fn unified_provider_bridge_reports_context_and_focus_request() {
    use fullapp_agent::provider::{AiConfig, ProviderId, Transport};
    use fullapp_module::{Request, Shell};

    let mut app = crate::design::app::App::new();
    assert!(!app.is_ai_running());
    assert_eq!(app.provider_context_label(), "Design · New screen");
    assert!(app.take_provider_log().is_empty());

    let mut cfg = AiConfig::default();
    cfg.active = ProviderId::Gemini;
    cfg.set_model(ProviderId::Gemini, "gemini-2.5-flash");
    cfg.set_transport(ProviderId::Gemini, Transport::Api);
    app.set_ai_config(cfg.clone());
    assert_eq!(app.ai_config, cfg);

    let mut design = Design::new("Bridge", theme::default_theme());
    let mut title = Node::new(Kind::Text);
    title.name = "Hero".into();
    let title_id = title.id;
    let mut body = Node::new(Kind::Column);
    body.children.push(title);
    let frame = Frame::new("Home", "iphone-16", body);
    let frame_id = frame.id;
    design.frames.push(frame);
    app.import_design(design).unwrap();

    assert_eq!(app.provider_context_label(), "Design · New screen");
    app.sel_frame = Some(frame_id);
    assert_eq!(app.provider_context_label(), "Design · Home");
    app.sel_node = Some(title_id);
    assert_eq!(app.provider_context_label(), "Design · Home / Hero");

    app.stop_ai();
    assert!(!app.is_ai_running());

    app.request_focus_provider = true;
    let ctx = egui::Context::default();
    let mut fonts = egui::FontDefinitions::default();
    crate::design::register_fonts(&mut fonts);
    ctx.set_fonts(fonts);
    let mut shell = Shell::new(true);
    let _ = ctx.run(Default::default(), |ctx| app.ui(ctx, &mut shell));
    assert!(matches!(shell.pop(), Some(Request::FocusProvider)));
}

#[test]
fn settings_from_older_versions_have_not_added_the_sample_yet() {
    let old: crate::design::storage::Settings = serde_json::from_str(r#"{"dark_ui":true}"#).unwrap();
    assert!(old.dark_ui);
    assert!(!old.sample_added);
    let mut s = crate::design::storage::Settings::default();
    s.sample_added = true;
    let back: crate::design::storage::Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert!(back.sample_added);
}

#[test]
fn panels_write_in_builds_inter_at_the_kit_sizes() {
    use fullapp_ui as kit;
    use fullapp_module::Shell;
    let ctx = egui::Context::default();
    let mut fonts = egui::FontDefinitions::default();
    crate::design::register_fonts(&mut fonts);
    ctx.set_fonts(fonts.clone());
    let mut design = Design::new("Panels", theme::default_theme());
    let mut title = Node::new(Kind::Text);
    title.name = "Title".into();
    title.props.text = "Welcome".into();
    let title_id = title.id;
    let mut row = Node::new(Kind::Row);
    row.name = "Actions".into();
    row.children.push(Node::new(Kind::Switch));
    let row_id = row.id;
    let mut body = Node::new(Kind::Column);
    body.children.extend([title, row, Node::new(Kind::Button)]);
    let frame = Frame::new("Login", "iphone-16", body);
    let frame_id = frame.id;
    design.frames.push(frame);
    let mut app = crate::design::app::App::new();
    app.import_design(design).unwrap();
    app.sel_frame = Some(frame_id);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1440.0, 868.0));
    let inter = ["ui", "storyboard", "storyboard-bold", "ui-bold"];
    let sizes = [kit::BODY_SIZE, kit::LABEL_SIZE, kit::SECTION_SIZE, kit::HEADING_SIZE, kit::SMALL_SIZE, kit::ROW_SIZE];
    for light in [false, true] {
        for (node, tab) in [(None, 0), (Some(title_id), 0), (Some(row_id), 0), (None, 2), (None, 1)] {
            app.sel_node = node;
            app.left_tab = tab;
            let mut output = None;
            for _ in 0..3 {
                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                output = Some(ctx.run(input, |ctx| app.ui(ctx, &mut Shell::new(light))));
            }
            let output = output.unwrap();
            let panels = [
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(260.0, 868.0)),
                egui::Rect::from_min_max(egui::pos2(1440.0 - 285.0, 0.0), egui::pos2(1440.0, 868.0)),
            ];
            let mut words = 0;
            for clipped in &output.shapes {
                let egui::Shape::Text(text) = &clipped.shape else { continue };
                let bounds = text.visual_bounding_rect();
                if !panels.iter().any(|panel| panel.contains_rect(bounds)) {
                    continue;
                }
                let job = &text.galley.job;
                for section in &job.sections {
                    let words_here = &job.text[section.byte_range.clone()];
                    let font = &section.format.font_id;
                    let first = fonts.families.get(&font.family).and_then(|faces| faces.first()).cloned().unwrap_or_default();
                    if !words_here.chars().any(|c| c.is_alphanumeric() && (c as u32) < 0xE000) {
                        continue;
                    }
                    words += 1;
                    assert!(inter.contains(&first.as_str()), "{words_here:?} in {:?} ({first})", font.family);
                    assert!(sizes.contains(&font.size), "{words_here:?} at {} px", font.size);
                }
            }
            assert!(words > 10, "{node:?}, tab {tab}: only {words} texts in the panels");
        }
    }
}

const CONTENT: [&str; 6] = ["render.rs", "export.rs", "layout.rs", "generator.rs", "style.rs", "port_tests.rs"];

#[test]
fn every_text_exists_in_both_languages_and_every_used_key_exists() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/design");
    assert_eq!(fullapp_i18n::check::problems(&crate::design::LOCALE), Vec::<String>::new());
    assert_eq!(fullapp_i18n::check::unknown_keys(&crate::design::LOCALE, &src), Vec::<String>::new());
    let tables = crate::design::ui_theme::WEIGHTS.iter().map(|(_, key)| *key).chain(crate::design::ui_theme::COLOR_GROUPS.iter().map(|(key, _)| *key));
    for key in tables {
        for language in fullapp_i18n::Language::ALL {
            assert!(crate::design::LOCALE.has(language, key), "{key}");
        }
    }
}

#[test]
fn no_hardcoded_label_and_no_interface_colour_literal() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/design");
    let content = |line: &String| CONTENT.iter().any(|file| line.contains(&format!("/{file}:")));
    let labels: Vec<String> = fullapp_i18n::check::hardcoded_labels(&src).into_iter().filter(|line| !content(line)).collect();
    assert_eq!(labels, Vec::<String>::new());
    let colours: Vec<String> = fullapp_theme::guard::literal_colours(&src).into_iter().filter(|line| !content(line)).collect();
    assert_eq!(colours, Vec::<String>::new());
}

#[test]
fn design_reads_french() {
    let french = |key: &str| fullapp_i18n::tr_in(&crate::design::LOCALE, fullapp_i18n::Language::French, key, Vec::new());
    assert_eq!(french("design-layers"), "Calques");
    assert_eq!(french("cancel"), "Annuler");
    let count = fullapp_i18n::tr_in(&crate::design::LOCALE, fullapp_i18n::Language::French, "design-frames-exported", vec![("count", fullapp_i18n::Value::from(2))]);
    assert_eq!(count, "2 cadres exportés");
}
