//! Paints laid-out design nodes onto the canvas at any zoom.

use egui::{
    epaint::{Mesh, PathShape, PathStroke},
    pos2, vec2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind,
};

use crate::layout::{text_job, text_size, Laid};
use crate::model::{Kind, Node, TextAlign};
use crate::theme::Theme;

pub struct Paint<'a> {
    pub painter: &'a Painter,
    pub origin: Pos2,
    pub zoom: f32,
    pub theme: &'a Theme,
    pub dark: bool,
    pub photos: &'a crate::images::Photos,
}

impl<'a> Paint<'a> {
    fn r(&self, r: Rect) -> Rect {
        Rect::from_min_size(self.origin + r.min.to_vec2() * self.zoom, r.size() * self.zoom)
    }

    fn col(&self, token: &str, fallback: Color32) -> Color32 {
        self.theme.color(token, self.dark).unwrap_or(fallback)
    }

    fn text_color(&self, n: &Node, fallback: &str) -> Color32 {
        let t = if n.props.color.is_empty() { fallback } else { &n.props.color };
        self.col(t, Color32::GRAY)
    }
}

pub fn corner(radius: f32, r: Rect, zoom: f32) -> CornerRadius {
    let v = (radius.min(r.width().min(r.height()) / zoom / 2.0) * zoom).clamp(0.0, 255.0);
    CornerRadius::same(v.round() as u8)
}

/// Icon names usable in designs and the glyph each one draws with.
pub const ICONS: &[(&str, &str)] = &[
    ("home", "🏠"),
    ("search", "🔍"),
    ("user", "👤"),
    ("settings", "⚙"),
    ("heart", "♥"),
    ("bell", "🔔"),
    ("play", "▶"),
    ("pause", "⏸"),
    ("next", "⏭"),
    ("previous", "⏮"),
    ("shuffle", "🔀"),
    ("repeat", "🔁"),
    ("plus", "➕"),
    ("check", "✔"),
    ("close", "✖"),
    ("star", "★"),
    ("chart", "📊"),
    ("back", "⬅"),
    ("forward", "➡"),
    ("up", "⬆"),
    ("down", "⬇"),
    ("menu", "☰"),
    ("more", "…"),
    ("cart", "🛒"),
    ("mail", "✉"),
    ("calendar", "📅"),
    ("lock", "🔒"),
    ("music", "🎵"),
    ("map", "🗺"),
    ("camera", "📷"),
    ("phone", "📞"),
    ("chat", "💬"),
    ("bookmark", "🔖"),
    ("card", "💳"),
    ("edit", "✏"),
    ("trash", "🗑"),
    ("cloud", "☁"),
    ("sun", "☀"),
    ("moon", "🌙"),
    ("fire", "🔥"),
    ("bolt", "⚡"),
    ("clock", "🕐"),
    ("globe", "🌐"),
    ("pin", "📍"),
    ("gift", "🎁"),
    ("trophy", "🏆"),
    ("book", "📖"),
    ("timer", "⏱"),
    ("info", "ℹ"),
    ("warning", "⚠"),
    ("file", "📄"),
    ("folder", "📁"),
    ("image", "🖼"),
    ("flag", "⚑"),
    ("key", "🔑"),
];

/// Material icon names used by the original's designs and the glyph drawn for each.
pub const MATERIAL_ICONS: &[(&str, &str)] = &[
    ("add", "+"),
    ("arrow_back", "⬅"),
    ("assignment", "📋"),
    ("badge", "🆔"),
    ("calendar_today", "📅"),
    ("chat_bubble_outline", "💬"),
    ("check_circle", "✔"),
    ("check", "✔"),
    ("chevron_right", "›"),
    ("close", "✖"),
    ("contact_support", "❓"),
    ("dashboard", "▦"),
    ("delete_outline", "🗑"),
    ("description", "📄"),
    ("draw", "✏"),
    ("edit_note", "📝"),
    ("emergency", "✳"),
    ("event_available", "📆"),
    ("event_note", "🗓"),
    ("event", "📅"),
    ("face", "☺"),
    ("filter_list", "☰"),
    ("fingerprint", "☝"),
    ("folder_shared", "📂"),
    ("group", "👥"),
    ("history", "🕓"),
    ("home", "🏠"),
    ("language", "🌐"),
    ("lock", "🔒"),
    ("logout", "⎋"),
    ("medical_services", "💼"),
    ("monitor_weight", "⚖"),
    ("person_outline", "👤"),
    ("person_search", "👤"),
    ("pill", "💊"),
    ("remove", "−"),
    ("science", "⚗"),
    ("search", "🔍"),
    ("settings", "⚙"),
    ("share", "↗"),
    ("storage", "🗄"),
    ("tune", "☷"),
    ("verified_user", "🛡"),
    ("vpn_key", "🔑"),
    ("warning_amber", "⚠"),
    ("warning", "⚠"),
    ("water_drop", "💧"),
];

