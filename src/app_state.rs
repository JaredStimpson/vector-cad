use crate::canvas::{self, camera::Camera2D, selection::SelectionState, snapping::SnapSettings};
use crate::commands::{create_entity::CreateEntityCommand, delete_entity::DeleteEntityCommand};
use crate::commands::CommandStack;
use crate::config::AppConfig;
use crate::constraints::{Constraint, ConstraintKind};
use crate::document::{Document, Units};
use crate::export::{dxf, svg};
use crate::geometry::{CircleEntity, Entity, LineEntity, Point2, RectangleEntity};
use crate::tools::{
    CircleMode, DrawingInteraction, LineConstraintMode, RectangleMode, Tool,
};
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
        self.state.handle_global_shortcuts(ctx);

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            ui::menu_bar::show(ui, &mut self.state);
        });

        egui::SidePanel::left("left_toolbar")
            .resizable(false)
            .default_width(170.0)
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

        ui::command_palette::show(ctx, &mut self.state);
    }
}

pub struct AppState {
    pub document: Document,
    pub camera: Camera2D,
    pub selection: SelectionState,
    pub command_stack: CommandStack,
    pub active_tool: Tool,
    pub line_constraint_mode: LineConstraintMode,
    pub rectangle_mode: RectangleMode,
    pub circle_mode: CircleMode,
    pub drawing_interaction: Option<DrawingInteraction>,
    pub preview_entity: Option<Entity>,
    pub snap_settings: SnapSettings,
    pub config: AppConfig,
    pub cursor_world: Option<Point2>,
    pub current_snap_label: Option<String>,
    pub toolbox_open: bool,
    pub toolbox_query: String,
    pub zoom_to_fit_requested: bool,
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
            command_stack: CommandStack::default(),
            active_tool: Tool::Select,
            line_constraint_mode: LineConstraintMode::Free,
            rectangle_mode: RectangleMode::Corner,
            circle_mode: CircleMode::CenterRadius,
            drawing_interaction: None,
            preview_entity: None,
            snap_settings,
            config,
            cursor_world: None,
            current_snap_label: None,
            toolbox_open: false,
            toolbox_query: String::new(),
            zoom_to_fit_requested: false,
            status_hint: "Select: click geometry or drag a selection window".to_owned(),
        }
    }

    pub fn set_active_tool(&mut self, tool: Tool) {
        self.active_tool = tool;
        self.cancel_drawing();
        self.status_hint = tool.default_hint().to_owned();
    }

    pub fn handle_global_shortcuts(&mut self, ctx: &egui::Context) {
        if self.toolbox_open {
            if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                self.toolbox_open = false;
            }
            return;
        }

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::S)) {
            self.toolbox_open = true;
            self.toolbox_query.clear();
        }

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F)) {
            self.zoom_to_fit_requested = true;
        }

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::G)) {
            self.snap_settings.grid_enabled = !self.snap_settings.grid_enabled;
        }

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::L)) {
            self.set_active_tool(Tool::Line);
        }

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::R)) {
            self.set_active_tool(Tool::Rectangle);
        }

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::C)) {
            self.set_active_tool(Tool::Circle);
        }

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            if self.toolbox_open {
                self.toolbox_open = false;
            } else if self.drawing_interaction.is_some() || self.preview_entity.is_some() {
                self.cancel_drawing();
            } else {
                self.selection.clear();
            }
        }

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Delete)) {
            self.delete_selected();
        }

        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::Z)) {
            if self.command_stack.undo(&mut self.document).is_ok() {
                self.selection.clear();
                self.status_hint = "Undo".to_owned();
            }
        }

        let ctrl_shift = egui::Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        };
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::Y))
            || ctx.input_mut(|input| input.consume_key(ctrl_shift, egui::Key::Z))
        {
            if self.command_stack.redo(&mut self.document).is_ok() {
                self.selection.clear();
                self.status_hint = "Redo".to_owned();
            }
        }
    }

    pub fn cancel_drawing(&mut self) {
        self.drawing_interaction = None;
        self.preview_entity = None;
        self.current_snap_label = None;
    }

    pub fn create_entity(&mut self, entity: Entity) {
        if !entity.is_drawable() {
            self.status_hint = "Shape was too small to create".to_owned();
            return;
        }

        let constraints = self.constraints_for_entity(&entity);
        let mut command = CreateEntityCommand::with_constraints(entity, constraints);
        let entity_id = command.entity_id();
        if self
            .command_stack
            .execute(Box::new(command), &mut self.document)
            .is_ok()
        {
            self.selection.set_single(entity_id);
            self.status_hint = "Created shape".to_owned();
        }
    }

    pub fn delete_selected(&mut self) {
        if self.selection.selected_entities.is_empty() {
            return;
        }

        let selected = self.selection.selected_entities.clone();
        if self
            .command_stack
            .execute(Box::new(DeleteEntityCommand::new(selected)), &mut self.document)
            .is_ok()
        {
            self.selection.clear();
            self.status_hint = "Deleted selected geometry".to_owned();
        }
    }

    pub fn export_svg(&mut self) {
        let path = self.default_export_path("svg");
        match svg::export_document_to_svg(&self.document, &path) {
            Ok(()) => {
                self.status_hint = format!("Exported SVG: {}", path.display());
            }
            Err(error) => {
                self.status_hint = format!("SVG export failed: {error}");
            }
        }
    }

    pub fn export_dxf(&mut self) {
        let path = self.default_export_path("dxf");
        match dxf::export_document_to_dxf(&self.document, &path) {
            Ok(()) => {
                self.status_hint = format!("Exported DXF: {}", path.display());
            }
            Err(error) => {
                self.status_hint = format!("DXF export failed: {error}");
            }
        }
    }

    fn default_export_path(&self, extension: &str) -> std::path::PathBuf {
        let stem = self
            .document
            .name
            .trim_end_matches(".vcad")
            .trim()
            .replace(' ', "_");
        self.config
            .paths
            .exports_path()
            .join(format!("{stem}.{extension}"))
    }

    pub fn make_drag_entity(&self, tool: Tool, start: Point2, current: Point2) -> Option<Entity> {
        match tool {
            Tool::Line => Some(Entity::Line(LineEntity::new(
                start,
                constrained_line_end(start, current, self.line_constraint_mode),
            ))),
            Tool::Rectangle => match self.rectangle_mode {
                RectangleMode::Corner => Some(Entity::Rectangle(
                    RectangleEntity::from_opposite_corners(start, current),
                )),
                RectangleMode::Center => Some(Entity::Rectangle(
                    RectangleEntity::from_center_corner(start, current),
                )),
                RectangleMode::Square => {
                    Some(Entity::Rectangle(RectangleEntity::from_square(start, current)))
                }
                RectangleMode::ThreePoint => None,
            },
            Tool::Circle => match self.circle_mode {
                CircleMode::CenterRadius => {
                    Some(Entity::Circle(CircleEntity::from_center_radius(start, current)))
                }
                CircleMode::Diameter => Some(Entity::Circle(CircleEntity::from_diameter(
                    start, current,
                ))),
                CircleMode::ThreePoint => None,
            },
            _ => None,
        }
    }

    fn constraints_for_entity(&self, entity: &Entity) -> Vec<Constraint> {
        match (entity, self.line_constraint_mode) {
            (Entity::Line(line), LineConstraintMode::Horizontal)
                if (line.start.y - line.end.y).abs() <= 0.001 =>
            {
                vec![Constraint::new(ConstraintKind::Horizontal, vec![line.id])]
            }
            (Entity::Line(line), LineConstraintMode::Vertical)
                if (line.start.x - line.end.x).abs() <= 0.001 =>
            {
                vec![Constraint::new(ConstraintKind::Vertical, vec![line.id])]
            }
            _ => Vec::new(),
        }
    }
}

fn constrained_line_end(start: Point2, current: Point2, mode: LineConstraintMode) -> Point2 {
    match mode {
        LineConstraintMode::Free => current,
        LineConstraintMode::Horizontal => Point2::new(current.x, start.y),
        LineConstraintMode::Vertical => Point2::new(start.x, current.y),
    }
}
