use crate::app_state::AppState;
use crate::tools::{CircleMode, LineConstraintMode, RectangleMode, Tool};

pub fn show(ctx: &egui::Context, state: &mut AppState) {
    if !state.toolbox_open {
        return;
    }

    let mut open = state.toolbox_open;
    egui::Window::new("Toolbox")
        .open(&mut open)
        .collapsible(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            ui.text_edit_singleline(&mut state.toolbox_query);
            ui.separator();

            let query = state.toolbox_query.to_ascii_lowercase();
            tool_button(ui, state, Tool::Select, &query);
            tool_button(ui, state, Tool::Line, &query);
            tool_button(ui, state, Tool::Rectangle, &query);
            tool_button(ui, state, Tool::Circle, &query);

            ui.separator();
            mode_button(
                ui,
                "Line free",
                "free line unconstrained",
                &query,
                || {
                    state.line_constraint_mode = LineConstraintMode::Free;
                    state.set_active_tool(Tool::Line);
                },
            );
            mode_button(
                ui,
                "Line horizontal",
                "world horizontal constraint",
                &query,
                || {
                    state.line_constraint_mode = LineConstraintMode::Horizontal;
                    state.set_active_tool(Tool::Line);
                },
            );
            mode_button(
                ui,
                "Line vertical",
                "world vertical constraint",
                &query,
                || {
                    state.line_constraint_mode = LineConstraintMode::Vertical;
                    state.set_active_tool(Tool::Line);
                },
            );

            mode_button(ui, "Rectangle corner", "corner opposite", &query, || {
                state.rectangle_mode = RectangleMode::Corner;
                state.set_active_tool(Tool::Rectangle);
            });
            mode_button(ui, "Rectangle center", "center corner", &query, || {
                state.rectangle_mode = RectangleMode::Center;
                state.set_active_tool(Tool::Rectangle);
            });
            mode_button(ui, "Rectangle square", "square equal sides", &query, || {
                state.rectangle_mode = RectangleMode::Square;
                state.set_active_tool(Tool::Rectangle);
            });
            mode_button(ui, "Rectangle 3 point", "edge height rotated", &query, || {
                state.rectangle_mode = RectangleMode::ThreePoint;
                state.set_active_tool(Tool::Rectangle);
            });

            mode_button(ui, "Circle center", "center radius", &query, || {
                state.circle_mode = CircleMode::CenterRadius;
                state.set_active_tool(Tool::Circle);
            });
            mode_button(ui, "Circle diameter", "two point diameter", &query, || {
                state.circle_mode = CircleMode::Diameter;
                state.set_active_tool(Tool::Circle);
            });
            mode_button(ui, "Circle 3 point", "three edge points", &query, || {
                state.circle_mode = CircleMode::ThreePoint;
                state.set_active_tool(Tool::Circle);
            });

            ui.separator();
            mode_button(ui, "Export SVG", "write svg file", &query, || {
                state.export_svg();
            });
            mode_button(ui, "Export DXF", "write dxf file", &query, || {
                state.export_dxf();
            });
        });

    state.toolbox_open = open;
}

fn tool_button(ui: &mut egui::Ui, state: &mut AppState, tool: Tool, query: &str) {
    mode_button(ui, tool.label(), tool.default_hint(), query, || {
        state.set_active_tool(tool);
    });
}

fn mode_button(
    ui: &mut egui::Ui,
    label: &str,
    keywords: &str,
    query: &str,
    mut action: impl FnMut(),
) {
    let haystack = format!("{} {}", label, keywords).to_ascii_lowercase();
    if !query.is_empty() && !haystack.contains(query) {
        return;
    }

    if ui.button(label).clicked() {
        action();
    }
}
