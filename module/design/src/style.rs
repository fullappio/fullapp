//! Keeps every screen of a design on ONE design system: a screen made by the AI (or by the
//! offline templates) is brought back to the design's own colour tokens, text styles, spacing
//! and corner scales, its shadow habit, and its shared components (Button, TextField, Switch,
//! Checkbox) — so a new page looks like it belongs to the same app.

use egui::Color32;

use crate::model::{Component, Design, Kind, Node, Size};
use crate::theme::{parse_hex, Theme, COLOR_TOKENS};

/// What the design's existing screens do, so new ones do the same.
pub struct Profile {
    pub uses_shadow: bool,
    /// radii actually used by boxes (most common first)
    pub radii: Vec<f32>,
    /// gaps and paddings the screens use at least twice (the scale in practice: MediConnect's
    /// theme lists 16 then 48, its screens also use 20 and 24)
    pub spacing: Vec<f32>,
}

pub fn profile(d: &Design) -> Profile {
    let mut shadow = false;
    let mut counts: Vec<(f32, usize)> = Vec::new();
    let mut gaps: Vec<(f32, usize)> = Vec::new();
    let count = |list: &mut Vec<(f32, usize)>, v: f32| {
        if v <= 0.0 {
            return;
        }
        match list.iter_mut().find(|(x, _)| (*x - v).abs() < 0.5) {
            Some(c) => c.1 += 1,
            None => list.push((v, 1)),
        }
    };
    for f in d.frames.iter().filter(|f| !f.pending) {
        f.root.walk_mut_ref(&mut |n| {
            count(&mut gaps, n.props.gap);
            for v in n.props.padding {
                count(&mut gaps, v);
            }
            if !n.props.shadow.is_empty() && n.props.shadow != "none" {
                shadow = true;
            }
            if matches!(n.kind, Kind::Container) && (n.props.border_width > 0.0 || !n.props.fill.is_empty()) {
                let r = n.props.radius;
                match counts.iter_mut().find(|(v, _)| (*v - r).abs() < 0.5) {
                    Some(c) => c.1 += 1,
                    None => counts.push((r, 1)),
                }
            }
        });
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    gaps.sort_by(|a, b| b.1.cmp(&a.1));
    Profile {
        uses_shadow: shadow,
        radii: counts.into_iter().map(|(v, _)| v).collect(),
        spacing: gaps.into_iter().filter(|g| g.1 >= 2).map(|(v, _)| v).collect(),
    }
}

fn nearest(v: f32, scale: &[f32]) -> f32 {
    scale.iter().copied().min_by(|a, b| (a - v).abs().partial_cmp(&(b - v).abs()).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(v)
}

fn dist(a: Color32, b: Color32) -> f32 {
    let d = |x: u8, y: u8| (x as f32 - y as f32).powi(2);
    d(a.r(), b.r()) + d(a.g(), b.g()) + d(a.b(), b.b()) + d(a.a(), b.a()) * 0.5
}

/// A colour as one of the design's tokens: "#hex" → the closest token, a made-up name → the
/// token it means; tokens (and "token/NN" opacities) stay.
pub fn token_for(value: &str, th: &Theme) -> String {
    let v = value.trim();
    if v.is_empty() {
        return String::new();
    }
    let base = v.split('/').next().unwrap_or(v);
    if COLOR_TOKENS.contains(&base) {
        return v.to_string();
    }
    if v.starts_with('#') {
        let Some(c) = parse_hex(v) else { return String::new() };
        if c.a() == 0 {
            return "transparent".into();
        }
        let mut best = ("primary".to_string(), f32::MAX);
        // on equal colours the everyday tokens win (white is "surface", not "on_primary")
        const FIRST: [&str; 9] = ["surface", "background", "primary_text", "secondary_text", "primary", "secondary", "accent", "outline", "divider"];
        let rank = |k: &str| FIRST.iter().position(|x| *x == k).unwrap_or(if k.starts_with("on_") { 99 } else { 50 });
        let mut tokens: Vec<&(String, String)> = th.light.iter().collect();
        tokens.sort_by_key(|(k, _)| rank(k));
        for (k, hex) in tokens {
            if k == "transparent" {
                continue;
            }
            if let Some(tc) = parse_hex(hex) {
                let dd = dist(c, tc);
                if dd < best.1 {
                    best = (k.clone(), dd);
                }
            }
        }
        return best.0;
    }
    let l = base.to_lowercase().replace(['-', ' '], "_");
    let alias = match l.as_str() {
        "text" | "text_primary" | "foreground" | "fg" | "on_background" => "primary_text",
        "muted" | "subtle" | "text_secondary" | "secondary_text_color" | "gray" | "grey" => "secondary_text",
        "card" | "panel" | "white" => "surface",
        "border" | "stroke" | "line" => "outline",
        "bg" | "page" => "background",
        "danger" | "destructive" | "red" => "error",
        "ok" | "green" | "positive" => "success",
        "blue" | "link" | "highlight" => "accent",
        "black" | "dark" => "primary",
        "yellow" | "orange" | "caution" => "warning",
        _ => "",
    };
    if !alias.is_empty() {
        return alias.into();
    }
    COLOR_TOKENS.iter().find(|t| l.contains(*t) || t.contains(l.as_str())).map(|t| t.to_string()).unwrap_or_else(|| "primary_text".into())
}

/// Bring one generated tree onto the design's system (see the module comment).
pub fn conform(root: &mut Node, d: &Design) {
    let th = &d.theme;
    let prof = profile(d);
    let mut spacing: Vec<f32> = th.spacing_scale().iter().map(|(_, v)| *v).collect();
    spacing.extend(prof.spacing.iter().copied());
    let mut radii: Vec<f32> = th.radius_scale().iter().map(|(_, v)| *v).filter(|v| *v < 1000.0).collect();
    radii.extend(prof.radii.iter().copied());
    let full_radius = th.radius_scale().iter().map(|(_, v)| *v).find(|v| *v >= 1000.0).unwrap_or(9999.0);
    let styles: Vec<(String, f32, u16)> = th.text_styles.iter().map(|(k, t)| (k.clone(), t.size, t.weight)).collect();
    let comps = &d.components;
    root.walk_mut(&mut |n| conform_node(n, th, &prof, &spacing, &radii, full_radius, &styles, comps));
}

#[allow(clippy::too_many_arguments)]
fn conform_node(n: &mut Node, th: &Theme, prof: &Profile, spacing: &[f32], radii: &[f32], full_radius: f32, styles: &[(String, f32, u16)], comps: &[Component]) {
    let p = &mut n.props;
    // colours: tokens only
    p.fill = token_for(&p.fill, th);
    p.color = token_for(&p.color, th);
    if !p.border_color.is_empty() {
        p.border_color = token_for(&p.border_color, th);
    }
    // spacing scale
    if p.gap > 0.0 {
        p.gap = nearest(p.gap, spacing);
    }
    for v in p.padding.iter_mut().chain(p.margin.iter_mut()) {
        if *v > 0.0 {
            *v = nearest(*v, spacing);
        }
    }
    // corner scale
    if p.radius > 0.0 && !matches!(n.kind, Kind::Avatar) {
        p.radius = if p.radius >= 100.0 { full_radius } else { nearest(p.radius, radii) };
    }
    // the design's shadow habit
    if !prof.uses_shadow {
        p.shadow = "none".into();
    }
    // text styles only
    if matches!(n.kind, Kind::Text | Kind::Button | Kind::Chip | Kind::Badge | Kind::TextField) {
        if !styles.iter().any(|(k, _, _)| *k == p.text_style) {
            let fam = p.text_style.split('_').next().unwrap_or("body").to_string();
            p.text_style = styles.iter().find(|(k, _, _)| k.starts_with(&fam)).map(|s| s.0.clone()).unwrap_or_else(|| "body_medium".into());
        }
        if p.font_size > 0.0 {
            let want = p.font_size;
            if let Some((k, _, w)) = styles.iter().min_by(|a, b| (a.1 - want).abs().partial_cmp(&(b.1 - want).abs()).unwrap_or(std::cmp::Ordering::Equal)) {
                p.text_style = k.clone();
                if p.weight > 0.0 && (p.weight - *w as f32).abs() < 1.0 {
                    p.weight = 0.0;
                }
            }
            p.font_size = 0.0;
        }
    }
    // shared components instead of loose controls, as the design's screens use them
    let comp = |name: &str| comps.iter().find(|c| c.name == name);
    match n.kind {
        Kind::Button => {
            if let Some(c) = comp("Button") {
                let variant = if n.props.border_width > 0.0 && n.props.fill.is_empty() {
                    "outline"
                } else if n.props.fill.is_empty() || n.props.fill == "transparent" {
                    "ghost"
                } else if n.props.fill.starts_with("error") {
                    "destructive"
                } else if n.props.fill.starts_with("secondary") || n.props.fill.starts_with("surface") {
                    "secondary"
                } else {
                    "primary"
                };
                let full = n.props.width == Size::Fill;
                let mut params = vec![("content".to_string(), n.props.text.clone())];
                if !n.props.icon.is_empty() && n.props.icon != "star" {
                    params.push(("icon".into(), n.props.icon.clone()));
                }
                let mut choice = c.default_choice();
                for (ai, a) in c.axes.iter().enumerate() {
                    let want = match a.name.to_lowercase().as_str() {
                        "variant" => variant,
                        "full width" | "full_width" => if full { "true" } else { "false" },
                        _ => continue,
                    };
                    if let Some(oi) = a.options.iter().position(|o| o.eq_ignore_ascii_case(want)) {
                        choice[ai] = oi;
                    }
                }
                into_instance(n, c, params, choice);
            }
        }
        Kind::TextField => {
            if let Some(c) = comp("TextField") {
                let mut params = vec![("hint".to_string(), n.props.text.clone())];
                if !n.props.icon.is_empty() && n.props.icon != "star" {
                    params.push(("leading_icon".into(), n.props.icon.clone()));
                }
                let choice = c.default_choice();
                into_instance(n, c, params, choice);
                n.props.width = Size::Fill;
            }
        }
        Kind::Switch => {
            if let Some(c) = comp("Switch") {
                let mut choice = c.default_choice();
                if let Some(ai) = c.axes.iter().position(|a| a.name.eq_ignore_ascii_case("active")) {
                    choice[ai] = c.axes[ai].options.iter().position(|o| o == if n.props.checked { "true" } else { "false" }).unwrap_or(0);
                }
                into_instance(n, c, Vec::new(), choice);
            }
        }
        Kind::Checkbox => {
            if let Some(c) = comp("Checkbox") {
                let mut choice = c.default_choice();
                if let Some(ai) = c.axes.iter().position(|a| a.name.to_lowercase().contains("checked")) {
                    choice[ai] = c.axes[ai].options.iter().position(|o| o == if n.props.checked { "true" } else { "false" }).unwrap_or(0);
                }
                if let Some(ai) = c.axes.iter().position(|a| a.name.to_lowercase().contains("subtitle")) {
                    choice[ai] = c.axes[ai].options.iter().position(|o| o == "false").unwrap_or(0);
                }
                into_instance(n, c, vec![("label".into(), n.props.text.clone())], choice);
            }
        }
        _ => {}
    }
}

fn into_instance(n: &mut Node, c: &Component, params: Vec<(String, String)>, choice: Vec<usize>) {
    let width = n.props.width;
    let visible = n.props.visible;
    let margin = n.props.margin;
    let mut inst = Node::new(Kind::Instance);
    inst.id = n.id;
    inst.name = c.name.clone();
    inst.props.component = c.id;
    inst.props.params = params;
    inst.props.variant = choice;
    inst.props.width = if width == Size::Fill { Size::Fill } else { Size::Hug };
    inst.props.visible = visible;
    inst.props.margin = margin;
    *n = inst;
}

/// A short style guide of the design for the AI, plus up to two of its screens as references.
pub fn guide(d: &Design, skip_frame: Option<u64>) -> String {
    let th = &d.theme;
    let prof = profile(d);
    let mut sp: Vec<String> = th.spacing_scale().iter().map(|(k, v)| format!("{k}={v}")).collect();
    for v in prof.spacing.iter().filter(|v| !th.spacing_scale().iter().any(|(_, x)| (x - **v).abs() < 0.5)).take(4) {
        sp.push(format!("{v} (used by the screens)"));
    }
    let rd: Vec<String> = th.radius_scale().iter().map(|(k, v)| format!("{k}={v}")).collect();
    let mut s = format!(
        "THIS APP HAS ONE DESIGN SYSTEM — every screen must look like part of the same app.\n\
         Rules: colours = only the colour tokens below (never #hex); text = only the text styles below \
         (never font_size); spacing values only from [{}]; corner radius only from [{}] (the screens mostly use {}); {}.\n\
         Copy the look of the reference screens: the same top header, the same section titles, the same card \
         style, the same list rows, the same bottom navigation, and the shared components (Button, TextField, \
         Switch, Checkbox, NavItem, Bottom Nav and the project's own) instead of loose controls.",
        sp.join(", "),
        rd.join(", "),
        prof.radii.iter().take(3).map(|r| format!("{r}")).collect::<Vec<_>>().join("/"),
        if prof.uses_shadow { "shadows as in the references" } else { "no shadows" }
    );
    let mut refs: Vec<&crate::model::Frame> = d.frames.iter().filter(|f| Some(f.id) != skip_frame && !f.pending).collect();
    // screens with a bottom navigation and the most shared components show the style best
    refs.sort_by_key(|f| {
        let mut inst = 0usize;
        f.root.walk_mut_ref(&mut |n| {
            if n.kind == Kind::Instance {
                inst += 1;
            }
        });
        std::cmp::Reverse(inst)
    });
    let mut budget = 30_000usize;
    for f in refs.into_iter().take(2) {
        let j = serde_json::to_string(&crate::ai::strip_for_prompt(&f.root, &d.components)).unwrap_or_default();
        if j.len() > budget {
            continue;
        }
        budget -= j.len();
        s.push_str(&format!("\nReference screen \"{}\":\n{}", f.name, j));
    }
    s
}
