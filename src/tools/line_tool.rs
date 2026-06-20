use crate::geometry::Point2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LineToolState {
    WaitingForStart,
    WaitingForEnd { start: Point2 },
}
