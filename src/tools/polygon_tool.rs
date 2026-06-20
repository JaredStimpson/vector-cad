use crate::geometry::Point2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PolygonToolState {
    WaitingForCenter,
    WaitingForRadius { center: Point2, sides: u32 },
}