/// Material icon names drawn with the bundled Lucide icon font (name without _rounded /
/// _outlined / _sharp → Lucide codepoint), the closest match for each.
pub const MATERIAL_LUCIDE: &[(&str, u32)] = &[
    ("access_time", 0xe250),
    ("accessibility", 0xe297),
    ("account_balance_wallet", 0xe204),
    ("account_circle", 0xe461),
    ("add", 0xe13d),
    ("add_circle", 0xe081),
    ("admin_panel_settings", 0xe1ff),
    ("alarm", 0xe03a),
    ("analytics", 0xe2a2),
    ("apartment", 0xe1cc),
    ("apps", 0xe0ff),
    ("archive", 0xe041),
    ("arrow_back", 0xe048),
    ("arrow_downward", 0xe042),
    ("arrow_forward", 0xe049),
    ("arrow_upward", 0xe04a),
    ("assignment", 0xe086),
    ("attach_file", 0xe12d),
    ("attach_money", 0xe0b1),
    ("autorenew", 0xe145),
    ("av_timer", 0xe1e0),
    ("badge", 0xe617),
    ("bar_chart", 0xe2a3),
    ("battery_full", 0xe055),
    ("bedtime", 0xe11e),
    ("biotech", 0xe2e4),
    ("block", 0xe051),
    ("bloodtype", 0xe0b4),
    ("bluetooth", 0xe05c),
    ("bolt", 0xe1b4),
    ("bookmark", 0xe060),
    ("bookmark_border", 0xe060),
    ("bug_report", 0xe20c),
    ("build", 0xe1b1),
    ("business", 0xe290),
    ("calculate", 0xe1bc),
    ("calendar_month", 0xe2b9),
    ("calendar_today", 0xe063),
    ("call", 0xe133),
    ("camera", 0xe064),
    ("camera_alt", 0xe064),
    ("campaign", 0xe235),
    ("cancel", 0xe084),
    ("card_giftcard", 0xe0e1),
    ("chat", 0xe116),
    ("chat_bubble_outline", 0xe116),
    ("check", 0xe06c),
    ("check_box", 0xe559),
    ("check_box_outline_blank", 0xe167),
    ("check_circle", 0xe226),
    ("checklist", 0xe1d0),
    ("chevron_left", 0xe06e),
    ("chevron_right", 0xe06f),
    ("child_care", 0xe2ce),
    ("close", 0xe1b2),
    ("close_rounded", 0xe1b2),
    ("cloud", 0xe088),
    ("code", 0xe093),
    ("construction", 0xe0ec),
    ("contact_support", 0xe082),
    ("content_copy", 0xe09e),
    ("credit_card", 0xe0aa),
    ("dark_mode", 0xe11e),
    ("dashboard", 0xe1c1),
    ("delete", 0xe18e),
    ("delete_outline", 0xe18e),
    ("description", 0xe0cc),
    ("directions_car", 0xe1d5),
    ("directions_walk", 0xe3b9),
    ("done", 0xe06c),
    ("done_all", 0xe38e),
    ("download", 0xe0b2),
    ("draw", 0xe130),
    ("eco", 0xe2de),
    ("edit", 0xe1f9),
    ("edit_note", 0xe596),
    ("elderly", 0xe21e),
    ("email", 0xe10f),
    ("emergency", 0xe2ef),
    ("emoji_events", 0xe373),
    ("error", 0xe077),
    ("error_outline", 0xe077),
    ("euro", 0xe0b8),
    ("event", 0xe063),
    ("event_available", 0xe2b7),
    ("event_note", 0xe2b9),
    ("expand_less", 0xe070),
    ("expand_more", 0xe06d),
    ("extension", 0xe29c),
    ("face", 0xe164),
    ("favorite", 0xe0f2),
    ("favorite_border", 0xe0f2),
    ("favorite_rounded", 0xe0f2),
    ("filter_list", 0xe460),
    ("fingerprint", 0xe2cb),
    ("fitness_center", 0xe3a1),
    ("flag", 0xe0d1),
    ("flash_on", 0xe1b4),
    ("flight", 0xe1de),
    ("folder", 0xe0d7),
    ("folder_shared", 0xe247),
    ("fullscreen", 0xe112),
    ("g_translate", 0xe0fe),
    ("gift", 0xe0e1),
    ("grid_view", 0xe0ff),
    ("group", 0xe1a4),
    ("groups", 0xe1a4),
    ("handyman", 0xe1b1),
    ("headphones", 0xe0f1),
    ("headset_mic", 0xe5bd),
    ("healing", 0xe61d),
    ("help", 0xe082),
    ("help_outline", 0xe082),
    ("highlight_off", 0xe084),
    ("history", 0xe1f5),
    ("home", 0xe0f5),
    ("home_work", 0xe1cc),
    ("hourglass_empty", 0xe296),
    ("how_to_reg", 0xe1a0),
    ("image", 0xe0f6),
    ("info", 0xe0f9),
    ("info_outline", 0xe0f9),
    ("insert_chart", 0xe2a3),
    ("inventory", 0xe129),
    ("key", 0xe0fd),
    ("keyboard_arrow_down", 0xe06d),
    ("keyboard_arrow_right", 0xe06f),
    ("label", 0xe17f),
    ("language", 0xe0e8),
    ("launch", 0xe0b9),
    ("light_mode", 0xe178),
    ("link", 0xe102),
    ("list", 0xe106),
    ("local_cafe", 0xe096),
    ("local_fire_department", 0xe0d2),
    ("local_hospital", 0xe5d8),
    ("local_offer", 0xe17f),
    ("local_shipping", 0xe194),
    ("location_on", 0xe111),
    ("lock", 0xe10b),
    ("lock_open", 0xe10c),
    ("login", 0xe10d),
    ("logout", 0xe10e),
    ("mail", 0xe10f),
    ("manage_accounts", 0xe342),
    ("map", 0xe110),
    ("masks", 0xe158),
    ("medical_services", 0xe5d6),
    ("medication", 0xe3bd),
    ("menu", 0xe115),
    ("message", 0xe117),
    ("mic", 0xe118),
    ("monitor_heart", 0xe36e),
    ("monitor_weight", 0xe530),
    ("mood", 0xe164),
    ("more_horiz", 0xe0b6),
    ("more_vert", 0xe0b7),
    ("music_note", 0xe122),
    ("note", 0xe303),
    ("notes", 0xe598),
    ("notification_important", 0xe224),
    ("notifications", 0xe059),
    ("notifications_none", 0xe059),
    ("open_in_new", 0xe0b9),
    ("pause", 0xe12e),
    ("payments", 0xe0aa),
    ("people", 0xe1a4),
    ("percent", 0xe132),
    ("person", 0xe19f),
    ("person_add", 0xe1a2),
    ("person_outline", 0xe19f),
    ("person_search", 0xe579),
    ("pets", 0xe4f5),
    ("phone", 0xe133),
    ("photo", 0xe0f6),
    ("pie_chart", 0xe06b),
    ("pill", 0xe3bd),
    ("place", 0xe111),
    ("play_arrow", 0xe13c),
    ("print", 0xe141),
    ("psychology", 0xe3c6),
    ("public", 0xe0e8),
    ("qr_code", 0xe1df),
    ("radio_button_checked", 0xe345),
    ("radio_button_unchecked", 0xe076),
    ("receipt", 0xe3d3),
    ("receipt_long", 0xe3d3),
    ("record_voice_over", 0xe118),
    ("refresh", 0xe145),
    ("remove", 0xe11c),
    ("report", 0xe0d1),
    ("restaurant", 0xe2f6),
    ("save", 0xe14d),
    ("schedule", 0xe250),
    ("school", 0xe234),
    ("science", 0xe0d5),
    ("search", 0xe151),
    ("security", 0xe158),
    ("sell", 0xe17f),
    ("send", 0xe152),
    ("sentiment_satisfied", 0xe164),
    ("settings", 0xe154),
    ("share", 0xe156),
    ("shield", 0xe158),
    ("shopping_cart", 0xe15c),
    ("show_chart", 0xe2a5),
    ("sick", 0xe186),
    ("skip_next", 0xe160),
    ("skip_previous", 0xe15f),
    ("sort", 0xe37d),
    ("spa", 0xe2de),
    ("sports_soccer", 0xe62f),
    ("star", 0xe176),
    ("stop", 0xe167),
    ("storage", 0xe0ad),
    ("store", 0xe3e4),
    ("straighten", 0xe14b),
    ("supervisor_account", 0xe1a4),
    ("support_agent", 0xe5bd),
    ("sync", 0xe145),
    ("task_alt", 0xe226),
    ("terminal", 0xe181),
    ("thermostat", 0xe186),
    ("thumb_down", 0xe189),
    ("thumb_up", 0xe18a),
    ("timeline", 0xe2a5),
    ("timer", 0xe1e0),
    ("today", 0xe063),
    ("toggle_off", 0xe18b),
    ("toggle_on", 0xe18c),
    ("train", 0xe506),
    ("translate", 0xe0fe),
    ("trending_down", 0xe190),
    ("trending_up", 0xe191),
    ("tune", 0xe29a),
    ("upload", 0xe19e),
    ("vaccines", 0xe2f2),
    ("verified_user", 0xe1ff),
    ("videocam", 0xe1a5),
    ("view_list", 0xe106),
    ("visibility", 0xe0ba),
    ("visibility_off", 0xe0bb),
    ("visibility_rounded", 0xe0ba),
    ("volume_up", 0xe1ab),
    ("vpn_key", 0xe4a3),
    ("warning", 0xe193),
    ("warning_amber", 0xe193),
    ("water_drop", 0xe0b4),
    ("wb_sunny", 0xe178),
    ("widgets", 0xe0ff),
    ("wifi", 0xe1ae),
    ("work", 0xe062),
    ("zoom_in", 0xe1b6),
    ("zoom_out", 0xe1b7),
];

