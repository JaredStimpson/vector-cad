use crate::app_state::AppState;
use crate::geometry::Point2;

pub fn paint_canvas(painter: &egui::Painter, viewport: egui::Rect, state: &AppState) {
    painter.rect_filled(viewport, 0.0, egui::Color32::from_rgb(18, 20, 22));
    paint_grid(painter, viewport, state);
    paint_origin_axes(painter, viewport, state);
    paint_empty_document_hint(painter, viewport, state);
}

fn paint_grid(painter: &egui::Painter, viewport: egui::Rect, state: &AppState) {
    if !state.snap_settings.grid_enabled {
        return;
    }

    let spacing = state.snap_settings.grid_spacing.max(0.001);
    let top_left = state.camera.screen_to_world(viewport.left_top(), viewport);
    let bottom_right = state.camera.screen_to_world(viewport.right_bottom(), viewport);
    let min_x = top_left.x.min(bottom_right.x);
    let max_x = top_left.x.max(bottom_right.x);
    let min_y = top_left.y.min(bottom_right.y);
    let max_y = top_left.y.max(bottom_right.y);

    let grid_color = egui::Color32::from_gray(45);
    let stroke = egui::Stroke::new(1.0, grid_color);

    let start_x = (min_x / spacing).floor() as i32 - 1;
    let end_x = (max_x / spacing).ceil() as i32 + 1;
    for index in start_x..=end_x {
        let x = index as f32 * spacing;
        let a = state.camera.world_to_screen(Point2::new(x, min_y), viewport);
        let b = state.camera.world_to_screen(Point2::new(x, max_y), viewport);
        painter.line_segment([a, b], stroke);
    }

    let start_y = (min_y / spacing).floor() as i32 - 1;
    let end_y = (max_y / spacing).ceil() as i32 + 1;
    for index in start_y..=end_y {
        let y = index as f32 * spacing;
        let a = state.camera.world_to_screen(Point2::new(min_x, y), viewport);
        let b = state.camera.world_to_screen(Point2::new(max_x, y), viewport);
        painter.line_segment([a, b], stroke);
    }
}

fn paint_origin_axes(painter: &egui::Painter, viewport: egui::Rect, state: &AppState) {
    let top_left = state.camera.screen_to_world(viewport.left_top(), viewport);
    let bottom_right = state.camera.screen_to_world(viewport.right_bottom(), viewport);
    let min_x = top_left.x.min(bottom_right.x);
    let max_x = top_left.x.max(bottom_right.x);
    let min_y = top_left.y.min(bottom_right.y);
    let max_y = top_left.y.max(bottom_right.y);

    let x_axis_a = state.camera.world_to_screen(Point2::new(min_x, 0.0), viewport);
    let x_axis_b = state.camera.world_to_screen(Point2::new(max_x, 0.0), viewport);
    let y_axis_a = state.camera.world_to_screen(Point2::new(0.0, min_y), viewport);
    let y_axis_b = state.camera.world_to_screen(Point2::new(0.0, max_y), viewport);

    painter.line_segment(
        [x_axis_a, x_axis_b],
        egui::Stroke::new(1.5, egui::Color32::from_rgb(90, 96, 104)),
    );
    painter.line_segment(
        [y_axis_a, y_axis_b],
        egui::Stroke::new(1.5, egui::Color32::from_rgb(90, 96, 104)),
    );
}

fn paint_empty_document_hint(painter: &egui::Painter, viewport: egui::Rect, state: &AppState) {
    if state.document.entity_count() != 0 {
        return;
    }

    painter.text(
        viewport.center(),
        egui::Align2::CENTER_CENTER,
        "Vector CAD",
        egui::FontId::proportional(24.0),
        egui::Color32::from_gray(130),
    );
}
