use uuid::Uuid;

use crate::geometry::EntityId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub struct ConstraintId(pub Uuid);

impl ConstraintId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Constraint {
    pub id: ConstraintId,
    pub kind: ConstraintKind,
    pub entity_ids: Vec<EntityId>,
}

impl Constraint {
    pub fn new(kind: ConstraintKind, entity_ids: Vec<EntityId>) -> Self {
        Self {
            id: ConstraintId::new(),
            kind,
            entity_ids,
        }
    }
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
