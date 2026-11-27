//! Project skills. Original 7.2.41 function reads and rules:
//! evidence/skills-pseudocode-deep20261112 and skills-trim-deep20261112.
//! Storage and workspace sync are local adapters.
use crate::{studio::*, core::model::Project};
use egui::{RichText, Ui};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

pub const INTRO: &str = "Skills are procedures a coding agent follows when a task matches them: a release checklist, a review routine, your team's conventions. Publish them to this project, to yourself, or to your whole team. When two share a name, the project's wins over a personal one, and a personal one over the team's. FlutterFlow's built-in skills come with the agent workspace, so they aren't listed here.";
pub const STARTER: &str = "# When this applies\n\nState the trigger precisely. An agent only sees the description when deciding\nwhether to load this, so the two should agree.\n\n## Steps\n\n1.\n2.\n\n## Rules\n\n-\n\n## Done when\n\n-\n";

/// Exact characters in original StringBase scan functions 0x8a08 / 0x88ac,
/// called by String.trim 0x87d8. Includes NEXT LINE and BOM.
fn dart_whitespace(c: char) -> bool {
    matches!(c, '\u{0009}'..='\u{000d}' | '\u{0020}' | '\u{0085}' | '\u{00a0}'
        | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}'
        | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn dart_trim(value: &str) -> &str { value.trim_matches(dart_whitespace) }

/// parseWorkspaceSkill 0x2a0064: replace RegExp(r'\s+') with a space, then trim.
/// The regex uses ECMAScript whitespace, which excludes NEXT LINE.
fn agent_description(value: &str) -> String {
    let collapsed = value.split(|c| dart_whitespace(c) && c != '\u{0085}')
        .filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
    dart_trim(&collapsed).into()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub body: String,
}

impl Default for Skill {
    fn default() -> Self { Self { name: String::new(), description: String::new(), body: STARTER.into() } }
}

impl Skill {
    fn trimmed(&self) -> Self {
        Self { name: dart_trim(&self.name).into(), description: dart_trim(&self.description).into(), body: dart_trim(&self.body).into() }
    }
}

#[derive(Clone, Debug)]
pub struct Draft {
    pub skill: Skill,
    pub original: Option<Skill>,
    pub error: String,
}

impl Draft {
    fn new(original: Option<Skill>) -> Self {
        Self { skill: original.clone().unwrap_or_default(), original, error: String::new() }
    }
    /// Original changed 0x1a6f6e8 compares controller text with its raw initial
    /// snapshot. Save trims separately (0x1a6fa58), so whitespace is still an edit.
    pub fn changed(&self) -> bool { self.skill != self.original.clone().unwrap_or_default() }
    /// Original untouchedTemplate 0x1a6f8ec applies only when existing == null.
    pub fn untouched_template(&self) -> bool {
        self.original.is_none() && dart_trim(&self.skill.body) == dart_trim(STARTER)
    }
    pub fn can_save(&self) -> bool {
        self.changed() && validation(&self.skill).is_none() && !self.untouched_template()
    }
}

#[derive(Default)]
pub struct SkillsUi {
    pub editor: Option<Draft>,
    pub deleting: Option<Skill>,
    pub discard: bool,
    pub notice: String,
}

/// Original isValidSkillName 0x1a6f9a8 checks length <= 64, then hyphen-separated
/// lowercase alphanumeric runs. The same restriction protects workspace paths.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64
        && name.split('-').all(|run| !run.is_empty() && run.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

pub fn validation(skill: &Skill) -> Option<&'static str> {
    let skill = skill.trimmed();
    if !valid_name(&skill.name) { return Some("Lowercase letters and digits in hyphen-separated runs, at most 64 characters. It can't be changed later."); }
    if skill.description.is_empty() { return Some("Description is required."); }
    if skill.body.is_empty() { return Some("Instructions are required."); }
    None
}

pub fn load(project: &Project) -> Result<Vec<Skill>, String> {
    serde_json::from_str(crate::core::project_setting::ai::PROJECT_SKILLS.str(project))
        .map_err(|error| format!("Could not read project skills: {error}"))
}

pub fn save(project: &mut Project, draft: &Draft) -> Result<(), String> {
    if let Some(error) = validation(&draft.skill) { return Err(error.into()); }
    if draft.untouched_template() {
        return Err("Replace the starter template with your own steps before publishing.".into());
    }
    let skill = draft.skill.trimmed();
    let mut skills = load(project)?;
    if let Some(original) = &draft.original {
        if skill.name != original.name { return Err("A skill's name can't be changed later.".into()); }
        let current = skills.iter_mut().find(|s| s.name == original.name).ok_or("This skill no longer exists. Refresh and try again.")?;
        if current != original { return Err("This skill has changed. Refresh and try again.".into()); }
        *current = skill;
    } else {
        if skills.iter().any(|s| s.name == skill.name) {
            return Err(format!("There is already a Project skill named \"{}\". Open it to edit it, or pick another name.", skill.name));
        }
        skills.push(skill);
    }
    skills.sort_by(|a,b| a.name.cmp(&b.name));
    crate::core::project_setting::ai::PROJECT_SKILLS.set(project, serde_json::to_string(&skills).map_err(|e| e.to_string())?);
    Ok(())
}

fn control(ui: &mut Ui, label: &str, enabled: bool) -> egui::Response {
    let mut button=egui::Button::new(if label=="New skill" {"+ New skill"} else {label});
    if matches!(label,"New skill"|"Publish"|"Save") {button=button.fill(ACCENT);}
    let response = ui.add_enabled(enabled, button);
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("skill_control", label)), (response.rect, response.enabled())));
    response
}

