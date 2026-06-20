use crate::canvas::{self, camera::Camera2D, selection::SelectionState, snapping::SnapSettings};
use crate::config::AppConfig;
use crate::document::{Document, Units};
use crate::geometry::Point2;
use crate::tools::Tool;
use crate::ui;

pub struct VectorCadApp {
    state: AppState,
}

impl VectorCadApp {
    pub fn new(_creation_context: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load().unwrap_or_else(|error| {
            eprintln!("Failed to load config, using defaults: {error}");
            AppConfig::default()
        });

        Self {
            state: AppState::from_config(config),
        }
    }
}

impl eframe::App for VectorCadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            ui::menu_bar::show(ui, &mut self.state);
        });

        egui::SidePanel::left("left_toolbar")
            .resizable(false)
            .default_width(88.0)
            .show(ctx, |ui| {
                ui::left_toolbar::show(ui, &mut self.state);
            });

        egui::SidePanel::right("right_panel")
            .default_width(280.0)
            .width_range(220.0..=420.0)
            .show(ctx, |ui| {
                ui::right_panel::show(ui, &mut self.state);
            });

        egui::TopBottomPanel::bottom("status_bar")
            .resizable(false)
            .show(ctx, |ui| {
                ui::status_bar::show(ui, &self.state);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            canvas::show(ui, &mut self.state);
        });
    }
}

pub struct AppState {
    pub document: Document,
    pub camera: Camera2D,
    pub selection: SelectionState,
    pub active_tool: Tool,
    pub snap_settings: SnapSettings,
    pub config: AppConfig,
    pub cursor_world: Option<Point2>,
    pub status_hint: String,
}

impl AppState {
    pub fn from_config(config: AppConfig) -> Self {
        let units = Units::from_config_value(&config.app.units);
        let mut snap_settings = SnapSettings::default();
        snap_settings.grid_enabled = config.canvas.grid_enabled;
        snap_settings.snap_enabled = config.canvas.snap_enabled;
        snap_settings.free_mode = config.canvas.free_mode;
        snap_settings.grid_spacing = config.canvas.grid_spacing;

        Self {
            document: Document::new("Untitled.vcad", units),
            camera: Camera2D::default(),
            selection: SelectionState::default(),
            active_tool: Tool::Select,
            snap_settings,
            config,
            cursor_world: None,
            status_hint: "Select: click geometry or drag a selection window".to_owned(),
        }
    }

    pub fn set_active_tool(&mut self, tool: Tool) {
        self.active_tool = tool;
        self.status_hint = tool.default_hint().to_owned();
    }
}
