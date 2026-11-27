# module/build/src/ai/builder/ui.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 373 — `if !blocked.is_empty() && ui.add(egui::Button::new(RichText::new("Always allow").color(Color32::WHITE)).fill(A…`

```text
"Always allow" (0x41cac00), "Allow once" (0x3e227a0), "Reject" (0x3d6a460)
```

## ligne 472 — `if input.events.iter().any(|event| matches!(event, egui::Event::Paste(_))) {`

```text
Original 0x100007214 calls the debounced 0x100003fd0 only for
Command-V with a nonzero CGEvent source PID. Delivered egui pastes
are the normal platform path and must not advance that timer.
```

## ligne 486 — `if self.last_synthetic_paste.is_some_and(|last| now.duration_since(last) <= Duration::from_secs_f64(crate::ver…`

```text
Original 0x100003fd0 updates its timestamp only when elapsed > 0.3 s.
```

## ligne 494 — `pub fn attach(&mut self, context: String, new_chat: bool) {`

```text
"Attach this widget to the current AI Agent chat" (0x429a050) / "Start a new AI Agent chat about this
widget" (0x3e0ada0): the widget goes into the message as context and the panel opens.
```
