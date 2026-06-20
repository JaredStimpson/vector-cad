use crate::geometry::{EntityId, Point2};

#[derive(Debug, Clone)]
pub struct HitTestResult {
    pub entity_id: EntityId,
    pub distance: f32,
    pub world_point: Point2,
}
