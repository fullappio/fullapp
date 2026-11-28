use crate::core::model::Project;
use crate::core::project_setting as setting;
use fullapp_ui::control::{self as k, icon};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub const PLANS: [(&str, &str, &str); 3] = [
    ("Team Project", "Growth Plan", "A project associated with your team.\n\nVisible to all team members."),
    ("Restricted Team Project", "Growth Plan", "A project associated with your team, but only visible to you, the team owner, and team members added directly to the project."),
    ("Personal Project", "Free Plan", "A project owned by you and not shared with your team. Only you and the users you add directly can open it."),
];
pub const ROLES: [&str; 4] = ["Owner", "Manager", "Editor", "Read only"];
pub const STATUSES: [&str; 2] = ["Active", "Pending"];

pub fn named(s: &str) -> String {
    match s {
        "Team Project" => t!("build-setting-collab-team-project"),
        "Restricted Team Project" => t!("build-setting-collab-restricted-team-project"),
        "Personal Project" => t!("build-setting-collab-personal-project"),
        "Growth Plan" => t!("build-setting-collab-growth-plan"),
        "Free Plan" => t!("build-setting-collab-free-plan"),
        "Owner" => t!("build-setting-collab-owner"),
        "Manager" => t!("build-setting-collab-manager"),
        "Editor" => t!("build-setting-collab-editor"),
        "Read only" => t!("build-setting-collab-read-only"),
        "Remove" => t!("remove"),
        "Active" => t!("build-setting-collab-active"),
        "Pending" => t!("build-setting-collab-pending"),
        _ => s.to_string(),
    }
}

fn plan_tip(name: &str) -> String {
    match name {
        "Team Project" => format!("{}\n\n{}", t!("build-setting-collab-team-project-tip"), t!("build-setting-collab-team-project-tip-visible")),
        "Restricted Team Project" => t!("build-setting-collab-restricted-team-project-tip"),
        "Personal Project" => t!("build-setting-collab-personal-project-tip"),
        _ => PLANS.iter().find(|(plan, _, _)| *plan == name).map(|(_, _, tip)| tip.to_string()).unwrap_or_default(),
    }
}

