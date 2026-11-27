//! Loopback-only validation adapter for the actual egui editor, not a product UI.
//! Browser controls dispatch pointer/keyboard events into FlowApp::draw_ui.
//! PNGs come from the production meshes; no HTML imitation of the editor runs.

use crate::editor::property::inspector::Fresh;
use crate::{studio::{Editing, FlowApp, LeftTab}, gate::audit::rasterize};
use egui::{ColorImage, Context, Event, Key, Modifiers, Pos2, TextureId};
use serde_json::{json, Value};
use std::{collections::HashMap, io::{BufRead, BufReader, Read, Write}, net::{TcpListener, TcpStream}, path::{Path, PathBuf}};

/// Validation storage uses the same eframe boundary as the desktop app and
/// actually writes/reloads a file. It never writes the user's project files.
struct PreferenceStorage {
    path: PathBuf,
    values: std::collections::BTreeMap<String, String>,
}

impl PreferenceStorage {
    fn load(path: PathBuf) -> Self {
        let values = if path.exists() {
            serde_json::from_slice(&std::fs::read(&path).expect("read preference fixture"))
                .expect("decode preference fixture")
        } else { Default::default() };
        Self { path, values }
    }
}

impl eframe::Storage for PreferenceStorage {
    fn get_string(&self, key: &str) -> Option<String> { self.values.get(key).cloned() }
    fn set_string(&mut self, key: &str, value: String) { self.values.insert(key.into(), value); }
    fn flush(&mut self) {
        std::fs::write(&self.path, serde_json::to_vec_pretty(&self.values).unwrap())
            .expect("write preference fixture");
    }
}

struct Session {
    args: crate::cli::Args,
    ctx: Context,
    app: Box<dyn crate::studio::window::Window>,
    original: crate::core::model::Project,
    textures: HashMap<TextureId, ColorImage>,
    output: Option<egui::FullOutput>,
    size: [u32; 2],
    frame: u64,
    png: Vec<u8>,
    trace: Vec<Value>,
    storage: PreferenceStorage,
    actions: Vec<Value>,
    icon_checks: Vec<Value>,
}

impl Session {
    #[cfg(test)]
    fn new(dir: &Path) -> Self {
        Self::with_args(dir, &crate::cli::Args::default())
    }

    fn with_args(dir: &Path, args: &crate::cli::Args) -> Self {
        let ctx = Context::default();
        let mut app = FlowApp::scene(&ctx, args);
        app.left = LeftTab::Pages;
        while app.project.pages.len() < 23 {
            let page = crate::core::model::page_from_template("Sign In", &format!("SamplePage{:02}", app.project.pages.len() + 1));
            app.project.setup().pages.push(page);
        }
        let studio_fixture = dir.join("studio-project.json");
        let original = if studio_fixture.is_file() {
            let encoded = std::fs::read_to_string(&studio_fixture).expect("read studio project fixture");
            let project = crate::core::model::project_from_json(&encoded).expect("decode studio project fixture");
            app.no_save = false;
            app.open_project(project.clone(), Some(studio_fixture));
            project
        } else {
            let project = app.project.clone();
            app.open_project(project.clone(), Some(dir.join("project-a.json")));
            project
        };
        // --test-live <id>: the Test Live instance's window, run as that instance runs it (import, build, server).
        if let Some(request) = crate::marketplace::test_live::request() {
            app.view = crate::studio::View::Dashboard;
            app.no_save = true;
            app.test_live = Some(crate::marketplace::test_live::TestLive::start(request));
        }
        let mut storage = PreferenceStorage::load(dir.join("preferences.json"));
        let mut app = crate::studio::window::open(app);
        app.load_preferences(&storage);
        app.sync_palette_view(&mut storage);
        Self { args: args.clone(), ctx, app, original, textures: HashMap::new(), output: None,
            size: [1600, 1000], frame: 0, png: vec![], trace: vec![], storage, actions: vec![], icon_checks: vec![] }
    }

