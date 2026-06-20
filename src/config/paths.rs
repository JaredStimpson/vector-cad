#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct PathConfig {
    pub documents_dir: String,
    pub exports_dir: String,
    pub autosave_dir: String,
    pub logs_dir: String,
}

impl PathConfig {
    pub fn exports_path(&self) -> std::path::PathBuf {
        expand_tilde(&self.exports_dir)
    }
}

pub fn expand_tilde(path: &str) -> std::path::PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home_dir) = dirs::home_dir() {
            return home_dir.join(rest);
        }
    }

    std::path::PathBuf::from(path)
}

impl Default for PathConfig {
    fn default() -> Self {
        Self {
            documents_dir: "~/Documents/VectorCAD".to_owned(),
            exports_dir: "~/Documents/VectorCAD/Exports".to_owned(),
            autosave_dir: "~/Documents/VectorCAD/Autosave".to_owned(),
            logs_dir: "~/Documents/VectorCAD/Logs".to_owned(),
        }
    }
}
