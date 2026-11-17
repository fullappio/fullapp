//! Native sound rules from the original main executable's FFSounds functions.
//! Handler 0x10001bd5c, lookup 0x10001b35c, playback 0x10001b61c,
//! completion 0x10001b6d4. See MECHANICS.md and evidence/ghidra/sound-*.c.

#[cfg(any(target_os = "macos", test))]
pub(crate) const DEFAULT_SOUND: &str = "Glass";
#[cfg(any(target_os = "macos", test))]
const FALLBACK_SOUND: &str = "Ping";

#[cfg(any(target_os = "macos", test))]
fn resolve<T>(name: Option<&str>, mut lookup: impl FnMut(&str) -> Option<T>) -> Option<T> {
    lookup(name.unwrap_or(DEFAULT_SOUND)).or_else(|| lookup(FALLBACK_SOUND))
}

fn pending_id() -> egui::Id {
    egui::Id::new("pending_native_turn_chimes")
}

/// Agent workers enqueue the request. AppKit playback runs in the UI update.
pub fn request_turn_chime(ctx: &egui::Context) {
    request_named_turn_chime(ctx, None);
}

/// 0x10001bd5c forwards a supplied String unchanged, including an empty one.
/// Carry it across the worker/UI boundary instead of always using the default.
pub fn request_named_turn_chime(ctx: &egui::Context, name: Option<String>) {
    ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<Vec<Option<String>>>(pending_id()).push(name);
    });
    ctx.request_repaint();
}

pub fn update(ctx: &egui::Context) {
    let requests = ctx
        .data_mut(|data| data.remove_temp::<Vec<Option<String>>>(pending_id()))
        .unwrap_or_default();
    #[cfg(target_os = "macos")]
    for name in requests {
        mac::play(name.as_deref());
    }
    #[cfg(not(target_os = "macos"))]
    let _ = requests;
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2::rc::Retained;
    use objc2::runtime::ProtocolObject;
    use objc2::{define_class, msg_send, DefinedClass, MainThreadOnly};
    use objc2_app_kit::{NSSound, NSSoundDelegate};
    use objc2_foundation::{MainThreadMarker, NSObject, NSObjectProtocol, NSString};
    use std::cell::{OnceCell, RefCell};

    #[derive(Default)]
    struct PlayerState {
        playing: RefCell<Vec<Retained<NSSound>>>,
    }

    impl PlayerState {
        fn release_sound(&self, sound: &NSSound) {
            // 0x10001c0f8 removes every reference to this exact sound object.
            self.playing
                .borrow_mut()
                .retain(|active| !std::ptr::eq(Retained::as_ptr(active), sound));
        }
    }

    define_class!(
        // NSObject has no subclassing requirements. The delegate is UI-thread-only.
        #[unsafe(super = NSObject)]
        #[thread_kind = MainThreadOnly]
        #[ivars = PlayerState]
        struct SoundPlayer;

        unsafe impl NSObjectProtocol for SoundPlayer {}

        unsafe impl NSSoundDelegate for SoundPlayer {
            #[unsafe(method(sound:didFinishPlaying:))]
            fn sound_did_finish_playing(&self, sound: &NSSound, _finished: bool) {
                self.ivars().release_sound(sound);
            }
        }
    );

    impl SoundPlayer {
        fn new(marker: MainThreadMarker) -> Retained<Self> {
            let allocated = Self::alloc(marker).set_ivars(PlayerState::default());
            // NSObject's init returns the initialized retained subclass instance.
            unsafe { msg_send![super(allocated), init] }
        }

        fn play(&self, sound: Retained<NSSound>) {
            sound.setDelegate(Some(ProtocolObject::from_ref(self)));
            self.ivars().playing.borrow_mut().push(sound.clone());
            // Release the RefCell borrow before AppKit can invoke the delegate.
            if !sound.play() && !sound.isPlaying() {
                // Adapter safeguard for a rejected idle start without a callback.
                self.ivars().release_sound(&sound);
            }
        }
    }

    thread_local! {
        static PLAYER: OnceCell<Retained<SoundPlayer>> = const { OnceCell::new() };
    }

    pub(super) fn play(name: Option<&str>) {
        let Some(marker) = MainThreadMarker::new() else {
            return;
        };
        let Some(sound) =
            super::resolve(name, |name| NSSound::soundNamed(&NSString::from_str(name)))
        else {
            return;
        };
        PLAYER.with(|player| player.get_or_init(|| SoundPlayer::new(marker)).play(sound));
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn completion_releases_every_matching_object_and_keeps_other_sounds() {
            let state = PlayerState::default();
            let first =
                NSSound::soundNamed(&NSString::from_str("Glass")).expect("macOS Glass sound");
            let second =
                NSSound::soundNamed(&NSString::from_str("Ping")).expect("macOS Ping sound");
            state
                .playing
                .borrow_mut()
                .extend([first.clone(), second.clone(), first.clone()]);
            state.release_sound(&first);
            let remaining = state.playing.borrow();
            assert_eq!(remaining.len(), 1);
            assert!(std::ptr::eq(Retained::as_ptr(&remaining[0]), &*second));
            drop(remaining);
            state.release_sound(&first);
            assert_eq!(state.playing.borrow().len(), 1);
            state.release_sound(&second);
            assert!(state.playing.borrow().is_empty());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_lookup_matches_native_default_and_fallback_order() {
        for name in [None, Some("Custom"), Some("")] {
            let mut attempts = Vec::new();
            let result = resolve(name, |candidate| {
                attempts.push(candidate.to_string());
                (candidate == FALLBACK_SOUND).then_some(7)
            });
            assert_eq!(result, Some(7));
            assert_eq!(attempts, [name.unwrap_or("Glass"), "Ping"]);
        }
        let mut attempts = Vec::new();
        assert_eq!(
            resolve(Some("Glass"), |candidate| {
                attempts.push(candidate.to_string());
                Some(9)
            }),
            Some(9)
        );
        assert_eq!(attempts, ["Glass"]);
        assert_eq!(resolve::<()>(None, |_| None), None);
    }

    #[test]
    fn requests_from_workers_are_consumed_once_on_the_ui_thread() {
        let ctx = egui::Context::default();
        let worker_ctx = ctx.clone();
        std::thread::spawn(move || {
            request_turn_chime(&worker_ctx);
            request_named_turn_chime(&worker_ctx, Some("Ping".into()));
            request_named_turn_chime(&worker_ctx, Some(String::new()));
        })
        .join()
        .unwrap();
        let requests = ctx.data_mut(|data| data.remove_temp::<Vec<Option<String>>>(pending_id()));
        assert_eq!(requests, Some(vec![None, Some("Ping".into()), Some(String::new())]));
        assert_eq!(
            ctx.data_mut(|data| data.remove_temp::<Vec<Option<String>>>(pending_id())),
            None
        );
    }
}
