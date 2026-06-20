use crate::document::Document;

pub trait Command {
    fn apply(&mut self, document: &mut Document) -> anyhow::Result<()>;
    fn undo(&mut self, document: &mut Document) -> anyhow::Result<()>;
    fn label(&self) -> &'static str;
}

#[derive(Default)]
pub struct CommandStack {
    undo_stack: Vec<Box<dyn Command>>,
    redo_stack: Vec<Box<dyn Command>>,
}

impl CommandStack {
    pub fn execute(
        &mut self,
        mut command: Box<dyn Command>,
        document: &mut Document,
    ) -> anyhow::Result<()> {
        command.apply(document)?;
        self.undo_stack.push(command);
        self.redo_stack.clear();
        Ok(())
    }

    pub fn undo(&mut self, document: &mut Document) -> anyhow::Result<()> {
        if let Some(mut command) = self.undo_stack.pop() {
            command.undo(document)?;
            self.redo_stack.push(command);
        }
        Ok(())
    }

    pub fn redo(&mut self, document: &mut Document) -> anyhow::Result<()> {
        if let Some(mut command) = self.redo_stack.pop() {
            command.apply(document)?;
            self.undo_stack.push(command);
        }
        Ok(())
    }
}
