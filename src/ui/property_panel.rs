use crate::app_state::AppState;

pub fn show(ui: &mut egui::Ui, state: &AppState) {
    ui.label(format!("Document: {}", state.document.name));
    ui.label(format!("Units: {}", state.document.units.label()));
    ui.label(format!("Entities: {}", state.document.entity_count()));
    ui.label(format!("Selected: {}", state.selection.count()));
}
