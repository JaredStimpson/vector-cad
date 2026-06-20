use crate::geometry::EntityId;

#[derive(Debug, Default, Clone)]
pub struct SelectionState {
    pub selected_entities: Vec<EntityId>,
    pub hovered_entity: Option<EntityId>,
}

impl SelectionState {
    pub fn count(&self) -> usize {
        self.selected_entities.len()
    }

    pub fn clear(&mut self) {
        self.selected_entities.clear();
        self.hovered_entity = None;
    }
}
