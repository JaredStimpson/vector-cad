use std::fs;
use std::path::PathBuf;

use crate::config::PathConfig;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct AppConfig {
    pub app: GeneralConfig,
    pub paths: PathConfig,
    pub dev: DevConfig,
    pub canvas: CanvasConfig,
    pub export: ExportConfig,
}

impl AppConfig {
    pub fn load() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();

        let config_path = std::env::var("VECTOR_CAD_CONFIG_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("config/default_config.yaml"));

        let mut config = if config_path.exists() {
            let source = fs::read_to_string(config_path)?;
            serde_yaml::from_str::<Self>(&source)?
        } else {
            Self::default()
        };

        config.apply_env_overrides();
        Ok(config)
    }

    fn apply_env_overrides(&mut self) {
        if let Ok(value) = std::env::var("VECTOR_CAD_DOCUMENTS_DIR") {
            self.paths.documents_dir = value;
        }

        if let Ok(value) = std::env::var("VECTOR_CAD_EXPORTS_DIR") {
            self.paths.exports_dir = value;
        }

        if let Ok(value) = std::env::var("VECTOR_CAD_ALLOW_REPO_LOCAL_OUTPUT") {
            self.dev.allow_repo_local_output = matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            );
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app: GeneralConfig::default(),
            paths: PathConfig::default(),
            dev: DevConfig::default(),
            canvas: CanvasConfig::default(),
            export: ExportConfig::default(),
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub units: String,
    pub theme: String,
    pub autosave_enabled: bool,
    pub autosave_interval_seconds: u64,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            units: "mm".to_owned(),
            theme: "dark".to_owned(),
            autosave_enabled: true,
            autosave_interval_seconds: 60,
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct DevConfig {
    pub allow_repo_local_output: bool,
    pub repo_local_output_dir: String,
}

impl Default for DevConfig {
    fn default() -> Self {
        Self {
            allow_repo_local_output: false,
            repo_local_output_dir: ".dev-output".to_owned(),
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct CanvasConfig {
    pub grid_enabled: bool,
    pub grid_spacing: f32,
    pub snap_enabled: bool,
    pub free_mode: bool,
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self {
            grid_enabled: true,
            grid_spacing: 10.0,
            snap_enabled: true,
            free_mode: false,
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct ExportConfig {
    pub default_format: String,
    pub include_construction_geometry: bool,
    pub flatten_groups: bool,
    pub export_selected_only: bool,
}

impl Default for ExportConfig {
    fn default() -> Self {
        Self {
            default_format: "dxf".to_owned(),
            include_construction_geometry: false,
            flatten_groups: true,
            export_selected_only: false,
        }
    }
}
