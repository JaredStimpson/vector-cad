use crate::app_state::AppState;

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    egui::menu::bar(ui, |ui| {
        ui.menu_button("File", |ui| {
            ui.add_enabled(false, egui::Button::new("New"));
            ui.add_enabled(false, egui::Button::new("Open"));
            ui.add_enabled(false, egui::Button::new("Save"));
            ui.add_enabled(false, egui::Button::new("Export"));
        });

        ui.menu_button("Edit", |ui| {
            ui.add_enabled(false, egui::Button::new("Undo"));
            ui.add_enabled(false, egui::Button::new("Redo"));
            ui.add_enabled(false, egui::Button::new("Delete"));
        });

        ui.menu_button("View", |ui| {
            ui.checkbox(&mut state.snap_settings.grid_enabled, "Grid");
            if ui.button("Zoom to Fit").clicked() {
                state.camera = Default::default();
                ui.close_menu();
            }
        });

        ui.menu_button("Sketch", |ui| {
            ui.add_enabled(false, egui::Button::new("Constraints"));
            ui.add_enabled(false, egui::Button::new("Smart Dimension"));
        });

        ui.menu_button("Export", |ui| {
            ui.add_enabled(false, egui::Button::new("SVG"));
            ui.add_enabled(false, egui::Button::new("DXF"));
        });

        ui.menu_button("Help", |ui| {
            ui.label("Shortcuts will be added with the first tool pass.");
        });
    });
}
