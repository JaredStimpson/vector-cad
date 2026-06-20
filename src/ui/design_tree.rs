use crate::app_state::AppState;

pub fn show(ui: &mut egui::Ui, state: &AppState) {
    ui.label(&state.document.name);
    ui.indent("document_tree", |ui| {
        ui.label("Layers");
        ui.label("Groups");
        ui.label(format!("Entities ({})", state.document.entity_count()));
        ui.label("Constraints");
        ui.label("Dimensions");
    });
}
