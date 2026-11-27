//! PROJECT SETUP > Collaboration as FlutterFlow Studio 7.2.44 lays it out
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/01-collaboration, 1600×1000): "Plan Sharing
//! Settings" and "Read-Only Access" side by side, then "Access control and activity" with the "Project-level access"
//! table (search, role and status filter, "Add users" row of e-mail chips, sort by user) and "Branch-level access".
//!
//! Everything is kept with the project (`collab.*` settings); FullApp sends nothing: an invited address is listed as
//! "Pending" with its role, and the copied URL is the project file's.
use crate::core::model::Project;
use crate::core::project_setting as setting;
use fullapp_ui::control::{self as k, icon};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Ui};

pub const PLANS: [(&str, &str, &str); 3] = [
    ("Team Project", "Growth Plan", "A project associated with your team.\n\nVisible to all team members."),
    ("Restricted Team Project", "Growth Plan", "A project associated with your team, but only visible to you, the team owner, and team members added directly to the project."),
    ("Personal Project", "Free Plan", "A project owned by you and not shared with your team. Only you and the users you add directly can open it."),
];
pub const ROLES: [&str; 4] = ["Owner", "Manager", "Editor", "Read only"];
pub const STATUSES: [&str; 2] = ["Active", "Pending"];
const PLAN_TIP: &str = "Whether to share the project with your team members.\n\nSee the dropdown values for specific information on who will have access to the project.";
const USERS_TIP: &str = "Only the project owner, team owner, or managers can invite users.";
const BRANCH_TIP: &str = "Read-only users in this project have read-only access on all branches.";
const INVITE: &str = "Invite people by email. Anyone not on FlutterFlow yet gets an invite, and people outside the team join as read-only.";

/// A user of the table: name, e-mail, role, status, and its row in `collab.people` (None: the owner).
#[derive(Clone, Debug, PartialEq)]
pub struct Member { pub name: String, pub email: String, pub role: String, pub status: String, pub row: Option<usize> }

/// A valid e-mail address as the original's chip input accepts it: one "@", a dotted domain, no spaces.
pub fn valid_email(s: &str) -> bool {
    let s = s.trim();
    match s.split_once('@') {
        Some((name, domain)) => !name.is_empty() && !domain.contains('@') && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.') && !s.contains(char::is_whitespace),
        None => false,
    }
}

/// The owner (this computer's account: its name, its git e-mail when there is one) and the invited users.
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
    }).unwrap_or_else(|| "You".into())
}

