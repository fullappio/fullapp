//! Original macOS color sampling, main executable 0x10000aeb0 / 0x10000b078.
//! See MECHANICS.md and evidence/ghidra/color-sampler.*.

/// FRINTA rounds to nearest, with ties away from zero, after a lower clamp.
/// The final ARM64 `fcsel ... mi` caps at 255 (also for unordered/NaN input).
#[cfg(any(target_os = "macos", test))]
fn channel(component: f64) -> u8 {
    if component < 1.0 {
        (component.max(0.0) * 255.0).round() as u8
    } else {
        255
    }
}

#[cfg(any(target_os = "macos", test))]
fn argb(red: f64, green: f64, blue: f64, alpha: f64) -> u32 {
    (u32::from(channel(alpha)) << 24)
        | (u32::from(channel(red)) << 16)
        | (u32::from(channel(green)) << 8)
        | u32::from(channel(blue))
}

#[cfg(any(target_os = "macos", test))]
fn rgba(value: u32) -> [u8; 4] {
    [
        (value >> 16) as u8,
        (value >> 8) as u8,
        value as u8,
        (value >> 24) as u8,
    ]
}

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSColor, NSColorSampler, NSColorSpace};
    use std::{
        cell::RefCell,
        sync::{Arc, Mutex},
    };

    thread_local! {
        // Match the original's static active sampler, cleared by its callback.
        static ACTIVE: RefCell<Option<Retained<NSColorSampler>>> = const { RefCell::new(None) };
    }

    #[derive(Default)]
    pub(super) struct Selection {
        owner: Option<egui::Id>,
        expected: [u8; 4],
        // None = waiting; Some(None) = canceled or failed color-space conversion.
        result: Option<Option<u32>>,
    }

    impl Selection {
        fn take(&mut self, owner: egui::Id, current: [u8; 4]) -> Option<[u8; 4]> {
            if self.owner != Some(owner) {
                return None;
            }
            let value = self.result.take()?;
            self.owner = None;
            // Adapter guard: a delayed callback must not replace a subsequent edit.
            if self.expected != current {
                return None;
            }
            value.map(rgba)
        }
    }

    pub fn button(
        ui: &mut egui::Ui,
        id: impl std::hash::Hash,
        current: [u8; 4],
    ) -> Option<[u8; 4]> {
        let owner = ui.make_persistent_id(("screen_color", id));
        let state = ui.ctx().data_mut(|data| {
            data.get_temp_mut_or_default::<Arc<Mutex<Selection>>>(egui::Id::new(
                "color_sampler_state",
            ))
            .clone()
        });
        let (result, waiting) = {
            let mut selection = state.lock().unwrap();
            let result = selection.take(owner, current);
            (
                result,
                selection.owner.is_some() && selection.result.is_none(),
            )
        };
        let response = ui
            .add_enabled(!waiting, egui::Button::new("Pick").small())
            .on_hover_text("Pick a color from your screen");
        start_if(ui, owner, state, current, response.clicked());
        result
    }

    /// The sampling behind a button the caller draws: `clicked` starts it; the colour picked comes back on a later
    /// frame.
    pub fn sample(ui: &mut egui::Ui, id: impl std::hash::Hash, current: [u8; 4], clicked: bool) -> Option<[u8; 4]> {
        let owner = ui.make_persistent_id(("screen_color", id));
        let state = ui.ctx().data_mut(|data| {
            data.get_temp_mut_or_default::<Arc<Mutex<Selection>>>(egui::Id::new("color_sampler_state")).clone()
        });
        let (result, waiting) = {
            let mut selection = state.lock().unwrap();
            let result = selection.take(owner, current);
            (result, selection.owner.is_some() && selection.result.is_none())
        };
        start_if(ui, owner, state, current, clicked && !waiting);
        result
    }

    fn start_if(ui: &egui::Ui, owner: egui::Id, state: Arc<Mutex<Selection>>, current: [u8; 4], clicked: bool) {
        if clicked {
            *state.lock().unwrap() = Selection {
                owner: Some(owner),
                expected: current,
                result: None,
            };
            let ctx = ui.ctx().clone();
            let handler = block2::RcBlock::new(move |color: *mut NSColor| {
                ACTIVE.with(|active| active.borrow_mut().take());
                // AppKit supplies a borrowed color valid for this callback, or nil.
                let result = unsafe { color.as_ref() }
                    .and_then(|color| color.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace()))
                    .map(|color| {
                        argb(
                            color.redComponent(),
                            color.greenComponent(),
                            color.blueComponent(),
                            color.alphaComponent(),
                        )
                    });
                state.lock().unwrap().result = Some(result);
                ctx.request_repaint();
            });
            let sampler = NSColorSampler::new();
            ACTIVE.with(|active| *active.borrow_mut() = Some(sampler.clone()));
            // Called on eframe's main thread. AppKit retains the copied callback
            // until selection/cancellation and calls it on that same thread.
            unsafe { sampler.showSamplerWithSelectionHandler(&handler) };
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn asynchronous_selection_stays_with_its_field_and_preserves_later_edits() {
            let owner = egui::Id::new("background");
            let mut selection = Selection {
                owner: Some(owner),
                expected: [1, 2, 3, 255],
                result: Some(Some(0x80402010)),
            };
            assert_eq!(selection.take(egui::Id::new("text"), [1, 2, 3, 255]), None);
            assert_eq!(
                selection.take(owner, [1, 2, 3, 255]),
                Some([64, 32, 16, 128])
            );
            assert_eq!(selection.take(owner, [1, 2, 3, 255]), None);
            selection = Selection {
                owner: Some(owner),
                expected: [1, 2, 3, 255],
                result: Some(Some(0x80402010)),
            };
            assert_eq!(selection.take(owner, [9, 2, 3, 255]), None);
            assert_eq!(selection.owner, None);
            selection = Selection {
                owner: Some(owner),
                expected: [1, 2, 3, 255],
                result: Some(None),
            };
            assert_eq!(selection.take(owner, [1, 2, 3, 255]), None);
            assert_eq!(selection.owner, None);
        }
    }
}

/// Returns exact unpremultiplied RGBA bytes only when this field's pick completes.
pub fn button(ui: &mut egui::Ui, id: impl std::hash::Hash, current: [u8; 4]) -> Option<[u8; 4]> {
    #[cfg(target_os = "macos")]
    {
        mac::button(ui, id, current)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (ui, id, current);
        None
    }
}

/// Screen colour sampling behind a button drawn by the caller (`clicked`), macOS only.
pub fn sample(ui: &mut egui::Ui, id: impl std::hash::Hash, current: [u8; 4], clicked: bool) -> Option<[u8; 4]> {
    #[cfg(target_os = "macos")]
    {
        mac::sample(ui, id, current, clicked)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (ui, id, current, clicked);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgba_packing_keeps_channel_order_alpha_and_rounds_half_up() {
        assert_eq!(argb(1.0, 0.5, 0.0, 0.5), 0x80ff8000);
        assert_eq!(rgba(0x80402010), [64, 32, 16, 128]);
        assert_eq!(channel(0.5 / 255.0), 1);
        assert_eq!(channel(0.499 / 255.0), 0);
        assert_eq!(channel(127.5 / 255.0), 128);
        assert_eq!(channel(-0.2), 0);
        assert_eq!(channel(1.2), 255);
        assert_eq!(channel(f64::NEG_INFINITY), 0);
        assert_eq!(channel(f64::INFINITY), 255);
        assert_eq!(channel(f64::NAN), 255);
    }
}
