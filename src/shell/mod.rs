//! Project module registry and lifecycle. Build borrows the existing editor.

mod chrome;

pub(crate) use chrome::{sync_studio_visuals, title_bar, toolbar_row};
use egui::Key;
use fullapp_kit::{Module, ModuleId, ModuleInfo, ModuleMessage, ModuleResult, ProjectDirs, Shell};
use std::path::Path;

pub(crate) static BUILD: ModuleInfo = ModuleInfo {
    id: ModuleId::Build,
    label: "Build",
    icon: "construction_outlined",
    shortcut: Key::Num1,
    mcp_tools: Some(crate::mcp::TOOLS),
    cli_commands: crate::cli::build::COMMANDS,
};
static DESIGN: ModuleInfo = ModuleInfo {
    id: ModuleId::Design,
    label: "Design",
    icon: "palette_outlined",
    shortcut: Key::Num2,
    mcp_tools: Some(fullapp_design::MCP_TOOLS),
    cli_commands: &[],
};
static SCREEN: ModuleInfo = ModuleInfo {
    id: ModuleId::Screen,
    label: "Screen",
    icon: "screenshot_outlined",
    shortcut: Key::Num3,
    mcp_tools: None,
    cli_commands: fullapp_screens::CLI_COMMANDS,
};

pub(crate) struct Registration {
    info: &'static ModuleInfo,
    factory: Option<fn() -> Box<dyn Module>>,
}

const REGISTRY: [Registration; 3] = [
    Registration {
        info: &BUILD,
        factory: None,
    },
    Registration {
        info: &DESIGN,
        factory: Some(fullapp_design::module),
    },
    Registration {
        info: &SCREEN,
        factory: Some(fullapp_screens::module),
    },
];

static REGISTERED: [&ModuleInfo; 3] = [&BUILD, &DESIGN, &SCREEN];

pub(crate) fn registered() -> impl Iterator<Item = &'static ModuleInfo> {
    REGISTERED.into_iter()
}

struct Slot {
    registration: Registration,
    visible: bool,
    instance: Option<Box<dyn Module>>,
}

pub(crate) struct Modules {
    active: ModuleId,
    slots: [Slot; REGISTRY.len()],
}

impl Default for Modules {
    fn default() -> Self {
        Self {
            active: ModuleId::Build,
            slots: REGISTRY.map(|registration| Slot {
                registration,
                visible: true,
                instance: None,
            }),
        }
    }
}

impl Modules {
    pub(crate) fn active(&self) -> ModuleId {
        self.active
    }

    fn slot(&mut self, id: ModuleId) -> &mut Slot {
        self.slots
            .iter_mut()
            .find(|slot| slot.registration.info.id == id)
            .expect("registered module")
    }

    pub(crate) fn current(&mut self) -> Option<&mut (dyn Module + 'static)> {
        self.slot(self.active).instance.as_deref_mut()
    }

    pub(crate) fn tick(&mut self, ctx: &egui::Context, shell: &mut Shell) {
        for module in self
            .slots
            .iter_mut()
            .filter_map(|slot| slot.instance.as_mut())
        {
            module.tick(ctx, shell);
        }
    }

    fn load(&mut self, id: ModuleId, path: Option<&Path>) -> Result<&mut Slot, String> {
        let slot = self.slot(id);
        if let (None, Some(factory)) = (&slot.instance, slot.registration.factory) {
            let mut instance = factory();
            if let Some(dirs) = ProjectDirs::from_path(path) {
                instance.open(&dirs).map_err(|error| {
                    format!("Could not open {}: {error}", slot.registration.info.label)
                })?;
            }
            slot.instance = Some(instance);
        }
        Ok(slot)
    }

    pub(crate) fn activate(&mut self, id: ModuleId, path: Option<&Path>) -> ModuleResult {
        self.load(id, path)?;
        self.active = id;
        Ok(())
    }

    pub(crate) fn receive(
        &mut self,
        id: ModuleId,
        message: ModuleMessage,
        path: Option<&Path>,
        shell: &mut Shell,
    ) -> ModuleResult {
        let slot = self.load(id, path)?;
        let label = slot.registration.info.label;
        let instance = slot.instance.as_mut().expect("module with a factory");
        instance
            .receive(message, shell)
            .map_err(|error| format!("{label}: {error}"))
    }

    pub(crate) fn preferences(
        &mut self,
        id: ModuleId,
        path: Option<&Path>,
        ui: &mut egui::Ui,
        shell: &mut Shell,
    ) -> ModuleResult {
        let slot = self.load(id, path)?;
        if let Some(module) = &mut slot.instance {
            module.preferences(ui, shell);
        }
        Ok(())
    }

    pub(crate) fn dirty(&self) -> bool {
        self.slots
            .iter()
            .any(|slot| slot.instance.as_ref().is_some_and(|module| module.dirty()))
    }

    pub(crate) fn save(&mut self, dirs: &ProjectDirs) -> ModuleResult {
        let errors: Vec<_> = self
            .slots
            .iter_mut()
            .filter_map(|slot| {
                let module = slot.instance.as_mut().filter(|module| module.dirty())?;
                module.save(dirs).err().map(|error| {
                    format!("Could not save {}: {error}", slot.registration.info.label)
                })
            })
            .collect();
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("\n"))
        }
    }

    pub(crate) fn close(&mut self) {
        for slot in &mut self.slots {
            if let Some(mut module) = slot.instance.take() {
                module.close();
            }
        }
        self.active = ModuleId::Build;
    }

    fn reorder(&mut self, id: ModuleId, insertion: usize) {
        let Some(from) = self
            .slots
            .iter()
            .position(|slot| slot.registration.info.id == id)
        else {
            return;
        };
        let to = if from < insertion {
            insertion - 1
        } else {
            insertion
        };
        if from < to {
            self.slots[from..=to].rotate_left(1);
        } else if to < from {
            self.slots[to..=from].rotate_right(1);
        }
    }

    pub(crate) fn load_preferences(&mut self, storage: &dyn eframe::Storage) {
        if let Some(order) = storage.get_string("module-order") {
            self.slots.sort_by_key(|slot| {
                order
                    .split(',')
                    .position(|label| label == slot.registration.info.label)
                    .unwrap_or(usize::MAX)
            });
        }
        for slot in &mut self.slots {
            let key = visibility_key(slot.registration.info);
            slot.visible = storage.get_string(&key).as_deref() != Some("false");
        }
    }

    pub(crate) fn save_preferences(&self, storage: &mut dyn eframe::Storage) {
        let order = self
            .slots
            .each_ref()
            .map(|slot| slot.registration.info.label);
        storage.set_string("module-order", order.join(","));
        for slot in &self.slots {
            storage.set_string(
                &visibility_key(slot.registration.info),
                slot.visible.to_string(),
            );
        }
    }
}

fn visibility_key(info: &ModuleInfo) -> String {
    format!("module-visible-{}", info.label.to_ascii_lowercase())
}

#[cfg(test)]
mod tests;
