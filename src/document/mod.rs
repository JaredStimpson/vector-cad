pub mod save_load;
pub mod schema;
pub mod units;

pub use units::Units;

use crate::constraints::{Constraint, Dimension};
use crate::geometry::Bounds2;
use crate::geometry::Entity;
use crate::geometry::EntityId;

#[derive(Debug, Clone)]
pub struct Document {
    pub name: String,
    pub units: Units,
    pub entities: Vec<Entity>,
    pub constraints: Vec<Constraint>,
    pub dimensions: Vec<Dimension>,
    pub dirty: bool,
}

impl Document {
    pub fn new(name: impl Into<String>, units: Units) -> Self {
        Self {
            name: name.into(),
            units,
            entities: Vec::new(),
            constraints: Vec::new(),
            dimensions: Vec::new(),
            dirty: false,
        }
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    pub fn add_entity(&mut self, entity: Entity) {
        self.entities.push(entity);
        self.dirty = true;
    }

    pub fn remove_entity(&mut self, entity_id: EntityId) -> Option<Entity> {
        let index = self
            .entities
            .iter()
            .position(|entity| entity.id() == entity_id)?;
        self.dirty = true;
        Some(self.entities.remove(index))
    }

    pub fn entity(&self, entity_id: EntityId) -> Option<&Entity> {
        self.entities.iter().find(|entity| entity.id() == entity_id)
    }

    pub fn bounds(&self) -> Option<Bounds2> {
        let mut bounds = Bounds2::empty();
        for entity in &self.entities {
            bounds.include_bounds(entity.bounds());
        }

        if bounds.is_empty() {
            None
        } else {
            Some(bounds)
        }
    }
}
