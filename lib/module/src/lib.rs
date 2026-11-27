//! The interface between a FullApp module and its host.

pub mod cli;
pub mod design;
pub mod mcp;

use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};

/// Stable project locations, independent of the display name in the JSON file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectDirs {
    pub project: PathBuf,
    pub design: PathBuf,
    pub screens: PathBuf,
}

impl ProjectDirs {
    pub fn new(project: impl Into<PathBuf>) -> Self {
        let project = project.into();
        Self {
            design: project.with_extension("design"),
            screens: project.with_extension("screens"),
            project,
        }
    }

    pub fn from_path(project: Option<&Path>) -> Option<Self> {
        project
            .filter(|path| !path.as_os_str().is_empty())
            .map(Self::new)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModuleId {
    Build,
    Design,
    Screen,
}

#[cfg(feature = "ui")]
pub struct ModuleInfo {
    pub id: ModuleId,
    pub label: &'static str,
    pub icon: &'static str,
    pub shortcut: egui::Key,
    pub mcp_tools: Option<mcp::McpTools>,
    pub cli_commands: &'static [cli::Command],
}

#[derive(Debug)]
pub enum ModuleMessage {
    /// Ask another module to open a document at the given path.
    OpenFile(PathBuf),
    Screenshot(Screenshot),
    ImportDesign(design::DesignFrame),
    ApplyTheme(SharedTheme),
}

#[derive(Debug)]
pub struct Screenshot {
    pub name: String,
    pub image_png: Vec<u8>,
    pub size: [u32; 2],
    pub language: Option<String>,
}

#[derive(Debug)]
pub struct SharedTheme {
    pub body_font: String,
    pub heading_font: String,
    pub colors: Vec<SharedColor>,
    pub text_styles: Vec<SharedTextStyle>,
}

#[derive(Debug)]
pub struct SharedColor {
    pub name: String,
    pub light: [u8; 4],
    pub dark: [u8; 4],
}

#[derive(Debug)]
pub struct SharedTextStyle {
    pub name: String,
    pub size: f32,
    pub bold: bool,
    pub heading_font: bool,
}

#[derive(Debug)]
pub enum Request {
    Activate(ModuleId),
    Preferences(ModuleId),
    Dashboard,
    Undo,
    Redo,
    Save,
    Send {
        to: ModuleId,
        message: ModuleMessage,
    },
}

/// Modules enqueue requests during a frame. The host applies them in order.
#[derive(Default)]
pub struct Shell {
    light: bool,
    requests: VecDeque<Request>,
}

impl Shell {
    pub fn new(light: bool) -> Self {
        Self {
            light,
            ..Self::default()
        }
    }

    pub fn light(&self) -> bool {
        self.light
    }

    pub fn request(&mut self, request: Request) {
        self.requests.push_back(request);
    }

    pub fn pop(&mut self) -> Option<Request> {
        self.requests.pop_front()
    }
}

pub type ModuleResult = Result<(), String>;

pub trait Companions {
    fn dirty(&self) -> bool;
    fn save(&mut self, dirs: &ProjectDirs) -> ModuleResult;
    fn close(&mut self);
}

#[cfg(feature = "ui")]
pub trait Module {
    /// Load saved state on first access. A demo has no path and uses the factory's initial state.
    fn open(&mut self, _dirs: &ProjectDirs) -> ModuleResult {
        Ok(())
    }

    fn toolbar(&mut self, _ui: &mut egui::Ui, _shell: &mut Shell) {}

    fn preferences(&mut self, _ui: &mut egui::Ui, _shell: &mut Shell) {}

    /// Handle background work even while a different studio is visible.
    fn tick(&mut self, _ctx: &egui::Context, _shell: &mut Shell) {}

    fn ui(&mut self, ctx: &egui::Context, shell: &mut Shell);

    fn undo(&mut self) {}
    fn redo(&mut self) {}

    fn dirty(&self) -> bool {
        false
    }

    /// Write changes and clear the dirty flag only on success.
    fn save(&mut self, _dirs: &ProjectDirs) -> ModuleResult {
        Ok(())
    }

    fn receive(&mut self, _message: ModuleMessage, _shell: &mut Shell) -> ModuleResult {
        Err("This module cannot receive that item.".into())
    }

    /// Release resources after all modules have saved successfully.
    fn close(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidecars_follow_the_stable_json_path_and_demos_have_none() {
        let dirs = ProjectDirs::new("projects/123.stable.json");
        assert_eq!(dirs.project, Path::new("projects/123.stable.json"));
        assert_eq!(dirs.design, Path::new("projects/123.stable.design"));
        assert_eq!(dirs.screens, Path::new("projects/123.stable.screens"));
        assert_eq!(ProjectDirs::from_path(None), None);
        assert_eq!(ProjectDirs::from_path(Some(Path::new(""))), None);
    }
}
