use crate::studio::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Ui};
use crate::editor::Editor;
use crate::editor::left::palette::PaletteState;

pub const SECTIONS: [&str; 5] = ["UI Elements", "Bottom Sheets", "Headers", "Card Views", "Content Views"];

const CARD_FILL: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const CARD_EDGE: Color32 = Color32::from_rgb(0x22, 0x25, 0x2B);
const CARD_GAP: f32 = 13.0;
const INK: Color32 = Color32::from_rgb(0x91, 0x9A, 0xA4);
const WHITE: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF8);

fn open_id(section: &str) -> egui::Id { egui::Id::new(("palette_section", "templates", section)) }

pub fn fold_all(ctx: &egui::Context) {
    ctx.data_mut(|d| for (i, s) in SECTIONS.iter().enumerate() { d.insert_temp(open_id(s), i == 0); });
}

fn section_of(item: &crate::marketplace::Item) -> usize {
    let group = item.group.to_lowercase();
    SECTIONS.iter().position(|s| group.contains(&s.to_lowercase()) || group.contains(&s.to_lowercase().trim_end_matches('s').to_string())).unwrap_or(0)
}

pub fn list(palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui, width: f32) {
    let query = palette.query.trim().to_lowercase();
    let (title, _) = ui.allocate_exact_size(vec2(width, 37.0), Sense::hover());
    ui.painter().text(pos2(title.center().x, title.top() + 24.0), Align2::CENTER_CENTER, "FullApp Templates", FontId::new(13.5, egui::FontFamily::Name("storyboard".into())), INK);
    ui.add_space(4.0);
    let catalog = crate::marketplace::cached();
    let mut items: Vec<crate::marketplace::Item> = crate::marketplace::find(&catalog, crate::marketplace::ItemKind::Element, "All", &query);
    items.extend(crate::marketplace::find(&catalog, crate::marketplace::ItemKind::Component, "All", &query));
    for (index, name) in SECTIONS.iter().enumerate() {
        let id = open_id(name);
        let mut open = ui.ctx().data_mut(|d| d.get_temp::<bool>(id)).unwrap_or(index == 0);
        let (row, response) = ui.allocate_exact_size(vec2(width, 37.5), Sense::click());
        let job = egui::text::LayoutJob::single_section(name.to_uppercase(), egui::TextFormat {
            font_id: FontId::new(12.5, egui::FontFamily::Name("storyboard".into())), color: INK, extra_letter_spacing: 0.5, ..Default::default() });
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(pos2(row.left() + 4.0, row.top() + 18.75 - 7.5), galley, INK);
        let chevron = if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
        ui.painter().text(pos2(row.right() - 11.0, row.top() + 18.75), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), INK);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name.to_uppercase()));
        if response.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
        if !open { continue; }
        for item in items.iter().filter(|i| section_of(i) == index) {
            card(editor, ui, item, width);
            ui.add_space(CARD_GAP);
        }
    }
    ui.add_space(8.0);
}

fn card(editor: &mut Editor, ui: &mut Ui, item: &crate::marketplace::Item, width: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 150.0), Sense::click());
    ui.painter().rect(rect, 10, CARD_FILL, Stroke::new(1.0, if response.hovered() { fullapp_ui::control::ACCENT } else { CARD_EDGE }), StrokeKind::Inside);
    ui.painter().text(pos2(rect.left() + 13.0, rect.top() + 18.0), Align2::LEFT_CENTER, &item.name, FontId::new(12.5, egui::FontFamily::Name("storyboard-bold".into())), if response.hovered() { WHITE } else { INK });
    let preview = Rect::from_min_max(pos2(rect.left() + 13.0, rect.top() + 36.0), pos2(rect.right() - 13.0, rect.bottom() - 13.0));
    ui.painter().rect_filled(preview, 6, Color32::from_rgb(0x16, 0x18, 0x1B));
    crate::marketplace::draw_preview(&ui.painter().with_clip_rect(preview.intersect(ui.clip_rect())), preview.shrink(4.0), item, &editor.project.theme, editor.time);
    let response = response.on_hover_text(format!("{}\n{}", item.group, item.description));
    if response.clicked() {
        if let Some(node) = item.node() {
            item.bring_components(editor.project.scope());
            editor.insert_node(node, None);
        }
    }
}
