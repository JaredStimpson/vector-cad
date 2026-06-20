use std::path::Path;

use crate::document::Document;

pub fn save_document(_document: &Document, _path: &Path) -> anyhow::Result<()> {
    anyhow::bail!("native .vcad save is not implemented yet")
}

pub fn load_document(_path: &Path) -> anyhow::Result<Document> {
    anyhow::bail!("native .vcad load is not implemented yet")
}
