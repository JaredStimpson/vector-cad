use crate::geometry::Point2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RectangleToolState {
    WaitingForFirstCorner,
    WaitingForOppositeCorner { first: Point2 },
}
