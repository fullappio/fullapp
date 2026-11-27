//! FlutterFlow's « On Shortcut Press » trigger (`Trigger::OnShortcut`): the keys pressed together, as Flutter's
//! `LogicalKeyboardKey` ids (FlutterFlow's `shortcutInfo.keyboardKeys`), kept on the widget (`spec["shortcut@<n>"]`,
//! comma-separated; a page's on its body's root). Their names in the Actions panel (« Meta + Shift + G »), their code
//! (`CallbackShortcuts` around the widget, `Focus(autofocus: true)` to receive them) and their press in the preview.

use crate::core::model::{Node, Trigger};

/// The keys FlutterFlow's shortcut picker offers besides letters and digits (their id is their character): Flutter's
/// `LogicalKeyboardKey` ids, the modifiers as their synonyms (either side).
pub const NAMED: &[(u64, &str)] = &[
    (0x2000001f0, "Control"), (0x2000001f2, "Shift"), (0x2000001f4, "Alt"), (0x2000001f6, "Meta"),
    (0x200000100, "Control Left"), (0x200000101, "Control Right"), (0x200000102, "Shift Left"), (0x200000103, "Shift Right"),
    (0x200000104, "Alt Left"), (0x200000105, "Alt Right"), (0x200000106, "Meta Left"), (0x200000107, "Meta Right"),
    (0x10000000d, "Enter"), (0x100000009, "Tab"), (0x100000008, "Backspace"), (0x10000001b, "Escape"), (0x10000007f, "Delete"),
    (0x100000301, "Arrow Down"), (0x100000302, "Arrow Left"), (0x100000303, "Arrow Right"), (0x100000304, "Arrow Up"),
    (0x100000305, "End"), (0x100000306, "Home"), (0x100000307, "Page Down"), (0x100000308, "Page Up"),
    (0x20, "Space"),
    (0x100000801, "F1"), (0x100000802, "F2"), (0x100000803, "F3"), (0x100000804, "F4"), (0x100000805, "F5"), (0x100000806, "F6"),
    (0x100000807, "F7"), (0x100000808, "F8"), (0x100000809, "F9"), (0x10000080a, "F10"), (0x10000080b, "F11"), (0x10000080c, "F12"),
];

/// The spec key holding the keys of the shortcut `n`.
pub fn spec_key(n: u8) -> String { format!("shortcut@{n}") }

/// A key's name (« Enter », « G »), its id in hex for one without.
pub fn name(id: u64) -> String {
    if let Some((_, n)) = NAMED.iter().find(|(k, _)| *k == id) { return n.to_string(); }
    match char::from_u32(id as u32).filter(|c| id < 0x80 && c.is_ascii_graphic()) {
        Some(c) => c.to_ascii_uppercase().to_string(),
        None => format!("0x{id:x}"),
    }
}

/// The keys by their names, « + » between them (« Meta + Shift + G »).
pub fn describe(ids: &[u64]) -> String { ids.iter().map(|k| name(*k)).collect::<Vec<_>>().join(" + ") }

/// A key by its name (any case, « Ctrl » and « Cmd » too) or its id (decimal or 0x…).
pub fn parse_key(text: &str) -> Option<u64> {
    let t = text.trim();
    if t.is_empty() { return None; }
    let lower = t.to_lowercase();
    let alias = match lower.as_str() { "ctrl" => "control", "cmd" | "command" | "super" | "win" => "meta", "option" | "opt" => "alt", "return" => "enter", "esc" => "escape", "del" => "delete", "up" => "arrow up", "down" => "arrow down", "left" => "arrow left", "right" => "arrow right", other => other };
    if let Some((k, _)) = NAMED.iter().find(|(_, n)| n.to_lowercase() == alias) { return Some(*k); }
    if let Some(hex) = lower.strip_prefix("0x") { return u64::from_str_radix(hex, 16).ok(); }
    let mut chars = t.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_graphic() { return Some(c.to_ascii_lowercase() as u64); }
    }
    t.parse::<u64>().ok()
}

/// « Meta + Shift + G » read back to its keys; None while a part isn't a key.
pub fn parse(text: &str) -> Option<Vec<u64>> {
    let keys: Option<Vec<u64>> = text.split('+').map(parse_key).collect();
    keys.filter(|k| !k.is_empty())
}

/// The keys of the widget's shortcut `n`.
pub fn keys(node: &Node, n: u8) -> Vec<u64> {
    node.props.spec.get(&spec_key(n)).map(|v| v.split(',').filter_map(|k| k.trim().parse().ok()).collect()).unwrap_or_default()
}

pub fn set_keys(node: &mut Node, n: u8, keys: &[u64]) {
    if keys.is_empty() { node.props.spec.remove(&spec_key(n)); return; }
    node.props.spec.insert(spec_key(n), keys.iter().map(u64::to_string).collect::<Vec<_>>().join(","));
}

/// The next shortcut number free on the widget.
pub fn next(node: &Node) -> u8 {
    let used = node.flows.iter().filter_map(|f| if let Trigger::OnShortcut(i) = f.trigger { Some(i) } else { None }).max().unwrap_or(0);
    used + 1
}

/// The activator of `CallbackShortcuts.bindings` for these keys: `LogicalKeySet(k1, k2…)` (a set literal of keys would
/// be made `const` by the export's const pass, which Dart refuses for a type overriding `==`); more than four keys from
/// a list.
pub fn dart_activator(keys: &[u64]) -> String {
    let keys: Vec<String> = keys.iter().map(|k| format!("LogicalKeyboardKey(0x{k:x})")).collect();
    if keys.len() <= 4 { format!("LogicalKeySet({})", keys.join(", ")) } else { format!("LogicalKeySet.fromSet(Set.of([{}]))", keys.join(", ")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_named_and_read_back() {
        // FlutterFlow's ids (wkvGiVVY: Meta + Shift + G; WI2yeBBo: Enter, the arrows).
        let ids = [8589935094, 8589935090, 103];
        assert_eq!(describe(&ids), "Meta + Shift + G");
        assert_eq!(parse("Meta + Shift + G"), Some(ids.to_vec()));
        assert_eq!(parse("cmd+shift+g"), Some(ids.to_vec()));
        assert_eq!(describe(&[4294967309]), "Enter");
        assert_eq!(describe(&[4294968065]), "Arrow Down");
        assert_eq!(parse("Enter + Nope"), None);
        assert_eq!(dart_activator(&[4294967309]), "LogicalKeySet(LogicalKeyboardKey(0x10000000d))");
    }

    #[test]
    fn a_widget_keeps_its_shortcuts_keys() {
        let mut n = Node::new(crate::core::model::Kind::Container);
        assert_eq!(next(&n), 1);
        set_keys(&mut n, 1, &[4294967309]);
        n.flows.push(crate::core::model::ActionFlow { trigger: Trigger::OnShortcut(1), actions: vec![crate::core::model::Action::NavigateBack] });
        assert_eq!(keys(&n, 1), vec![4294967309]);
        assert_eq!(next(&n), 2);
        assert_eq!(Trigger::from_label("On Shortcut Press 2"), Some(Trigger::OnShortcut(2)));
        assert_eq!(Trigger::OnShortcut(1).label(), "On Shortcut Press");
    }
}
