use super::*;
use egui::{pos2, Color32, Layout, RichText};
use crate::dashboard::tr;
use fullapp_i18n::t;
use fullapp_theme::Role;

const CATEGORIES: [&str; 9] = [
    "Business",
    "E-Commerce",
    "AI & Chat",
    "Dashboard & CRM",
    "Food & Delivery",
    "Health & Fitness",
    "Social",
    "Calendar",
    "Education",
];
const FACETS: [(&str, &str); 6] = [
    ("build-marketplace-facet-pub-package", "PUB_PACKAGE"),
    ("build-marketplace-facet-animation", "ANIMATION"),
    ("build-marketplace-facet-firestore", "FIRESTORE"),
    ("build-marketplace-facet-auth", "AUTH"),
    ("build-marketplace-facet-api", "API"),
    ("build-marketplace-free", "FREE"),
];

fn section_title(section: &str) -> String {
    match section {
        "Starter apps" => t!("build-marketplace-starter-apps"),
        "Premium templates" => t!("build-marketplace-premium-templates"),
        "Free templates" => t!("build-marketplace-free-templates"),
        "Featured" => t!("build-marketplace-featured"),
        other => other.to_owned(),
    }
}

pub(super) enum Destination {
    Stay,
    Item(usize),
    Personal,
}

fn has_feature(item: &Listing, feature: &str) -> bool {
    feature.is_empty()
        || (feature == "FREE" && item.available)
        || item
            .features
            .iter()
            .chain(&item.services)
            .any(|s| s == feature)
}

fn in_section(item: &Listing, section: &str) -> bool {
    match section {
        "" | "All" => true,
        "Featured" => item.featured,
        "Starter apps" => item.starter,
        "Premium templates" => item.kind == "SAMPLE_APP" && !item.available,
        "Free templates" => item.available,
        category => category == item.category,
    }
}

fn rail(state: &mut State, ui: &mut Ui, catalog: &Catalog, p: Palette) -> Destination {
    let mut row = |ui: &mut Ui, title: &str, key: &str, badge: String| {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
        if state.section == key || response.hovered() {
            ui.painter().rect_filled(rect, 7, p.selected);
        }
        let icon = match key {
            "" => "explore_outlined",
            "Featured" => "workspace_premium_outlined",
            "Business" => "work_outline",
            "E-Commerce" => "shopping_cart_outlined",
            "AI & Chat" => "chat_bubble_outline",
            "Dashboard & CRM" => "dashboard_outlined",
            "Food & Delivery" => "restaurant",
            "Health & Fitness" => "fitness_center",
            "Social" => "groups_outlined",
            "Calendar" => "calendar_today_outlined",
            "Education" => "school_outlined",
            _ => "open_in_new",
        };
        ui.painter().text(
            rect.left_center() + vec2(13.0, 0.0),
            Align2::CENTER_CENTER,
            crate::render::nav_icons::glyph(icon),
            crate::render::nav_icons::font(14.0),
            p.muted,
        );
        ui.painter().text(
            rect.left_center() + vec2(28.0, 0.0),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(13.5),
            if state.section == key {
                p.text
            } else {
                p.muted
            },
        );
        ui.painter().text(
            rect.right_center() - vec2(8.0, 0.0),
            Align2::RIGHT_CENTER,
            badge,
            FontId::proportional(12.0),
            p.muted,
        );
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
        if response.clicked() {
            state.section = key.into();
            state.page = 0;
        }
    };
    ui.spacing_mut().item_spacing.y = 5.0;
    row(ui, &t!("build-marketplace-for-you"), "", t!("build-marketplace-picked"));
    row(ui, &t!("build-marketplace-featured"), "Featured", String::new());
    ui.add_space(19.0);
    ui.label(RichText::new(t!("build-marketplace-categories-caps")).small().strong().color(p.muted));
    ui.add_space(4.0);
    for category in CATEGORIES {
        let count = catalog
            .listings
            .iter()
            .filter(|i| i.category == category && i.kind == "SAMPLE_APP")
            .count();
        row(ui, category, category, count.to_string());
    }
    ui.add_space(17.0);
    row(ui, &t!("build-marketplace-browse-full"), "All", "›".into());
    if ui.small_button(t!("build-marketplace-my-templates")).clicked() {
        Destination::Personal
    } else {
        Destination::Stay
    }
}

