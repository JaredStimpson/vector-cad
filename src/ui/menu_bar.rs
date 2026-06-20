use crate::app_state::AppState;

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    egui::menu::bar(ui, |ui| {
        ui.menu_button("File", |ui| {
            ui.add_enabled(false, egui::Button::new("New"));
            ui.add_enabled(false, egui::Button::new("Open"));
            ui.add_enabled(false, egui::Button::new("Save"));
            if ui.button("Export SVG").clicked() {
                state.export_svg();
                ui.close_menu();
            }
            if ui.button("Export DXF").clicked() {
                state.export_dxf();
                ui.close_menu();
            }
        });

        ui.menu_button("Edit", |ui| {
            ui.add_enabled(false, egui::Button::new("Undo"));
            ui.add_enabled(false, egui::Button::new("Redo"));
            ui.add_enabled(false, egui::Button::new("Delete"));
        });

        ui.menu_button("View", |ui| {
            ui.checkbox(&mut state.snap_settings.grid_enabled, "Grid");
            if ui.button("Zoom to Fit").clicked() {
                state.zoom_to_fit_requested = true;
                ui.close_menu();
            }
        });

        ui.menu_button("Sketch", |ui| {
            ui.add_enabled(false, egui::Button::new("Constraints"));
            ui.add_enabled(false, egui::Button::new("Smart Dimension"));
        });

        ui.menu_button("Export", |ui| {
            if ui.button("SVG").clicked() {
                state.export_svg();
                ui.close_menu();
            }
            if ui.button("DXF").clicked() {
                state.export_dxf();
                ui.close_menu();
            }
        });

        ui.menu_button("Help", |ui| {
            ui.label("S toolbox");
            ui.label("F zoom to fit");
            ui.label("Shift-drag pan");
            ui.label("G grid");
            ui.label("Delete selected");
            ui.label("Ctrl+Z undo");
        });
    });
}
