use crate::app_state::AppState;

pub fn show(ui: &mut egui::Ui, state: &AppState) {
    ui.label(format!("Document: {}", state.document.name));
    ui.label(format!("Units: {}", state.document.units.label()));
    ui.label(format!("Entities: {}", state.document.entity_count()));
    ui.label(format!("Constraints: {}", state.document.constraints.len()));
    ui.label(format!("Dimensions: {}", state.document.dimensions.len()));
    ui.label(format!("Selected: {}", state.selection.count()));
    ui.separator();
    ui.label(format!("Line mode: {}", state.line_constraint_mode.label()));
    ui.label(format!("Rectangle mode: {}", state.rectangle_mode.label()));
    ui.label(format!("Circle mode: {}", state.circle_mode.label()));
}
