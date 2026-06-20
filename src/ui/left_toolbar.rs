use crate::app_state::AppState;
use crate::tools::Tool;

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    ui.vertical_centered(|ui| {
        ui.heading("Tools");
    });
    ui.separator();

    for tool in Tool::toolbar_tools() {
        let selected = state.active_tool == *tool;
        if ui
            .selectable_label(selected, tool.label())
            .on_hover_text(tool.default_hint())
            .clicked()
        {
            state.set_active_tool(*tool);
        }
    }
}