/// The Lucide glyph for a Material icon name, when there is one.
pub fn material_lucide(name: &str) -> Option<char> {
    let base = name.trim_end_matches("_rounded").trim_end_matches("_outlined").trim_end_matches("_sharp");
    MATERIAL_LUCIDE.iter().find(|(k, _)| *k == base).and_then(|(_, c)| char::from_u32(*c))
}

pub fn icon_glyph(name: &str) -> &'static str {
    if let Some((_, g)) = ICONS.iter().find(|(k, _)| *k == name) {
        return g;
    }
    let base = name
        .trim_end_matches("_rounded")
        .trim_end_matches("_outlined")
        .trim_end_matches("_sharp");
    MATERIAL_ICONS
        .iter()
        .find(|(k, _)| *k == base)
        .map(|(_, g)| *g)
        .unwrap_or("★")
}

/// Border on all sides, or only on the sides `sides` names (1 left, 2 top, 4 right, 8 bottom).
fn paint_border(p: &Paint, rect: Rect, cr: CornerRadius, width: f32, color: Color32, sides: u8) {
    let w = width * p.zoom;
    if sides == 0 {
        p.painter.rect_stroke(rect, cr, Stroke::new(w, color), StrokeKind::Inside);
        return;
    }
    let w = w.max(0.5);
    if sides & 1 != 0 {
        p.painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.min.x + w, rect.max.y)), CornerRadius::ZERO, color);
    }
    if sides & 2 != 0 {
        p.painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + w)), CornerRadius::ZERO, color);
    }
    if sides & 4 != 0 {
        p.painter.rect_filled(Rect::from_min_max(pos2(rect.max.x - w, rect.min.y), rect.max), CornerRadius::ZERO, color);
    }
    if sides & 8 != 0 {
        p.painter.rect_filled(Rect::from_min_max(pos2(rect.min.x, rect.max.y - w), rect.max), CornerRadius::ZERO, color);
    }
}

