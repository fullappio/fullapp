//! Project skills. Original 7.2.41 function reads and rules:
//! evidence/skills-pseudocode-deep20261112 and skills-trim-deep20261112.
//! Storage and workspace sync are local adapters.
use crate::core::model::Project;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
pub const STARTER: &str = "# When this applies\n\nState the trigger precisely. An agent only sees the description when deciding\nwhether to load this, so the two should agree.\n\n## Steps\n\n1.\n2.\n\n## Rules\n\n-\n\n## Done when\n\n-\n";

/// Exact characters in original StringBase scan functions 0x8a08 / 0x88ac,
/// called by String.trim 0x87d8. Includes NEXT LINE and BOM.
pub fn dart_whitespace(c: char) -> bool {
    matches!(c, '\u{0009}'..='\u{000d}' | '\u{0020}' | '\u{0085}' | '\u{00a0}'
        | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}'
        | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

pub fn dart_trim(value: &str) -> &str { value.trim_matches(dart_whitespace) }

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
    pub fn trimmed(&self) -> Self {
        Self { name: dart_trim(&self.name).into(), description: dart_trim(&self.description).into(), body: dart_trim(&self.body).into() }
    }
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
