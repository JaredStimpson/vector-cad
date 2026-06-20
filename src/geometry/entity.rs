use uuid::Uuid;

use crate::geometry::{Bounds2, Point2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub struct EntityId(pub Uuid);

impl EntityId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub enum Entity {
    Point(PointEntity),
    Line(LineEntity),
    Rectangle(RectangleEntity),
    Circle(CircleEntity),
    Arc(ArcEntity),
    Polyline(PolylineEntity),
    NPolygon(NPolygonEntity),
    ConstructionLine(LineEntity),
}

impl Entity {
    pub fn id(&self) -> EntityId {
        match self {
            Self::Point(entity) => entity.id,
            Self::Line(entity) => entity.id,
            Self::Rectangle(entity) => entity.id,
            Self::Circle(entity) => entity.id,
            Self::Arc(entity) => entity.id,
            Self::Polyline(entity) => entity.id,
            Self::NPolygon(entity) => entity.id,
            Self::ConstructionLine(entity) => entity.id,
        }
    }

    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Point(_) => "Point",
            Self::Line(_) => "Line",
            Self::Rectangle(_) => "Rectangle",
            Self::Circle(_) => "Circle",
            Self::Arc(_) => "Arc",
            Self::Polyline(_) => "Polyline",
            Self::NPolygon(_) => "N-Polygon",
            Self::ConstructionLine(_) => "Construction Line",
        }
    }

    pub fn bounds(&self) -> Bounds2 {
        match self {
            Self::Point(entity) => Bounds2::new(entity.position, entity.position),
            Self::Line(entity) | Self::ConstructionLine(entity) => {
                bounds_from_points(&[entity.start, entity.end])
            }
            Self::Rectangle(entity) => bounds_from_points(&entity.corners),
            Self::Circle(entity) => Bounds2::new(
                Point2::new(entity.center.x - entity.radius, entity.center.y - entity.radius),
                Point2::new(entity.center.x + entity.radius, entity.center.y + entity.radius),
            ),
            Self::Arc(entity) => Bounds2::new(
                Point2::new(entity.center.x - entity.radius, entity.center.y - entity.radius),
                Point2::new(entity.center.x + entity.radius, entity.center.y + entity.radius),
            ),
            Self::Polyline(entity) => bounds_from_points(&entity.points),
            Self::NPolygon(entity) => Bounds2::new(
                Point2::new(entity.center.x - entity.radius, entity.center.y - entity.radius),
                Point2::new(entity.center.x + entity.radius, entity.center.y + entity.radius),
            ),
        }
    }

    pub fn snap_points(&self) -> Vec<(&'static str, Point2)> {
        match self {
            Self::Point(entity) => vec![("Point", entity.position)],
            Self::Line(entity) | Self::ConstructionLine(entity) => vec![
                ("Endpoint", entity.start),
                ("Endpoint", entity.end),
                ("Midpoint", midpoint(entity.start, entity.end)),
            ],
            Self::Rectangle(entity) => {
                let mut points = Vec::with_capacity(5);
                for corner in entity.corners {
                    points.push(("Endpoint", corner));
                }
                points.push(("Center", entity.center()));
                points
            }
            Self::Circle(entity) => vec![("Center", entity.center)],
            Self::Arc(entity) => vec![("Center", entity.center)],
            Self::Polyline(entity) => entity
                .points
                .iter()
                .copied()
                .map(|point| ("Endpoint", point))
                .collect(),
            Self::NPolygon(entity) => vec![("Center", entity.center)],
        }
    }

    pub fn hit_test_distance(&self, point: Point2) -> f32 {
        match self {
            Self::Point(entity) => entity.position.distance_to(point),
            Self::Line(entity) | Self::ConstructionLine(entity) => {
                distance_to_segment(point, entity.start, entity.end)
            }
            Self::Rectangle(entity) => entity
                .edges()
                .iter()
                .map(|(a, b)| distance_to_segment(point, *a, *b))
                .fold(f32::INFINITY, f32::min),
            Self::Circle(entity) => (entity.center.distance_to(point) - entity.radius).abs(),
            Self::Arc(entity) => (entity.center.distance_to(point) - entity.radius).abs(),
            Self::Polyline(entity) => entity
                .points
                .windows(2)
                .map(|points| distance_to_segment(point, points[0], points[1]))
                .fold(f32::INFINITY, f32::min),
            Self::NPolygon(entity) => (entity.center.distance_to(point) - entity.radius).abs(),
        }
    }

    pub fn is_drawable(&self) -> bool {
        match self {
            Self::Point(_) => true,
            Self::Line(entity) | Self::ConstructionLine(entity) => {
                entity.start.distance_to(entity.end) > 0.001
            }
            Self::Rectangle(entity) => {
                entity.bounds().width() > 0.001 && entity.bounds().height() > 0.001
            }
            Self::Circle(entity) => entity.radius > 0.001,
            Self::Arc(entity) => entity.radius > 0.001,
            Self::Polyline(entity) => entity.points.len() >= 2,
            Self::NPolygon(entity) => entity.sides >= 3 && entity.radius > 0.001,
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct PointEntity {
    pub id: EntityId,
    pub position: Point2,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct LineEntity {
    pub id: EntityId,
    pub start: Point2,
    pub end: Point2,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RectangleEntity {
    pub id: EntityId,
    pub corners: [Point2; 4],
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct CircleEntity {
    pub id: EntityId,
    pub center: Point2,
    pub radius: f32,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct ArcEntity {
    pub id: EntityId,
    pub center: Point2,
    pub radius: f32,
    pub start_angle_radians: f32,
    pub end_angle_radians: f32,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct PolylineEntity {
    pub id: EntityId,
    pub points: Vec<Point2>,
    pub closed: bool,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct NPolygonEntity {
    pub id: EntityId,
    pub center: Point2,
    pub radius: f32,
    pub sides: u32,
}

pub trait EntityGeometry {
    fn bounds(&self) -> Bounds2;
}

impl LineEntity {
    pub fn new(start: Point2, end: Point2) -> Self {
        Self {
            id: EntityId::new(),
            start,
            end,
        }
    }
}

impl RectangleEntity {
    pub fn from_opposite_corners(a: Point2, b: Point2) -> Self {
        let min = Point2::new(a.x.min(b.x), a.y.min(b.y));
        let max = Point2::new(a.x.max(b.x), a.y.max(b.y));
        Self {
            id: EntityId::new(),
            corners: [
                Point2::new(min.x, min.y),
                Point2::new(max.x, min.y),
                Point2::new(max.x, max.y),
                Point2::new(min.x, max.y),
            ],
        }
    }

    pub fn from_center_corner(center: Point2, corner: Point2) -> Self {
        let delta = corner - center;
        Self::from_opposite_corners(center - delta, center + delta)
    }

    pub fn from_square(a: Point2, b: Point2) -> Self {
        let delta = b - a;
        let side = delta.x.abs().max(delta.y.abs());
        let x = if delta.x.is_sign_negative() { -side } else { side };
        let y = if delta.y.is_sign_negative() { -side } else { side };
        Self::from_opposite_corners(a, Point2::new(a.x + x, a.y + y))
    }

    pub fn from_three_points(edge_start: Point2, edge_end: Point2, height_point: Point2) -> Self {
        let edge = edge_end - edge_start;
        let normal = edge.perpendicular_left().normalized();
        let height = (height_point - edge_start).dot(normal);
        let height_vec = normal * height;
        Self {
            id: EntityId::new(),
            corners: [
                edge_start,
                edge_end,
                edge_end + height_vec,
                edge_start + height_vec,
            ],
        }
    }

    pub fn center(&self) -> Point2 {
        let sum = self
            .corners
            .iter()
            .copied()
            .fold(Point2::ZERO, |total, point| total + point);
        sum * 0.25
    }

    pub fn edges(&self) -> [(Point2, Point2); 4] {
        [
            (self.corners[0], self.corners[1]),
            (self.corners[1], self.corners[2]),
            (self.corners[2], self.corners[3]),
            (self.corners[3], self.corners[0]),
        ]
    }

    pub fn bounds(&self) -> Bounds2 {
        bounds_from_points(&self.corners)
    }
}

impl CircleEntity {
    pub fn from_center_radius(center: Point2, radius_point: Point2) -> Self {
        Self {
            id: EntityId::new(),
            center,
            radius: center.distance_to(radius_point),
        }
    }

    pub fn from_diameter(a: Point2, b: Point2) -> Self {
        let center = Point2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
        Self {
            id: EntityId::new(),
            center,
            radius: a.distance_to(b) * 0.5,
        }
    }

    pub fn from_three_points(a: Point2, b: Point2, c: Point2) -> Option<Self> {
        let d = 2.0
            * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));

        if d.abs() <= 0.0001 {
            return None;
        }

        let a_sq = a.x * a.x + a.y * a.y;
        let b_sq = b.x * b.x + b.y * b.y;
        let c_sq = c.x * c.x + c.y * c.y;
        let center = Point2::new(
            (a_sq * (b.y - c.y) + b_sq * (c.y - a.y) + c_sq * (a.y - b.y)) / d,
            (a_sq * (c.x - b.x) + b_sq * (a.x - c.x) + c_sq * (b.x - a.x)) / d,
        );

        Some(Self {
            id: EntityId::new(),
            center,
            radius: center.distance_to(a),
        })
    }
}

fn bounds_from_points(points: &[Point2]) -> Bounds2 {
    let mut bounds = Bounds2::empty();
    for point in points {
        bounds.include_point(*point);
    }
    bounds
}

fn midpoint(a: Point2, b: Point2) -> Point2 {
    Point2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5)
}

pub fn distance_to_segment(point: Point2, a: Point2, b: Point2) -> f32 {
    let ab = b - a;
    let ab_length_sq = ab.dot(ab);
    if ab_length_sq <= f32::EPSILON {
        return point.distance_to(a);
    }

    let t = ((point - a).dot(ab) / ab_length_sq).clamp(0.0, 1.0);
    let projection = a + ab * t;
    point.distance_to(projection)
}