/// Shared frame layout and paint, after the caller clips its painter to the frame.
pub fn paint_frame<'a>(paint: &Paint<'_>, root: &'a Node, size: egui::Vec2) -> Vec<Laid<'a>> {
    let rect = Rect::from_min_size(paint.origin, size * paint.zoom);
    paint.painter.rect_filled(rect, 0, frame_background(paint.theme, paint.dark));
    let cx = crate::layout::Cx { painter: paint.painter, theme: paint.theme };
    let laid = crate::layout::layout(root, size, &cx);
    paint_nodes(paint, &laid);
    laid
}

pub fn paint_nodes(p: &Paint, laid: &[Laid]) {
    for l in laid {
        paint_node(p, l.node, l.rect);
    }
}

/// A shadow token of the design's theme: its colour, x/y offset, blur and spread.
fn draw_shadow(p: &Paint, rect: Rect, cr: CornerRadius, name: &str) {
    let s = p.theme.shadow(name);
    if s.color.a() == 0 {
        return;
    }
    let z = p.zoom;
    let base = s.color;
    if s.blur <= 0.5 {
        if s.spread <= 0.0 {
            // a hard offset copy of the box (the Brutalist preset's 4 px black shadow)
            let off = egui::vec2(s.dx, s.dy) * z;
            if off.length() > 0.1 {
                p.painter.rect_filled(rect.translate(off), cr, base);
            }
            return;
        }
        // hairline ring
        p.painter.rect_stroke(
            rect.expand(s.spread * z * 0.5),
            cr,
            Stroke::new(s.spread * z, base),
            StrokeKind::Middle,
        );
        return;
    }
    let sh = egui::epaint::Shadow {
        offset: [(s.dx * z).round().clamp(-127.0, 127.0) as i8, (s.dy * z).round().clamp(-127.0, 127.0) as i8],
        blur: (s.blur * z).round().clamp(0.0, 255.0) as u8,
        spread: (s.spread * z).round().clamp(0.0, 255.0) as u8,
        color: base,
    };
    p.painter.add(sh.as_shape(rect, cr));
}

