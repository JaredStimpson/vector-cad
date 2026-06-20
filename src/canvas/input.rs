use crate::app_state::AppState;

pub fn handle_canvas_input(
    ui: &mut egui::Ui,
    viewport: egui::Rect,
    response: &egui::Response,
    state: &mut AppState,
) {
    if let Some(pointer_pos) = response.hover_pos() {
        state.cursor_world = Some(state.camera.screen_to_world(pointer_pos, viewport));
    }

    if response.dragged_by(egui::PointerButton::Middle) {
        let pointer_delta = ui.input(|input| input.pointer.delta());
        state.camera.pan_by(pointer_delta);
    }

    if response.hovered() {
        let scroll_delta = ui.input(|input| input.smooth_scroll_delta.y);
        if scroll_delta.abs() > f32::EPSILON {
            let zoom_factor = if scroll_delta > 0.0 { 1.1 } else { 1.0 / 1.1 };
            let pointer_pos = ui
                .input(|input| input.pointer.hover_pos())
                .unwrap_or_else(|| viewport.center());
            state.camera.zoom_at(viewport, pointer_pos, zoom_factor);
        }
    }
}