fn input(ui: &mut Ui, label: &str, value: &mut String, multiline: bool, enabled: bool) {
    let id = egui::Id::new(("skill_input", label));
    let edit = if multiline { egui::TextEdit::multiline(value).desired_rows(if label == "Instructions" {9} else {2}) }
        else { egui::TextEdit::singleline(value).hint_text("release-checklist") };
    let response = ui.add_enabled(enabled, edit.id(id).desired_width(f32::INFINITY));
    ui.ctx().data_mut(|data| data.insert_temp(id.with("rect"), (response.rect.intersect(ui.clip_rect()), response.enabled())));
}

pub fn page(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("AI Skills").strong().size(20.0));
        ui.label(RichText::new("BETA").size(10.0).color(MUTED));
    });
    ui.label(RichText::new(INTRO).color(MUTED).size(12.0));
    ui.add_space(14.0);
    let loaded = load(&editor.project);
    if let Err(error) = &loaded { ui.colored_label(RED, error); }
    let skills = loaded.as_ref().cloned().unwrap_or_default();
    ui.horizontal(|ui| {
        ui.label(RichText::new(match skills.len() {
            0 => "No skills yet".into(), 1 => "1 skill in effect".into(), count => format!("{count} skills in effect"),
        }).size(12.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if control(ui, "New skill", loaded.is_ok()).clicked() { schema.skills.editor = Some(Draft::new(None)); }
            if control(ui, "Refresh", true).clicked() { schema.skills.notice.clear(); }
        });
    });
    ui.add_space(10.0);
    if !schema.skills.notice.is_empty() { ui.label(RichText::new(&schema.skills.notice).color(ACCENT_HI).size(12.0)); }
    egui::ScrollArea::vertical().id_salt("project_skills").show(ui, |ui| {
        if skills.is_empty() {
            egui::Frame::new().stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(6).inner_margin(24.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    // Original _EmptyState._buildModern 0x265c1fc,
                    // PP+0x116478: Lucide300 codepoint 0xe05f.
                    ui.label(RichText::new("\u{e05f}").font(egui::FontId::new(24.0, egui::FontFamily::Name("lucide-light".into()))).color(MUTED));
                    ui.label(RichText::new("No skills yet").strong().size(13.0));
                    ui.label(RichText::new("Write down how something should be done here, and every agent working on this project will follow it.").color(MUTED).size(12.0));
                });
            });
        }
        for skill in &skills {
            ui.push_id(&skill.name, |ui| {
                egui::Frame::new().stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(6).inner_margin(12.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&skill.name).strong().size(14.0));
                        ui.label(RichText::new("Project").color(MUTED).size(11.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Delete").clicked() { schema.skills.deleting = Some(skill.clone()); }
                            if ui.button("Edit").clicked() { schema.skills.editor = Some(Draft::new(Some(skill.clone()))); }
                        });
                    });
                    ui.label(RichText::new(&skill.description).color(MUTED).size(12.0));
                });
            });
            ui.add_space(8.0);
        }
    });
    self::editor(schema, editor, ui.ctx());
}

