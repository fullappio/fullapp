//! The app's file dialogs (open, open several, choose a folder, save as), over `rfd::FileDialog`.
//!
//! Every dialog of the app goes through here so that a test never opens a native one: under `cargo test` nothing
//! is shown and the dialog answers what the test asked it to (`answer`), else nothing, as if cancelled. rfd's macOS
//! backend panics when a dialog is opened off the main thread ("You are running RFD in NonWindowed environment…"),
//! which a test's thread is: the left-tab monkey test failed there on Download screenshot.

use std::path::PathBuf;

/// A file dialog being set up; the same builder as rfd's for the parts the app uses.
#[derive(Default)]
pub struct FileDialog {
    #[cfg(not(test))]
    inner: Option<rfd::FileDialog>,
    #[cfg(test)]
    title: String,
}

impl FileDialog {
    pub fn new() -> Self {
        #[cfg(not(test))]
        return Self { inner: Some(rfd::FileDialog::new()) };
        #[cfg(test)]
        return Self::default();
    }

    #[cfg(not(test))]
    fn map(mut self, f: impl FnOnce(rfd::FileDialog) -> rfd::FileDialog) -> Self {
        self.inner = self.inner.take().map(f);
        self
    }

    pub fn add_filter(self, name: impl Into<String>, extensions: &[impl ToString]) -> Self {
        #[cfg(not(test))]
        return self.map(|d| d.add_filter(name, extensions));
        #[cfg(test)]
        { let _ = (name.into(), extensions.len()); self }
    }

    pub fn set_title(self, title: impl Into<String>) -> Self {
        #[cfg(not(test))]
        return self.map(|d| d.set_title(title));
        #[cfg(test)]
        { let mut d = self; d.title = title.into(); d }
    }

    pub fn set_file_name(self, name: impl Into<String>) -> Self {
        #[cfg(not(test))]
        return self.map(|d| d.set_file_name(name));
        #[cfg(test)]
        { let _ = name.into(); self }
    }

    pub fn pick_file(self) -> Option<PathBuf> {
        #[cfg(not(test))]
        return self.inner.and_then(|d| d.pick_file());
        #[cfg(test)]
        self.answered().and_then(|paths| paths.into_iter().next())
    }

    pub fn pick_files(self) -> Option<Vec<PathBuf>> {
        #[cfg(not(test))]
        return self.inner.and_then(|d| d.pick_files());
        #[cfg(test)]
        self.answered()
    }

    pub fn pick_folder(self) -> Option<PathBuf> {
        #[cfg(not(test))]
        return self.inner.and_then(|d| d.pick_folder());
        #[cfg(test)]
        self.answered().and_then(|paths| paths.into_iter().next())
    }

    pub fn save_file(self) -> Option<PathBuf> {
        #[cfg(not(test))]
        return self.inner.and_then(|d| d.save_file());
        #[cfg(test)]
        self.answered().and_then(|paths| paths.into_iter().next())
    }
}

#[cfg(test)]
thread_local! {
    static ANSWER: std::cell::RefCell<Option<Vec<PathBuf>>> = const { std::cell::RefCell::new(None) };
    static ASKED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
impl FileDialog {
    fn answered(self) -> Option<Vec<PathBuf>> {
        ASKED.with(|asked| asked.borrow_mut().push(self.title));
        ANSWER.with(|answer| answer.borrow_mut().take())
    }
}

/// The next dialog on this thread answers `paths` (one for a single file or folder); later ones are cancelled.
#[cfg(test)]
pub fn answer(paths: Vec<PathBuf>) {
    ANSWER.with(|answer| *answer.borrow_mut() = Some(paths));
}

/// The titles of the dialogs opened on this thread so far (empty for an untitled one), and forget them.
#[cfg(test)]
pub fn asked() -> Vec<String> {
    ASKED.with(|asked| std::mem::take(&mut *asked.borrow_mut()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_test_s_dialog_opens_nothing_and_answers_what_it_was_told() {
        let _ = super::asked();
        assert_eq!(super::FileDialog::new().add_filter("Images", &["png"]).pick_file(), None);
        super::answer(vec!["/tmp/a.png".into(), "/tmp/b.png".into()]);
        assert_eq!(super::FileDialog::new().set_title("Pick").pick_files(), Some(vec!["/tmp/a.png".into(), "/tmp/b.png".into()]));
        assert_eq!(super::FileDialog::new().pick_folder(), None, "an answer is for one dialog");
        assert_eq!(super::asked(), vec!["".to_string(), "Pick".into(), "".into()]);
    }
}