fn paint_text(p: &Paint, n: &Node, rect: Rect, text: &str, color: Color32, align: TextAlign, vcenter: bool) {
    let (size, lh, weight) = text_size(n, p.theme);
    let z = p.zoom;
    if size * z < 1.5 {
        // too small to read: draw a grey line placeholder
        p.painter.line_segment(
            [pos2(rect.min.x, rect.center().y), pos2(rect.max.x, rect.center().y)],
            Stroke::new((size * z * 0.6).max(0.5), color.gamma_multiply(0.5)),
        );
        return;
    }
    let mut job = text_job(p.painter.ctx(), text, size * z, lh, color, rect.width() + 1.5 * z, align, weight, crate::layout::text_family(n, p.theme));
    if n.props.max_lines > 0 {
        job.wrap.max_rows = n.props.max_lines as usize;
        if n.props.overflow == "clip" {
            job.wrap.overflow_character = None;
        }
    }
    for s in job.sections.iter_mut() {
        if n.props.underline {
            s.format.underline = Stroke::new((size * z / 14.0).max(0.6), color);
        }
        if n.props.strike {
            s.format.strikethrough = Stroke::new((size * z / 14.0).max(0.6), color);
        }
        s.format.italics = n.props.italic;
    }
    let galley = p.painter.layout_job(job);
    let x = match align {
        TextAlign::Left => rect.min.x,
        TextAlign::Center => rect.center().x,
        TextAlign::Right => rect.max.x,
        TextAlign::Justify => rect.min.x,
    };
    let y = if vcenter {
        rect.center().y - galley.size().y / 2.0
    } else {
        rect.min.y
    };
    let pos = pos2(x, y);
    if weight >= 800.0 {
        // heavier than the bundled Bold cut: thicken it slightly
        p.painter.galley(pos + vec2(0.3 * z.max(0.6), 0.0), galley.clone(), color);
    }
    p.painter.galley(pos, galley, color);
}

