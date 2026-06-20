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

    pub fn set_single(&mut self, entity_id: EntityId) {
        self.selected_entities.clear();
        self.selected_entities.push(entity_id);
        self.hovered_entity = Some(entity_id);
    }

    pub fn toggle(&mut self, entity_id: EntityId) {
        if let Some(index) = self
            .selected_entities
            .iter()
            .position(|selected| *selected == entity_id)
        {
            self.selected_entities.remove(index);
        } else {
            self.selected_entities.push(entity_id);
        }
        self.hovered_entity = Some(entity_id);
    }

    pub fn contains(&self, entity_id: EntityId) -> bool {
        self.selected_entities.contains(&entity_id)
    }
}
