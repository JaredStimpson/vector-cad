use crate::app_state::AppState;

pub fn show(ui: &mut egui::Ui, state: &AppState) {
    ui.label(&state.document.name);
    ui.indent("document_tree", |ui| {
        ui.label("Layers");
        ui.label("Groups");
        egui::CollapsingHeader::new(format!("Entities ({})", state.document.entity_count()))
            .default_open(true)
            .show(ui, |ui| {
                for entity in &state.document.entities {
                    ui.label(format!("{} {:?}", entity.kind_name(), entity.id()));
                }
            });
        ui.label("Constraints");
        ui.label("Dimensions");
    });
}
