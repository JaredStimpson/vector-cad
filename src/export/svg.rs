use std::path::Path;

use crate::document::Document;
use crate::export::Exporter;

pub struct SvgExporter;

impl Exporter for SvgExporter {
    fn export(&self, _document: &Document, _path: &Path) -> anyhow::Result<()> {
        anyhow::bail!("SVG export is not implemented yet")
    }
}