pub(super) fn draw(state: &mut State, ui: &mut Ui, p: Palette, catalog: &Catalog) -> Destination {
    let compact = ui.available_width() < 740.0;
    let margin = if compact { 16 } else { 32 };
    let mut dest = Destination::Stay;
    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(margin,0)).show(ui,|ui| {
        ui.add_space(90.0);
        ui.label(RichText::new(t!("build-dashboard-templates")).font(crate::dashboard::bold(26.0)).color(p.text));
        ui.label(RichText::new(t!("build-marketplace-intro")).color(p.muted));
        ui.add_space(8.0);
        super::update::bar(state,ui,p,Some(&catalog.root),&t!("build-marketplace-update"));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            let width=(ui.available_width()-176.0).clamp(110.0,380.0);
            let response=ui.add_sized([width,32.0], egui::TextEdit::singleline(&mut state.query)
                .margin(egui::Margin{left:34,right:6,top:6,bottom:6}).hint_text(t!("build-marketplace-search-templates")));
            crate::dashboard::paint_glyph(ui,response.rect.left_center()+vec2(18.0,0.0),crate::dashboard::glyph::SEARCH,14.0,p.muted);
            if response.changed(){state.page=0;}
            ui.with_layout(Layout::right_to_left(egui::Align::Center),|ui|{
                for platform in ["Web","Mobile"] {
                    let label=if platform=="Web" {t!("build-marketplace-web")} else {t!("build-marketplace-mobile")};
                    if ui.selectable_label(state.platform==platform,label).clicked(){
                        state.platform=if state.platform==platform {String::new()}else{platform.into()};state.page=0;
                    }
                }
            });
        });
        ui.add_space(14.0);
        if compact { ui.collapsing(t!("build-marketplace-categories-and-collections"),|ui| { dest=rail(state,ui,catalog,p); }); }
        ui.horizontal_top(|ui| {
            if !compact {
                ui.allocate_ui_with_layout(vec2(200.0,0.0),Layout::top_down(egui::Align::Min),|ui|{ui.set_width(200.0);dest=rail(state,ui,catalog,p);});
                ui.add_space(22.0);
            }
            ui.vertical(|ui| {
                let q=state.query.trim().to_lowercase();
                let base:Vec<_>=catalog.listings.iter().enumerate().filter(|(_,i)|{
                    in_section(i,&state.section) && (state.kind.is_empty()||i.kind==state.kind) &&
                    (state.platform.is_empty()||i.platforms.iter().any(|v| match state.platform.as_str(){"Web"=>v=="WEB",_=>v=="ANDROID"||v=="IOS"})) &&
                    (q.is_empty()||i.name.to_lowercase().contains(&q)||i.category.to_lowercase().contains(&q)||i.tags.iter().any(|s|s.to_lowercase().contains(&q)))
                }).collect();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x=6.0;
                    for (label,key) in FACETS {
                        let label=tr(label);
                        let count=base.iter().filter(|(_,i)|has_feature(i,key)).count();
                        let active=state.feature==key;
                        if ui.add(egui::Button::new(RichText::new(format!("{label}  {count}")).size(12.0)).fill(if active {p.selected}else{p.background}).stroke(Stroke::new(1.0,p.border)).corner_radius(14)).clicked() {
                            state.feature=if active {String::new()}else{key.into()};state.page=0;
                        }
                    }
                });
                let hits:Vec<_>=base.into_iter().filter(|(_,i)|has_feature(i,&state.feature)).collect();
                let home=state.section.is_empty() && state.feature.is_empty() && state.query.trim().is_empty() && state.kind.is_empty() && state.platform.is_empty();
                if home {
                    for (section,caption,limit) in [("Starter apps",Some("build-marketplace-free-starter-projects"),5),("Premium templates",Some("build-marketplace-from-the-community"),6),("Free templates",Some("build-marketplace-from-the-community"),6),("Featured",None,8)] {
                        let caption=caption.map(tr).unwrap_or_default();
                        let mut items:Vec<_>=hits.iter().copied().filter(|(_,i)|in_section(i,section)).collect();
                        if section=="Starter apps"{
                            let order=["Meal Planner","Treads.io","FinWallet","FlutterMet","UpHomes"];
                            items.sort_by_key(|(_,i)|order.iter().position(|name|i.name.starts_with(name)).unwrap_or(order.len()));
                        }
                        ui.add_space(13.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(section_title(section)).strong().size(16.0));
                            ui.label(RichText::new(format!("{}   {caption}",items.len())).size(12.0).color(p.muted));
                            ui.with_layout(Layout::right_to_left(egui::Align::Center),|ui|{
                                if ui.add(egui::Button::new(RichText::new(t!("build-marketplace-see-all")).color(p.muted)).frame(false)).clicked(){state.section=section.into();state.page=0;}
                            });
                        });
                        if let Some(i)=cards(ui,p,catalog,items.iter().copied().take(limit)){dest=Destination::Item(i);}
                    }
                } else {
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(t!("build-marketplace-results",count=hits.len().to_string()));
                        egui::ComboBox::from_id_salt("template-type").selected_text(tr(match state.kind.as_str(){"SAMPLE_APP"=>"build-marketplace-apps","LIBRARY"=>"build-marketplace-libraries","TEMPLATE"=>"build-marketplace-pages-components",_=>"build-marketplace-all-types"})).show_ui(ui,|ui|{
                            for (key,label) in [("","build-marketplace-all-types"),("SAMPLE_APP","build-marketplace-apps"),("LIBRARY","build-marketplace-libraries"),("TEMPLATE","build-marketplace-pages-components")] {
                                if ui.selectable_value(&mut state.kind,key.into(),tr(label)).changed(){state.page=0;}
                            }
                        });
                        if ui.small_button(t!("build-marketplace-clear-filters")).clicked(){state.query.clear();state.feature.clear();state.kind.clear();state.platform.clear();state.section="All".into();state.page=0;}
                        let pages=hits.len().div_ceil(PAGE_SIZE);
                        if ui.add_enabled(state.page>0,egui::Button::new("‹")).clicked(){state.page-=1;}
                        ui.label(format!("{} / {}",(state.page+1).min(pages),pages));
                        if ui.add_enabled(state.page+1<pages,egui::Button::new("›")).clicked(){state.page+=1;}
                    });
                    if let Some(i)=cards(ui,p,catalog,hits.into_iter().skip(state.page*PAGE_SIZE).take(PAGE_SIZE)){dest=Destination::Item(i);}
                }
            });
        });
    });
    dest
}