fn owner_email() -> String {
    static EMAIL: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    EMAIL.get_or_init(|| std::process::Command::new("git").args(["config", "--global", "user.email"]).output().ok()
        .and_then(|o| String::from_utf8(o.stdout).ok()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Saved on this computer".into())).clone()
}

/// The users shown: the search (name or e-mail), the role and status filters, the sort (1 A→Z, -1 Z→A).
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

/// Invites the chips' addresses (new ones only) as pending users with the role chosen.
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
    k::titled_page(ui, "collaboration", "Collaboration", "Manage who has access to this project.", &[(icon::BOOK_OPEN, "Docs", "https://docs.flutterflow.io/collaboration")], |ui, card, x0| content(app, ui, card, x0));
    k::toasts(ui.ctx());
}

fn content(app: &mut crate::studio::FlowApp, ui: &mut Ui, card: Rect, x0: f32) {
    let ctx = ui.ctx().clone();
    let mut v: View = k::get(&ctx, "collab-view");
    let top = ui.cursor().min.y + 18.5;
    // The cards end 29 short of the card's right edge (1561 in a card to 1590).
    let w = card.right() - 28.0 - x0;
    let p = app.editor.project.scope();

    // ---- the two cards
    let card_w = (w - 16.0) / 2.0;
    let left = Rect::from_min_size(pos2(x0, top), vec2(card_w, 205.0));
    let right = Rect::from_min_size(pos2(x0 + card_w + 16.0, top), vec2(card_w, 205.0));
    k::filled_card(ui, left);
    k::filled_card(ui, right);
    let title_y = top + 33.0;
    let t = k::text_at(ui, left.left() + 17.0, title_y, "Plan Sharing Settings", k::semibold(15.0), k::TEXT);
    k::info(ui, pos2(t.right() + 13.0, title_y), "plan-sharing", PLAN_TIP);
    // "Choose whether to share this project with some or all team members in your plan." ("team members": a link).
    {
        let mut job = egui::text::LayoutJob::default();
        let fmt = |c: Color32| egui::TextFormat { font_id: k::regular(14.0), color: c, line_height: Some(20.0), ..Default::default() };
        job.append("Choose whether to share this project with some or all ", 0.0, fmt(k::MUTED));
        job.append("team members", 0.0, fmt(k::LINK));
        job.append(" in your plan.", 0.0, fmt(k::MUTED));
        job.wrap.max_width = card_w - 34.0;
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(pos2(left.left() + 17.0, top + 54.0), galley, k::TEXT);
    }
    let plan = setting::collab::PLAN_SHARING.get(p);
    let select = Rect::from_min_max(pos2(left.left() + 17.0, top + 106.0), pos2(left.right() - 17.0, top + 138.0));
    let select_response = ui.interact(select, ui.id().with("plan-select"), Sense::click());
    k::outlined(ui, select, false, k::FIELD_BORDER);
    k::text_at(ui, select.left() + 11.0, select.center().y, &plan, k::regular(k::BODY), k::TEXT);
    let badge = PLANS.iter().find(|(name, _, _)| *name == plan).map(|(_, b, _)| *b).unwrap_or("Growth Plan");
    k::pill(ui, pos2(select.right() - 31.0 - k::width(ui, badge, k::semibold(12.0)) / 2.0 - 9.0, select.center().y), false, badge, k::semibold(12.0), k::PILL, k::MUTED, 22.0, 9.0);
    k::glyph(ui, pos2(select.right() - 16.0, select.center().y), icon::CHEVRON_DOWN, 13.0, k::TEXT);
    if select_response.clicked() { v.plan_menu = !v.plan_menu; v.filter_menu = false; }

    let t = k::text_at(ui, right.left() + 17.0, title_y, "Read-Only Access", k::semibold(15.0), k::TEXT);
    let _ = t;
    let copy = Rect::from_center_size(pos2(right.right() - 33.0, title_y), vec2(32.0, 32.0));
    let copy_response = ui.interact(copy, ui.id().with("copy-url"), Sense::click());
    if copy_response.hovered() { k::outlined(ui, copy, false, k::FIELD_BORDER); }
    k::glyph(ui, copy.center(), icon::COPY, 14.0, k::MUTED);
    k::hover_tip(ui, &copy_response, "Copy URL");
    if copy_response.clicked() {
        let url = match &app.editor.path {
            Some(path) => format!("file://{}", path.display()),
            None => format!("file://{}.json", p.name),
        };
        ctx.copy_text(url);
        k::show_toast(&ctx, "URL copied to clipboard.");
    }
    k::text_block(ui, right.left() + 17.0, top + 54.0, card_w - 34.0, "Change the read access settings on the project so that all FlutterFlow users can view it. Make sure you don't have keys or sensitive information before sharing. You can also optionally expose the option to clone it.", 14.0, k::MUTED, 20.0);
    for (i, (key, label)) in [(setting::collab::PUBLIC_READ, "Give all FlutterFlow users Read-Only access"), (setting::collab::HIDE_DUPLICATE, "Hide duplicate project button for Read-Only users")].into_iter().enumerate() {
        let mut on = key.on(p);
        if k::switch_row_gap(ui, right.left() + 17.0, top + 140.0 + 32.0 * i as f32, &mut on, label, k::BODY, k::TEXT, 40.0) {
            key.set(p, on);
        }
    }

    // ---- Access control and activity
    let heading_y = top + 247.0;
    k::text_at(ui, x0, heading_y, "Access control and activity", k::semibold(15.0), k::TEXT);
    let tabs_y = top + 283.0;
    let names = ["Project-level access", "Branch-level access"];
    let mut x = x0 + 12.0;
    for (i, name) in names.iter().enumerate() {
        let on = v.tab == i;
        let font = if on { k::semibold(k::BODY) } else { k::regular(k::BODY) };
        let r = k::text_at(ui, x, tabs_y, name, font, if on { k::TEXT } else { k::MUTED });
        let mut hit = r.expand2(vec2(0.0, 10.0));
        if i == 1 { k::info(ui, pos2(r.right() + 11.0, tabs_y), "branch-level", BRANCH_TIP); hit.max.x += 18.0; }
        if on { ui.painter().line_segment([pos2(r.left(), tabs_y + 20.0), pos2(hit.right(), tabs_y + 20.0)], egui::Stroke::new(2.0, k::ACCENT)); }
        if ui.interact(Rect::from_min_max(hit.min, pos2(r.right(), hit.max.y)), ui.id().with(("tab", i)), Sense::click()).clicked() { v.tab = i; }
        x = hit.right() + 23.0;
    }
    ui.painter().line_segment([pos2(x0, tabs_y + 21.5), pos2(x0 + w, tabs_y + 21.5)], egui::Stroke::new(1.0, k::RULE));
    let block = top + 329.0;

    let bottom = if v.tab == 1 { branches(p, ui, x0, block, w) } else { users(p, ui, &mut v, x0, block, w) };
    ui.allocate_rect(Rect::from_min_max(pos2(x0, ui.cursor().min.y), pos2(x0 + w, bottom + 24.0)), Sense::hover());

    // ---- popups
    if v.plan_menu {
        let rect = Rect::from_min_size(pos2(select.left(), select.bottom() + 5.0), vec2(select.width(), 104.0));
        let mut chosen = None;
        let still = k::popup(&ctx, egui::Id::new("collab-plan-menu"), rect, |ui, rect| {
            for (i, (name, badge, tip)) in PLANS.iter().enumerate() {
                let row = Rect::from_min_size(pos2(rect.left() + 4.0, rect.top() + 4.0 + 32.0 * i as f32), vec2(rect.width() - 8.0, 32.0));
                let response = ui.interact(row, ui.id().with(("plan", i)), Sense::click());
                if response.hovered() || (plan == *name && !ui.rect_contains_pointer(rect)) { ui.painter().rect_filled(row, 6, k::MENU_HIGHLIGHT); }
                k::text_at(ui, row.left() + 9.0, row.center().y, name, k::regular(k::BODY), k::TEXT);
                let bw = k::width(ui, badge, k::semibold(12.0)) + 18.0;
                k::pill(ui, pos2(row.right() - 32.0 - bw / 2.0, row.center().y), false, badge, k::semibold(12.0), k::PILL, k::MUTED, 22.0, 9.0);
                k::info(ui, pos2(row.right() - 16.0, row.center().y), ("plan-option", i), tip);
                if response.clicked() { chosen = Some(*name); }
            }
        });
        if let Some(name) = chosen { setting::collab::PLAN_SHARING.set(p, name); v.plan_menu = false; }
        else if !still && !select_response.clicked() { v.plan_menu = false; }
    }
    k::set(&ctx, "collab-view", v);
}

/// "Branch-level access": the project's branches (`collab.snapshots`, made from the bottom bar's branch menu), or the
/// original's empty card.
fn branches(p: &Project, ui: &mut Ui, x0: f32, top: f32, w: f32) -> f32 {
    let names: Vec<String> = crate::setting::project_setup::collab::branch::branch_names(p);
    if names.is_empty() {
        let rect = Rect::from_min_size(pos2(x0, top), vec2(w, 77.0));
        k::filled_card(ui, rect);
        k::text_at(ui, x0 + 17.0, top + 27.0, "No branches yet.", k::regular(14.0), k::TEXT);
        k::text_at(ui, x0 + 17.0, top + 51.0, "Create one from the branch menu in the bottom bar.", k::regular(14.0), k::MUTED);
        return rect.bottom();
    }
    let current = setting::collab::CURRENT_BRANCH.get(p);
    let h = 37.0 + 53.0 * names.len() as f32;
    let rect = Rect::from_min_size(pos2(x0, top), vec2(w, h));
    k::filled_card(ui, rect);
    let header = top + 18.0;
    k::text_at(ui, x0 + 17.0, header, "Branch", k::semibold(13.0), k::MUTED);
    k::text_at(ui, x0 + (w * 0.4826).round(), header, "Access", k::semibold(13.0), k::MUTED);
    k::text_at(ui, x0 + (w * 0.7162).round(), header, "Status", k::semibold(13.0), k::MUTED);
    for (i, name) in names.iter().enumerate() {
        let row_top = top + 37.0 + 53.0 * i as f32;
        ui.painter().line_segment([pos2(x0, row_top), pos2(x0 + w, row_top)], egui::Stroke::new(1.0, k::RULE));
        let y = row_top + 26.5;
        k::glyph(ui, pos2(x0 + 30.0, y), '\u{e0e2}', 15.0, k::MUTED);
        k::text_at(ui, x0 + 54.0, y, name, k::semibold(14.0), k::TEXT);
        k::text_at(ui, x0 + (w * 0.4826).round(), y, "Read-only users: read-only", k::regular(14.0), k::MUTED);
        let current_branch = *name == current;
        ui.painter().circle_filled(pos2(x0 + (w * 0.7162).round() + 4.0, y), 3.5, if current_branch { k::GREEN } else { k::MUTED });
        k::text_at(ui, x0 + (w * 0.7162).round() + 16.0, y, if current_branch { "Current" } else { "Saved" }, k::regular(14.0), k::TEXT);
    }
    rect.bottom()
}

fn users(p: &mut Project, ui: &mut Ui, v: &mut View, x0: f32, top: f32, w: f32) -> f32 {
    let ctx = ui.ctx().clone();
    let all = members(p);
    let shown = visible(&all, &v.query, &v.roles, &v.statuses, v.sort);
    let filtered = !v.query.trim().is_empty() || !v.roles.is_empty() || !v.statuses.is_empty();
    let right_edge = x0 + w - 17.0;
    // The card goes under everything: its height is known once the rows are counted.
    let card_slot = ui.painter().add(egui::Shape::Noop);
    let title_y = top + 28.0;
    let t = k::text_at(ui, x0 + 17.0, title_y, "Users with access", k::semibold(15.0), k::TEXT);
    let count = if filtered { format!("{} of {}", shown.len(), all.len()) } else { all.len().to_string() };
    let header_bottom;
    let desc_x = x0 + 17.0;
    // Search, filter and "Add users": beside the title and its text, or above the e-mail row while adding.
    let (search, filter, add) = if v.adding {
        let filter = Rect::from_min_size(pos2(right_edge - 32.0, top + 24.0), vec2(32.0, 32.0));
        (Rect::from_min_max(pos2(filter.left() - 288.0, top + 24.0), pos2(filter.left() - 9.0, top + 56.0)), filter, None)
    } else {
        let add = Rect::from_min_size(pos2(right_edge - 115.0, top + 34.0), vec2(115.0, 32.0));
        let filter = Rect::from_min_size(pos2(add.left() - 40.0, top + 34.0), vec2(32.0, 32.0));
        (Rect::from_min_max(pos2(filter.left() - 288.0, top + 34.0), pos2(filter.left() - 8.0, top + 66.0)), filter, Some(add))
    };
    let desc_w = search.left() - 16.0 - desc_x;
    let desc_lines = k::lines(ui, desc_w, INVITE, 14.0).max(1) as f32;
    let email_row = Rect::from_min_size(pos2(x0 + 17.0, top + 44.0 + 20.0 * desc_lines + 15.0), vec2(right_edge - x0 - 17.0, 32.0));
    header_bottom = if v.adding { email_row.bottom() + 13.0 } else { top + 44.0 + 20.0 * desc_lines + 16.0 };
    let empty = shown.is_empty();
    let bottom = header_bottom + 37.0 + if empty { 69.0 } else { 53.0 * shown.len() as f32 };
    let card = Rect::from_min_max(pos2(x0, top), pos2(x0 + w, bottom));
    ui.painter().set(card_slot, egui::epaint::RectShape::new(card, 10, k::CARD, egui::Stroke::new(1.0, k::CHIP_BORDER), egui::StrokeKind::Inside));
    let _ = t;
    let pill = k::pill(ui, pos2(t.right() + 9.0, title_y), true, &count, k::semibold(12.0), k::PILL, k::MUTED, 20.0, if filtered { 8.0 } else { 7.0 });
    k::info(ui, pos2(pill.right() + 14.0, title_y), "users-with-access", USERS_TIP);
    k::text_block(ui, desc_x, top + 44.0, desc_w, INVITE, 14.0, k::MUTED, 20.0);

    // Search users.
    let search_id = ui.id().with("search-users");
    let search_focused = ui.ctx().memory(|m| m.has_focus(search_id));
    k::outlined(ui, search, false, if search_focused { Color32::from_rgb(0x60, 0x55, 0xEF) } else { Color32::from_rgb(0x2E, 0x32, 0x3A) });
    k::glyph(ui, pos2(search.left() + 16.0, search.center().y), icon::SEARCH, 13.0, k::MUTED);
    let field = Rect::from_min_max(pos2(search.left() + 27.0, search.top() + 1.0), pos2(search.right() - 28.0, search.bottom() - 1.0));
    let mut query = v.query.clone();
    if !query.is_empty() {
        let clear = Rect::from_center_size(pos2(search.right() - 20.0, search.center().y), vec2(20.0, 20.0));
        k::glyph(ui, clear.center(), icon::X, 13.0, k::MUTED);
        if ui.interact(clear, ui.id().with("clear-search"), Sense::click()).clicked() { query.clear(); }
    }
    let response = ui.put(field, egui::TextEdit::singleline(&mut query).frame(false).font(k::regular(k::BODY)).text_color(k::TEXT)
        .hint_text(egui::RichText::new("Search users").color(k::MUTED).size(k::BODY)).vertical_align(egui::Align::Center).id(search_id));
    let _ = response;
    v.query = query;

    // Filter by role and status.
    let filter_response = ui.interact(filter, ui.id().with("filter"), Sense::click());
    k::outlined(ui, filter, filter_response.hovered(), k::FIELD_BORDER);
    k::glyph(ui, filter.center(), icon::SLIDERS, 14.0, k::TEXT);
    let active = v.roles.len() + v.statuses.len();
    if active > 0 {
        let c = pos2(filter.right() - 3.0, filter.top() + 3.0);
        ui.painter().circle_filled(c, 6.5, k::ACCENT);
        ui.painter().text(c, Align2::CENTER_CENTER, active.to_string(), k::semibold(9.0), Color32::WHITE);
    }
    if !v.filter_menu { k::hover_tip(ui, &filter_response, "Filter by role and status"); }
    if filter_response.clicked() { v.filter_menu = !v.filter_menu; v.plan_menu = false; }

    if let Some(add) = add {
        if k::primary(ui, add, Some(icon::USER_PLUS), "Add users", true, "add-users").clicked() {
            v.adding = true;
            v.draft.clear();
            v.chips.clear();
            ctx.memory_mut(|m| m.request_focus(egui::Id::new("collab-invite-emails")));
        }
    } else {
        invite_row(p, ui, v, email_row);
    }

    // The table.
    ui.painter().line_segment([pos2(x0, header_bottom), pos2(x0 + w, header_bottom)], egui::Stroke::new(1.0, k::RULE));
    let header_y = header_bottom + 18.5;
    let role_x = x0 + (w * 0.4826).round();
    let status_x = x0 + (w * 0.7162).round();
    {
        let sort_slot = ui.painter().add(egui::Shape::Noop);
        let user = k::text_at(ui, x0 + 17.0, header_y, "User", k::regular(k::BODY), if v.sort != 0 { k::TEXT } else { k::MUTED });
        let arrow = match v.sort { 1 => icon::ARROW_UP, -1 => icon::ARROW_DOWN, _ => icon::ARROW_UP_DOWN };
        let a = k::glyph(ui, pos2(user.right() + 11.0, header_y), arrow, 12.0, if v.sort != 0 { k::TEXT } else { k::MUTED });
        let hit = user.union(a).expand2(vec2(8.0, 6.0));
        let response = ui.interact(hit, ui.id().with("sort-user"), Sense::click());
        if response.hovered() || v.sort != 0 {
            ui.painter().set(sort_slot, egui::epaint::RectShape::filled(hit, 6, k::MENU_HIGHLIGHT));
        }
        if response.clicked() { v.sort = match v.sort { 0 => 1, 1 => -1, _ => 0 }; }
    }
    k::text_at(ui, role_x, header_y, "Role", k::regular(k::BODY), k::MUTED);
    k::text_at(ui, status_x, header_y, "Status", k::regular(k::BODY), k::MUTED);
    let rows_top = header_bottom + 37.0;
    ui.painter().line_segment([pos2(x0, rows_top), pos2(x0 + w, rows_top)], egui::Stroke::new(1.0, k::RULE));
    if empty {
        ui.painter().text(pos2(x0 + w / 2.0, rows_top + 35.0), Align2::CENTER_CENTER, "No users match your search or filters.", k::regular(14.0), k::MUTED);
    }
    let mut remove = None;
    let mut set_role = None;
    for (i, m) in shown.iter().enumerate() {
        let y = rows_top + 26.5 + 53.0 * i as f32;
        if i > 0 { ui.painter().line_segment([pos2(x0, y - 26.5), pos2(x0 + w, y - 26.5)], egui::Stroke::new(1.0, k::RULE)); }
        let avatar = pos2(x0 + 31.0, y);
        ui.painter().circle_filled(avatar, 13.0, Color32::from_rgb(0x0F, 0x10, 0x11));
        ui.painter().text(avatar, Align2::CENTER_CENTER, initials(&m.name), egui::FontId::new(11.5, egui::FontFamily::Name("storyboard-bold".into())), Color32::WHITE);
        k::text_at(ui, x0 + 55.0, y - 8.5, &m.name, k::semibold(k::BODY), k::TEXT);
        k::text_at(ui, x0 + 55.0, y + 10.5, &m.email, k::regular(12.5), k::MUTED);
        let role = k::pill(ui, pos2(role_x - 1.0, y), true, &m.role, k::semibold(12.5), k::PILL, k::TEXT, 22.0, 9.0);
        if let Some(row) = m.row {
            let response = ui.interact(role, ui.id().with(("role", row)), Sense::click());
            if response.clicked() { v.role_menu = if v.role_menu == Some(row) { None } else { Some(row) }; }
            if v.role_menu == Some(row) {
                let rect = Rect::from_min_size(pos2(role.left(), role.bottom() + 4.0), vec2(170.0, 4.0 + 32.0 * 4.0 + 4.0));
                let still = k::popup(&ctx, egui::Id::new(("collab-role-menu", row)), rect, |ui, rect| {
                    for (j, label) in ["Manager", "Editor", "Read only", "Remove"].iter().enumerate() {
                        let r = Rect::from_min_size(pos2(rect.left() + 4.0, rect.top() + 4.0 + 32.0 * j as f32), vec2(rect.width() - 8.0, 32.0));
                        let resp = ui.interact(r, ui.id().with(("role-option", j)), Sense::click());
                        if resp.hovered() { ui.painter().rect_filled(r, 6, k::MENU_HIGHLIGHT); }
                        k::text_at(ui, r.left() + 10.0, r.center().y, label, k::regular(14.0), if j == 3 { k::ERROR_TEXT } else { k::TEXT });
                        if *label == m.role { k::glyph(ui, pos2(r.right() - 14.0, r.center().y), icon::CHECK, 13.0, k::TEXT); }
                        if resp.clicked() { if j == 3 { remove = Some(row); } else { set_role = Some((row, label.to_string())); } }
                    }
                });
                if !still && !response.clicked() { v.role_menu = None; }
            }
        }
        ui.painter().circle_filled(pos2(status_x + 4.0, y), 3.5, if m.status == "Active" { k::GREEN } else { k::AMBER });
        k::text_at(ui, status_x + 16.0, y, &m.status, k::regular(k::BODY), k::TEXT);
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
            let caps = |ui: &Ui, y: f32, s: &str| { k::text_at(ui, rect.left() + 12.0, y, s, k::semibold(11.0), k::MUTED); };
            let item = |ui: &mut Ui, y: f32, label: &str, on: bool, id: (&str, usize)| {
                let r = Rect::from_min_size(pos2(rect.left() + 5.0, y - 15.0), vec2(rect.width() - 10.0, 30.0));
                let resp = ui.interact(r, ui.id().with(id), Sense::click());
                if resp.hovered() { ui.painter().rect_filled(r, 6, k::MENU_HIGHLIGHT); }
                k::paint_checkbox(ui, Rect::from_center_size(pos2(rect.left() + 20.0, y), vec2(14.0, 14.0)), on);
                k::text_at(ui, rect.left() + 38.0, y, label, k::regular(k::BODY), k::TEXT);
                resp.clicked()
            };
            caps(ui, rect.top() + 18.0, "ROLE");
            for (i, role) in ROLES.iter().enumerate() {
                if item(ui, rect.top() + 46.0 + 32.0 * i as f32, role, v.roles.iter().any(|r| r == role), ("role-filter", i)) { toggle = Some((true, role.to_string())); }
            }
            ui.painter().line_segment([pos2(rect.left(), rect.top() + 162.0), pos2(rect.right(), rect.top() + 162.0)], egui::Stroke::new(1.0, k::SWITCH_OFF));
            caps(ui, rect.top() + 181.0, "STATUS");
            for (i, status) in STATUSES.iter().enumerate() {
                if item(ui, rect.top() + 209.0 + 32.0 * i as f32, status, v.statuses.iter().any(|s| s == status), ("status-filter", i)) { toggle = Some((false, status.to_string())); }
            }
            ui.painter().line_segment([pos2(rect.left(), rect.top() + 261.0), pos2(rect.right(), rect.top() + 261.0)], egui::Stroke::new(1.0, k::SWITCH_OFF));
            let r = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 267.0), vec2(rect.width() - 10.0, 30.0));
            let resp = ui.interact(r, ui.id().with("clear-filters"), Sense::click());
            if resp.hovered() { ui.painter().rect_filled(r, 6, k::MENU_HIGHLIGHT); }
            k::glyph(ui, pos2(rect.left() + 20.0, r.center().y), icon::X, 13.0, k::MUTED);
            k::text_at(ui, rect.left() + 38.0, r.center().y, "Clear all filters", k::regular(k::BODY), k::TEXT);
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

/// The "Add users" row: e-mail chips in a focused field, "Confirm" (enabled once a chip is there) and "Cancel".
/// Enter, a comma or a space turns a valid address into a chip; an invalid one stays as typed.
fn invite_row(p: &mut Project, ui: &mut Ui, v: &mut View, row: Rect) {
    let cancel = Rect::from_min_max(pos2(row.right() - 76.0, row.top()), row.max);
    let confirm = Rect::from_min_max(pos2(cancel.left() - 110.0, row.top()), pos2(cancel.left() - 9.0, row.bottom()));
    let input = Rect::from_min_max(row.min, pos2(confirm.left() - 8.0, row.bottom()));
    let id = egui::Id::new("collab-invite-emails");
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    ui.painter().rect(input, 6, Color32::from_rgb(0x12, 0x13, 0x15), egui::Stroke::new(1.0, if focused { Color32::from_rgb(0x60, 0x55, 0xEF) } else { k::FIELD_BORDER }), egui::StrokeKind::Inside);
    let mut x = input.left();
    let mut remove = None;
    for (i, chip) in v.chips.iter().enumerate() {
        let r = k::pill(ui, pos2(x + 6.0, input.center().y), true, &format!("{chip}    "), k::regular(13.0), k::PILL, k::TEXT, 22.0, 8.0);
        let xr = Rect::from_center_size(pos2(r.right() - 12.0, r.center().y), vec2(14.0, 14.0));
        k::glyph(ui, xr.center(), icon::X, 11.0, k::MUTED);
        if ui.interact(xr, ui.id().with(("chip-x", i)), Sense::click()).clicked() { remove = Some(i); }
        x = r.right();
    }
    if let Some(i) = remove { v.chips.remove(i); }
    let field = Rect::from_min_max(pos2(x + 8.0, input.top() + 1.0), pos2(input.right() - 6.0, input.bottom() - 1.0));
    let mut draft = v.draft.clone();
    let hint = if v.chips.is_empty() { "Enter one or more emails..." } else { "" };
    let response = ui.put(field, egui::TextEdit::singleline(&mut draft).frame(false).font(k::regular(k::BODY)).text_color(k::TEXT).id(id)
        .hint_text(egui::RichText::new(hint).color(k::MUTED).size(k::BODY)).vertical_align(egui::Align::Center));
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
    if k::primary(ui, confirm, Some(icon::CHECK), "Confirm", !v.chips.is_empty(), "confirm-invite").clicked() {
        let chips = std::mem::take(&mut v.chips);
        invite(p, &chips, "Editor");
        v.adding = false;
    }
    if k::secondary(ui, cancel, "Cancel", "cancel-invite").clicked() || (focused && ui.input(|i| i.key_pressed(egui::Key::Escape))) {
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
        // The filters and the search, as the original's "0 of 1".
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
