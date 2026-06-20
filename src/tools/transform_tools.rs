use crate::geometry::Point2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MoveToolState {
    WaitingForBasePoint,
    WaitingForTargetPoint { base: Point2 },
}