    fn draw(&mut self, events: Vec<Event>) {
        self.app.sync_palette_view(&mut self.storage);
        self.frame += 1;
        let modifiers=events.iter().rev().find_map(|event|match event {
            Event::Key{modifiers,..}|Event::PointerButton{modifiers,..}|Event::MouseWheel{modifiers,..}=>Some(*modifiers),
            _=>None,
        }).unwrap_or_default();
        let output = self.ctx.run(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO,
                egui::vec2(self.size[0] as f32, self.size[1] as f32))),
            time: Some(self.frame as f64 / 60.0), modifiers, events, ..Default::default()
        }, |ctx| self.app.draw_ui(ctx));
        for (id, delta) in &output.textures_delta.set {
            let egui::ImageData::Color(source) = &delta.image;
            if let Some([x, y]) = delta.pos {
                let target = self.textures.get_mut(id).expect("existing atlas");
                for row in 0..source.size[1] {
                    let offset = (y + row) * target.size[0] + x;
                    target.pixels[offset..offset + source.size[0]]
                        .copy_from_slice(&source.pixels[row * source.size[0]..(row + 1) * source.size[0]]);
                }
            } else { self.textures.insert(*id, (**source).clone()); }
        }
        for id in &output.textures_delta.free { self.textures.remove(id); }
        self.output = Some(output);
    }

    fn point(&self, label: &str) -> Result<Pos2, String> {
        self.output.as_ref().unwrap().shapes.iter().rev().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                let center = text.pos + text.galley.size() / 2.0;
                shape.clip_rect.contains(center).then_some(center)
            }, _ => None,
        }).ok_or_else(|| format!("No visible native control: {label}"))
    }

    fn click(&mut self, point: Pos2) {
        for pressed in [true, false] {
            self.draw(vec![Event::PointerMoved(point), Event::PointerButton {
                pos: point, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
            }]);
        }
    }

    fn drag(&mut self, start: Pos2, end: Pos2) {
        self.draw(vec![Event::PointerMoved(start), Event::PointerButton {
            pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE,
        }]);
        self.draw(vec![Event::PointerMoved(end)]);
        self.draw(vec![Event::PointerButton {
            pos: end, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE,
        }]);
    }

    fn type_at(&mut self, point: Pos2, value: &str) {
        self.click(point);
        self.draw(vec![Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false,
            modifiers: Modifiers { command: true, mac_cmd: true, ..Modifiers::NONE } }]);
        if value.is_empty() {
            self.draw(vec![Event::Key { key: Key::Backspace, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        } else { self.draw(vec![Event::Text(value.into())]); }
    }

    fn action(&mut self, action: &Value, dir: &Path) -> Result<(), String> {
        match action["kind"].as_str().unwrap_or("") {
            "skills_fixture" => {
                let project=crate::core::model::Project::blank("Project skills verification");
                self.original=project.clone();self.app.open_project(project,None);
                self.app.left=LeftTab::Settings;
                self.app.schema.settings_sel=crate::setting::SECTIONS.iter().position(|s|s.name=="AI Skills").unwrap();
                self.app.schema.settings_search.clear();
            }
            "skill_input" => {
                let field=action["field"].as_str().ok_or("Missing skill input")?;
                let (rect,enabled)=self.ctx.data(|data|data.get_temp::<(egui::Rect,bool)>(egui::Id::new(("skill_input",field)).with("rect")))
                    .ok_or("Skill input is not visible")?;
                if !enabled || !rect.is_positive() || !self.ctx.content_rect().contains(rect.center()) {return Err("Skill input is disabled or outside the viewport".into());}
                self.type_at(rect.center(),action["value"].as_str().ok_or("Missing skill input value")?);
            }
            "skill_control" => {
                let label=action["label"].as_str().ok_or("Missing skill control")?;
                let (rect,enabled)=self.ctx.data(|data|data.get_temp::<(egui::Rect,bool)>(egui::Id::new(("skill_control",label))))
                    .ok_or("Skill control is not visible")?;
                if !enabled || !rect.intersects(self.ctx.content_rect()) {return Err("Skill control is disabled or outside the viewport".into());}
                self.click(rect.center());
            }
            "skills_roundtrip" => {
                let path=dir.join("skills-project.json");
                crate::studio::save_project(&path,&self.app.project).map_err(|e|e.to_string())?;
                let project=crate::core::model::project_from_json(&std::fs::read_to_string(&path).map_err(|e|e.to_string())?)?;
                if project!=self.app.project {return Err("Skills did not survive save/reload".into());}
                let export=dir.join("skills-export");
                crate::export::codegen::export(&project,&export).map_err(|e|e.to_string())?;
                let context=crate::ai::skills::agent_context(&project)?;
                std::fs::write(dir.join("skills-agent-context.txt"),context.as_bytes()).map_err(|e|e.to_string())?;
                for skill in crate::ai::skills::load(&project)? {
                    let relative=format!("fullapp/skills/{}/SKILL.md",skill.name);
                    let source=std::fs::read_to_string(export.join(&relative)).map_err(|e|e.to_string())?;
                    if !source.contains(&skill.body)||!context.contains(&relative) {return Err("Exported skill or agent pointer is incomplete".into());}
                }
                self.app.open_project(project,Some(path));self.app.left=LeftTab::Settings;
                self.app.schema.settings_sel=crate::setting::SECTIONS.iter().position(|s|s.name=="AI Skills").unwrap();
            }
            "pointer" => self.click(Pos2::new(action["x"].as_f64().ok_or("Missing pointer x")? as f32,
                action["y"].as_f64().ok_or("Missing pointer y")? as f32)),
            "drag_labels" => {
                let start = self.point(action["from"].as_str().ok_or("Missing drag source label")?)?;
                let end = self.point(action["to"].as_str().ok_or("Missing drag target label")?)?
                    + egui::vec2(0.0, action["dy"].as_f64().unwrap_or(0.0) as f32);
                self.drag(start, end);
            }
            "component_fixture" | "component_string_fixture" => {
                let mut project=crate::gate::audit::component_parameters_fixture();
                if action["kind"] == "component_string_fixture" {
                    project.components[0].root.inspector.component_parameters.push(crate::core::model::Variable::new("note",crate::core::model::VarType::String,""));
                }
                self.original=project.clone();self.app.open_project(project,None);self.app.left=LeftTab::Pages;
                self.app.prop_query="Component".into();
                self.ctx.data_mut(|data|data.insert_temp(egui::Id::new("widget_tree_only"),true));
            }
            "component_argument" => {
                let field=action["field"].as_str().ok_or("Missing component parameter name")?;
                let rect=self.ctx.data(|data|data.get_temp::<egui::Rect>(egui::Id::new(("inspector_input_rect",field))))
                    .ok_or("Component parameter input is not visible")?;
                if !rect.intersects(self.ctx.content_rect()) {return Err("Component parameter input is outside the viewport".into());}
                self.type_at(rect.center(),action["value"].as_str().ok_or("Missing component parameter value")?);
            }
            "component_clear_argument" => {
                let field=action["field"].as_str().ok_or("Missing component parameter name")?;
                let rect=self.ctx.data(|data|data.get_temp::<egui::Rect>(egui::Id::new(("component_parameter_clear_rect",field))))
                    .ok_or("Component parameter clear button is not visible")?;
                if !rect.intersects(self.ctx.content_rect()) {return Err("Component parameter clear button is outside the viewport".into());}
                self.click(rect.center());
            }
            "variable_fixture" => {
                use crate::core::model::*;
                let mut project = Project::blank("Variable picker verification");
                let mut button = Node::new(Kind::Button); button.name = "ContinueButton".into();
                let mut input = Node::new(Kind::TextField); input.name = "EmailField".into();
                project.pages[0].root.children = vec![button, input];
                self.original = project.clone();
                self.app.open_project(project, None);
                self.app.left = LeftTab::Pages;
                self.app.prop_query = "width".into();
                self.ctx.data_mut(|d|d.insert_temp(egui::Id::new("widget_tree_only"), true));
            }
            "variable_open" => {
                let node = self.app.selected.ok_or("Select a widget before opening its binding")?;
                let key = action["key"].as_str().unwrap_or("width");
                let response = self.ctx.read_response(crate::core::bindings::button_id(node, key)).ok_or("Binding button is not visible")?;
                self.click(response.rect.center());
            }
            "variable_key" => {
                let key=match action["key"].as_str().ok_or("Missing picker key")? {
                    "ArrowDown"=>Key::ArrowDown,"ArrowUp"=>Key::ArrowUp,"ArrowLeft"=>Key::ArrowLeft,
                    "ArrowRight"=>Key::ArrowRight,"Enter"=>Key::Enter,"Tab"=>Key::Tab,
                    _=>return Err("Unsupported picker key".into()),
                };
                for pressed in [true,false] {
                    self.draw(vec![Event::Key{key,physical_key:None,pressed,
                        repeat:pressed && action["repeat"].as_bool().unwrap_or(false),modifiers:Modifiers::NONE}]);
                }
            }
            "editor_key" => {
                let key=match action["key"].as_str() {
                    Some("Delete")=>Key::Delete,Some("Backspace")=>Key::Backspace,
                    Some("D")=>Key::D,Some("C")=>Key::C,Some("V")=>Key::V,Some("Z")=>Key::Z,
                    Some("ArrowUp")=>Key::ArrowUp,Some("ArrowDown")=>Key::ArrowDown,
                    _=>return Err("Unsupported editor key".into()),
                };
                let command=action["command"].as_bool().unwrap_or(false);
                let modifiers=Modifiers{command,mac_cmd:command,alt:action["alt"].as_bool().unwrap_or(false),
                    shift:action["shift"].as_bool().unwrap_or(false),..Modifiers::NONE};
                for pressed in [true,false] {
                    self.draw(vec![Event::Key{key,physical_key:None,pressed,repeat:false,modifiers}]);
                }
            }
            "variable_drag" => {
                let node = self.app.selected.ok_or("Select a widget before resizing its binding")?;
                let key = action["key"].as_str().unwrap_or("width");
                let grip = self.ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("variable_dialog_grip", node, key))))
                    .ok_or("Open the variable picker before resizing it")?;
                let start = grip.center();
                let end = start + egui::vec2(action["dx"].as_f64().unwrap_or(0.0) as f32,
                    action["dy"].as_f64().ok_or("Missing vertical drag distance")? as f32);
                self.drag(start, end);
            }
            "variable_scroll" => {
                let rect = self.ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("variable_scroll_rect")))
                    .ok_or("Open the variable picker before scrolling it")?;
                self.draw(vec![Event::PointerMoved(rect.center()), Event::MouseWheel {
                    unit:egui::MouseWheelUnit::Point, delta:egui::vec2(0.0,action["delta"].as_f64().unwrap_or(-500.0) as f32),
                    modifiers:Modifiers::NONE,
                }]);
            }
            "search_field" => {
                let hint = action["hint"].as_str().ok_or("Missing native search hint")?;
                let rect = self.ctx.data_mut(|d|d.get_temp::<egui::Rect>(egui::Id::new(("search_box_rect",hint))))
                    .ok_or("Native search field is not visible")?;
                self.type_at(rect.center(), action["value"].as_str().ok_or("Missing search text")?);
            }
            "settings_search" => {
                if self.app.left != LeftTab::Settings { return Err("Open App Settings first".into()); }
                let response = self.ctx.read_response(egui::Id::new("app_settings_search")).ok_or("Native settings search is not visible")?;
                self.type_at(response.rect.center(), action["value"].as_str().ok_or("Missing settings query")?);
            }
            "variable_argument" => {
                let key = action["key"].as_str().ok_or("Missing variable argument")?;
                let rect = self.ctx.data_mut(|d|d.get_temp::<egui::Rect>(egui::Id::new(("variable_argument",key))))
                    .ok_or("Native argument input is not visible")?;
                self.type_at(rect.center(), action["value"].as_str().ok_or("Missing argument value")?);
            }
            "files_fixture" => {
                let mut project=crate::core::model::Project::blank("File Explorer");
                project.pages.push(crate::core::model::page_from_template("Profile","ProfilePage"));
                project.components.push(crate::core::model::Component{id:crate::core::model::new_id(),name:"Header".into(),root:crate::core::model::Node::new(crate::core::model::Kind::Column)});
                for (name,context,arguments) in [("initializeApp",false,false),("finalizeApp",false,false),("requiresContext",true,false),("requiresArgument",false,true)] {
                    let mut file=crate::editor::code::custom::new_file(&project,"Actions");file.name=name.into();file.include_context=context;file.return_type="void".into();
                    if arguments{file.parameters.push(crate::editor::code::custom::Parameter{name:"input".into(),..Default::default()});}
                    file.source.clear();crate::editor::code::custom::update_signature(&mut file);project.custom_code.push(file);
                }
                for category in ["Widgets","Functions"]{let file=crate::editor::code::custom::new_file(&project,category);project.custom_code.push(file);}
                self.original=project.clone();self.app.open_project(project,None);self.app.left=LeftTab::Pages;
                self.ctx.data_mut(|d|{d.insert_temp(egui::Id::new("widget_tree_only"),false);d.insert_temp(egui::Id::new("file_explorer_scope"),0usize);});
            }
            "file_storage" => {
                // Exercise the production save path with a real filesystem
                // failure, confined to this validation session's directory.
                let path=match action["mode"].as_str() {
                    Some("blocked")=>{
                        let blocker=dir.join("blocked-parent");
                        std::fs::write(&blocker,b"not a directory").map_err(|e|e.to_string())?;
                        blocker.join("project.json")
                    },
                    Some("ready")=>dir.join("file-settings-project.json"),
                    Some("memory")=>{
                        self.app.no_save=true;
                        self.app.path=None;
                        self.app.toasts.clear();
                        return Ok(());
                    },
                    _=>return Err("Unknown file storage mode".into()),
                };
                self.app.path=Some(path);
                self.app.no_save=false;
                self.app.toasts.clear();
            }
            "file_control" => {
                let group=action["group"].as_str().unwrap_or("file_heading");
                if !["file_heading","rail_control","explorer_control","file_toolbar"].contains(&group){return Err("Invalid file control group".into());}
                let label=action["label"].as_str().ok_or("Missing control label")?;
                let rect=self.ctx.data_mut(|d|d.get_temp::<egui::Rect>(egui::Id::new((group,label)))).ok_or("Native file control is not visible")?;
                self.click(rect.center());
            }
            "file_context" => {
                let rect=self.ctx.data_mut(|d|d.get_temp::<egui::Rect>(egui::Id::new("file_source_toolbar"))).ok_or("Source toolbar is not visible")?;
                for pressed in [true,false] {
                    self.draw(vec![Event::PointerMoved(rect.center()),Event::PointerButton {
                        pos:rect.center(),button:egui::PointerButton::Secondary,pressed,modifiers:Modifiers::NONE,
                    }]);
                }
            }
            "file_row_control" => {
                let anchor = action["anchor"].as_str().ok_or("Missing row label")?;
                let label = action["label"].as_str().ok_or("Missing row control")?;
                let output = self.output.as_ref().ok_or("No native frame")?;
                let row = output.shapes.iter().find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == anchor
                        && text.pos.x > self.size[0] as f32 - 340.0
                        && shape.clip_rect.contains(text.pos + text.galley.size()/2.0) =>
                            Some(text.pos + text.galley.size()/2.0),
                    _ => None,
                }).ok_or_else(|| format!("Native settings row is not visible: {anchor}"))?;
                let point = output.shapes.iter().find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == label => {
                        let point = text.pos + text.galley.size()/2.0;
                        (point.x > row.x && (point.y-row.y).abs() < 8.0
                            && shape.clip_rect.contains(point)).then_some(point)
                    },
                    _ => None,
                }).ok_or_else(|| format!("Native settings row control is not visible: {anchor}/{label}"))?;
                self.click(point);
            }
            "file_select" => {
                let name=action["label"].as_str().ok_or("Missing file name")?;
                self.ctx.data_mut(|d|d.insert_temp(egui::Id::new("reveal_explorer_row"),name.to_string()));
                for _ in 0..3 {self.draw(vec![]);}
                let rect=self.ctx.data_mut(|d|d.get_temp::<egui::Rect>(egui::Id::new(("explorer_row",name))))
                    .ok_or_else(||format!("Native explorer row not found: {name}"))?;
                let point=self.output.as_ref().unwrap().shapes.iter().find_map(|shape|match &shape.shape{
                    egui::Shape::Text(text) if text.galley.job.text==name && text.pos.x>48.0 && text.pos.x<400.0 && text.pos.y>100.0
                        && rect.contains(text.pos+text.galley.size()/2.0)
                        && shape.clip_rect.contains(text.pos+text.galley.size()/2.0)=>Some(text.pos+text.galley.size()/2.0),_=>None,
                }).ok_or_else(||{
                    let seen:Vec<String>=self.output.as_ref().unwrap().shapes.iter().filter_map(|shape|match &shape.shape{
                        egui::Shape::Text(text) if text.galley.job.text==name=>Some(format!("{:?} clip {:?}",text.pos,shape.clip_rect)),_=>None}).collect();
                    format!("Native explorer row not visible: {name} (row {rect:?}; drawn {seen:?})")
                })?;
                self.click(point);
            }
            "source_name_input" | "source_description_input" => {
                let field=action["kind"].as_str().unwrap();
                let response=self.ctx.read_response(egui::Id::new((field,self.app.schema.code_sel)))
                    .ok_or("Native source name input is not visible")?;
                if !response.rect.is_positive() || !self.ctx.content_rect().contains(response.rect.center()) {
                    return Err("Native source name input is outside the viewport".into());
                }
                self.type_at(response.rect.center(),action["value"].as_str().ok_or("Missing source name")?);
                if field=="source_name_input" {
                    self.draw(vec![Event::Key{key:Key::Tab,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers::NONE}]);
                }
            }
            "file_input" => {
                let field=action["field"].as_str().ok_or("Missing file input field")?;
                let path=self.app.file_editor.path.clone().unwrap_or_default();
                let index=action["index"].as_u64().unwrap_or(0) as usize;
                let id=match field{
                    "folder"=>egui::Id::new("new_explorer_folder"),
                    "source"=>egui::Id::new(("file_source",&path)),
                    "entry_name"=>egui::Id::new(("file_entry_name",path.as_str(),index)),
                    "entry_value"=>egui::Id::new(("file_entry_value",path.as_str(),index)),
                    "variable_name"=>egui::Id::new(("file_variable_name",path.as_str(),index)),
                    "variable_value"=>egui::Id::new(("file_variable_value",path.as_str(),index)),
                    _=>return Err("Unknown file input".into()),
                };
                let response=self.ctx.read_response(id).ok_or("Native file input is not visible")?;
                let mut point=response.rect.center();point.y=point.y.min(self.size[1] as f32-70.0);
                self.click(point);
                self.draw(vec![Event::Key{key:Key::A,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers{command:true,mac_cmd:true,..Modifiers::NONE}}]);
                let value=action["value"].as_str().ok_or("Missing file input value")?;
                if value.is_empty(){self.draw(vec![Event::Key{key:Key::Backspace,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers::NONE}]);}else{self.draw(vec![Event::Text(value.into())]);}
            }
            "file_scroll" => self.draw(vec![Event::PointerMoved(Pos2::new(action["x"].as_f64().unwrap_or(250.0) as f32,action["y"].as_f64().unwrap_or(400.0) as f32)),Event::MouseWheel{unit:egui::MouseWheelUnit::Point,delta:egui::vec2(0.0,action["delta"].as_f64().unwrap_or(-500.0) as f32),modifiers:Modifiers::NONE}]),
            "verify_files" | "verify_state" => {
                let state=self.state();
                for (key,value) in action["expected"].as_object().ok_or("Missing expected file observations")? {
                    if matches!(key.as_str(),"visible_text_contains"|"visible_text_excludes"|"file_visible_left_contains"|"file_visible_left_excludes"|"canvas_text_contains"|"canvas_text_excludes") {
                        let labels = &state[if key.starts_with("file_") {"file_visible_left"} else if key.starts_with("canvas_") {"canvas_text"} else {"visible_text"}];
                        for label in value.as_array().ok_or("Visible text assertions need a list")? {
                            if labels.as_array().is_some_and(|labels|labels.contains(label)) != key.ends_with("contains") {
                                return Err(format!("Visible text assertion failed: {key}: {label}"));
                            }
                        }
                        continue;
                    }
                    if matches!(key.as_str(),"file_source_contains"|"file_source_excludes") {
                        let source=state["file_source"].as_str().ok_or("No file source")?;
                        for needle in value.as_array().ok_or("Source assertions need a list")? {
                            let needle=needle.as_str().ok_or("Source assertion must be text")?;
                            if source.contains(needle)!=(key=="file_source_contains") {return Err(format!("Source check failed: {key} {needle:?}"));}
                        }
                        continue;
                    }
                    let same_number=state.get(key).filter(|actual|actual.is_number()&&value.is_number())
                        .is_some_and(|actual|actual.as_f64()==value.as_f64());
                    if state.get(key)!=Some(value)&&!same_number{return Err(format!("Expected {key}={value}; found {}",state[key]));}
                }
            }
            "files_reload_editor" => {
                let path=dir.join("file-settings-project.json");
                crate::studio::save_project(&path,&self.app.project).map_err(|e|e.to_string())?;
                let loaded=crate::core::model::project_from_json(&std::fs::read_to_string(&path).map_err(|e|e.to_string())?)?;
                self.app.open_project(loaded,Some(path));
                self.app.left=LeftTab::Pages;
            }
            "files_roundtrip_export" => {
                let path=dir.join("file-settings-project.json");
                crate::studio::save_project(&path,&self.app.project).map_err(|e|e.to_string())?;
                let loaded=crate::core::model::project_from_json(&std::fs::read_to_string(&path).map_err(|e|e.to_string())?)?;
                if self.app.project!=loaded{return Err("File settings did not survive save/reload".into());}
                crate::export::codegen::export(&loaded,&dir.join("flutter-export")).map_err(|e|e.to_string())?;
                let expected=crate::export::codegen::all_files(&loaded);
                for file in &expected {
                    if crate::editor::code::file_editor::FILES.iter().any(|f|f.2==file.path){
                        let actual=std::fs::read_to_string(dir.join("flutter-export").join(&file.path)).map_err(|e|e.to_string())?;
                        if file.path==crate::editor::code::file_editor::MAIN && actual!=file.text {return Err(format!("Exported file differs: {}",file.path));}
                        if let Some(settings)=crate::editor::code::file_editor::configuration(&loaded).files.get(&file.path){
                            for entry in &settings.entries {
                                // XML snippet names are editor labels. Their emitted keys,
                                // resolved values and markup are checked by the independent
                                // XML/export verifier, not this scalar-entry assertion.
                                if entry.kind=="XML" {continue;}
                                if !actual.contains(&entry.name) {return Err(format!("Missing exported entry {}",entry.name));}
                                if !entry.value.is_empty() && !actual.contains(&entry.value.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")){return Err(format!("Missing exported entry value {}",entry.name));}
                            }
                        }
                    }
                }
            }
            "dynamic_fixture" | "dynamic_deep_fixture" => {
                use crate::core::model::{Kind, Node};
                let mut fixture=crate::gate::audit::object_project();
                fixture.pages[0].name="HomePage".into();
                fixture.pages[0].root.name="PageLayout".into();
                fixture.pages[0].root.children[0].name="Title".into();
                let mut second=Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
                second.name="SecondList".into();
                let mut container=Node::new(Kind::Container).kids(vec![Node::new(Kind::Text)]);
                container.name="SingleContainer".into();
                fixture.pages[0].root.children.extend([second,container]);
                if action["kind"]=="dynamic_deep_fixture" {
                    let mut typed=Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
                    typed.name="TypedQueryList".into();
                    typed.inspector.dynamic=fixture.pages[0].root.children[1].inspector.dynamic.clone();
                    typed.inspector.backend=Some(crate::editor::property::inspector::BackendQuery {
                        source:fixture.collections.first().map(|c|c.name.clone()).unwrap_or_default(),
                        ..Default::default()
                    });
                    let mut single=typed.cloned_fresh();single.name="SingleQueryList".into();
                    single.inspector.backend.as_mut().unwrap().single=true;
                    fixture.pages[0].root.children.extend([typed,single]);
                }
                fixture.components[0].root.name="ComponentList".into();
                self.original=fixture.clone();
                self.app.open_project(fixture,None);
                self.app.left=LeftTab::Pages;
                self.app.prop_query.clear();
                self.app.right=crate::studio::RightTab::Properties;
                self.ctx.data_mut(|data|data.insert_temp(egui::Id::new("widget_tree_only"),true));
            }
            "dynamic_component_fixture" => {
                self.app.editing=Editing::Component(self.app.project.components[0].id);
                self.app.selected=None;
                self.app.right=crate::studio::RightTab::Properties;
            }
            "tree_select" => {
                let name=action["label"].as_str().ok_or("Missing tree label")?;
                let point=self.output.as_ref().unwrap().shapes.iter().find_map(|shape|match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text==name && text.pos.x>48.0 && text.pos.x<400.0 && text.pos.y>128.0
                        && shape.clip_rect.contains(text.pos+text.galley.size()/2.0)=>Some(text.pos+text.galley.size()/2.0),
                    _=>None,
                }).ok_or_else(||format!("No visible tree row: {name}"))?;
                self.click(point);
                let selected=self.app.selected_node().map(|node|node.display_name());
                let expected=if name==self.app.editing_name(){None}else{Some(name.to_string())};
                if selected!=expected { return Err(format!("Tree selection expected {expected:?}, found {selected:?}")); }
            }
            "verify_dynamic_selection" => {
                let state=self.state();
                if state["selected_name"]!=action["selected_name"] {
                    return Err(format!("Expected selected widget {}, found {}",action["selected_name"],state["selected_name"]));
                }
                let supported=matches!(action["selected_name"].as_str(),Some("CategoryList"|"SecondList"|"ComponentList"));
                for key in ["dynamic_heading_visible","dynamic_tab_visible"] {
                    if state[key].as_bool()!=Some(supported) { return Err(format!("Incorrect {key} for selected widget: {state}")); }
                }
                let configured=self.app.selected_node().is_some_and(|node|node.inspector.dynamic.is_some());
                if configured!=action["configured"].as_bool().ok_or("Missing expected configuration state")? {
                    return Err("The selected widget has an unexpected configuration".into());
                }
                if state["dynamic_settings_visible"].as_bool()!=Some(supported&&configured) {
                    return Err("Settings do not match the selected widget's own configuration".into());
                }
                let mut expected=self.original.clone();
                for (actual,original) in self.app.project.pages[0].root.children.iter().zip(expected.pages[0].root.children.iter_mut()) {
                    if original.name=="SecondList" { original.inspector.dynamic=actual.inspector.dynamic.clone(); }
                }
                if matches!(self.app.editing,Editing::Component(_)) {
                    expected.components[0].root.inspector.dynamic=self.app.project.components[0].root.inspector.dynamic.clone();
                }
                if self.app.project!=expected { return Err("Dynamic Children modified another widget's configuration".into()); }
            }
            "dynamic_input" => {
                let id=self.app.selected.ok_or("Select a generator widget")?;
                let field=match action["field"].as_str() {
                    Some("max")=>"dynamic_max_items",Some("name")=>"dynamic_variable_name",
                    _=>return Err("Unknown generator field".into()),
                };
                if !action["append"].as_bool().unwrap_or(false) {
                    let response=self.ctx.read_response(egui::Id::new((field,id))).ok_or("Generator input not visible")?;
                    self.click(response.rect.center());
                    self.draw(vec![Event::Key{key:Key::A,physical_key:None,pressed:true,repeat:false,
                        modifiers:Modifiers{command:true,mac_cmd:true,..Modifiers::NONE}}]);
                }
                let value=action["value"].as_str().ok_or("Missing input value")?;
                if value.is_empty() {
                    self.draw(vec![Event::Key{key:Key::Backspace,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers::NONE}]);
                } else { self.draw(vec![Event::Text(value.into())]); }
            }
            "verify_dynamic_rules" => {
                let state=self.state();
                for (key,value) in action["expected"].as_object().ok_or("Missing expected observations")? {
                    if state.get(key)!=Some(value) { return Err(format!("Expected {key}={value}, found {}",state[key])); }
                }
                let mut expected=self.original.clone();
                for node in &mut expected.pages[0].root.children {
                    if matches!(node.name.as_str(),"CategoryList"|"SecondList"|"TypedQueryList"|"SingleQueryList") {
                        let actual=self.app.project.pages[0].root.find(node.id).ok_or("Fixture widget disappeared")?;
                        node.inspector.dynamic=actual.inspector.dynamic.clone();
                        if let (Some(query),Some(actual))=(&mut node.inspector.backend,&actual.inspector.backend) {query.single=actual.single;}
                    }
                }
                if expected!=self.app.project { return Err("Generator edits affected another widget or property".into()); }
            }
            "named_search_fixture" => {
                // Isolated verification data, never a user project.
                let mut fixture = self.original.clone();
                fixture.components = ["ProfileHeader", "Credit Card"].into_iter().map(|name|
                    crate::core::model::Component { id:crate::core::model::new_id(), name:name.into(),
                        root:crate::core::model::Node::new(crate::core::model::Kind::Container) }).collect();
                fixture.custom_code = ["WeatherSummary", "ProfileSummary", "CreditCardWidget"].into_iter().map(|name|
                    crate::editor::data::sources::SourceFile { name:name.into(), category:"Widgets".into(),
                        ..Default::default() }).collect();
                self.original = fixture.clone();
                self.app.open_project(fixture, Some(dir.join("search-fixture.json")));
                self.app.left = LeftTab::Palette;
            }
            "palette_tab" => {
                let index = action["index"].as_u64().ok_or("Missing tab index")? as usize;
                let rect = self.ctx.data_mut(|data| data.get_temp::<egui::Rect>(
                    egui::Id::new(("palette_tab_control", index)))).ok_or("Native palette tab not found")?;
                self.click(rect.center());
            }
            "named_filter" => {
                if self.app.left != LeftTab::Components { return Err("Open Components first".into()); }
                let index = action["index"].as_u64().ok_or("Missing filter index")? as usize;
                let rect = self.ctx.data_mut(|data| data.get_temp::<egui::Rect>(
                    egui::Id::new(("component_palette_filter_control", index))))
                    .ok_or("Native component filter not found")?;
                self.click(rect.center());
            }
            "verify_named_results" => {
                let state = self.state();
                if state["visible_named_results"] != action["results"] {
                    return Err(format!("Expected visible results {}, found {}", action["results"], state["visible_named_results"]));
                }
                if !state["project_unchanged"].as_bool().unwrap_or(false) {
                    return Err("Searching changed fixture contents".into());
                }
            }
            "widget_tree" => {
                let glyph = "\u{e919}";
                let point = self.output.as_ref().unwrap().shapes.iter().find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == glyph && text.pos.x < 48.0 =>
                        Some(text.pos + text.galley.size()/2.0),
                    _ => None,
                }).ok_or("Native widget-tree rail button not found")?;
                self.click(point);
            }
            "verify_selected_widget_icon" => {
                let kind = self.app.selected_node().ok_or("Select a widget first")?.kind;
                if self.app.left != LeftTab::Pages { return Err("Open the widget tree first".into()); }
                let reference: Value = serde_json::from_str(include_str!("../../../../evidence/widget-icons20261111/reference.json")).unwrap();
                let key = serde_json::to_value(kind).unwrap();
                let expected = &reference["icons"][key.as_str().unwrap()];
                let glyph = char::from_u32(expected["codepoint"].as_u64().unwrap() as u32).unwrap().to_string();
                let family = expected["family"].as_str().unwrap();
                let mut tree = false;
                let mut inspector = false;
                for shape in &self.output.as_ref().unwrap().shapes {
                    let egui::Shape::Text(text) = &shape.shape else { continue; };
                    if !shape.clip_rect.contains(text.pos + text.galley.size()/2.0) { continue; }
                    let job = &text.galley.job;
                    let correct_icon = job.sections.iter().any(|section| {
                        matches!(&section.format.font_id.family, egui::FontFamily::Name(name) if name.as_ref() == family)
                            && job.text[section.byte_range.clone()].trim() == glyph
                    });
                    if !correct_icon { continue; }
                    tree |= text.pos.x > 48.0 && text.pos.x < 400.0 && job.text == glyph;
                    inspector |= text.pos.x > self.size[0] as f32 - 330.0
                        && job.text == format!("{glyph}  {}", kind.label());
                }
                if !tree || !inspector { return Err(format!("Expected original {family} icon in tree and inspector; tree={tree}, inspector={inspector}")); }
                std::fs::write(dir.join("selected-widget-icon.json"), serde_json::to_vec_pretty(&json!({
                    "kind":kind,"codepoint":expected["codepoint"],"family":family,
                    "tree":tree,"inspector":inspector,"frame":self.frame})).unwrap())
                    .map_err(|error| error.to_string())?;
            }
            "verify_widget_icon" => {
                self.verify_widget_icon(action)?;
            }
            "verify_all_widget_icons" => {
                if self.app.left != LeftTab::Palette { return Err("Open the palette first".into()); }
                let reference: Value = serde_json::from_str(include_str!("../../../../evidence/widget-icons20261111/reference.json")).unwrap();
                let mut kinds = vec![];
                for section in crate::core::model::PALETTE {
                    for kind in section.kinds {
                        if !kinds.contains(kind) { kinds.push(*kind); }
                    }
                }
                for view in ["grid", "list"] {
                    self.action(&json!({"kind":"palette_view","view":view}), dir)?;
                    for kind in &kinds {
                        self.action(&json!({"kind":"palette_search","value":kind.label()}), dir)?;
                        for _ in 0..4 { self.draw(vec![]); }
                        let key = serde_json::to_value(kind).unwrap();
                        let expected = &reference["icons"][key.as_str().unwrap()];
                        self.verify_widget_icon(&json!({"label":kind.label(),
                            "codepoint":expected["codepoint"],"family":expected["family"]}))?;
                    }
                    for label in crate::core::model::PAGE_ELEMENTS {
                        self.action(&json!({"kind":"palette_search","value":label}), dir)?;
                        for _ in 0..4 { self.draw(vec![]); }
                        let key = if *label == "End Drawer" { "Drawer" } else { label };
                        let expected = &reference["page_elements"][key];
                        self.verify_widget_icon(&json!({"label":label,
                            "codepoint":expected["codepoint"],"family":expected["family"]}))?;
                    }
                }
                std::fs::write(dir.join("widget-icon-checks.json"), serde_json::to_vec_pretty(&self.icon_checks).unwrap())
                    .map_err(|error| error.to_string())?;
            }
            "palette_view" => {
                if self.app.left != LeftTab::Palette { return Err("Open the palette before changing its view".into()); }
                let list = match action["view"].as_str() {
                    Some("grid") => false, Some("list") => true, _ => return Err("Unknown palette view".into()),
                };
                // The GridView tile reuses the grid glyph. Target the actual
                // toggle's response rectangle, not a text/glyph search.
                let rect = self.ctx.data_mut(|data| data.get_temp::<egui::Rect>(
                    egui::Id::new(("palette_view_toggle", list))))
                    .ok_or("Native palette view button not found")?;
                self.click(rect.center());
            }
            "palette_project" => {
                let slot = match action["project"].as_str() {
                    Some("a") => "a", Some("b") => "b", _ => return Err("Unknown project fixture".into()),
                };
                self.app.save(&mut self.storage);
                self.app.open_project(self.original.clone(), Some(dir.join(format!("project-{slot}.json"))));
                self.app.left = LeftTab::Palette;
                self.app.sync_palette_view(&mut self.storage);
            }
            "palette_restart" => {
                self.app.save(&mut self.storage);
                self.storage = PreferenceStorage::load(self.storage.path.clone());
                let path = self.app.path.clone();
                let mut fresh = crate::studio::window::open(FlowApp::scene(&self.ctx, &self.args));
                fresh.open_project(self.original.clone(), path);
                fresh.left = LeftTab::Palette;
                fresh.load_preferences(&self.storage);
                fresh.sync_palette_view(&mut self.storage);
                self.app = fresh;
            }
            "verify_palette_view" => {
                let state = self.state();
                for key in ["palette_view", "palette_project", "palette_stored_view"] {
                    if state[key] != action[key] { return Err(format!("Expected {key}={}, got {}", action[key], state[key])); }
                }
                if !state["project_unchanged"].as_bool().unwrap_or(false) {
                    return Err("Changing palette preference modified project content".into());
                }
            }
            "palette" => { let point = self.point("\u{e959}")?; self.click(point); }
            "palette_search" | "named_search" => {
                if !matches!(self.app.left, LeftTab::Palette | LeftTab::Components) { return Err("Open the native palette first".into()); }
                let hint = if self.app.left == LeftTab::Components { "Search component or custom widget..." } else { "Search widget..." };
                let rect = self.ctx.data_mut(|data| data.get_temp::<egui::Rect>(
                    egui::Id::new(("search_box_rect", hint))))
                    .ok_or("Native widget search field not found")?;
                self.click(rect.center());
                let modifiers = Modifiers { command: true, mac_cmd: true, ..Modifiers::NONE };
                self.draw(vec![Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers }]);
                let value = action["value"].as_str().unwrap_or("");
                if value.is_empty() {
                    self.draw(vec![Event::Key { key: Key::Backspace, physical_key: None,
                        pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
                } else { self.draw(vec![Event::Text(value.to_string())]); }
            }
            "verify_palette" => {
                let state = self.state();
                if !state["palette_summary_visible"].as_bool().unwrap_or(false) {
                    return Err("Native palette summary is missing".into());
                }
                for (key, expected) in [("palette_count", "widgets"), ("page_element_count", "pages")] {
                    if state[key] != action[expected] {
                        return Err(format!("Expected {key}={}, found {}", action[expected], state[key]));
                    }
                }
                if self.app.project != self.original { return Err("Palette verification changed project data".into()); }
            }
            "undo" => {
                let point = self.point(&crate::render::nav_icons::glyph("undo_outlined").to_string())?;
                self.click(point);
            }
            "click" => { let point = self.point(action["label"].as_str().unwrap_or(""))?; self.click(point); }
            // Types `value` into the field at x, y, or the one showing `label` (its hint or value): the marketplace's search,
            // Test Live's Flutter SDK folder.
            "type" => {
                let point = match action["label"].as_str() {
                    Some(label) => self.point(label)?,
                    None => Pos2::new(action["x"].as_f64().ok_or("Missing x")? as f32, action["y"].as_f64().ok_or("Missing y")? as f32),
                };
                self.type_at(point, action["value"].as_str().unwrap_or(""));
            }
            // Draws until the Test Live run reaches `until` ("imported", "ready", or "done": ready or failed).
            // A template of the local marketplace opened as « Clone for Free » does (its source `<root>/templates/<id>.pbtxt`,
            // its media from `<root>/template-assets` or $FULLAPP_TEMPLATE_ASSETS), on the page named `page`; `element`
            // picks one of its Scaffold's parts (« AppBar », « Drawer », « End Drawer »), `widget` a widget by its name.
            "open_template" => {
                let root = std::path::PathBuf::from(action["root"].as_str().unwrap_or("marketplace-local"));
                let id = action["id"].as_str().ok_or("Missing template id")?;
                let (mut project, _) = crate::marketplace::import::import(&root, id, crate::marketplace::import::Media::Cached)?;
                crate::studio::prepare_opened(&mut project);
                self.original = project.clone();
                self.app.open_project(project, None);
                if let Some(name) = action["page"].as_str() {
                    let page = self.app.project.pages.iter().find(|p| p.name == name).ok_or(format!("No page {name}"))?.id;
                    self.app.editing = Editing::Page(page);
                }
                self.app.selected = None;
                for _ in 0..4 { self.draw(vec![]); }
                // The canvas, not the notice of the custom code said with the standard names.
                self.app.dialogs.code_rewrites.clear();
                if let Some(element) = action["element"].as_str() {
                    let page = self.app.page().map(|p| p.id).ok_or("No page open")?;
                    if element == "AppBar" { crate::editor::property::select_page_element(&self.ctx, page, Some("AppBar")); }
                    else { crate::editor::left::page_elements::select(&mut self.app, &self.ctx, element); }
                }
                if let Some(name) = action["widget"].as_str() {
                    let id = self.app.page().and_then(|p| { let mut found = None; p.walk_all(&mut |n| if found.is_none() && (n.name == name || n.props.text() == name) { found = Some(n.id) }); found });
                    self.app.selected = Some(id.ok_or(format!("No widget {name}"))?);
                }
                for _ in 0..8 { self.draw(vec![]); }
            }
            "wait_test_live" => {
                let until = action["until"].as_str().unwrap_or("done").to_string();
                let timeout = std::time::Duration::from_secs(action["timeout"].as_u64().unwrap_or(900));
                let began = std::time::Instant::now();
                loop {
                    self.draw(vec![]);
                    let live = self.app.test_live.as_ref().ok_or("No Test Live run")?;
                    let ready = live.url.is_some();
                    let reached = match until.as_str() {
                        "imported" => live.imported.is_some() || live.failure.is_some(),
                        "ready" => ready,
                        _ => ready || live.failure.is_some(),
                    };
                    if reached { break; }
                    if began.elapsed() > timeout { return Err(format!("Test Live didn't reach {until} in time")); }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
            }
            "toolbar" | "toolbar_hover" => {
                let label = match action["control"].as_str().unwrap_or("") {
                    "search" => "Search or run a command…".to_string(),
                    "preview" => crate::render::nav_icons::glyph("visibility_outlined").to_string(),
                    "code" => crate::render::nav_icons::glyph("code_outlined").to_string(),
                    _ => return Err("Unknown native toolbar control".into()),
                };
                let point = self.output.as_ref().unwrap().shapes.iter().find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == label => {
                        let center = text.pos + text.galley.size() / 2.0;
                        (center.y < 48.0 && shape.clip_rect.contains(center)).then_some(center)
                    }, _ => None,
                }).ok_or("Native toolbar glyph not found")?;
                if action["kind"] == "toolbar_hover" {
                    self.draw(vec![Event::PointerMoved(point)]);
                    for _ in 0..40 { self.draw(vec![]); }
                } else { self.click(point); }
            }
            "search" => {
                if !self.app.page_overview.open { return Err("The native overview is closed".into()); }
                let rect = self.ctx.read_response(egui::Id::new("page_overview_search"))
                    .ok_or("Native search field not found")?.rect;
                self.click(rect.center());
                let modifiers = Modifiers { command: true, mac_cmd: true, ..Modifiers::NONE };
                self.draw(vec![Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers }]);
                let value = action["value"].as_str().unwrap_or("");
                // egui ignores an empty Text event; clearing an input requires
                // an actual deletion key, as it does with a physical keyboard.
                if value.is_empty() {
                    self.draw(vec![Event::Key { key: Key::Backspace, physical_key: None,
                        pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
                } else { self.draw(vec![Event::Text(value.to_string())]); }
            }
            "escape" => self.draw(vec![Event::Key { key: Key::Escape, physical_key: None,
                pressed: true, repeat: false, modifiers: Modifiers::NONE }]),
            "inspector_top" => self.draw(vec![Event::PointerMoved(Pos2::new(self.size[0] as f32 - 100.0, 180.0)),
                Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0,4000.0), modifiers: Modifiers::NONE }]),
            "scroll" => self.draw(vec![Event::PointerMoved(Pos2::new(self.size[0] as f32 / 2.0, self.size[1] as f32 / 2.0)),
                Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0,
                    action["delta"].as_f64().unwrap_or(-500.0) as f32), modifiers: Modifiers::NONE }]),
            "resize" => self.size = [action["width"].as_u64().unwrap_or(1600).clamp(800, 2000) as u32,
                action["height"].as_u64().unwrap_or(1000).clamp(600, 1400) as u32],
            "verify_overview" => {
                if !self.app.page_overview.open { return Err("Open the overview before verifying it".into()); }
                if self.app.project != self.original { return Err("Browsing changed project data".into()); }
                let state = self.state();
                let cards = state["overview_cards"].as_array().unwrap();
                if cards.is_empty() {
                    if !state["overview_empty_message"].as_bool().unwrap_or(false) {
                        return Err("Missing original empty-state message".into());
                    }
                } else {
                    let first = &cards[0];
                    let width = first["width"].as_f64().unwrap();
                    let height = first["height"].as_f64().unwrap();
                    let top = first["top"].as_f64().unwrap();
                    let row: Vec<_> = cards.iter().take_while(|card| card["top"].as_f64() == Some(top)).collect();
                    let expected = match (self.size[0], self.app.page_overview.bezels) {
                        (1000, false) | (1000, true) => 4,
                        (1600, false) => 6, (1600, true) => 7,
                        (1100, false) => 4, (1100, true) => 5,
                        _ => return Err("No independent geometry expectation for this size".into()),
                    };
                    if cards.len() > 7 && row.len() != expected {
                        return Err(format!("Expected {expected} first-row cards, found {}", row.len()));
                    }
                    if !self.app.page_overview.bezels && (height - width - 40.0).abs() > 0.1 {
                        return Err("Unframed tile must have a square body plus 40-point title".into());
                    }
                    if self.app.page_overview.bezels && height <= width + 40.0 {
                        return Err("Framed page must retain its portrait ratio".into());
                    }
                    if row.len() > 1 && (row[1]["left"].as_f64().unwrap()
                        - first["left"].as_f64().unwrap() - width - 24.0).abs() > 0.1 {
                        return Err("Expected the original 24-point grid gap".into());
                    }
                }
            }
            "canvas" => {
                if self.app.page_overview.open { return Err("Close the native overview first".into()); }
                let key = action["control"].as_str().unwrap_or("");
                let point = self.ctx.read_response(egui::Id::new(("canvas_preview_control", key)))
                    .ok_or("Native canvas control not found")?.rect.center();
                self.click(point);
            }
            "capture" => {
                let rect = self.ctx.data_mut(|data| data.get_temp::<egui::Rect>(egui::Id::new("canvas_capture_rect")))
                    .ok_or("Native canvas rectangle not found")?;
                let rgba = image::load_from_memory(&self.png).map_err(|error| error.to_string())?.into_rgba8();
                let image = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
                // The validation adapter supplies its actual framebuffer in
                // place of the OS screenshot event. The production handler
                // performs the crop/save; the OS file picker is not exercised.
                self.app.canvas.capture = Some((dir.join("downloaded-canvas.png"), rect, 1.0));
                self.draw(vec![Event::Screenshot { viewport_id: egui::ViewportId::ROOT,
                    user_data: egui::UserData::default(), image: std::sync::Arc::new(image) }]);
            }
            _ => return Err("Unknown validation action".into()),
        }
        Ok(())
    }

    fn verify_widget_icon(&mut self, expected: &Value) -> Result<(), String> {
        let glyph = char::from_u32(expected["codepoint"].as_u64().ok_or("Missing expected codepoint")? as u32)
            .ok_or("Invalid expected codepoint")?;
        let family = expected["family"].as_str().ok_or("Missing expected family")?;
        let label = expected["label"].as_str().ok_or("Missing expected label")?;
        let output = self.output.as_ref().ok_or("No native frame")?;
        let visible: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.pos.x > 48.0 && text.pos.x < 400.0 && text.pos.y > 150.0
                && shape.clip_rect.contains(text.pos + text.galley.size()/2.0) => Some(text),
            _ => None,
        }).collect();
        if !visible.iter().any(|text| text.galley.job.text == label
            || text.galley.job.text == format!("{glyph}  {label}")) {
            return Err(format!("Missing visible widget label: {label}"));
        }
        let found = visible.iter().find_map(|text| text.galley.job.sections.iter().find_map(|section| {
            let egui::FontFamily::Name(name) = &section.format.font_id.family else { return None; };
            let value = &text.galley.job.text[section.byte_range.clone()];
            (name.as_ref() == family && value.trim() == glyph.to_string())
                .then(|| json!({"label":label,"glyph":glyph.to_string(),"codepoint":glyph as u32,
                    "family":name,"x":text.pos.x,"y":text.pos.y,
                    "view":if self.app.palette.list {"list"} else {"grid"},
                    "width":self.size[0],"height":self.size[1],"frame":self.frame}))
        })).ok_or_else(|| format!("Incorrect or missing icon for {label}: {family} U+{:04X}", glyph as u32))?;
        if self.app.project != self.original { return Err("Icon inspection changed project content".into()); }
        self.icon_checks.push(found);
        Ok(())
    }

    /// The actions of the project open (its pages', components' and blocks'), as the marketplace bench counts them.
    fn project_actions(&self) -> usize {
        let mut n = 0usize;
        let mut count = |l: &[crate::core::model::Action]| crate::action::walk(l, &mut |_| n += 1);
        for p in &self.app.project.pages { count(&p.on_load); count(&p.on_dispose); p.root.walk(&mut |x| for f in &x.flows { count(&f.actions) }); }
        for c in &self.app.project.components { count(&c.root.inspector.component_on_init); c.root.walk(&mut |x| for f in &x.flows { count(&f.actions) }); }
        for b in &self.app.project.action_blocks { count(&b.actions); }
        n
    }

    fn state(&self) -> Value {
        let inspector_text_visible=|label:&str|self.output.as_ref().is_some_and(|output|
            output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(text)
                if text.pos.x>self.size[0] as f32-400.0 && text.galley.job.text==label
                && shape.clip_rect.contains(text.pos+text.galley.size()/2.0))));
        let mut visible_named_results = vec![];
        if self.app.left == LeftTab::Components {
            if let Some(output) = &self.output {
                for (kind,name) in self.app.project.components.iter().map(|c|("component",&c.name))
                    .chain(self.app.project.custom_code.iter().filter(|f|f.category=="Widgets").map(|f|("widget",&f.name))) {
                    let salt = if kind == "component" { "component_palette_widget" } else { "custom_palette_widget" };
                    let rect = self.ctx.data_mut(|data|data.get_temp::<egui::Rect>(egui::Id::new((salt,name))));
                    if let Some(top) = output.shapes.iter().find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) if text.galley.job.text == *name
                            && rect.is_some_and(|r|r.contains(text.pos))
                            && shape.clip_rect.contains(text.pos+text.galley.size()/2.0) => Some(text.pos.y),
                        _ => None,
                    }) {
                        visible_named_results.push((top,json!({"kind":kind,"name":name})));
                    }
                }
            }
        }
        visible_named_results.sort_by(|a,b|a.0.total_cmp(&b.0));
        let visible_named_results: Vec<_> = visible_named_results.into_iter().map(|(_,v)|v).collect();
        let palette_count = crate::core::model::palette_widget_count(&self.app.palette.query);
        let page_element_count = crate::core::model::PAGE_ELEMENTS.iter()
            .filter(|label| crate::core::model::page_element_matches(label, &self.app.palette.query)).count();
        let summary = crate::core::model::palette_summary(&self.app.palette.query);
        let palette_summary_visible = self.app.left == LeftTab::Palette && self.output.as_ref().is_some_and(|output|
            output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
                if text.galley.job.text == summary && shape.clip_rect.contains(text.pos))));
        let query = self.app.page_overview.query.trim().to_lowercase();
        let cards: Vec<_> = if self.app.page_overview.open {
            self.app.project.pages.iter().filter(|page| page.name.to_lowercase().contains(&query))
                .map(|page| page.name.clone()).collect()
        } else { vec![] };
        let overview_cards: Vec<_> = if self.app.page_overview.open {
            self.app.project.pages.iter().filter(|page| page.name.to_lowercase().contains(&query))
                .filter_map(|page| self.ctx.read_response(egui::Id::new(("page_overview_card", page.id)))
                    .map(|response| json!({"name":page.name,"left":response.rect.left(),
                        "top":response.rect.top(),"width":response.rect.width(),"height":response.rect.height()}))).collect()
        } else { vec![] };
        let overview_empty_message = self.output.as_ref().is_some_and(|output| output.shapes.iter().any(|shape|
            matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == "No pages match your search")));
        let dynamic_observations=json!({
            "dynamic_max_value":self.app.selected_node().and_then(|node|node.inspector.dynamic.as_ref()).map(|dynamic|dynamic.max_items),
            "dynamic_max_text":self.app.selected_node().and_then(|node|node.inspector.dynamic.as_ref().map(|dynamic|
                self.ctx.data_mut(|data|data.get_temp::<(i64,String)>(egui::Id::new(("dynamic_max_items",node.id))))
                    .map(|(_,text)|text).unwrap_or_else(||dynamic.max_items_text()))),
            "dynamic_name":self.app.selected_node().and_then(|node|node.inspector.dynamic.as_ref()).map(|dynamic|&dynamic.variable),
            "dynamic_name_valid":self.app.selected_node().and_then(|node|node.inspector.dynamic.as_ref())
                .map(|dynamic|crate::editor::property::inspector::dynamic_name_error(&dynamic.variable).is_none()),
            "dynamic_preview_count":self.app.selected_node().and_then(|node|crate::editor::property::inspector::expand_dynamic(node,&self.app.project,&crate::render::Runtime::from_project(&self.app.project)))
                .map(|node|node.children.len()),
            "dynamic_backend_single":self.app.selected_node().and_then(|node|node.inspector.backend.as_ref()).map(|query|query.single),
        });
        let file_path=self.app.file_editor.path.clone();
        let draft=file_path.as_ref().and_then(|path|self.app.file_editor.drafts.get(path));
        let file_errors=draft.zip(file_path.as_ref()).map(|(d,p)|crate::editor::code::file_editor::errors_for(&self.app.project,p,&d.settings)).unwrap_or_default();
        let file_saved=file_path.as_ref().map(|path|crate::editor::code::file_editor::configuration(&self.app.project).files.get(path).cloned().unwrap_or_default());
        let action_picker=self.ctx.data(|data|data.get_temp::<(egui::Id,bool,String,Vec<String>)>(egui::Id::new("file_action_picker")))
            .filter(|(id,_,_,_)|egui::Popup::is_id_open(&self.ctx,*id))
            .map(|(_,initial,query,visible)|json!({"initial":initial,"query":query,"visible":visible}));
        let visible_left:Vec<_>=self.output.as_ref().unwrap().shapes.iter().filter_map(|shape|match &shape.shape{
            egui::Shape::Text(text) if text.pos.x>48.0&&text.pos.x<400.0&&text.pos.y>100.0&&shape.clip_rect.contains(text.pos+text.galley.size()/2.0)=>Some(text.galley.job.text.clone()),_=>None}).collect();
        let file_observations=json!({
            "file_path":file_path,"file_errors":file_errors,
            "file_save_enabled":file_errors.is_empty()&&draft.zip(file_saved.as_ref()).is_some_and(|(draft,saved)|draft.settings!=*saved),
            "file_draft":draft.map(|d|&d.settings),"file_saved":file_saved,"file_unlocked":draft.map(|d|d.settings.unlocked),
            "file_draft_dirty":draft.map(|d|d.settings!=d.baseline),
            "file_persisted":self.app.path.as_ref().and_then(|path|std::fs::read_to_string(path).ok())
                .and_then(|text|crate::core::model::project_from_json(&text).ok())
                .and_then(|project|file_path.as_ref().map(|path|crate::editor::code::file_editor::configuration(&project).files.get(path).cloned().unwrap_or_default())),
            "project_toasts":self.app.toasts.iter().map(|(text,_)|text).collect::<Vec<_>>(),
            // The project open: its name, the page it shows, its actions and the problems panel's errors (marketplace
            // clones, crate::gate::marketplace_bench).
            "project_name":&self.app.project.name,
            "project_page":match self.app.editing { crate::studio::Editing::Page(id) => self.app.project.page(id).map(|p| p.name.clone()), _ => None },
            "project_initial_page":self.app.project.page(self.app.project.initial_page).map(|p| p.name.clone()),
            "project_actions":self.project_actions(),
            "project_errors":self.app.issues().into_iter().filter(|(s,_,_)| *s == 2).map(|(_,m,_)| m).collect::<Vec<_>>(),
            "project_save_failed":self.app.toasts.last().is_some_and(|(text,_)|text.starts_with("Could not save project:")),
            "file_success_toasts":self.app.toasts.iter().filter(|(text,_)|text=="File settings updated").count(),
            "file_lock_confirmation":self.app.file_editor.lock_confirmation,
            "file_settings_hidden":self.app.file_editor.settings_hidden,
            "file_source_width":file_path.as_ref().and_then(|_|self.ctx.data(|data|
                data.get_temp::<egui::Rect>(egui::Id::new("file_source_rect")))).map(|rect|rect.width()),
            "file_initial_actions":draft.map(|d|&d.settings.initial_actions),
            "file_final_actions":draft.map(|d|&d.settings.final_actions),
            "file_action_picker":action_picker,
            "file_visible_left":visible_left,"file_tree_visible":visible_left.iter().any(|s|s=="Widget Tree"),
            "file_folder_count":crate::editor::code::file_editor::configuration(&self.app.project).folders.len(),
            "file_source":draft.zip(file_path.as_ref()).map(|(d,p)|crate::editor::code::file_editor::render(&self.app.project,p,&d.settings)),
            "file_left_tab":format!("{:?}",self.app.left),
            "file_rail_order":(["Widget Palette (Tab+1)","File Explorer & Widget Tree (Tab+2)","Search (Tab+3)"].iter().map(|label|self.ctx.data_mut(|d|d.get_temp::<egui::Rect>(egui::Id::new(("rail_control",*label)))).map(|rect|rect.top())).collect::<Vec<_>>()),
            "file_eligible_actions":self.app.project.custom_code.iter().filter(|f|crate::editor::code::file_editor::eligible_action(&self.app.project,&f.name)).map(|f|f.name.clone()).collect::<Vec<_>>(),
            "file_visible_settings":self.output.as_ref().unwrap().shapes.iter().filter_map(|shape|match &shape.shape {
                egui::Shape::Text(text) if file_path.is_some() && text.pos.x>self.size[0] as f32-340.0
                    && shape.clip_rect.contains(text.pos+text.galley.size()/2.0)=>Some(text.galley.job.text.clone()),_=>None,
            }).collect::<Vec<_>>(),
        });
        let variable_dialog = self.ctx.data(|d| d.get_temp::<(u64,String)>(egui::Id::new("variable_dialog_active")))
            .filter(|(node,key)| self.ctx.read_response(crate::core::bindings::button_id(*node,key))
                .is_some_and(|r| egui::Popup::is_id_open(&self.ctx,egui::Popup::default_response_id(&r))))
            .and_then(|(node,key)| self.ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("variable_dialog_rect",node,key.as_str())))))
            .map(|rect|json!({"width":rect.width(),"height":rect.height(),"left":rect.left(),"top":rect.top(),"bottom":rect.bottom()}));
        let parity_observations=json!({
            "main_draft":self.app.file_editor.drafts.get(crate::editor::code::file_editor::MAIN).map(|draft|&draft.settings),
            "main_baseline":self.app.file_editor.drafts.get(crate::editor::code::file_editor::MAIN).map(|draft|&draft.baseline),
            "main_draft_dirty":self.app.file_editor.drafts.get(crate::editor::code::file_editor::MAIN).map(|draft|draft.settings!=draft.baseline),
            "main_draft_errors":self.app.file_editor.drafts.get(crate::editor::code::file_editor::MAIN)
                .map(|draft|crate::editor::code::file_editor::errors_for(&self.app.project,crate::editor::code::file_editor::MAIN,&draft.settings)),
            "source_names":self.app.project.custom_code.iter().map(|file|file.name.as_str()).collect::<Vec<_>>(),
            "source_name":self.app.file_editor.path.as_ref().and_then(|path|self.app.project.custom_code.iter()
                .find(|file|crate::editor::data::sources::source_path(file)==*path)).map(|file|file.name.as_str()),
            "source_description":self.app.file_editor.path.as_ref().and_then(|path|self.app.project.custom_code.iter()
                .find(|file|crate::editor::data::sources::source_path(file)==*path)).map(|file|file.description.as_str()),
            "source_name_input":self.ctx.read_response(egui::Id::new(("source_name_input",self.app.schema.code_sel)))
                .filter(|response|response.rect.is_positive()).and_then(|response|self.output.as_ref().unwrap().shapes.iter()
                    .find_map(|shape|match &shape.shape {egui::Shape::Text(text)
                        if response.rect.contains(text.pos+text.galley.size()/2.0)=>Some(text.galley.job.text.clone()),_=>None})),
            "source_delete_enabled":self.app.file_editor.path.as_ref().filter(|path|self.app.project.custom_code.iter()
                .any(|file|crate::editor::data::sources::source_path(file)==**path)).and_then(|_|self.ctx.data(|data|
                    data.get_temp::<(egui::Rect,bool)>(egui::Id::new("source_delete_control")))).map(|(_,enabled)|enabled),
            "source_usages":self.app.file_editor.path.as_ref().and_then(|path|self.app.project.custom_code.iter()
                .find(|file|crate::editor::data::sources::source_path(file)==*path)).map(|file|crate::editor::code::custom::editor_usages(&self.app,file)
                    .into_iter().map(|usage|usage.label).collect::<Vec<_>>()),
            "visible_text":self.output.as_ref().unwrap().shapes.iter().filter_map(|shape|match &shape.shape {
                egui::Shape::Text(text) if shape.clip_rect.contains(text.pos+text.galley.size()/2.0)
                    && text.pos.x>=0.0 && text.pos.x<self.size[0] as f32 && text.pos.y>=0.0 && text.pos.y<self.size[1] as f32=>Some(text.galley.job.text.clone()),_=>None,
            }).collect::<Vec<_>>(),
            "settings_section":crate::setting::SECTIONS[self.app.schema.settings_sel.min(crate::setting::SECTIONS.len()-1)].name,
            "skills":crate::ai::skills::load(&self.app.project).ok(),
            "skill_editor":self.app.schema.skills.editor.is_some(),
            "skill_draft":self.app.schema.skills.editor.as_ref().map(|draft|&draft.skill),
            "skill_can_save":self.app.schema.skills.editor.as_ref().is_some_and(|draft|draft.can_save()),
            "skill_error":self.app.schema.skills.editor.as_ref().map(|draft|draft.error.as_str()),
            "skill_discard":self.app.schema.skills.discard,
            "skill_delete":self.app.schema.skills.deleting.as_ref().map(|skill|skill.name.as_str()),
            "settings_sections":crate::setting::SECTIONS.iter().map(|section|section.name).collect::<Vec<_>>(),
            "explorer_query":self.app.left_panel.tree_query,
            "selected_bindings":self.app.selected_node().map(|node|&node.props.bindings),
            "selected_component_arguments":self.app.selected_node().map(|node|&node.inspector.component_arguments),
            "canvas_text":self.output.as_ref().unwrap().shapes.iter().filter_map(|shape|match &shape.shape {
                egui::Shape::Text(text) if text.pos.x>400.0 && text.pos.x<self.size[0] as f32-340.0
                    && text.pos.y>100.0 && shape.clip_rect.contains(text.pos+text.galley.size()/2.0)=>Some(text.galley.job.text.clone()),_=>None,
            }).collect::<Vec<_>>(),
            "variable_dialog":variable_dialog,
            "variable_cursor":self.ctx.data(|data|data.get_temp::<Option<(String,Option<String>)>>(egui::Id::new("variable_cursor"))).flatten(),
            "variable_scroll_offset":self.ctx.data(|data|data.get_temp::<f32>(egui::Id::new("variable_scroll_offset"))),
            "variable_cursor_rect":self.ctx.data(|data|data.get_temp::<Option<egui::Rect>>(egui::Id::new("variable_cursor_rect"))).flatten().map(|rect|[rect.left(),rect.top(),rect.right(),rect.bottom()]),
        });
        let mut state=json!({"open":self.app.page_overview.open,"query":self.app.page_overview.query,
            "selected_name":self.app.selected_node().map(|node|node.display_name()),
            "dynamic_heading_visible":inspector_text_visible("Generate Dynamic Children"),
            "dynamic_tab_visible":inspector_text_visible("\u{f492}"),
            "dynamic_settings_visible":inspector_text_visible("Variable Name"),
            "dynamic_configuration":self.app.selected_node().and_then(|node|node.inspector.dynamic.as_ref()),
            "inspector_properties":self.app.right==crate::studio::RightTab::Properties,
            "visible_named_results":visible_named_results,
            "named_filter":self.ctx.data_mut(|d|d.get_temp::<usize>(egui::Id::new("component_palette_filter")).unwrap_or(0)),
            "widget_icon_checks":self.icon_checks.len(),"last_widget_icon_check":self.icon_checks.last(),
            "palette_query":self.app.palette.query,"palette_count":palette_count,
            "palette_view":if self.app.palette.list { "list" } else { "grid" },
            "palette_project":self.app.path.as_ref().and_then(|path| path.file_stem()).map(|name|name.to_string_lossy()),
            "palette_preference_key":crate::editor::left::palette_view::local_key(self.app.path.as_deref()),
            "palette_stored_view":self.storage.values.get(&crate::editor::left::palette_view::local_key(self.app.path.as_deref())),
            "page_element_count":page_element_count,"palette_summary_visible":palette_summary_visible,
            "selected_kind":self.app.selected_node().map(|node| node.kind.label()),
            "overview_bezels":self.app.page_overview.bezels,"overview_cards":overview_cards,
            "overview_empty_message":overview_empty_message,
            "editing":self.app.editing_name(),"page_count":self.app.project.pages.len(),"matches":cards,
            "studio":format!("{:?}", self.app.studio()),
            "project_unchanged":self.app.project==self.original,"preview_running":self.app.preview.running.is_some(),
            "command_open":self.app.dialogs.command_open,"code_open":self.app.dialogs.code_open,
            "width":self.size[0],"height":self.size[1],"frame":self.frame,
            "editing_page":matches!(self.app.editing,Editing::Page(_)),
            "canvas_frame":self.app.canvas.frame,"canvas_status_bar":self.app.canvas.status_bar,
            "canvas_keyboard":self.app.canvas.keyboard,"canvas_dark":self.app.canvas.dark});
        state.as_object_mut().unwrap().extend(dynamic_observations.as_object().unwrap().clone());
        state.as_object_mut().unwrap().extend(file_observations.as_object().unwrap().clone());
        state.as_object_mut().unwrap().extend(parity_observations.as_object().unwrap().clone());
        if let Some(live) = &self.app.test_live {
            state["test_live"] = json!({"id":live.id,"name":live.name,"step":live.step().map(|s|format!("{s:?}")),
                "imported":live.imported,"url":live.url,"cached":live.cached,
                "failure":live.failure.as_ref().map(|f|json!({"kind":format!("{:?}",f.kind),"title":f.title,"detail":f.detail})),
                "log_tail":live.lines().iter().rev().take(40).rev().cloned().collect::<Vec<_>>(),
                "preview":self.app.preview.running.is_some(),"project_pages":self.app.project.pages.len(),"no_save":self.app.no_save,
                "backend":live.backend.as_ref().map(|b|json!({"summary":b.summary,"problem":b.problem,"needs_tools":b.needs_tools,"config":b.config()}))});
        }
        state
    }

    fn capture(&mut self, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
        for _ in 0..8 { self.draw(vec![]); }
        let output = self.output.as_ref().unwrap();
        let jobs = self.ctx.tessellate(output.shapes.clone(), output.pixels_per_point);
        let image = rasterize(&jobs, &self.textures, self.size[0], self.size[1])?;
        let mut bytes = std::io::Cursor::new(vec![]);
        image.write_to(&mut bytes, image::ImageFormat::Png)?;
        self.png = bytes.into_inner();
        std::fs::write(dir.join(format!("frame-{:03}.png", self.trace.len())), &self.png)?;
        self.trace.push(self.state());
        std::fs::write(dir.join("trace.json"), serde_json::to_vec_pretty(&self.trace)?)?;
        Ok(())
    }
}

