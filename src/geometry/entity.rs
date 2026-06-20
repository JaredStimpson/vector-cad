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
    pub min: Point2,
    pub max: Point2,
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
