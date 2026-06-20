use std::path::Path;

use crate::document::Document;
use crate::export::Exporter;

pub struct DxfExporter;

impl Exporter for DxfExporter {
    fn export(&self, _document: &Document, _path: &Path) -> anyhow::Result<()> {
        anyhow::bail!("DXF export is not implemented yet")
    }
}