fn cards<'a>(
    ui: &mut Ui,
    p: Palette,
    catalog: &Catalog,
    items: impl Iterator<Item = (usize, &'a Listing)>,
) -> Option<usize> {
    let mut picked = None;
    let width = ui.available_width();
    let cols = (((width + 14.0) / 285.0) as usize).clamp(1, 5);
    let w = ((width - 14.0 * (cols - 1) as f32) / cols as f32).max(100.0);
    for row in items.collect::<Vec<_>>().chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            for &(index, item) in row {
                let cover_height = (w - 10.0) * 0.60;
                let (rect, r) =
                    ui.allocate_exact_size(vec2(w, cover_height + 69.0), Sense::click());
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &item.name)
                });
                if ui.is_rect_visible(rect) {
                    ui.painter().rect(
                        rect,
                        10,
                        p.surface,
                        Stroke::new(1.0, if r.hovered() { p.muted } else { p.border }),
                        StrokeKind::Inside,
                    );
                    let cover = egui::Rect::from_min_size(
                        rect.min + vec2(5.0, 5.0),
                        vec2(w - 10.0, cover_height),
                    );
                    paint_cover(ui, catalog, item, cover);
                    let price = item.price_label();
                    let badge = ui.painter().layout_no_wrap(
                        price,
                        FontId::proportional(12.0),
                        Color32::WHITE,
                    );
                    let pos = cover.right_top() + vec2(-badge.size().x - 14.0, 8.0);
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(pos, badge.size() + vec2(10.0, 5.0)),
                        4,
                        p.get(Role::BuildMarketplaceBadge),
                    );
                    ui.painter()
                        .galley(pos + vec2(5.0, 2.0), badge, Color32::WHITE);
                    let painter = ui
                        .painter()
                        .with_clip_rect(rect.shrink(10.0).intersect(ui.clip_rect()));
                    painter.text(
                        pos2(rect.left() + 12.0, cover.bottom() + 21.0),
                        Align2::LEFT_CENTER,
                        &item.name,
                        crate::dashboard::bold(15.0),
                        p.text,
                    );
                    let mut stats = Vec::new();
                    if let Some(n) = item.objects.get("PAGE") {
                        stats.push(t!("build-marketplace-n-pages", n = n.to_string()));
                    }
                    if let Some(n) = item.objects.get("COMPONENT") {
                        stats.push(t!("build-marketplace-n-components", n = n.to_string()));
                    }
                    if item
                        .services
                        .iter()
                        .any(|s| s == "FIRESTORE" || s.starts_with("FIREBASE_"))
                    {
                        stats.push(t!("build-marketplace-firebase-backend"));
                    }
                    if stats.is_empty() {
                        stats.push(item.kind_label());
                        if !item.category.is_empty() {
                            stats.push(item.category.clone());
                        }
                    }
                    painter.text(
                        pos2(rect.left() + 12.0, cover.bottom() + 43.0),
                        Align2::LEFT_CENTER,
                        stats.join(" · "),
                        FontId::proportional(12.0),
                        p.muted,
                    );
                }
                if r.on_hover_text(&item.name).clicked() {
                    picked = Some(index);
                }
            }
        });
        ui.add_space(5.0);
    }
    picked
}
