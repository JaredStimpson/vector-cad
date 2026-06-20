use crate::commands::Command;
use crate::document::Document;
use crate::geometry::Entity;

pub struct CreateEntityCommand {
    entity: Option<Entity>,
}

impl CreateEntityCommand {
    pub fn new(entity: Entity) -> Self {
        Self {
            entity: Some(entity),
        }
    }
}

impl Command for CreateEntityCommand {
    fn apply(&mut self, document: &mut Document) -> anyhow::Result<()> {
        if let Some(entity) = self.entity.take() {
            document.entities.push(entity);
            document.dirty = true;
        }
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> anyhow::Result<()> {
        self.entity = document.entities.pop();
        document.dirty = true;
        Ok(())
    }

    fn label(&self) -> &'static str {
        "Create Entity"
    }
}
