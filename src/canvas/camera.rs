use crate::geometry::Point2;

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
}
