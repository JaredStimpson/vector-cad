#[derive(Debug, Clone)]
pub struct SnapSettings {
    pub snap_enabled: bool,
    pub grid_enabled: bool,
    pub free_mode: bool,
    pub grid_spacing: f32,
}

impl Default for SnapSettings {
    fn default() -> Self {
        Self {
            snap_enabled: true,
            grid_enabled: true,
            free_mode: false,
            grid_spacing: 10.0,
        }
    }
}

impl SnapSettings {
    pub fn status_label(&self) -> &'static str {
        if self.free_mode || !self.snap_enabled {
            "Free"
        } else if self.grid_enabled {
            "Grid"
        } else {
            "Snap"
        }
    }
}
