use std::path::{Path, PathBuf};

fn trusted_file() -> PathBuf {
    fullapp_platform::tools::home().join(".gemini/trustedFolders.json")
}

pub fn trust_folder(dir: &Path) -> Result<(), String> {
    let path = trusted_file();
    let mut v: serde_json::Value = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| serde_json::json!({}));
    let obj = v.as_object_mut().ok_or("trustedFolders.json isn't a JSON object")?;
    obj.insert(dir.display().to_string(), serde_json::Value::String("TRUST_FOLDER".into()));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap_or_default()).map_err(|e| e.to_string())
}

pub fn trusts(dir: &Path) -> bool {
    std::fs::read_to_string(trusted_file())
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .map(|v| v.as_object().map(|o| o.iter().any(|(k, val)| val.as_str() != Some("DO_NOT_TRUST") && dir.display().to_string().starts_with(k.as_str()))).unwrap_or(false))
        .unwrap_or(false)
}
