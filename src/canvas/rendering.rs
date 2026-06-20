use crate::app_state::AppState;
use crate::geometry::{Entity, Point2};

pub fn paint_canvas(painter: &egui::Painter, viewport: egui::Rect, state: &AppState) {
    painter.rect_filled(viewport, 0.0, egui::Color32::from_rgb(18, 20, 22));
    paint_grid(painter, viewport, state);
    paint_origin_axes(painter, viewport, state);
    paint_entities(painter, viewport, state);
    paint_preview(painter, viewport, state);
    paint_snap_marker(painter, viewport, state);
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
    if state.document.entity_count() != 0 || state.preview_entity.is_some() {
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

fn paint_entities(painter: &egui::Painter, viewport: egui::Rect, state: &AppState) {
    for entity in &state.document.entities {
        let selected = state.selection.contains(entity.id());
        let hovered = state.selection.hovered_entity == Some(entity.id());
        let color = if selected {
            egui::Color32::from_rgb(80, 190, 255)
        } else if hovered {
            egui::Color32::from_rgb(155, 230, 170)
        } else {
            egui::Color32::from_rgb(220, 226, 230)
        };
        paint_entity(
            painter,
            viewport,
            state,
            entity,
            egui::Stroke::new(if selected { 2.5 } else { 1.8 }, color),
        );
    }
}

fn paint_preview(painter: &egui::Painter, viewport: egui::Rect, state: &AppState) {
    if let Some(entity) = &state.preview_entity {
        paint_entity(
            painter,
            viewport,
            state,
            entity,
            egui::Stroke::new(1.8, egui::Color32::from_rgb(255, 205, 90)),
        );
    }
}

fn paint_entity(
    painter: &egui::Painter,
    viewport: egui::Rect,
    state: &AppState,
    entity: &Entity,
    stroke: egui::Stroke,
) {
    match entity {
        Entity::Point(entity) => {
            let center = state.camera.world_to_screen(entity.position, viewport);
            painter.circle_filled(center, 3.0, stroke.color);
        }
        Entity::Line(entity) | Entity::ConstructionLine(entity) => {
            let a = state.camera.world_to_screen(entity.start, viewport);
            let b = state.camera.world_to_screen(entity.end, viewport);
            painter.line_segment([a, b], stroke);
        }
        Entity::Rectangle(entity) => {
            for (a, b) in entity.edges() {
                painter.line_segment(
                    [
                        state.camera.world_to_screen(a, viewport),
                        state.camera.world_to_screen(b, viewport),
                    ],
                    stroke,
                );
            }
        }
        Entity::Circle(entity) => {
            let center = state.camera.world_to_screen(entity.center, viewport);
            painter.circle_stroke(center, entity.radius * state.camera.zoom, stroke);
        }
        Entity::Arc(entity) => {
            let center = state.camera.world_to_screen(entity.center, viewport);
            painter.circle_stroke(center, entity.radius * state.camera.zoom, stroke);
        }
        Entity::Polyline(entity) => {
            for segment in entity.points.windows(2) {
                painter.line_segment(
                    [
                        state.camera.world_to_screen(segment[0], viewport),
                        state.camera.world_to_screen(segment[1], viewport),
                    ],
                    stroke,
                );
            }
            if entity.closed && entity.points.len() > 2 {
                if let Some(last) = entity.points.last() {
                    painter.line_segment(
                        [
                            state.camera.world_to_screen(*last, viewport),
                            state.camera.world_to_screen(entity.points[0], viewport),
                        ],
                        stroke,
                    );
                }
            }
        }
        Entity::NPolygon(entity) => {
            let mut points = Vec::new();
            for index in 0..entity.sides {
                let angle = index as f32 / entity.sides as f32 * std::f32::consts::TAU;
                points.push(Point2::new(
                    entity.center.x + angle.cos() * entity.radius,
                    entity.center.y + angle.sin() * entity.radius,
                ));
            }

            for index in 0..points.len() {
                let a = points[index];
                let b = points[(index + 1) % points.len()];
                painter.line_segment(
                    [
                        state.camera.world_to_screen(a, viewport),
                        state.camera.world_to_screen(b, viewport),
                    ],
                    stroke,
                );
            }
        }
    }
}

fn paint_snap_marker(painter: &egui::Painter, viewport: egui::Rect, state: &AppState) {
    let (Some(cursor), Some(label)) = (state.cursor_world, state.current_snap_label.as_ref()) else {
        return;
    };

    let center = state.camera.world_to_screen(cursor, viewport);
    let color = egui::Color32::from_rgb(255, 205, 90);
    painter.circle_stroke(center, 5.0, egui::Stroke::new(1.5, color));
    painter.text(
        center + egui::vec2(9.0, -9.0),
        egui::Align2::LEFT_BOTTOM,
        label,
        egui::FontId::proportional(12.0),
        color,
    );
}
