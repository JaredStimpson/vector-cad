use crate::app_state::AppState;
use crate::canvas::{hit_test, snapping};
use crate::geometry::{CircleEntity, Entity, LineEntity, Point2, RectangleEntity};
use crate::tools::{CircleMode, DrawingInteraction, RectangleMode, Tool};

pub fn handle_canvas_input(
    ui: &mut egui::Ui,
    viewport: egui::Rect,
    response: &egui::Response,
    state: &mut AppState,
) {
    if state.zoom_to_fit_requested {
        state.camera.zoom_to_bounds(viewport, state.document.bounds());
        state.zoom_to_fit_requested = false;
    }

    let modifiers = ui.input(|input| input.modifiers);
    let raw_world = response
        .hover_pos()
        .map(|pointer_pos| state.camera.screen_to_world(pointer_pos, viewport));

    if let Some(pointer_pos) = response.hover_pos() {
        let raw = state.camera.screen_to_world(pointer_pos, viewport);
        let snapped = snapping::snap_world_point(raw, state, modifiers.ctrl);
        state.cursor_world = Some(snapped.point);
        state.current_snap_label = snapped.label;
    }

    if response.dragged_by(egui::PointerButton::Middle) {
        let pointer_delta = ui.input(|input| input.pointer.delta());
        state.camera.pan_by(pointer_delta);
        return;
    }

    if modifiers.shift && response.dragged_by(egui::PointerButton::Primary) {
        let pointer_delta = ui.input(|input| input.pointer.delta());
        state.camera.pan_by(pointer_delta);
        state.status_hint = "Pan: shift-drag to move the view".to_owned();
        return;
    }

    if response.hovered() {
        let scroll_delta = ui.input(|input| input.smooth_scroll_delta.y);
        if scroll_delta.abs() > f32::EPSILON {
            let zoom_factor = (1.0 + scroll_delta.abs() * 0.0015).clamp(1.01, 1.12);
            let zoom_factor = if scroll_delta > 0.0 {
                zoom_factor
            } else {
                1.0 / zoom_factor
            };
            let pointer_pos = ui
                .input(|input| input.pointer.hover_pos())
                .unwrap_or_else(|| viewport.center());
            state.camera.zoom_at(viewport, pointer_pos, zoom_factor);
        }
    }

    let Some(raw_world) = raw_world else {
        return;
    };

    let snapped = snapping::snap_world_point(raw_world, state, modifiers.ctrl);
    let world = snapped.point;
    state.current_snap_label = snapped.label;

    if handle_pending_interaction(response, state, world) {
        return;
    }

    match state.active_tool {
        Tool::Select => handle_select(response, state, raw_world, modifiers),
        Tool::Line | Tool::Rectangle | Tool::Circle => {
            handle_draw_drag(response, state, world);
        }
        _ => {}
    }
}

fn handle_pending_interaction(
    response: &egui::Response,
    state: &mut AppState,
    world: Point2,
) -> bool {
    match state.drawing_interaction.clone() {
        Some(DrawingInteraction::RectangleHeight {
            edge_start,
            edge_end,
        }) => {
            let rectangle = RectangleEntity::from_three_points(edge_start, edge_end, world);
            state.preview_entity = Some(Entity::Rectangle(rectangle));
            state.status_hint = "3 point rectangle: click to set height".to_owned();

            if response.clicked_by(egui::PointerButton::Primary) {
                if let Some(entity) = state.preview_entity.clone() {
                    state.cancel_drawing();
                    state.create_entity(entity);
                }
                return true;
            }
            true
        }
        Some(DrawingInteraction::CircleThreePoint { first, second }) => {
            if let Some(second) = second {
                state.preview_entity =
                    CircleEntity::from_three_points(first, second, world).map(Entity::Circle);
                state.status_hint = "3 point circle: click third edge point".to_owned();

                if response.clicked_by(egui::PointerButton::Primary) {
                    if let Some(entity) = state.preview_entity.clone() {
                        state.cancel_drawing();
                        state.create_entity(entity);
                    } else {
                        state.status_hint = "Circle points are collinear".to_owned();
                    }
                    return true;
                }
            } else {
                state.preview_entity = Some(Entity::Line(LineEntity::new(first, world)));
                state.status_hint = "3 point circle: click second edge point".to_owned();

                if response.clicked_by(egui::PointerButton::Primary) {
                    state.drawing_interaction = Some(DrawingInteraction::CircleThreePoint {
                        first,
                        second: Some(world),
                    });
                    return true;
                }
            }
            true
        }
        _ => false,
    }
}

fn handle_select(
    response: &egui::Response,
    state: &mut AppState,
    raw_world: Point2,
    modifiers: egui::Modifiers,
) {
    let tolerance = (10.0 / state.camera.zoom).max(0.001);
    let hit = hit_test::hit_test_document(&state.document, raw_world, tolerance);
    state.selection.hovered_entity = hit.as_ref().map(|hit| hit.entity_id);

    if response.clicked_by(egui::PointerButton::Primary) {
        if let Some(hit) = hit {
            if modifiers.shift {
                state.selection.toggle(hit.entity_id);
            } else {
                state.selection.set_single(hit.entity_id);
            }
            state.status_hint = "Selected geometry".to_owned();
        } else if !modifiers.shift {
            state.selection.clear();
        }
    }
}

fn handle_draw_drag(response: &egui::Response, state: &mut AppState, world: Point2) {
    if state.active_tool == Tool::Circle && state.circle_mode == CircleMode::ThreePoint {
        if state.drawing_interaction.is_none() && response.clicked_by(egui::PointerButton::Primary)
        {
            state.drawing_interaction = Some(DrawingInteraction::CircleThreePoint {
                first: world,
                second: None,
            });
            state.status_hint = "3 point circle: click second edge point".to_owned();
        }
        return;
    }

    if response.drag_started_by(egui::PointerButton::Primary) {
        state.drawing_interaction = Some(DrawingInteraction::Dragging {
            tool: state.active_tool,
            start: world,
        });
        state.preview_entity = None;
    }

    if response.dragged_by(egui::PointerButton::Primary) {
        if let Some(DrawingInteraction::Dragging { tool, start }) =
            state.drawing_interaction.clone()
        {
            state.preview_entity = state.make_drag_entity(tool, start, world);
            state.status_hint = match (tool, state.rectangle_mode) {
                (Tool::Rectangle, RectangleMode::ThreePoint) => {
                    "3 point rectangle: release to set first edge".to_owned()
                }
                _ => "Release to place geometry".to_owned(),
            };
        }
    }

    if response.drag_stopped_by(egui::PointerButton::Primary) {
        if let Some(DrawingInteraction::Dragging { tool, start }) =
            state.drawing_interaction.clone()
        {
            if tool == Tool::Rectangle && state.rectangle_mode == RectangleMode::ThreePoint {
                if start.distance_to(world) > 0.001 {
                    state.drawing_interaction = Some(DrawingInteraction::RectangleHeight {
                        edge_start: start,
                        edge_end: world,
                    });
                    state.preview_entity = None;
                    state.status_hint = "3 point rectangle: click to set height".to_owned();
                } else {
                    state.cancel_drawing();
                }
                return;
            }

            if let Some(entity) = state.preview_entity.clone() {
                state.cancel_drawing();
                state.create_entity(entity);
            } else {
                state.cancel_drawing();
            }
        }
    }
}
