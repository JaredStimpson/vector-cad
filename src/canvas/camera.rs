use crate::geometry::Point2;
use crate::geometry::Bounds2;

#[derive(Debug, Clone)]
pub struct Camera2D {
    pub zoom: f32,
    pub pan: egui::Vec2,
}

impl Default for Camera2D {
    fn default() -> Self {
        Self {
            zoom: 5.0,
            pan: egui::Vec2::ZERO,
        }
    }
}

impl Camera2D {
    pub const MIN_ZOOM: f32 = 0.05;
    pub const MAX_ZOOM: f32 = 1_000.0;

    pub fn world_to_screen(&self, world: Point2, viewport: egui::Rect) -> egui::Pos2 {
        let origin = viewport.center() + self.pan;
        egui::pos2(origin.x + world.x * self.zoom, origin.y - world.y * self.zoom)
    }

    pub fn screen_to_world(&self, screen: egui::Pos2, viewport: egui::Rect) -> Point2 {
        let origin = viewport.center() + self.pan;
        Point2::new(
            (screen.x - origin.x) / self.zoom,
            -(screen.y - origin.y) / self.zoom,
        )
    }

    pub fn pan_by(&mut self, delta: egui::Vec2) {
        self.pan += delta;
    }

    pub fn zoom_at(&mut self, viewport: egui::Rect, screen_pos: egui::Pos2, zoom_factor: f32) {
        let before = self.screen_to_world(screen_pos, viewport);
        self.zoom = (self.zoom * zoom_factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        let after_screen = self.world_to_screen(before, viewport);
        self.pan += screen_pos - after_screen;
    }

    pub fn zoom_to_bounds(&mut self, viewport: egui::Rect, bounds: Option<Bounds2>) {
        if let Some(bounds) = bounds {
            let padding = 80.0;
            let available_width = (viewport.width() - padding).max(100.0);
            let available_height = (viewport.height() - padding).max(100.0);
            let bounds_width = bounds.width().abs().max(1.0);
            let bounds_height = bounds.height().abs().max(1.0);
            self.zoom = (available_width / bounds_width)
                .min(available_height / bounds_height)
                .clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
            let screen_center = viewport.center();
            let world_center = bounds.center();
            let center_at_zero_pan = egui::pos2(
                viewport.center().x + world_center.x * self.zoom,
                viewport.center().y - world_center.y * self.zoom,
            );
            self.pan = screen_center - center_at_zero_pan;
        } else {
            *self = Self::default();
        }
    }
}