fn editor(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    if let Some(skill) = schema.skills.deleting.clone() {
        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("skill_delete")).show(ctx, |ui| {
            ui.set_width(460.0_f32.min(ctx.content_rect().width()-80.0));
            ui.label(RichText::new(format!("Delete the skill \"{}\"?",skill.name)).strong());
            ui.label("Agents working on this project stop getting it the next time their workspace syncs. This can't be undone.");
            ui.horizontal(|ui| {
                if control(ui,"Cancel",true).clicked() { close = true; }
                if control(ui,"Delete",true).clicked() {
                    match load(&editor.project) {
                        Ok(mut skills) => {
                            skills.retain(|s| s.name != skill.name);
                            crate::core::project_setting::ai::PROJECT_SKILLS.store(editor.project.scope(), &skills);
                            schema.skills.notice = format!("Deleted {}.",skill.name);
                        },
                        Err(error) => schema.skills.notice = error,
                    }
                    close = true;
                }
            });
        });
        if close || response.should_close() { schema.skills.deleting = None; }
        return;
    }
    let Some(mut draft) = schema.skills.editor.take() else { return; };
    let mut close = false;
    let mut cancel = false;
    let response = egui::Modal::new(egui::Id::new("skill_editor")).show(ctx, |ui| {
        ui.set_width(640.0_f32.min(ctx.content_rect().width()-100.0));
        ui.label(RichText::new(draft.original.as_ref().map(|s|format!("Edit {}",s.name)).unwrap_or_else(||"New skill".into())).strong().size(18.0));
        egui::ScrollArea::vertical().id_salt("skill_editor_fields").max_height((ctx.content_rect().height()-220.0).max(160.0)).show(ui, |ui| {
            ui.label(RichText::new("A skill is a procedure: what to check, in what order, and what \"done\" means. Keep code examples short and point at files for anything longer.").size(12.0).color(MUTED));
            ui.add_space(8.0);
            ui.label("Name");
            input(ui,"Name",&mut draft.skill.name,false,draft.original.is_none());
            ui.label(RichText::new("Lowercase letters and digits in hyphen-separated runs, at most 64 characters. It can't be changed later.").size(11.0).color(MUTED));
            ui.add_space(8.0);
            ui.label("Who gets it");
            egui::ComboBox::from_id_salt("skill_scope").selected_text("This project: everyone who works on it").width(ui.available_width()).show_ui(ui, |ui| {
                let _ = ui.selectable_label(true,"This project: everyone who works on it").on_hover_text("Saved with this project.");
                for label in ["Just me: follows me to every project","My team: everyone on every team project"] {
                    ui.add_enabled(false,egui::Button::new(label)).on_disabled_hover_text("A connected FlutterFlow account is required for this scope.");
                }
            });
            ui.add_space(8.0);
            ui.label("Description");
            input(ui,"Description",&mut draft.skill.description,true,true);
            ui.label(RichText::new("The only part an agent reads when deciding whether to load this. Say what it does and when to use it.").size(11.0).color(MUTED));
            ui.add_space(8.0);
            ui.label("Instructions");
            input(ui,"Instructions",&mut draft.skill.body,true,true);
            if draft.untouched_template() {
                ui.label(RichText::new("Replace the starter template with your own steps before publishing.").color(MUTED).size(11.0));
            }
        });
        if !draft.error.is_empty() { ui.colored_label(RED,&draft.error); }
        ui.horizontal(|ui| {
            if control(ui,"Cancel",true).clicked() { cancel = true; }
            let label = if draft.original.is_some() {"Save"} else {"Publish"};
            if control(ui,label,draft.can_save()).clicked() {
                match save(editor.project.scope(),&draft) {
                    Ok(()) => { schema.skills.notice = if draft.original.is_some() {format!("Saved {}.",dart_trim(&draft.skill.name))} else {"Published.".into()}; close = true; },
                    Err(error) => draft.error = error,
                }
            }
        });
    });
    if cancel || (response.should_close() && !schema.skills.discard) {
        if draft.changed() { schema.skills.discard = true; } else { close = true; }
    }
    if schema.skills.discard {
        egui::Modal::new(egui::Id::new("skill_discard")).show(ctx,|ui| {
            ui.label("Discard your changes to this skill?");
            ui.horizontal(|ui| {
                if control(ui,"Keep editing",true).clicked() { schema.skills.discard = false; }
                if control(ui,"Discard",true).clicked() { schema.skills.discard = false; close = true; }
            });
        });
    }
    if !close { schema.skills.editor = Some(draft); } else { schema.skills.discard = false; }
}

