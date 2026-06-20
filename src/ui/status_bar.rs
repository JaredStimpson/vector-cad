use crate::app_state::AppState;

pub fn show(ui: &mut egui::Ui, state: &AppState) {
    ui.horizontal_wrapped(|ui| {
        if let Some(cursor) = state.cursor_world {
            ui.label(format!("X: {:.3}", cursor.x));
            ui.label(format!("Y: {:.3}", cursor.y));
        } else {
            ui.label("X: --");
            ui.label("Y: --");
        }

        ui.separator();
        ui.label(format!("Tool: {}", state.active_tool.label()));
        ui.separator();
        ui.label(format!("Snap: {}", state.snap_settings.status_label()));
        if let Some(label) = &state.current_snap_label {
            ui.label(format!("({label})"));
        }
        ui.separator();
        ui.label(format!("Units: {}", state.document.units.label()));
        ui.separator();
        ui.label(format!("Selected: {}", state.selection.count()));
        ui.separator();
        ui.label(&state.status_hint);
    });
}
