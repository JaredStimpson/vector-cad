use crate::commands::Command;
use crate::constraints::Constraint;
use crate::document::Document;
use crate::geometry::{Entity, EntityId};

pub struct CreateEntityCommand {
    entity: Entity,
    constraints: Vec<Constraint>,
}

impl CreateEntityCommand {
    pub fn new(entity: Entity) -> Self {
        Self {
            entity,
            constraints: Vec::new(),
        }
    }

    pub fn with_constraints(entity: Entity, constraints: Vec<Constraint>) -> Self {
        Self {
            entity,
            constraints,
        }
    }

    pub fn entity_id(&self) -> EntityId {
        self.entity.id()
    }
}

impl Command for CreateEntityCommand {
    fn apply(&mut self, document: &mut Document) -> anyhow::Result<()> {
        if document.entity(self.entity.id()).is_none() {
            document.add_entity(self.entity.clone());
            document.constraints.extend(self.constraints.iter().cloned());
        }
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> anyhow::Result<()> {
        document.remove_entity(self.entity.id());
        document
            .constraints
            .retain(|constraint| !constraint.entity_ids.contains(&self.entity.id()));
        Ok(())
    }

    fn label(&self) -> &'static str {
        "Create Entity"
    }
}