fn respond(mut stream: TcpStream, status: &str, content_type: &str, body: &[u8]) -> std::io::Result<()> {
    let result = (|| {
        write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len())?;
        stream.write_all(body)
    })();
    match result {
        Err(error) if matches!(error.kind(), std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted) => Ok(()),
        result => result,
    }
}

pub fn run(dir: &Path, args: &crate::cli::Args) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(dir)?;
    crate::brand::use_audit_data_dir(dir.join("fullapp-data"));
    fullapp_store::preference::configure_preferences(crate::brand::data_dir().join("studio-preferences.json"));
    let mut session = Session::with_args(dir, args);
    session.capture(dir)?;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    println!("http://127.0.0.1:{}", listener.local_addr()?.port());
    std::io::stdout().flush()?;
    'connections: for incoming in listener.incoming() {
        let Ok(stream) = incoming else { continue; };
        if stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).is_err() { continue; }
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut first = String::new();
        if reader.read_line(&mut first).is_err() { continue; }
        let mut length = 0_usize;
        loop {
            let mut header = String::new();
            if reader.read_line(&mut header).is_err() { continue 'connections; }
            if header == "\r\n" || header.is_empty() { break; }
            if let Some((key, value)) = header.split_once(':') {
                if key.eq_ignore_ascii_case("content-length") { length = value.trim().parse().unwrap_or(0); }
            }
        }
        let path = first.split_whitespace().nth(1).unwrap_or("/").split('?').next().unwrap_or("/");
        if length > 16384 { respond(stream, "413 Content Too Large", "text/plain", b"Request too large")?; continue; }
        let mut body = vec![0; length];
        if reader.read_exact(&mut body).is_err() { continue; }
        match path {
            "/" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/widget-catalog-alignment/browser-harness.html"))?,
            "/palette-preferences" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/palette-view-deep20261111/browser-harness.html"))?,
            "/widget-icons" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/widget-icons20261111/browser-harness.html"))?,
            "/named-search" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/deep-function-pass20261111/browser-harness.html"))?,
            "/dynamic-children" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/dynamic-children-selection/browser-harness.html"))?,
            "/dynamic-deep" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/dynamic-children-deep20261111/browser-harness.html"))?,
            "/file-explorer" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/file-explorer20261111/browser-harness.html"))?,
            "/capture-alignment" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/capture-alignment20261112/browser-harness.html"))?,
            "/main-file-deep" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/main-file-deep20261112/browser-harness.html"))?,
            "/capture-parity" => respond(stream, "200 OK", "text/html; charset=utf-8", include_bytes!("../../../../evidence/capture-parity20261112/browser-harness.html"))?,
            "/named-reference" => respond(stream, "200 OK", "application/json", include_bytes!("../../../../evidence/deep-function-pass20261111/reference-vectors.json"))?,
            "/frame.png" => respond(stream, "200 OK", "image/png", &session.png)?,
            "/state" => respond(stream, "200 OK", "application/json", &serde_json::to_vec(&session.state())?)?,
            "/action" if first.starts_with("POST ") => {
                let action: Value = serde_json::from_slice(&body)?;
                let result = session.action(&action, dir);
                session.capture(dir)?;
                let response = json!({"ok":result.is_ok(),"error":result.err(),"state":session.state()});
                session.actions.push(json!({"action":action,"result":response}));
                std::fs::write(dir.join("action-results.json"), serde_json::to_vec_pretty(&session.actions)?)?;
                respond(stream, "200 OK", "application/json", &serde_json::to_vec(&response)?)?;
            }
            "/favicon.ico" => respond(stream, "204 No Content", "image/x-icon", b"")?,
            _ => respond(stream, "404 Not Found", "text/plain", b"Not found")?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(session:&mut Session,dir:&Path,action:Value)->Value {
        session.action(&action,dir).unwrap_or_else(|error|panic!("{action}: {error}"));
        for _ in 0..8 {session.draw(vec![]);}
        session.state()
    }

    #[test]
    fn unsaved_startup_references_survive_source_rename_and_history() {
        let dir=std::env::temp_dir().join(format!("fullapp-startup-rename-{}",std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut session=Session::new(&dir);
        for action in [json!({"kind":"files_fixture"}),json!({"kind":"file_select","label":"main.dart"}),
            json!({"kind":"file_control","label":"Initial actions"}),json!({"kind":"click","label":"initializeApp"}),
            json!({"kind":"file_control","label":"Variables"}),
            json!({"kind":"file_input","field":"variable_name","value":"launchLabel"}),
            json!({"kind":"file_input","field":"variable_value","value":"Unsaved label"}),
            json!({"kind":"file_select","label":"initializeApp"})] {step(&mut session,&dir,action);}
        let before=session.app.project.clone();
        // The original renames on Save (orig/08-custom-items): type the name, then Save.
        step(&mut session,&dir,json!({"kind":"source_name_input","value":"renamedStartup"}));
        step(&mut session,&dir,json!({"kind":"click","label":"Save"}));
        assert_eq!(session.app.project.custom_code[0].name,"renamedStartup");
        let check=|app:&FlowApp,name:&str| {
            let draft=&app.file_editor.drafts[crate::editor::code::file_editor::MAIN];
            assert_eq!(draft.settings.initial_actions,vec![name.to_string()]);
            assert!(draft.baseline.initial_actions.is_empty());
            assert_eq!(draft.settings.variables[0].value,"Unsaved label");
            assert!(crate::editor::code::file_editor::errors_for(&app.project,crate::editor::code::file_editor::MAIN,&draft.settings).is_empty());
        };
        check(&session.app,"renamedStartup");
        session.app.project.set_undo_steps(vec![before]);
        session.app.do_undo();check(&session.app,"initializeApp");
        for _ in 0..8 {session.draw(vec![]);}
        assert_eq!(session.state()["source_name_input"],"initializeApp");
        session.app.do_redo();check(&session.app,"renamedStartup");
        for _ in 0..8 {session.draw(vec![]);}
        assert_eq!(session.state()["source_name_input"],"renamedStartup");
        step(&mut session,&dir,json!({"kind":"file_select","label":"main.dart"}));
        step(&mut session,&dir,json!({"kind":"file_storage","mode":"ready"}));
        step(&mut session,&dir,json!({"kind":"click","label":"Save"}));
        step(&mut session,&dir,json!({"kind":"files_roundtrip_export"}));
        let main=std::fs::read_to_string(dir.join("flutter-export/lib/main.dart")).unwrap();
        assert!(main.contains("await startup_actions.renamedStartup();"));
        assert!(!main.contains("startup_actions.initializeApp"));
        assert!(dir.join("flutter-export/lib/custom_code/actions/renamed_startup.dart").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn deleting_an_action_used_only_by_a_main_draft_preserves_it() {
        let dir=std::env::temp_dir().join(format!("fullapp-startup-delete-{}",std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut session=Session::new(&dir);
        for action in [json!({"kind":"files_fixture"}),json!({"kind":"file_select","label":"main.dart"}),
            json!({"kind":"file_control","label":"Final actions"}),json!({"kind":"click","label":"initializeApp"}),
            json!({"kind":"file_select","label":"initializeApp"})] {step(&mut session,&dir,action);}
        let before=session.app.project.clone();
        // The trash beside the name asks first (orig/08-custom-items/23); a used action can't go.
        step(&mut session,&dir,json!({"kind":"click","label":"\u{e18e}"}));
        step(&mut session,&dir,json!({"kind":"click","label":"Delete"}));
        assert_eq!(session.app.project,before,"Delete must account for unsaved startup references");
        let labels=session.output.as_ref().unwrap().shapes.iter().filter_map(|shape|match &shape.shape {
            egui::Shape::Text(text)=>Some(text.galley.job.text.as_str()),_=>None,
        }).collect::<Vec<_>>();
        assert!(labels.contains(&"1 use(s)"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn canvas_shortcuts_cannot_edit_the_hidden_selection_in_file_or_full_page_workspaces() {
        let dir=crate::repo::root().join("target/test-scratch/hidden-canvas-shortcuts");
        std::fs::create_dir_all(&dir).unwrap();
        let mut session=Session::new(&dir);
        step(&mut session,&dir,json!({"kind":"variable_fixture"}));
        step(&mut session,&dir,json!({"kind":"tree_select","label":"ContinueButton"}));
        let selected=session.app.selected;
        let original=session.app.project.clone();
        session.app.copy_selected();
        { let app: &mut FlowApp = &mut session.app; crate::editor::code::file_editor::open(&mut app.schema, &mut app.editor,crate::editor::code::file_editor::MAIN); }
        for tab in [LeftTab::Pages,LeftTab::Settings,LeftTab::AppState,LeftTab::DataTypes,LeftTab::ApiCalls] {
            session.app.left=tab;
            session.draw(vec![]);
            session.ctx.memory_mut(|memory|memory.surrender_focus(memory.focused().unwrap_or(egui::Id::NULL)));
            for command in [json!({"kind":"editor_key","key":"Delete"}),
                json!({"kind":"editor_key","key":"Backspace"}),
                json!({"kind":"editor_key","key":"D","command":true}),
                json!({"kind":"editor_key","key":"V","command":true}),
                json!({"kind":"editor_key","key":"ArrowDown","alt":true}),
                json!({"kind":"editor_key","key":"ArrowUp","alt":true})] {
                step(&mut session,&dir,command);
                assert_eq!(session.app.project,original,"Hidden canvas changed from {tab:?}");
                assert_eq!(session.app.selected,selected);
            }
        }
        session.app.left=LeftTab::Pages;
        crate::editor::code::file_editor::close(&mut session.app);
        step(&mut session,&dir,json!({"kind":"editor_key","key":"D","command":true}));
        assert_ne!(session.app.project,original,"Canvas shortcuts must still work after returning to the canvas");
    }

    #[test]
    fn picker_keyboard_wraps_expands_returns_to_parent_and_commits_actual_binding() {
        let dir=crate::repo::root().join("target/test-scratch/picker-keyboard");
        std::fs::create_dir_all(&dir).unwrap();
        let mut session=Session::new(&dir);
        for action in [json!({"kind":"variable_fixture"}),json!({"kind":"tree_select","label":"ContinueButton"}),json!({"kind":"variable_open"})] {
            step(&mut session,&dir,action);
        }
        let down=step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowDown"}));
        assert_eq!(down["variable_cursor"],json!(["Responsive Value",null]));
        let up=step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowUp"}));
        assert_eq!(up["variable_cursor"],json!(["Custom Code Expression",null]));
        let wrap=step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowDown","repeat":true}));
        assert_eq!(wrap["variable_cursor"],json!(["Responsive Value",null]));
        let tab=step(&mut session,&dir,json!({"kind":"variable_key","key":"Tab"}));
        assert_eq!(tab["variable_cursor"],wrap["variable_cursor"]);
        assert!(tab["variable_dialog"].is_object());
        step(&mut session,&dir,json!({"kind":"search_field","hint":"Search variables","value":"scren widht"}));
        let leaf=step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowDown"}));
        assert_eq!(leaf["variable_cursor"],json!(["Global Properties","Screen Width"]));
        assert_eq!(leaf["selected_bindings"],json!({}));
        assert_eq!(leaf["project_unchanged"],true);
        let committed=step(&mut session,&dir,json!({"kind":"variable_key","key":"Enter"}));
        assert!(committed["variable_dialog"].is_null());
        assert_eq!(committed["selected_bindings"]["width"]["name"],"Screen Width");
        assert_eq!(committed["selected_bindings"]["width"]["source"],"Global");

        // Start a fresh scoped picker and use the horizontal hierarchy keys.
        for action in [json!({"kind":"variable_fixture"}),json!({"kind":"tree_select","label":"ContinueButton"}),json!({"kind":"variable_open"})] {
            step(&mut session,&dir,action);
        }
        for _ in 0..4 {step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowDown"}));}
        assert_eq!(session.state()["variable_cursor"],json!(["Global Properties",null]));
        step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowRight"}));
        let child=step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowRight"}));
        assert_eq!(child["variable_cursor"],json!(["Global Properties","Is User Logged In"]));
        // An unavailable choice must never become a binding through Enter.
        let disabled=step(&mut session,&dir,json!({"kind":"variable_key","key":"Enter"}));
        assert_eq!(disabled["selected_bindings"],json!({}));
        assert!(disabled["variable_dialog"].is_object());
        let parent=step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowLeft"}));
        assert_eq!(parent["variable_cursor"],json!(["Global Properties",null]));
        step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowLeft"}));
        let next=step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowDown"}));
        assert_eq!(next["variable_cursor"],json!(["Widget State",null]));
        assert_eq!(next["project_unchanged"],true);
    }

    #[test]
    fn recovered_search_enter_activates_the_leaf_and_visible_rows_do_not_recenter() {
        let dir=crate::repo::root().join("target/test-scratch/picker-recovered-cursor");
        std::fs::create_dir_all(&dir).unwrap();
        let mut session=Session::new(&dir);
        for width in [1600,1100] {
            for action in [json!({"kind":"resize","width":width,"height":700}),json!({"kind":"variable_fixture"}),
                json!({"kind":"tree_select","label":"ContinueButton"}),json!({"kind":"variable_open"})] {
                step(&mut session,&dir,action);
            }
            for _ in 0..7 {
                let state=step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowDown"}));
                assert_eq!(state["variable_scroll_offset"],0.0,"visible rows must not be centered: {state}");
            }
            step(&mut session,&dir,json!({"kind":"search_field","hint":"Search variables","value":"screen width"}));
            let draft=step(&mut session,&dir,json!({"kind":"variable_key","key":"Enter"}));
            let labels=draft["visible_text"].as_array().unwrap();
            assert!(labels.contains(&json!("Fraction of Screen Width")));
            assert!(labels.contains(&json!("Confirm")),"search Enter should activate a leaf, not collapse its group");
            assert_eq!(draft["selected_bindings"],json!({}));
            step(&mut session,&dir,json!({"kind":"click","label":"Cancel"}));
            step(&mut session,&dir,json!({"kind":"variable_open"}));
            step(&mut session,&dir,json!({"kind":"search_field","hint":"Search variables","value":"scren widht"}));
            let selected=step(&mut session,&dir,json!({"kind":"variable_key","key":"ArrowDown"}));
            assert_eq!(selected["variable_cursor"],json!(["Global Properties","Screen Width"]));
            let committed=step(&mut session,&dir,json!({"kind":"variable_key","key":"Enter"}));
            assert_eq!(committed["selected_bindings"]["width"]["name"],"Screen Width");
            step(&mut session,&dir,json!({"kind":"files_roundtrip_export"}));
        }
    }

    #[test]
    fn hidden_file_settings_keep_the_unsaved_draft_and_independent_lock_at_both_widths() {
        let dir=crate::repo::root().join("target/test-scratch/file-settings-visibility");
        std::fs::create_dir_all(&dir).unwrap();
        let mut session=Session::new(&dir);
        for width in [1600,1100] {
            step(&mut session,&dir,json!({"kind":"resize","width":width,"height":700}));
            step(&mut session,&dir,json!({"kind":"files_fixture"}));
            step(&mut session,&dir,json!({"kind":"search_field","hint":"Search pages, components, or custom ...","value":"main.dart"}));
            step(&mut session,&dir,json!({"kind":"file_select","label":"main.dart"}));
            step(&mut session,&dir,json!({"kind":"file_control","label":"Variables"}));
            step(&mut session,&dir,json!({"kind":"file_scroll","x":width-150,"y":540,"delta":-600}));
            // A new variable starts unnamed ("New variable", as the original); name it to save it.
            step(&mut session,&dir,json!({"kind":"file_input","field":"variable_name","value":"retainedDraft"}));
            let before=step(&mut session,&dir,json!({"kind":"file_input","field":"variable_value","value":"retained draft"}));
            assert_eq!(before["file_draft"]["variables"][0]["value"],"retained draft");
            let hidden=step(&mut session,&dir,json!({"kind":"file_control","group":"file_toolbar","label":"Settings"}));
            assert_eq!(hidden["file_settings_hidden"],true);
            assert_eq!(hidden["file_draft"],before["file_draft"]);
            assert_eq!(hidden["file_saved"],before["file_saved"]);
            assert!(hidden["file_source_width"].as_f64().unwrap()>before["file_source_width"].as_f64().unwrap()+200.0);
            assert!(!hidden["visible_text"].as_array().unwrap().contains(&json!("File settings")));
            step(&mut session,&dir,json!({"kind":"file_control","group":"file_toolbar","label":"Lock"}));
            assert_eq!(session.state()["file_lock_confirmation"],crate::editor::code::file_editor::MAIN);
            step(&mut session,&dir,json!({"kind":"click","label":"Cancel"}));
            let shown=step(&mut session,&dir,json!({"kind":"file_control","group":"file_toolbar","label":"Settings"}));
            assert_eq!(shown["file_settings_hidden"],false);
            assert_eq!(shown["file_draft"],before["file_draft"]);
            assert_eq!(shown["file_source_width"],before["file_source_width"]);
            let saved=step(&mut session,&dir,json!({"kind":"click","label":"Save"}));
            assert_eq!(saved["file_saved"],before["file_draft"]);
        }
    }
}