fn initials_font() -> egui::FontId {
    egui::FontId::new(11.5, egui::FontFamily::Name("storyboard-bold".into()))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member { pub name: String, pub email: String, pub role: String, pub status: String, pub row: Option<usize> }

pub fn valid_email(s: &str) -> bool {
    let s = s.trim();
    match s.split_once('@') {
        Some((name, domain)) => !name.is_empty() && !domain.contains('@') && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.') && !s.contains(char::is_whitespace),
        None => false,
    }
}

pub fn members(p: &Project) -> Vec<Member> {
    let mut out = vec![Member { name: owner_name(), email: owner_email(), role: "Owner".into(), status: "Active".into(), row: None }];
    for (i, r) in setting::collab::PEOPLE.rows(p).iter().enumerate() {
        let email = r.first().cloned().unwrap_or_default();
        let role = match r.get(1).map(String::as_str) { Some("Viewer") | None | Some("") => "Read only".to_string(), Some(other) => other.to_string() };
        let status = r.get(3).filter(|s| STATUSES.contains(&s.as_str())).cloned().unwrap_or_else(|| "Pending".into());
        out.push(Member { name: email.split('@').next().unwrap_or("").to_string(), email, role, status, row: Some(i) });
    }
    out
}

fn owner_name() -> String {
    std::env::var("USER").ok().filter(|u| !u.is_empty()).map(|u| {
        let mut c = u.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }).unwrap_or_else(|| t!("build-setting-collab-you"))
}

fn owner_email() -> String {
    static EMAIL: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    EMAIL.get_or_init(|| std::process::Command::new("git").args(["config", "--global", "user.email"]).output().ok()
        .and_then(|o| String::from_utf8(o.stdout).ok()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
        .clone().unwrap_or_else(|| t!("build-setting-collab-saved-on-this-computer"))
}

pub fn visible(all: &[Member], query: &str, roles: &[String], statuses: &[String], sort: i8) -> Vec<Member> {
    let q = query.trim().to_lowercase();
    let mut list: Vec<Member> = all.iter().filter(|m| (q.is_empty() || m.name.to_lowercase().contains(&q) || m.email.to_lowercase().contains(&q))
        && (roles.is_empty() || roles.contains(&m.role)) && (statuses.is_empty() || statuses.contains(&m.status))).cloned().collect();
    if sort != 0 {
        list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        if sort < 0 { list.reverse(); }
    }
    list
}

pub fn invite(p: &mut Project, emails: &[String], role: &str) -> usize {
    let mut people = setting::collab::PEOPLE.rows(p);
    let mut added = 0;
    for e in emails {
        let e = e.trim().to_lowercase();
        if !valid_email(&e) || people.iter().any(|r| r.first().is_some_and(|x| x.eq_ignore_ascii_case(&e))) { continue; }
        people.push(vec![e, role.into(), String::new(), "Pending".into()]);
        added += 1;
    }
    if added > 0 { setting::collab::PEOPLE.set_rows(p, &people); }
    added
}

fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let s: String = if words.len() > 1 { words.iter().take(2).filter_map(|w| w.chars().next()).collect() } else { name.chars().filter(|c| c.is_alphanumeric()).take(2).collect() };
    s.to_uppercase()
}

#[derive(Clone, Default)]
struct View {
    tab: usize,
    query: String,
    roles: Vec<String>,
    statuses: Vec<String>,
    sort: i8,
    adding: bool,
    draft: String,
    chips: Vec<String>,
    plan_menu: bool,
    filter_menu: bool,
    role_menu: Option<usize>,
}

pub fn page(app: &mut crate::studio::FlowApp, ui: &mut Ui) {
    k::titled_page(ui, "collaboration", &t!("build-setting-collab-collaboration"), &t!("build-setting-collab-manage-who-has-access"), &[(icon::BOOK_OPEN, &t!("build-setting-collab-docs"), "https://docs.flutterflow.io/collaboration")], |ui, card, x0| content(app, ui, card, x0));
    k::toasts(ui.ctx());
}

fn content(app: &mut crate::studio::FlowApp, ui: &mut Ui, card: Rect, x0: f32) {
    let ctx = ui.ctx().clone();
    let mut v: View = k::get(&ctx, "collab-view");
    let top = ui.cursor().min.y + 18.5;
    let w = card.right() - 28.0 - x0;
    let p = app.editor.project.scope();

    let card_w = (w - 16.0) / 2.0;
    let left = Rect::from_min_size(pos2(x0, top), vec2(card_w, 205.0));
    let right = Rect::from_min_size(pos2(x0 + card_w + 16.0, top), vec2(card_w, 205.0));
    k::filled_card(ui, left);
    k::filled_card(ui, right);
    let title_y = top + 33.0;
    let t = k::text_at(ui, left.left() + 17.0, title_y, &t!("build-setting-collab-plan-sharing-settings"), k::semibold(15.0), color(ui, Role::FormText));
    k::info(ui, pos2(t.right() + 13.0, title_y), "plan-sharing", &format!("{}\n\n{}", t!("build-setting-collab-plan-tip"), t!("build-setting-collab-plan-tip-dropdown")));
    {
        let mut job = egui::text::LayoutJob::default();
        let fmt = |c: Color32| egui::TextFormat { font_id: k::regular(14.0), color: c, line_height: Some(20.0), ..Default::default() };
        job.append(&format!("{} ", t!("build-setting-collab-choose-whether-to-share")), 0.0, fmt(color(ui, Role::FormTextMuted)));
        job.append(&t!("build-setting-collab-team-members"), 0.0, fmt(color(ui, Role::FormLink)));
        job.append(&format!(" {}", t!("build-setting-collab-in-your-plan")), 0.0, fmt(color(ui, Role::FormTextMuted)));
        job.wrap.max_width = card_w - 34.0;
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(pos2(left.left() + 17.0, top + 54.0), galley, color(ui, Role::FormText));
    }
    let plan = setting::collab::PLAN_SHARING.get(p);
    let select = Rect::from_min_max(pos2(left.left() + 17.0, top + 106.0), pos2(left.right() - 17.0, top + 138.0));
    let select_response = ui.interact(select, ui.id().with("plan-select"), Sense::click());
    k::outlined(ui, select, false, color(ui, Role::FormFieldEdge));
    k::text_at(ui, select.left() + 11.0, select.center().y, &named(&plan), k::regular(k::BODY), color(ui, Role::FormText));
    let badge = named(PLANS.iter().find(|(name, _, _)| *name == plan).map(|(_, b, _)| *b).unwrap_or("Growth Plan"));
    k::pill(ui, pos2(select.right() - 31.0 - k::width(ui, &badge, k::semibold(12.0)) / 2.0 - 9.0, select.center().y), false, &badge, k::semibold(12.0), color(ui, Role::FormPill), color(ui, Role::FormTextMuted), 22.0, 9.0);
    k::glyph(ui, pos2(select.right() - 16.0, select.center().y), icon::CHEVRON_DOWN, 13.0, color(ui, Role::FormText));
    if select_response.clicked() { v.plan_menu = !v.plan_menu; v.filter_menu = false; }

    let t = k::text_at(ui, right.left() + 17.0, title_y, &t!("build-setting-collab-read-only-access"), k::semibold(15.0), color(ui, Role::FormText));
    let _ = t;
    let copy = Rect::from_center_size(pos2(right.right() - 33.0, title_y), vec2(32.0, 32.0));
    let copy_response = ui.interact(copy, ui.id().with("copy-url"), Sense::click());
    if copy_response.hovered() { k::outlined(ui, copy, false, color(ui, Role::FormFieldEdge)); }
    k::glyph(ui, copy.center(), icon::COPY, 14.0, color(ui, Role::FormTextMuted));
    k::hover_tip(ui, &copy_response, &t!("build-setting-collab-copy-url"));
    if copy_response.clicked() {
        let url = match &app.editor.path {
            Some(path) => format!("file://{}", path.display()),
            None => format!("file://{}.json", p.name),
        };
        ctx.copy_text(url);
        k::show_toast(&ctx, &t!("build-setting-collab-url-copied-to-clipboard"));
    }
    k::text_block(ui, right.left() + 17.0, top + 54.0, card_w - 34.0, &t!("build-setting-collab-change-the-read-access-settings"), 14.0, color(ui, Role::FormTextMuted), 20.0);
    let text = color(ui, Role::FormText);
    for (i, (key, label)) in [(setting::collab::PUBLIC_READ, t!("build-setting-collab-give-all-users-read-only-access")), (setting::collab::HIDE_DUPLICATE, t!("build-setting-collab-hide-duplicate-project-button"))].into_iter().enumerate() {
        let mut on = key.on(p);
        if k::switch_row_gap(ui, right.left() + 17.0, top + 140.0 + 32.0 * i as f32, &mut on, &label, k::BODY, text, 40.0) {
            key.set(p, on);
        }
    }

    let heading_y = top + 247.0;
    k::text_at(ui, x0, heading_y, &t!("build-setting-collab-access-control-and-activity"), k::semibold(15.0), color(ui, Role::FormText));
    let tabs_y = top + 283.0;
    let names = [t!("build-setting-collab-project-level-access"), t!("build-setting-collab-branch-level-access")];
    let mut x = x0 + 12.0;
    for (i, name) in names.iter().enumerate() {
        let on = v.tab == i;
        let font = if on { k::semibold(k::BODY) } else { k::regular(k::BODY) };
        let r = k::text_at(ui, x, tabs_y, name, font, color(ui, if on { Role::FormText } else { Role::FormTextMuted }));
        let mut hit = r.expand2(vec2(0.0, 10.0));
        if i == 1 { k::info(ui, pos2(r.right() + 11.0, tabs_y), "branch-level", &t!("build-setting-collab-branch-tip")); hit.max.x += 18.0; }
        if on { ui.painter().line_segment([pos2(r.left(), tabs_y + 20.0), pos2(hit.right(), tabs_y + 20.0)], egui::Stroke::new(2.0, color(ui, Role::FormAccent))); }
        if ui.interact(Rect::from_min_max(hit.min, pos2(r.right(), hit.max.y)), ui.id().with(("tab", i)), Sense::click()).clicked() { v.tab = i; }
        x = hit.right() + 23.0;
    }
    ui.painter().line_segment([pos2(x0, tabs_y + 21.5), pos2(x0 + w, tabs_y + 21.5)], egui::Stroke::new(1.0, color(ui, Role::FormRule)));
    let block = top + 329.0;

    let bottom = if v.tab == 1 { branches(p, ui, x0, block, w) } else { users(p, ui, &mut v, x0, block, w) };
    ui.allocate_rect(Rect::from_min_max(pos2(x0, ui.cursor().min.y), pos2(x0 + w, bottom + 24.0)), Sense::hover());

    if v.plan_menu {
        let rect = Rect::from_min_size(pos2(select.left(), select.bottom() + 5.0), vec2(select.width(), 104.0));
        let mut chosen = None;
        let still = k::popup(&ctx, egui::Id::new("collab-plan-menu"), rect, |ui, rect| {
            for (i, (name, badge, _)) in PLANS.iter().enumerate() {
                let row = Rect::from_min_size(pos2(rect.left() + 4.0, rect.top() + 4.0 + 32.0 * i as f32), vec2(rect.width() - 8.0, 32.0));
                let response = ui.interact(row, ui.id().with(("plan", i)), Sense::click());
                if response.hovered() || (plan == *name && !ui.rect_contains_pointer(rect)) { ui.painter().rect_filled(row, 6, color(ui, Role::FormHover)); }
                k::text_at(ui, row.left() + 9.0, row.center().y, &named(name), k::regular(k::BODY), color(ui, Role::FormText));
                let badge = named(badge);
                let bw = k::width(ui, &badge, k::semibold(12.0)) + 18.0;
                k::pill(ui, pos2(row.right() - 32.0 - bw / 2.0, row.center().y), false, &badge, k::semibold(12.0), color(ui, Role::FormPill), color(ui, Role::FormTextMuted), 22.0, 9.0);
                k::info(ui, pos2(row.right() - 16.0, row.center().y), ("plan-option", i), &plan_tip(name));
                if response.clicked() { chosen = Some(*name); }
            }
        });
        if let Some(name) = chosen { setting::collab::PLAN_SHARING.set(p, name); v.plan_menu = false; }
        else if !still && !select_response.clicked() { v.plan_menu = false; }
    }
    k::set(&ctx, "collab-view", v);
}

fn branches(p: &Project, ui: &mut Ui, x0: f32, top: f32, w: f32) -> f32 {
    let names: Vec<String> = crate::setting::project_setup::collab::branch::branch_names(p);
    if names.is_empty() {
        let rect = Rect::from_min_size(pos2(x0, top), vec2(w, 77.0));
        k::filled_card(ui, rect);
        k::text_at(ui, x0 + 17.0, top + 27.0, &t!("build-setting-collab-no-branches-yet"), k::regular(14.0), color(ui, Role::FormText));
        k::text_at(ui, x0 + 17.0, top + 51.0, &t!("build-setting-collab-create-one-from-the-branch-menu"), k::regular(14.0), color(ui, Role::FormTextMuted));
        return rect.bottom();
    }
    let current = setting::collab::CURRENT_BRANCH.get(p);
    let h = 37.0 + 53.0 * names.len() as f32;
    let rect = Rect::from_min_size(pos2(x0, top), vec2(w, h));
    k::filled_card(ui, rect);
    let header = top + 18.0;
    k::text_at(ui, x0 + 17.0, header, &t!("build-setting-collab-branch"), k::semibold(13.0), color(ui, Role::FormTextMuted));
    k::text_at(ui, x0 + (w * 0.4826).round(), header, &t!("build-setting-collab-access"), k::semibold(13.0), color(ui, Role::FormTextMuted));
    k::text_at(ui, x0 + (w * 0.7162).round(), header, &t!("build-setting-collab-status"), k::semibold(13.0), color(ui, Role::FormTextMuted));
    for (i, name) in names.iter().enumerate() {
        let row_top = top + 37.0 + 53.0 * i as f32;
        ui.painter().line_segment([pos2(x0, row_top), pos2(x0 + w, row_top)], egui::Stroke::new(1.0, color(ui, Role::FormRule)));
        let y = row_top + 26.5;
        k::glyph(ui, pos2(x0 + 30.0, y), '\u{e0e2}', 15.0, color(ui, Role::FormTextMuted));
        k::text_at(ui, x0 + 54.0, y, name, k::semibold(14.0), color(ui, Role::FormText));
        k::text_at(ui, x0 + (w * 0.4826).round(), y, &t!("build-setting-collab-read-only-users-read-only"), k::regular(14.0), color(ui, Role::FormTextMuted));
        let current_branch = *name == current;
        ui.painter().circle_filled(pos2(x0 + (w * 0.7162).round() + 4.0, y), 3.5, color(ui, if current_branch { Role::SuccessMuted } else { Role::FormTextMuted }));
        k::text_at(ui, x0 + (w * 0.7162).round() + 16.0, y, &if current_branch { t!("build-setting-collab-current") } else { t!("build-setting-collab-saved") }, k::regular(14.0), color(ui, Role::FormText));
    }
    rect.bottom()
}

fn users(p: &mut Project, ui: &mut Ui, v: &mut View, x0: f32, top: f32, w: f32) -> f32 {
    let ctx = ui.ctx().clone();
    let all = members(p);
    let shown = visible(&all, &v.query, &v.roles, &v.statuses, v.sort);
    let filtered = !v.query.trim().is_empty() || !v.roles.is_empty() || !v.statuses.is_empty();
    let right_edge = x0 + w - 17.0;
    let card_slot = ui.painter().add(egui::Shape::Noop);
    let title_y = top + 28.0;
    let t = k::text_at(ui, x0 + 17.0, title_y, &t!("build-setting-collab-users-with-access"), k::semibold(15.0), color(ui, Role::FormText));
    let count = if filtered { t!("build-setting-collab-count-of-total", count = shown.len().to_string(), total = all.len().to_string()) } else { all.len().to_string() };
    let invite_text = t!("build-setting-collab-invite-people-by-email");
    let header_bottom;
    let desc_x = x0 + 17.0;
    let (search, filter, add) = if v.adding {
        let filter = Rect::from_min_size(pos2(right_edge - 32.0, top + 24.0), vec2(32.0, 32.0));
        (Rect::from_min_max(pos2(filter.left() - 288.0, top + 24.0), pos2(filter.left() - 9.0, top + 56.0)), filter, None)
    } else {
        let add = Rect::from_min_size(pos2(right_edge - 115.0, top + 34.0), vec2(115.0, 32.0));
        let filter = Rect::from_min_size(pos2(add.left() - 40.0, top + 34.0), vec2(32.0, 32.0));
        (Rect::from_min_max(pos2(filter.left() - 288.0, top + 34.0), pos2(filter.left() - 8.0, top + 66.0)), filter, Some(add))
    };
    let desc_w = search.left() - 16.0 - desc_x;
    let desc_lines = k::lines(ui, desc_w, &invite_text, 14.0).max(1) as f32;
    let email_row = Rect::from_min_size(pos2(x0 + 17.0, top + 44.0 + 20.0 * desc_lines + 15.0), vec2(right_edge - x0 - 17.0, 32.0));
    header_bottom = if v.adding { email_row.bottom() + 13.0 } else { top + 44.0 + 20.0 * desc_lines + 16.0 };
    let empty = shown.is_empty();
    let bottom = header_bottom + 37.0 + if empty { 69.0 } else { 53.0 * shown.len() as f32 };
    let card = Rect::from_min_max(pos2(x0, top), pos2(x0 + w, bottom));
    ui.painter().set(card_slot, egui::epaint::RectShape::new(card, 10, color(ui, Role::FormCard), egui::Stroke::new(1.0, color(ui, Role::FormChipEdge)), egui::StrokeKind::Inside));
    let _ = t;
    let pill = k::pill(ui, pos2(t.right() + 9.0, title_y), true, &count, k::semibold(12.0), color(ui, Role::FormPill), color(ui, Role::FormTextMuted), 20.0, if filtered { 8.0 } else { 7.0 });
    k::info(ui, pos2(pill.right() + 14.0, title_y), "users-with-access", &t!("build-setting-collab-users-tip"));
    k::text_block(ui, desc_x, top + 44.0, desc_w, &invite_text, 14.0, color(ui, Role::FormTextMuted), 20.0);

    let search_id = ui.id().with("search-users");
    let search_focused = ui.ctx().memory(|m| m.has_focus(search_id));
    k::outlined(ui, search, false, color(ui, if search_focused { Role::BuildSettingCollabFocus } else { Role::BuildSettingCollabSearchEdge }));
    k::glyph(ui, pos2(search.left() + 16.0, search.center().y), icon::SEARCH, 13.0, color(ui, Role::FormTextMuted));
    let field = Rect::from_min_max(pos2(search.left() + 27.0, search.top() + 1.0), pos2(search.right() - 28.0, search.bottom() - 1.0));
    let mut query = v.query.clone();
    if !query.is_empty() {
        let clear = Rect::from_center_size(pos2(search.right() - 20.0, search.center().y), vec2(20.0, 20.0));
        k::glyph(ui, clear.center(), icon::X, 13.0, color(ui, Role::FormTextMuted));
        if ui.interact(clear, ui.id().with("clear-search"), Sense::click()).clicked() { query.clear(); }
    }
    let response = ui.put(field, egui::TextEdit::singleline(&mut query).frame(false).font(k::regular(k::BODY)).text_color(color(ui, Role::FormText))
        .hint_text(egui::RichText::new(t!("build-setting-collab-search-users")).color(color(ui, Role::FormTextMuted)).size(k::BODY)).vertical_align(egui::Align::Center).id(search_id));
    let _ = response;
    v.query = query;

    let filter_response = ui.interact(filter, ui.id().with("filter"), Sense::click());
    k::outlined(ui, filter, filter_response.hovered(), color(ui, Role::FormFieldEdge));
    k::glyph(ui, filter.center(), icon::SLIDERS, 14.0, color(ui, Role::FormText));
    let active = v.roles.len() + v.statuses.len();
    if active > 0 {
        let c = pos2(filter.right() - 3.0, filter.top() + 3.0);
        ui.painter().circle_filled(c, 6.5, color(ui, Role::FormAccent));
        ui.painter().text(c, Align2::CENTER_CENTER, active.to_string(), k::semibold(9.0), color(ui, Role::AccentText));
    }
    if !v.filter_menu { k::hover_tip(ui, &filter_response, &t!("build-setting-collab-filter-by-role-and-status")); }
    if filter_response.clicked() { v.filter_menu = !v.filter_menu; v.plan_menu = false; }

    if let Some(add) = add {
        if k::primary(ui, add, Some(icon::USER_PLUS), &t!("build-setting-collab-add-users"), true, "add-users").clicked() {
            v.adding = true;
            v.draft.clear();
            v.chips.clear();
            ctx.memory_mut(|m| m.request_focus(egui::Id::new("collab-invite-emails")));
        }
    } else {
        invite_row(p, ui, v, email_row);
    }

    ui.painter().line_segment([pos2(x0, header_bottom), pos2(x0 + w, header_bottom)], egui::Stroke::new(1.0, color(ui, Role::FormRule)));
    let header_y = header_bottom + 18.5;
    let role_x = x0 + (w * 0.4826).round();
    let status_x = x0 + (w * 0.7162).round();
    {
        let sort_slot = ui.painter().add(egui::Shape::Noop);
        let user = k::text_at(ui, x0 + 17.0, header_y, &t!("build-setting-collab-user"), k::regular(k::BODY), color(ui, if v.sort != 0 { Role::FormText } else { Role::FormTextMuted }));
        let arrow = match v.sort { 1 => icon::ARROW_UP, -1 => icon::ARROW_DOWN, _ => icon::ARROW_UP_DOWN };
        let a = k::glyph(ui, pos2(user.right() + 11.0, header_y), arrow, 12.0, color(ui, if v.sort != 0 { Role::FormText } else { Role::FormTextMuted }));
        let hit = user.union(a).expand2(vec2(8.0, 6.0));
        let response = ui.interact(hit, ui.id().with("sort-user"), Sense::click());
        if response.hovered() || v.sort != 0 {
            ui.painter().set(sort_slot, egui::epaint::RectShape::filled(hit, 6, color(ui, Role::FormHover)));
        }
        if response.clicked() { v.sort = match v.sort { 0 => 1, 1 => -1, _ => 0 }; }
    }
    k::text_at(ui, role_x, header_y, &t!("build-setting-collab-role"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
    k::text_at(ui, status_x, header_y, &t!("build-setting-collab-status"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
    let rows_top = header_bottom + 37.0;
    ui.painter().line_segment([pos2(x0, rows_top), pos2(x0 + w, rows_top)], egui::Stroke::new(1.0, color(ui, Role::FormRule)));
    if empty {
        ui.painter().text(pos2(x0 + w / 2.0, rows_top + 35.0), Align2::CENTER_CENTER, t!("build-setting-collab-no-users-match"), k::regular(14.0), color(ui, Role::FormTextMuted));
    }
    let mut remove = None;
    let mut set_role = None;
    for (i, m) in shown.iter().enumerate() {
        let y = rows_top + 26.5 + 53.0 * i as f32;
        if i > 0 { ui.painter().line_segment([pos2(x0, y - 26.5), pos2(x0 + w, y - 26.5)], egui::Stroke::new(1.0, color(ui, Role::FormRule))); }
        let avatar = pos2(x0 + 31.0, y);
        ui.painter().circle_filled(avatar, 13.0, color(ui, Role::BuildSettingCollabAvatar));
        ui.painter().text(avatar, Align2::CENTER_CENTER, initials(&m.name), initials_font(), color(ui, Role::BuildSettingBright));
        k::text_at(ui, x0 + 55.0, y - 8.5, &m.name, k::semibold(k::BODY), color(ui, Role::FormText));
        k::text_at(ui, x0 + 55.0, y + 10.5, &m.email, k::regular(12.5), color(ui, Role::FormTextMuted));
        let role = k::pill(ui, pos2(role_x - 1.0, y), true, &named(&m.role), k::semibold(12.5), color(ui, Role::FormPill), color(ui, Role::FormText), 22.0, 9.0);
        if let Some(row) = m.row {
            let response = ui.interact(role, ui.id().with(("role", row)), Sense::click());
            if response.clicked() { v.role_menu = if v.role_menu == Some(row) { None } else { Some(row) }; }
            if v.role_menu == Some(row) {
                let rect = Rect::from_min_size(pos2(role.left(), role.bottom() + 4.0), vec2(170.0, 4.0 + 32.0 * 4.0 + 4.0));
                let still = k::popup(&ctx, egui::Id::new(("collab-role-menu", row)), rect, |ui, rect| {
                    for (j, label) in ["Manager", "Editor", "Read only", "Remove"].iter().enumerate() {
                        let r = Rect::from_min_size(pos2(rect.left() + 4.0, rect.top() + 4.0 + 32.0 * j as f32), vec2(rect.width() - 8.0, 32.0));
                        let resp = ui.interact(r, ui.id().with(("role-option", j)), Sense::click());
                        if resp.hovered() { ui.painter().rect_filled(r, 6, color(ui, Role::FormHover)); }
                        k::text_at(ui, r.left() + 10.0, r.center().y, &named(label), k::regular(14.0), color(ui, if j == 3 { Role::ErrorText } else { Role::FormText }));
                        if *label == m.role { k::glyph(ui, pos2(r.right() - 14.0, r.center().y), icon::CHECK, 13.0, color(ui, Role::FormText)); }
                        if resp.clicked() { if j == 3 { remove = Some(row); } else { set_role = Some((row, label.to_string())); } }
                    }
                });
                if !still && !response.clicked() { v.role_menu = None; }
            }
        }
        ui.painter().circle_filled(pos2(status_x + 4.0, y), 3.5, color(ui, if m.status == "Active" { Role::SuccessMuted } else { Role::Warning }));
        k::text_at(ui, status_x + 16.0, y, &named(&m.status), k::regular(k::BODY), color(ui, Role::FormText));
    }
    if let Some((row, role)) = set_role {
        let mut people = setting::collab::PEOPLE.rows(p);
        if let Some(r) = people.get_mut(row) { r.resize(4, String::new()); r[1] = role; }
        setting::collab::PEOPLE.set_rows(p, &people);
        v.role_menu = None;
    }
    if let Some(row) = remove {
        let mut people = setting::collab::PEOPLE.rows(p);
        if row < people.len() { people.remove(row); }
        setting::collab::PEOPLE.set_rows(p, &people);
        v.role_menu = None;
    }

    if v.filter_menu {
        let rect = Rect::from_min_size(pos2(filter.right() + 1.0 - 220.0, filter.bottom() + 5.0), vec2(219.0, 302.0));
        let mut toggle: Option<(bool, String)> = None;
        let mut clear = false;
        let still = k::popup(&ctx, egui::Id::new("collab-filter-menu"), rect, |ui, rect| {
            let caps = |ui: &Ui, y: f32, s: &str| { k::text_at(ui, rect.left() + 12.0, y, s, k::semibold(11.0), color(ui, Role::FormTextMuted)); };
            let item = |ui: &mut Ui, y: f32, label: &str, on: bool, id: (&str, usize)| {
                let r = Rect::from_min_size(pos2(rect.left() + 5.0, y - 15.0), vec2(rect.width() - 10.0, 30.0));
                let resp = ui.interact(r, ui.id().with(id), Sense::click());
                if resp.hovered() { ui.painter().rect_filled(r, 6, color(ui, Role::FormHover)); }
                k::paint_checkbox(ui, Rect::from_center_size(pos2(rect.left() + 20.0, y), vec2(14.0, 14.0)), on);
                k::text_at(ui, rect.left() + 38.0, y, &named(label), k::regular(k::BODY), color(ui, Role::FormText));
                resp.clicked()
            };
            caps(ui, rect.top() + 18.0, &t!("build-setting-collab-role-caps"));
            for (i, role) in ROLES.iter().enumerate() {
                if item(ui, rect.top() + 46.0 + 32.0 * i as f32, role, v.roles.iter().any(|r| r == role), ("role-filter", i)) { toggle = Some((true, role.to_string())); }
            }
            ui.painter().line_segment([pos2(rect.left(), rect.top() + 162.0), pos2(rect.right(), rect.top() + 162.0)], egui::Stroke::new(1.0, color(ui, Role::FormSwitchOff)));
            caps(ui, rect.top() + 181.0, &t!("build-setting-collab-status-caps"));
            for (i, status) in STATUSES.iter().enumerate() {
                if item(ui, rect.top() + 209.0 + 32.0 * i as f32, status, v.statuses.iter().any(|s| s == status), ("status-filter", i)) { toggle = Some((false, status.to_string())); }
            }
            ui.painter().line_segment([pos2(rect.left(), rect.top() + 261.0), pos2(rect.right(), rect.top() + 261.0)], egui::Stroke::new(1.0, color(ui, Role::FormSwitchOff)));
            let r = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 267.0), vec2(rect.width() - 10.0, 30.0));
            let resp = ui.interact(r, ui.id().with("clear-filters"), Sense::click());
            if resp.hovered() { ui.painter().rect_filled(r, 6, color(ui, Role::FormHover)); }
            k::glyph(ui, pos2(rect.left() + 20.0, r.center().y), icon::X, 13.0, color(ui, Role::FormTextMuted));
            k::text_at(ui, rect.left() + 38.0, r.center().y, &t!("build-setting-collab-clear-all-filters"), k::regular(k::BODY), color(ui, Role::FormText));
            clear = resp.clicked();
        });
        if let Some((role, value)) = toggle {
            let list = if role { &mut v.roles } else { &mut v.statuses };
            if let Some(i) = list.iter().position(|x| *x == value) { list.remove(i); } else { list.push(value); }
        } else if clear { v.roles.clear(); v.statuses.clear(); }
        else if !still && !filter_response.clicked() { v.filter_menu = false; }
    }
    bottom
}

fn invite_row(p: &mut Project, ui: &mut Ui, v: &mut View, row: Rect) {
    let cancel = Rect::from_min_max(pos2(row.right() - 76.0, row.top()), row.max);
    let confirm = Rect::from_min_max(pos2(cancel.left() - 110.0, row.top()), pos2(cancel.left() - 9.0, row.bottom()));
    let input = Rect::from_min_max(row.min, pos2(confirm.left() - 8.0, row.bottom()));
    let id = egui::Id::new("collab-invite-emails");
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    ui.painter().rect(input, 6, color(ui, Role::BuildSettingCollabInputFill), egui::Stroke::new(1.0, color(ui, if focused { Role::BuildSettingCollabFocus } else { Role::FormFieldEdge })), egui::StrokeKind::Inside);
    let mut x = input.left();
    let mut remove = None;
    for (i, chip) in v.chips.iter().enumerate() {
        let r = k::pill(ui, pos2(x + 6.0, input.center().y), true, &format!("{chip}    "), k::regular(13.0), color(ui, Role::FormPill), color(ui, Role::FormText), 22.0, 8.0);
        let xr = Rect::from_center_size(pos2(r.right() - 12.0, r.center().y), vec2(14.0, 14.0));
        k::glyph(ui, xr.center(), icon::X, 11.0, color(ui, Role::FormTextMuted));
        if ui.interact(xr, ui.id().with(("chip-x", i)), Sense::click()).clicked() { remove = Some(i); }
        x = r.right();
    }
    if let Some(i) = remove { v.chips.remove(i); }
    let field = Rect::from_min_max(pos2(x + 8.0, input.top() + 1.0), pos2(input.right() - 6.0, input.bottom() - 1.0));
    let mut draft = v.draft.clone();
    let hint = if v.chips.is_empty() { t!("build-setting-collab-enter-one-or-more-emails") } else { String::new() };
    let response = ui.put(field, egui::TextEdit::singleline(&mut draft).frame(false).font(k::regular(k::BODY)).text_color(color(ui, Role::FormText)).id(id)
        .hint_text(egui::RichText::new(hint).color(color(ui, Role::FormTextMuted)).size(k::BODY)).vertical_align(egui::Align::Center));
    let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let separators = draft.contains(',') || draft.contains(' ') || draft.contains(';');
    if enter || separators {
        let mut rest = vec![];
        for part in draft.split([',', ' ', ';']).map(str::trim).filter(|s| !s.is_empty()) {
            if valid_email(part) && !v.chips.iter().any(|c| c.eq_ignore_ascii_case(part)) { v.chips.push(part.to_lowercase()); } else if !valid_email(part) { rest.push(part.to_string()); }
        }
        draft = rest.join(" ");
        if enter { ui.ctx().memory_mut(|m| m.request_focus(id)); }
    }
    if ui.input(|i| i.key_pressed(egui::Key::Backspace)) && focused && v.draft.is_empty() && draft.is_empty() { v.chips.pop(); }
    v.draft = draft;
    if k::primary(ui, confirm, Some(icon::CHECK), &t!("build-setting-collab-confirm"), !v.chips.is_empty(), "confirm-invite").clicked() {
        let chips = std::mem::take(&mut v.chips);
        invite(p, &chips, "Editor");
        v.adding = false;
    }
    if k::secondary(ui, cancel, &t!("cancel"), "cancel-invite").clicked() || (focused && ui.input(|i| i.key_pressed(egui::Key::Escape))) {
        v.adding = false;
        v.chips.clear();
        v.draft.clear();
    }
}

#[allow(dead_code)]
fn unused(_: Pos2) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_chips_accept_addresses_only() {
        assert!(valid_email("test@example.invalid"));
        assert!(!valid_email("pas-un-email"));
        assert!(!valid_email("a@b"));
        assert!(!valid_email("a b@c.d"));
        assert!(!valid_email("@c.d"));
    }

    #[test]
    fn invited_users_are_saved_pending_and_read_back() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert_eq!(invite(&mut p, &["Test@Example.invalid".into(), "test@example.invalid".into(), "nope".into()], "Editor"), 1);
        let json = crate::core::model::project_to_json(&p);
        let back = crate::core::model::project_from_json(&json).unwrap();
        let m = members(&back);
        assert_eq!(m.len(), 2);
        assert_eq!((m[1].email.as_str(), m[1].role.as_str(), m[1].status.as_str()), ("test@example.invalid", "Editor", "Pending"));
        assert_eq!(visible(&m, "", &["Editor".into()], &[], 0).len(), 1);
        assert_eq!(visible(&m, "", &[], &["Active".into()], 0).len(), 1);
        assert_eq!(visible(&m, "zZZ", &[], &[], 0).len(), 0);
        assert_eq!(visible(&m[..1], "", &["Editor".into()], &[], 0).len(), 0);
        let sorted = visible(&m, "", &[], &[], -1);
        assert!(sorted[0].name.to_lowercase() >= sorted[1].name.to_lowercase());
    }

    #[test]
    fn plan_sharing_and_read_only_switches_are_project_settings() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        setting::collab::PLAN_SHARING.set(&mut p, "Restricted Team Project");
        setting::collab::HIDE_DUPLICATE.set(&mut p, true);
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        assert_eq!(setting::collab::PLAN_SHARING.or(&back, ""), "Restricted Team Project");
        assert_eq!(setting::collab::HIDE_DUPLICATE.or(&back, ""), "true");
        assert_eq!(PLANS.iter().map(|p| p.0).collect::<Vec<_>>(), ["Team Project", "Restricted Team Project", "Personal Project"]);
    }
}
