use crate::document::Document;
use crate::geometry::{EntityId, Point2};

#[derive(Debug, Clone)]
pub struct HitTestResult {
    pub entity_id: EntityId,
    pub distance: f32,
    pub world_point: Point2,
}

pub fn hit_test_document(
    document: &Document,
    world_point: Point2,
    tolerance: f32,
) -> Option<HitTestResult> {
    document
        .entities
        .iter()
        .map(|entity| HitTestResult {
            entity_id: entity.id(),
            distance: entity.hit_test_distance(world_point),
            world_point,
        })
        .filter(|hit| hit.distance <= tolerance)
        .min_by(|a, b| a.distance.total_cmp(&b.distance))
}
