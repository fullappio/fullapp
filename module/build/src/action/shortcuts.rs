use fullapp_theme::{color as hue, Role};
use fullapp_i18n::t;
pub use fullapp_build_core::action::shortcuts::*;
use crate::core::model::{Node, Trigger};

fn egui_key(id: u64) -> Option<egui::Key> {
    use egui::Key::*;
    Some(match id {
        0x10000000d => Enter, 0x100000009 => Tab, 0x100000008 => Backspace, 0x10000001b => Escape, 0x10000007f => Delete,
        0x100000301 => ArrowDown, 0x100000302 => ArrowLeft, 0x100000303 => ArrowRight, 0x100000304 => ArrowUp,
        0x100000305 => End, 0x100000306 => Home, 0x100000307 => PageDown, 0x100000308 => PageUp, 0x20 => Space,
        id if id < 0x80 => egui::Key::from_name(&(char::from_u32(id as u32)?.to_ascii_uppercase().to_string()))?,
        _ => return None,
    })
}

pub fn pressed(input: &egui::InputState, keys: &[u64]) -> bool {
    let (mut ctrl, mut shift, mut alt, mut meta, mut key) = (false, false, false, false, None);
    for k in keys {
        match k {
            0x2000001f0 | 0x200000100 | 0x200000101 => ctrl = true,
            0x2000001f2 | 0x200000102 | 0x200000103 => shift = true,
            0x2000001f4 | 0x200000104 | 0x200000105 => alt = true,
            0x2000001f6 | 0x200000106 | 0x200000107 => meta = true,
            other => match egui_key(*other) { Some(e) => key = Some(e), None => return false },
        }
    }
    let Some(key) = key else { return false };
    let m = input.modifiers;
    m.ctrl == ctrl && m.shift == shift && m.alt == alt && (m.mac_cmd || (m.command && !cfg!(target_os = "macos") && !ctrl)) == meta && input.key_pressed(key)
}

const KEYS_HINT: &str = "Meta + Shift + G";

pub fn editor(ui: &mut egui::Ui, node: &mut Node) {
    let shortcuts: Vec<u8> = node.flows.iter().filter_map(|f| if let Trigger::OnShortcut(i) = f.trigger { Some(i) } else { None }).collect();
    if shortcuts.is_empty() { return; }
    ui.add_space(12.0);
    ui.label(egui::RichText::new(t!("build-action-shortcut-keys")).font(egui::FontId::new(13.0, crate::render::bold_family())).color(hue(ui, Role::Text)));
    for n in shortcuts {
        ui.add_space(6.0);
        let id = ui.make_persistent_id(("shortcut-keys", node.id, n));
        let mut text: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| describe(&keys(node, n)));
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(Trigger::OnShortcut(n).label()).color(hue(ui, Role::TextMuted)).size(12.0));
            let ok = parse(&text).is_some() || text.trim().is_empty();
            let edit = ui.add(egui::TextEdit::singleline(&mut text).hint_text(KEYS_HINT).desired_width(ui.available_width())
                .text_color(if ok { hue(ui, Role::Text) } else { hue(ui, Role::BuildStudioRed) }));
            if edit.changed() {
                if let Some(k) = parse(&text) { set_keys(node, n, &k); }
            }
            if edit.has_focus() { ui.data_mut(|d| d.insert_temp(id, text.clone())); } else { ui.data_mut(|d| d.remove::<String>(id)); }
        });
    }
}
