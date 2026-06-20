use crate::app_state::AppState;

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Inspector");
    ui.separator();

    egui::CollapsingHeader::new("Properties")
        .default_open(true)
        .show(ui, |ui| {
            super::property_panel::show(ui, state);
        });

    egui::CollapsingHeader::new("Design Tree")
        .default_open(true)
        .show(ui, |ui| {
            super::design_tree::show(ui, state);
        });

    egui::CollapsingHeader::new("Groups")
        .default_open(false)
        .show(ui, |ui| {
            ui.label("No groups yet.");
        });
}