/// Agent context contains descriptions and pointers, leaving instructions on disk.
pub fn agent_context(project: &Project) -> Result<String,String> {
    let skills = load(project)?;
    if skills.is_empty() { return Ok(String::new()); }
    let mut context = String::from("\nProject skills\nWhen a skill's description matches the task, read its SKILL.md and follow its instructions.\n");
    for skill in skills {
        let skill=skill.trimmed();
        if let Some(error) = validation(&skill) { return Err(format!("{}: {error}",skill.name)); }
        context.push_str(&format!("- {}: {} — fullapp/skills/{}/SKILL.md\n",skill.name,agent_description(&skill.description),skill.name));
    }
    Ok(context)
}

/// Synchronize only files owned by this manager; edited workspace files are retained
/// and reported as conflicts. Removed skills disappear on the following sync.
pub fn sync_workspace(project: &Project, dir: &Path) -> std::io::Result<usize> {
    use std::io::{Error,ErrorKind};
    let invalid = |message| Error::new(ErrorKind::InvalidInput,message);
    let skills = load(project).map_err(invalid)?;
    let manifest = dir.join(".fullapp/project-skills.json");
    let previous: BTreeMap<String,String> = match std::fs::read(&manifest) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error:serde_json::Error|invalid(error.to_string()))?,
        Err(error) if error.kind()==ErrorKind::NotFound => BTreeMap::new(),
        Err(error) => return Err(error),
    };
    let mut files = BTreeMap::new();
    for skill in skills {
        if let Some(error) = validation(&skill) { return Err(invalid(format!("{}: {error}",skill.name))); }
        let name = dart_trim(&skill.name).to_string();
        let text = format!("---\nname: {}\ndescription: {}\n---\n\n{}\n",serde_json::to_string(&name)?,serde_json::to_string(dart_trim(&skill.description))?,dart_trim(&skill.body));
        if files.insert(name,text).is_some() { return Err(invalid("Duplicate project skill".into())); }
    }
    let base=dir.join("fullapp/skills");
    for name in previous.keys().chain(files.keys()) {
        if !valid_name(name) { return Err(invalid("Invalid skill name in workspace manifest".into())); }
        let folder=base.join(name);
        for path in [dir.join("fullapp"),base.clone(),folder.clone(),folder.join("SKILL.md")] {
            if path.symlink_metadata().is_ok_and(|m|m.file_type().is_symlink()) {return Err(invalid(format!("Skill workspace path is a symbolic link: {}",path.display())));}
        }
        match std::fs::read(folder.join("SKILL.md")) {
            Ok(bytes) => {
                let same = files.get(name).is_some_and(|text|text.as_bytes()==bytes);
                let managed = previous.get(name).is_some_and(|hash|*hash==crate::run::localrun::podfile_hash(&bytes));
                if !same && !managed { return Err(Error::new(ErrorKind::AlreadyExists,format!("Skill {name} was edited in the workspace. Keep a copy or resolve the conflict before syncing."))); }
            },
            Err(error) if error.kind()==ErrorKind::NotFound => {},
            Err(error) => return Err(error),
        }
    }
    let mut hashes=BTreeMap::new();
    for (name,text) in &files {
        let folder=base.join(name);std::fs::create_dir_all(&folder)?;
        std::fs::write(folder.join("SKILL.md"),text)?;
        hashes.insert(name.clone(),crate::run::localrun::podfile_hash(text.as_bytes()));
    }
    for name in previous.keys().filter(|name|!files.contains_key(*name)) {
        let folder=base.join(name);
        match std::fs::remove_file(folder.join("SKILL.md")) {Ok(())=>{},Err(error) if error.kind()==ErrorKind::NotFound=>{},Err(error)=>return Err(error)}
        // Companion files belong to their author and remain intact.
        let _=std::fs::remove_dir(folder);
    }
    if !hashes.is_empty() || manifest.exists() {
        std::fs::create_dir_all(manifest.parent().unwrap())?;
        std::fs::write(manifest,serde_json::to_vec_pretty(&hashes)?)?;
    }
    Ok(files.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_trim_and_description_rules_match_independent_dart_vectors() {
        let oracle:serde_json::Value=serde_json::from_str(include_str!("../../../../evidence/skills-trim-deep20261112/reference.json")).unwrap();
        let trimmed=oracle["trim_characters"].as_array().unwrap();
        let regex=oracle["regex_characters"].as_array().unwrap();
        for code in 0..=0xffff {
            let Some(c)=char::from_u32(code) else {continue;};
            assert_eq!(dart_whitespace(c),trimmed.contains(&serde_json::json!(code)),"trim U+{code:04X}");
            let input=format!("left{c}right");
            let expected=if regex.contains(&serde_json::json!(code)) {"left right"} else {&input};
            assert_eq!(agent_description(&input),expected,"description U+{code:04X}");
        }
        for vector in oracle["vectors"].as_array().unwrap() {
            let input=vector["input"].as_str().unwrap();
            assert_eq!(dart_trim(input),vector["trim"].as_str().unwrap());
            assert_eq!(agent_description(input),vector["description"].as_str().unwrap());
        }
    }

    #[test]
    fn copied_bom_text_cannot_bypass_validation_and_exports_normalized_content() {
        let mut project=Project::blank("Original whitespace");
        let mut draft=Draft::new(None);
        draft.skill.name="\u{feff}release-checklist\u{feff}".into();
        draft.skill.description="\u{feff}Use\u{feff}this\u{0085}trigger.\u{feff}".into();
        draft.skill.body=format!("\u{feff}{STARTER}\u{feff}");
        assert!(draft.changed());assert!(draft.untouched_template());assert!(!draft.can_save());
        draft.skill.body="\u{feff}".into();assert!(!draft.can_save());
        assert_eq!(validation(&draft.skill),Some("Instructions are required."));
        draft.skill.body="\u{feff}# Steps\n\n1. Verify.\u{feff}".into();
        let description=draft.skill.description.clone();
        draft.skill.description="\u{feff}".into();assert!(!draft.can_save());
        draft.skill.description=description;
        assert!(draft.can_save());save(&mut project,&draft).unwrap();
        let skill=load(&project).unwrap().remove(0);
        assert_eq!(skill.name,"release-checklist");
        assert_eq!(skill.description,"Use\u{feff}this\u{0085}trigger.");
        assert_eq!(skill.body,"# Steps\n\n1. Verify.");
        assert!(save(&mut project,&draft).unwrap_err().contains("already"));
        assert!(agent_context(&project).unwrap().contains("Use this\u{0085}trigger. — fullapp/skills/release-checklist/SKILL.md"));
        let dir=crate::repo::root().join("target/test-scratch/skill-original-whitespace");
        let _=std::fs::remove_dir_all(&dir);
        sync_workspace(&project,&dir).unwrap();
        let text=std::fs::read_to_string(dir.join("fullapp/skills/release-checklist/SKILL.md")).unwrap();
        assert!(text.starts_with("---\nname: \"release-checklist\"\n"));
        assert!(text.ends_with("\n\n# Steps\n\n1. Verify.\n"));
        assert!(text.contains(&serde_json::to_string(&skill.description).unwrap()));
        let mut edit=Draft::new(Some(skill));
        edit.skill.body=format!("\u{feff}{}\u{feff}",edit.skill.body);
        assert!(edit.changed());assert!(edit.can_save());save(&mut project,&edit).unwrap();
        assert!(!Draft::new(Some(load(&project).unwrap().remove(0))).can_save());
    }

    #[test]
    fn publishing_enforces_original_name_body_and_immutable_identity_rules() {
        for name in ["a","release-checklist","a0-1",&"a".repeat(64)] {assert!(valid_name(name));}
        for name in ["","A","a--b","-a","a-","a_b","../a","é",&"a".repeat(65)] {assert!(!valid_name(name));}
        let mut project=Project::blank("Skills");
        let mut draft=Draft::new(None);
        draft.skill.name=" release-checklist ".into();draft.skill.description=" Use before publishing. ".into();
        assert!(!draft.can_save());
        draft.skill.body="  1. Build.\n2. Verify the release.  ".into();assert!(draft.can_save());save(&mut project,&draft).unwrap();
        assert!(save(&mut project,&draft).unwrap_err().contains("already"));
        let saved=load(&project).unwrap().remove(0);assert_eq!(saved.body,"1. Build.\n2. Verify the release.");
        let mut edit=Draft::new(Some(saved));assert!(!edit.can_save());edit.skill.name="renamed".into();assert!(save(&mut project,&edit).is_err());
        edit.skill.name="release-checklist".into();edit.skill.body="Revised steps".into();save(&mut project,&edit).unwrap();
        let restored:Project=serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();assert_eq!(load(&project).unwrap(),load(&restored).unwrap());
    }

    #[test]
    fn raw_draft_edits_require_discard_even_when_save_normalizes_them() {
        let mut new=Draft::new(None);
        assert!(!new.changed());
        new.skill.name=" ".into();
        assert!(new.changed());
        assert!(!new.can_save());

        let mut project=Project::blank("Raw skill changes");
        let mut publish=Draft::new(None);
        publish.skill=Skill{name:"release-checklist".into(),description:"Use for a release.".into(),body:"Verify the build.".into()};
        save(&mut project,&publish).unwrap();
        let original=load(&project).unwrap().remove(0);
        for field in ["name","description","body"] {
            let mut edit=Draft::new(Some(original.clone()));
            assert!(!edit.changed());assert!(!edit.can_save());
            match field {
                "name"=>edit.skill.name=format!(" {} ",original.name),
                "description"=>edit.skill.description=format!(" {} ",original.description),
                _=>edit.skill.body=format!("\n{}\n",original.body),
            }
            assert!(edit.changed());assert!(edit.can_save());
            save(&mut project,&edit).unwrap();
            assert_eq!(load(&project).unwrap(),vec![original.clone()]);
        }
    }

    #[test]
    fn untouched_template_gate_is_specific_to_new_skills_and_not_persisted_content() {
        let mut project=Project::blank("Template gate");
        let mut draft=Draft::new(None);
        draft.skill.name="release-checklist".into();draft.skill.description="Use for a release.".into();
        draft.skill.body=format!("\n{}\n",STARTER);
        assert!(draft.untouched_template());assert!(!draft.can_save());
        assert!(save(&mut project,&draft).unwrap_err().contains("starter template"));
        draft.skill.body="Verify the build.".into();save(&mut project,&draft).unwrap();
        let mut edit=Draft::new(Some(load(&project).unwrap().remove(0)));
        edit.skill.body=STARTER.into();
        assert!(!edit.untouched_template());assert!(edit.can_save());
        save(&mut project,&edit).unwrap();
        assert_eq!(load(&project).unwrap()[0].body,STARTER.trim());
        assert!(agent_context(&project).unwrap().contains("release-checklist"));
        let dir=crate::repo::root().join("target/test-scratch/skill-existing-template");
        let _=std::fs::remove_dir_all(&dir);
        sync_workspace(&project,&dir).unwrap();
        assert!(std::fs::read_to_string(dir.join("fullapp/skills/release-checklist/SKILL.md")).unwrap().contains(STARTER.trim()));
        let reopened=Draft::new(Some(load(&project).unwrap().remove(0)));
        assert!(!reopened.changed());assert!(!reopened.can_save());
    }

    #[test]
    fn actual_exports_sync_skills_update_remove_and_protect_workspace_edits() {
        let dir=crate::repo::root().join("target/test-scratch/project-skills-sync");
        let _=std::fs::remove_dir_all(&dir);
        let mut project=Project::blank("Skills");
        let draft=Draft {skill:Skill{name:"release-checklist".into(),description:"Use for releases: verify builds.\nCheck devices.".into(),body:"# Steps\n\n1. Build and verify.".into()},original:None,error:String::new()};
        save(&mut project,&draft).unwrap();crate::export::codegen::export(&project,&dir).unwrap();
        let file=dir.join("fullapp/skills/release-checklist/SKILL.md");
        let source=std::fs::read_to_string(&file).unwrap();assert!(source.contains("description: \"Use for releases: verify builds.\\nCheck devices.\""));
        assert!(agent_context(&project).unwrap().contains("fullapp/skills/release-checklist/SKILL.md"));
        assert!(!agent_context(&project).unwrap().contains("1. Build"));
        let mut edit=Draft::new(Some(load(&project).unwrap().remove(0)));edit.skill.body="Updated instructions".into();save(&mut project,&edit).unwrap();
        crate::export::codegen::export(&project,&dir).unwrap();assert!(std::fs::read_to_string(&file).unwrap().contains("Updated instructions"));
        std::fs::write(&file,"Workspace edits").unwrap();assert!(sync_workspace(&project,&dir).is_err());assert_eq!(std::fs::read_to_string(&file).unwrap(),"Workspace edits");
        std::fs::write(&file,format!("---\nname: \"release-checklist\"\ndescription: \"Use for releases: verify builds.\\nCheck devices.\"\n---\n\nUpdated instructions\n")).unwrap();
        crate::core::project_setting::ai::PROJECT_SKILLS.set(&mut project,"[]");sync_workspace(&project,&dir).unwrap();assert!(!file.exists());assert!(agent_context(&project).unwrap().is_empty());
    }
}
