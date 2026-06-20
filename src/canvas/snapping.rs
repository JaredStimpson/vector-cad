use crate::app_state::AppState;
use crate::geometry::Point2;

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

#[derive(Debug, Clone)]
pub struct SnapResult {
    pub point: Point2,
    pub label: Option<String>,
}

pub fn snap_world_point(raw_point: Point2, state: &AppState, disable_snap: bool) -> SnapResult {
    if disable_snap || state.snap_settings.free_mode || !state.snap_settings.snap_enabled {
        return SnapResult {
            point: raw_point,
            label: None,
        };
    }

    let tolerance = (12.0 / state.camera.zoom).max(0.001);
    let mut best: Option<(Point2, String, f32)> = None;

    for entity in &state.document.entities {
        for (label, point) in entity.snap_points() {
            let distance = raw_point.distance_to(point);
            if distance <= tolerance
                && best
                    .as_ref()
                    .map(|(_, _, best_distance)| distance < *best_distance)
                    .unwrap_or(true)
            {
                best = Some((point, label.to_owned(), distance));
            }
        }
    }

    if let Some((point, label, _)) = best {
        return SnapResult {
            point,
            label: Some(label),
        };
    }

    if state.snap_settings.grid_enabled {
        let spacing = state.snap_settings.grid_spacing.max(0.001);
        let grid_point = Point2::new(
            (raw_point.x / spacing).round() * spacing,
            (raw_point.y / spacing).round() * spacing,
        );
        return SnapResult {
            point: grid_point,
            label: Some("Grid".to_owned()),
        };
    }

    SnapResult {
        point: raw_point,
        label: None,
    }
}