pub fn paint_node(p: &Paint, n: &Node, design_rect: Rect) {
    if !n.props.visible {
        return;
    }
    let z = p.zoom;
    let rect = p.r(design_rect);
    if rect.width() < 0.1 || rect.height() < 0.1 {
        return;
    }
    let pr = &n.props;
    let op = pr.opacity.clamp(0.0, 1.0);
    let cr = corner(pr.radius, rect, z);
    let fill = p.theme.color(&pr.fill, p.dark).map(|c| c.gamma_multiply(op));

    match n.kind {
        Kind::Container | Kind::Row | Kind::Column | Kind::Stack | Kind::Wrap | Kind::Instance => {
            if pr.shadow != "none" && !pr.shadow.is_empty() {
                draw_shadow(p, rect, cr, &pr.shadow);
            }
            if let Some(f) = fill {
                p.painter.rect_filled(rect, cr, f);
            }
            if pr.border_width > 0.0 {
                let bc = p.col(&pr.border_color, Color32::from_black_alpha(30)).gamma_multiply(op);
                paint_border(p, rect, cr, pr.border_width, bc, pr.border_sides);
            }
        }
        Kind::Text => {
            let c = p.text_color(n, "primary_text").gamma_multiply(op);
            paint_text(p, n, rect, &pr.text, c, pr.text_align, false);
        }
        Kind::Button | Kind::Badge | Kind::Chip => {
            if pr.shadow != "none" && !pr.shadow.is_empty() {
                draw_shadow(p, rect, cr, &pr.shadow);
            }
            if let Some(f) = fill {
                p.painter.rect_filled(rect, cr, f);
            }
            if pr.border_width > 0.0 {
                let bc = p.col(&pr.border_color, Color32::from_black_alpha(30)).gamma_multiply(op);
                paint_border(p, rect, cr, pr.border_width, bc, pr.border_sides);
            }
            let c = p.text_color(n, "on_primary").gamma_multiply(op);
            let inner = Rect::from_min_max(
                pos2(rect.min.x + pr.padding[0] * z * 0.5, rect.min.y),
                pos2(rect.max.x - pr.padding[2] * z * 0.5, rect.max.y),
            );
            paint_text(p, n, inner, &pr.text, c, TextAlign::Center, true);
        }
        Kind::Icon => {
            if let Some(f) = fill {
                p.painter.rect_filled(rect, cr, f);
            }
            let c = p.text_color(n, "primary_text").gamma_multiply(op);
            let s = rect.height().min(rect.width()) * 0.82;
            if s > 2.0 {
                // Material names are drawn with the matching Lucide icon (the bundled icon
                // font); others with the nearest symbol
                if let Some(ch) = material_lucide(&pr.icon) {
                    p.painter.text(rect.center(), egui::Align2::CENTER_CENTER, ch, FontId::new(rect.height().min(rect.width()) * 0.84, egui::FontFamily::Name("design:lucide".into())), c);
                } else {
                    p.painter.text(rect.center(), egui::Align2::CENTER_CENTER, icon_glyph(&pr.icon), FontId::proportional(s), c);
                }
            }
        }
        Kind::Avatar => {
            let c = fill.unwrap_or(Color32::from_gray(200));
            let rad = rect.width().min(rect.height()) / 2.0;
            if pr.radius * z >= rad - 0.5 {
                p.painter.circle_filled(rect.center(), rad, c);
            } else {
                p.painter.rect_filled(rect, cr, c);
            }
            if !pr.text.is_empty() && rad > 3.0 {
                let tc = p.text_color(n, "on_primary_container").gamma_multiply(op);
                p.painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    &pr.text,
                    crate::layout::design_font(p.painter.ctx(), rad * 0.62, 500.0, &p.theme.font_primary),
                    tc,
                );
            }
        }
        Kind::Image => paint_image_placeholder(p, n, rect, design_rect.size(), cr, op),
        Kind::TextField => {
            let f = fill.unwrap_or(Color32::from_gray(240));
            p.painter.rect_filled(rect, cr, f);
            let bw = if pr.border_width > 0.0 { pr.border_width } else { 1.0 };
            let bc = p.col(&pr.border_color, Color32::from_black_alpha(30)).gamma_multiply(op);
            p.painter.rect_stroke(rect, cr, Stroke::new(bw * z, bc), StrokeKind::Inside);
            let c = p.text_color(n, "hint").gamma_multiply(op);
            let inner = rect.shrink2(vec2(14.0 * z, 0.0));
            let mut label = pr.text.clone();
            if !pr.icon.is_empty() && pr.icon != "star" && material_lucide(&pr.icon).is_none() {
                let g = icon_glyph(&pr.icon);
                label = format!("{}  {}", g, label);
            } else if let Some(ch) = material_lucide(&pr.icon) {
                let sz = (rect.height() * 0.42).max(1.0);
                p.painter.text(pos2(rect.min.x + 10.0 * z + sz / 2.0, rect.center().y), egui::Align2::CENTER_CENTER, ch, FontId::new(sz, egui::FontFamily::Name("design:lucide".into())), p.text_color(n, "hint"));
                label = format!("      {}", label);
            }
            paint_text(p, n, inner, &label, c, TextAlign::Left, true);
        }
        Kind::Switch => {
            // Material 3 switch as the original draws it: on = filled track, big light thumb;
            // off = surface track with a 2 px #79747E ring and a small grey thumb
            let on = pr.checked;
            let track = Rect::from_center_size(rect.center(), vec2(rect.width(), rect.height().min(rect.width() * 0.62)));
            let full = CornerRadius::same((track.height() / 2.0).min(255.0) as u8);
            if on {
                p.painter.rect_filled(track, full, p.col("primary", Color32::BLUE).gamma_multiply(op));
                let rad = track.height() / 2.0 - 4.0 * z;
                let cx = track.max.x - track.height() / 2.0;
                p.painter.circle_filled(pos2(cx, track.center().y), rad.max(1.0), p.col("on_primary", Color32::WHITE).gamma_multiply(op));
            } else {
                p.painter.rect_filled(track, full, p.col("surface", Color32::WHITE).gamma_multiply(op));
                p.painter.rect_stroke(track, full, Stroke::new(2.0 * z, Color32::from_rgb(0x79, 0x74, 0x7E).gamma_multiply(op)), StrokeKind::Inside);
                let rad = 8.0 * z;
                let cx = track.min.x + track.height() / 2.0;
                p.painter.circle_filled(pos2(cx, track.center().y), rad.max(1.0), p.col("secondary_text", Color32::GRAY).gamma_multiply(op));
            }
        }
        Kind::Checkbox => {
            let on = pr.checked;
            let c = if on { p.col("primary", Color32::BLUE) } else { Color32::TRANSPARENT };
            let rr = cr;
            p.painter.rect_filled(rect, rr, c.gamma_multiply(op));
            if !on {
                p.painter.rect_stroke(rect, rr, Stroke::new(1.5 * z, p.col("outline", Color32::GRAY)), StrokeKind::Inside);
            } else {
                let a = rect.min + rect.size() * vec2(0.25, 0.52);
                let b = rect.min + rect.size() * vec2(0.43, 0.7);
                let c2 = rect.min + rect.size() * vec2(0.76, 0.32);
                p.painter.add(PathShape::line(vec![a, b, c2], PathStroke::new(2.0 * z, p.col("on_primary", Color32::WHITE))));
            }
        }
        Kind::Slider => {
            let y = rect.center().y;
            let v = pr.value.clamp(0.0, 1.0);
            let x = rect.min.x + rect.width() * v;
            let h = 4.0 * z;
            let bg = Rect::from_min_max(pos2(rect.min.x, y - h / 2.0), pos2(rect.max.x, y + h / 2.0));
            let full = CornerRadius::same((h / 2.0).min(255.0) as u8);
            p.painter.rect_filled(bg, full, p.col("surface_variant", Color32::LIGHT_GRAY));
            let fg = Rect::from_min_max(bg.min, pos2(x, bg.max.y));
            let ac = p.text_color(n, "primary");
            p.painter.rect_filled(fg, full, ac);
            p.painter.circle_filled(pos2(x, y), (rect.height() * 0.42).max(1.0), ac);
        }
        Kind::Progress => {
            let full = CornerRadius::same((rect.height() / 2.0).min(255.0) as u8);
            p.painter.rect_filled(rect, full, p.col("surface_variant", Color32::LIGHT_GRAY));
            let fg = Rect::from_min_size(rect.min, vec2(rect.width() * pr.value.clamp(0.0, 1.0), rect.height()));
            p.painter.rect_filled(fg, full, p.text_color(n, "primary"));
        }
        Kind::Divider => {
            let c = fill.unwrap_or(Color32::from_black_alpha(25));
            let t = if pr.border_width > 0.0 { (pr.border_width * z).max(0.5) } else { rect.height().max(1.0) };
            p.painter.rect_filled(
                Rect::from_center_size(rect.center(), vec2(rect.width(), t)),
                CornerRadius::ZERO,
                c,
            );
        }
        Kind::Spacer => {}
        Kind::LineChart => paint_line_chart(p, n, rect),
        Kind::BarChart => paint_bar_chart(p, n, rect),
    }
}

