pub mod camera;
pub mod hit_test;
pub mod input;
pub mod rendering;
pub mod selection;
pub mod snapping;

use crate::app_state::AppState;

pub fn show(ui: &mut egui::Ui, state: &mut AppState) {
    let available_size = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(available_size, egui::Sense::drag());
    let painter = ui.painter_at(rect);

    input::handle_canvas_input(ui, rect, &response, state);
    rendering::paint_canvas(&painter, rect, state);
}
