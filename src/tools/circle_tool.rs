use crate::geometry::Point2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CircleToolState {
    WaitingForCenter,
    WaitingForRadius { center: Point2 },
}
