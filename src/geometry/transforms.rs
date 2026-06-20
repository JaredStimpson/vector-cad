use crate::geometry::Point2;

pub fn translate_point(point: Point2, delta: Point2) -> Point2 {
    Point2::new(point.x + delta.x, point.y + delta.y)
}
