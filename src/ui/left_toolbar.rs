use crate::app_state::AppState;
use crate::tools::{CircleMode, LineConstraintMode, RectangleMode, Tool};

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

    ui.separator();
    ui.label("Line");
    mode_radio(
        ui,
        &mut state.line_constraint_mode,
        LineConstraintMode::Free,
        "Free",
    );
    mode_radio(
        ui,
        &mut state.line_constraint_mode,
        LineConstraintMode::Horizontal,
        "H",
    );
    mode_radio(
        ui,
        &mut state.line_constraint_mode,
        LineConstraintMode::Vertical,
        "V",
    );

    ui.separator();
    ui.label("Rectangle");
    mode_radio(ui, &mut state.rectangle_mode, RectangleMode::Corner, "Corner");
    mode_radio(ui, &mut state.rectangle_mode, RectangleMode::Center, "Center");
    mode_radio(ui, &mut state.rectangle_mode, RectangleMode::Square, "Square");
    mode_radio(ui, &mut state.rectangle_mode, RectangleMode::ThreePoint, "3 Point");

    ui.separator();
    ui.label("Circle");
    mode_radio(
        ui,
        &mut state.circle_mode,
        CircleMode::CenterRadius,
        "Center",
    );
    mode_radio(ui, &mut state.circle_mode, CircleMode::Diameter, "Diameter");
    mode_radio(ui, &mut state.circle_mode, CircleMode::ThreePoint, "3 Point");
}

fn mode_radio<T: Copy + PartialEq>(ui: &mut egui::Ui, value: &mut T, option: T, label: &str) {
    ui.radio_value(value, option, label);
}
