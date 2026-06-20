pub mod save_load;
pub mod schema;
pub mod units;

pub use units::Units;

use crate::geometry::Entity;

#[derive(Debug, Clone)]
pub struct Document {
    pub name: String,
    pub units: Units,
    pub entities: Vec<Entity>,
    pub dirty: bool,
}

impl Document {
    pub fn new(name: impl Into<String>, units: Units) -> Self {
        Self {
            name: name.into(),
            units,
            entities: Vec::new(),
            dirty: false,
        }
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }
}