fn paint_image_placeholder(p: &Paint, n: &Node, rect: Rect, design_size: egui::Vec2, cr: CornerRadius, op: f32) {
    // a free photo for what the layer shows, once it is on this computer (images.rs)
    if rect.width() >= 8.0 && rect.height() >= 8.0 {
        if let Some((tex, px)) = p.photos.texture_for(p.painter.ctx(), &n.name, design_size) {
            let uv = crate::images::cover_uv(px, rect.size());
            p.painter.add(egui::epaint::RectShape::filled(rect, cr, Color32::WHITE.gamma_multiply(op)).with_texture(tex, uv));
            return;
        }
    }
    let base = p
        .theme
        .color(if n.props.fill.is_empty() { "primary_container" } else { &n.props.fill }, p.dark)
        .unwrap_or(Color32::from_gray(220));
    // opaque soft tint so the placeholder reads as a picture
    let bg = p.col("surface_variant", Color32::from_gray(230));
    let mix = |a: Color32, b: Color32, t: f32| {
        Color32::from_rgb(
            (a.r() as f32 * (1.0 - t) + b.r() as f32 * t) as u8,
            (a.g() as f32 * (1.0 - t) + b.g() as f32 * t) as u8,
            (a.b() as f32 * (1.0 - t) + b.b() as f32 * t) as u8,
        )
    };
    let prim = p.col("primary", Color32::from_rgb(90, 120, 240));
    let tint = mix(bg, prim, 0.22);
    p.painter.rect_filled(rect, cr, tint.gamma_multiply(op));
    let _ = base;
    // simple landscape mark: sun + two hills, kept inside the rounded box
    let s = rect.width().min(rect.height());
    if s < 6.0 {
        return;
    }
    let c = rect.center();
    let u = s * 0.12;
    let hill = mix(tint, prim, 0.45).gamma_multiply(op);
    let hill2 = mix(tint, prim, 0.65).gamma_multiply(op);
    p.painter.circle_filled(c + vec2(u * 1.3, -u * 1.1), u * 0.55, mix(tint, Color32::WHITE, 0.6));
    p.painter.add(Shape::convex_polygon(
        vec![c + vec2(-u * 2.6, u * 1.4), c + vec2(-u * 0.6, -u * 0.8), c + vec2(u * 1.2, u * 1.4)],
        hill,
        Stroke::NONE,
    ));
    p.painter.add(Shape::convex_polygon(
        vec![c + vec2(-u * 0.6, u * 1.4), c + vec2(u * 1.1, -u * 0.2), c + vec2(u * 2.6, u * 1.4)],
        hill2,
        Stroke::NONE,
    ));
}

/// `range`: fixed (min, max) for the y axis; None = the data's own min and max.
fn chart_points_range(vals: &[f32], area: Rect, curved: bool, range: Option<(f32, f32)>) -> Vec<Pos2> {
    if vals.is_empty() {
        return vec![];
    }
    let (min, max) = range.unwrap_or_else(|| {
        (vals.iter().cloned().fold(f32::MAX, f32::min), vals.iter().cloned().fold(f32::MIN, f32::max))
    });
    let span = if (max - min).abs() < 1e-6 { 1.0 } else { max - min };
    let n = vals.len();
    let pts: Vec<Pos2> = vals
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = if n == 1 { area.center().x } else { area.min.x + area.width() * i as f32 / (n - 1) as f32 };
            let y = area.max.y - (v - min) / span * area.height();
            pos2(x, y)
        })
        .collect();
    if !curved || pts.len() < 3 {
        return pts;
    }
    // Catmull-Rom sampling
    let mut out = Vec::new();
    for i in 0..pts.len() - 1 {
        let p0 = if i == 0 { pts[i] } else { pts[i - 1] };
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = if i + 2 < pts.len() { pts[i + 2] } else { pts[i + 1] };
        for s in 0..8 {
            let t = s as f32 / 8.0;
            let t2 = t * t;
            let t3 = t2 * t;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * ((2.0 * b) + (-a + c) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (-a + 3.0 * b - 3.0 * c + d) * t3)
            };
            out.push(pos2(f(p0.x, p1.x, p2.x, p3.x), f(p0.y, p1.y, p2.y, p3.y).clamp(area.min.y - 4.0, area.max.y + 4.0)));
        }
    }
    out.push(*pts.last().unwrap());
    out
}

