use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub struct ConstraintId(pub Uuid);

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Constraint {
    pub id: ConstraintId,
    pub kind: ConstraintKind,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub enum ConstraintKind {
    Coincident,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Fixed,
    EqualLength,
    LengthDimension,
    AngleDimension,
    RadiusDimension,
    DiameterDimension,
}
