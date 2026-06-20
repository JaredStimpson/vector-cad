use crate::commands::Command;
use crate::constraints::Constraint;
use crate::document::Document;
use crate::geometry::{Entity, EntityId};

pub struct DeleteEntityCommand {
    entity_ids: Vec<EntityId>,
    removed_entities: Vec<Entity>,
    removed_constraints: Vec<Constraint>,
}

impl DeleteEntityCommand {
    pub fn new(entity_ids: Vec<EntityId>) -> Self {
        Self {
            entity_ids,
            removed_entities: Vec::new(),
            removed_constraints: Vec::new(),
        }
    }
}

impl Command for DeleteEntityCommand {
    fn apply(&mut self, document: &mut Document) -> anyhow::Result<()> {
        self.removed_entities.clear();
        self.removed_constraints.clear();
        for entity_id in &self.entity_ids {
            if let Some(entity) = document.remove_entity(*entity_id) {
                self.removed_entities.push(entity);
            }
        }

        let mut kept_constraints = Vec::new();
        for constraint in document.constraints.drain(..) {
            if constraint
                .entity_ids
                .iter()
                .any(|id| self.entity_ids.contains(id))
            {
                self.removed_constraints.push(constraint);
            } else {
                kept_constraints.push(constraint);
            }
        }
        document.constraints = kept_constraints;
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> anyhow::Result<()> {
        for entity in self.removed_entities.iter().cloned() {
            document.add_entity(entity);
        }
        document
            .constraints
            .extend(self.removed_constraints.iter().cloned());
        Ok(())
    }

    fn label(&self) -> &'static str {
        "Delete Entity"
    }
}