fn paint_line_chart(p: &Paint, n: &Node, rect: Rect) {
    let pr = &n.props;
    let c = p.text_color(n, "primary").gamma_multiply(pr.opacity);
    let z = p.zoom;
    let labels: Vec<&str> = pr.text.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    let label_h = if labels.is_empty() { 0.0 } else { 22.0 * z };
    let plot = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - label_h));
    // a chart with axis labels (the original's line_chart) starts its y axis at 0 and leaves
    // a quarter of headroom above the highest value, points 12 px in from each side
    // (measured on the original's capture of "Dossier Patient")
    let (area, range) = if labels.is_empty() {
        (plot.shrink2(vec2(rect.width() * 0.02, plot.height() * 0.12)), None)
    } else {
        let top = pr.values.iter().cloned().fold(0.0f32, f32::max) * 1.25;
        (plot.shrink2(vec2(12.0 * z, 0.0)), Some((0.0, top.max(1e-3))))
    };
    if !labels.is_empty() && 10.0 * z >= 3.0 {
        let n_l = labels.len();
        for (i, l) in labels.iter().enumerate() {
            let x = if n_l == 1 { area.center().x } else { area.min.x + area.width() * i as f32 / (n_l - 1) as f32 };
            p.painter.text(
                pos2(x, rect.max.y - label_h / 2.0),
                egui::Align2::CENTER_CENTER,
                *l,
                crate::layout::design_font(p.painter.ctx(), 10.0 * z, 400.0, &p.theme.font_primary),
                p.col("secondary_text", Color32::GRAY),
            );
        }
    }
    let raw = chart_points_range(&pr.values, area, false, range);
    let pts = chart_points_range(&pr.values, area, pr.curved, range);
    if pts.len() < 2 {
        return;
    }
    if pr.checked {
        for q in &raw {
            p.painter.circle_filled(*q, (3.5 * z).max(1.0), c);
        }
    }
    let lw = if pr.border_width > 0.0 { pr.border_width } else { 2.0 };
    if pr.filled_chart {
        let mut mesh = Mesh::default();
        let fc = c.gamma_multiply(0.18);
        for w in pts.windows(2) {
            let i = mesh.vertices.len() as u32;
            mesh.colored_vertex(w[0], fc);
            mesh.colored_vertex(w[1], fc);
            mesh.colored_vertex(pos2(w[1].x, rect.max.y), fc);
            mesh.colored_vertex(pos2(w[0].x, rect.max.y), fc);
            mesh.add_triangle(i, i + 1, i + 2);
            mesh.add_triangle(i, i + 2, i + 3);
        }
        p.painter.add(Shape::mesh(mesh));
    }
    p.painter.add(PathShape::line(pts, PathStroke::new((lw * p.zoom).max(0.8), c)));
}

fn paint_bar_chart(p: &Paint, n: &Node, rect: Rect) {
    let pr = &n.props;
    let c = p.text_color(n, "primary").gamma_multiply(pr.opacity);
    let vals = &pr.values;
    if vals.is_empty() {
        return;
    }
    let max = vals.iter().cloned().fold(f32::MIN, f32::max).max(1e-6);
    let n_b = vals.len() as f32;
    let slot = rect.width() / n_b;
    let bw = slot * 0.55;
    for (i, v) in vals.iter().enumerate() {
        let h = (v / max).clamp(0.0, 1.0) * rect.height() * 0.95;
        let x = rect.min.x + slot * i as f32 + (slot - bw) / 2.0;
        let r = Rect::from_min_size(pos2(x, rect.max.y - h), vec2(bw, h));
        let rr = corner(pr.radius, r, p.zoom);
        let col = if i + 1 == vals.len() { c } else { c.gamma_multiply(0.55) };
        p.painter.rect_filled(r, rr, col);
    }
}

/// Small mini-render helper for thumbnails: same painting with a scale.
pub fn frame_background(theme: &Theme, dark: bool) -> Color32 {
    theme.color("background", dark).unwrap_or(Color32::WHITE)
}

#[allow(dead_code)]
pub fn shadow_card(painter: &Painter, rect: Rect, z: f32) {
    let sh = egui::epaint::Shadow {
        offset: [0, (2.0 * z).clamp(0.0, 20.0) as i8],
        blur: (14.0 * z).clamp(0.0, 60.0) as u8,
        spread: 0,
        color: Color32::from_black_alpha(22),
    };
    painter.add(sh.as_shape(rect, CornerRadius::same(2)));
}

