use std::path::Path;

use crate::document::Document;
use crate::export::Exporter;
use crate::geometry::{Entity, Point2};

pub struct DxfExporter;

impl Exporter for DxfExporter {
    fn export(&self, document: &Document, path: &Path) -> anyhow::Result<()> {
        export_document_to_dxf(document, path)
    }
}

pub fn export_document_to_dxf(document: &Document, path: &Path) -> anyhow::Result<()> {
    let dxf = document_to_dxf(document);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, dxf)?;
    Ok(())
}

pub fn document_to_dxf(document: &Document) -> String {
    let mut output = String::from("0\nSECTION\n2\nENTITIES\n");
    for entity in &document.entities {
        write_entity_dxf(&mut output, entity);
    }
    output.push_str("0\nENDSEC\n0\nEOF\n");
    output
}

fn write_entity_dxf(output: &mut String, entity: &Entity) {
    match entity {
        Entity::Line(entity) | Entity::ConstructionLine(entity) => {
            write_line(output, entity.start, entity.end);
        }
        Entity::Rectangle(entity) => {
            for (a, b) in entity.edges() {
                write_line(output, a, b);
            }
        }
        Entity::Circle(entity) => {
            output.push_str(&format!(
                "0\nCIRCLE\n8\n0\n10\n{:.6}\n20\n{:.6}\n30\n0.0\n40\n{:.6}\n",
                entity.center.x, entity.center.y, entity.radius
            ));
        }
        Entity::Polyline(entity) => {
            output.push_str(&format!(
                "0\nLWPOLYLINE\n8\n0\n90\n{}\n70\n{}\n",
                entity.points.len(),
                if entity.closed { 1 } else { 0 }
            ));
            for point in &entity.points {
                output.push_str(&format!("10\n{:.6}\n20\n{:.6}\n", point.x, point.y));
            }
        }
        Entity::Point(_) | Entity::Arc(_) | Entity::NPolygon(_) => {}
    }
}

fn write_line(output: &mut String, a: Point2, b: Point2) {
    output.push_str(&format!(
        "0\nLINE\n8\n0\n10\n{:.6}\n20\n{:.6}\n30\n0.0\n11\n{:.6}\n21\n{:.6}\n31\n0.0\n",
        a.x, a.y, b.x, b.y
    ));
}
