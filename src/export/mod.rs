pub mod dxf;
pub mod lightburn;
pub mod svg;

use std::path::Path;

use crate::document::Document;

pub trait Exporter {
    fn export(&self, document: &Document, path: &Path) -> anyhow::Result<()>;
}
