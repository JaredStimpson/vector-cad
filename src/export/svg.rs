use std::path::Path;

use crate::document::Document;
use crate::export::Exporter;
use crate::geometry::Entity;

pub struct SvgExporter;

impl Exporter for SvgExporter {
    fn export(&self, document: &Document, path: &Path) -> anyhow::Result<()> {
        export_document_to_svg(document, path)
    }
}

pub fn export_document_to_svg(document: &Document, path: &Path) -> anyhow::Result<()> {
    let svg = document_to_svg(document);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, svg)?;
    Ok(())
}

pub fn document_to_svg(document: &Document) -> String {
    let bounds = document.bounds();
    let (view_x, view_y, view_width, view_height) = bounds
        .map(|bounds| {
            let padding = 10.0;
            (
                bounds.min.x - padding,
                -bounds.max.y - padding,
                bounds.width().max(1.0) + padding * 2.0,
                bounds.height().max(1.0) + padding * 2.0,
            )
        })
        .unwrap_or((-100.0, -100.0, 200.0, 200.0));

    let mut output = String::new();
    output.push_str(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    output.push('\n');
    output.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view_x:.3} {view_y:.3} {view_width:.3} {view_height:.3}" fill="none" stroke="black" stroke-width="0.25">"#
    ));
    output.push('\n');

    for entity in &document.entities {
        write_entity_svg(&mut output, entity);
    }

    output.push_str("</svg>\n");
    output
}

fn write_entity_svg(output: &mut String, entity: &Entity) {
    match entity {
        Entity::Point(entity) => {
            output.push_str(&format!(
                r#"  <circle cx="{:.3}" cy="{:.3}" r="0.5" />"#,
                entity.position.x,
                -entity.position.y
            ));
            output.push('\n');
        }
        Entity::Line(entity) | Entity::ConstructionLine(entity) => {
            output.push_str(&format!(
                r#"  <line x1="{:.3}" y1="{:.3}" x2="{:.3}" y2="{:.3}" />"#,
                entity.start.x, -entity.start.y, entity.end.x, -entity.end.y
            ));
            output.push('\n');
        }
        Entity::Rectangle(entity) => {
            let points = entity
                .corners
                .iter()
                .map(|point| format!("{:.3},{:.3}", point.x, -point.y))
                .collect::<Vec<_>>()
                .join(" ");
            output.push_str(&format!(r#"  <polygon points="{points}" />"#));
            output.push('\n');
        }
        Entity::Circle(entity) => {
            output.push_str(&format!(
                r#"  <circle cx="{:.3}" cy="{:.3}" r="{:.3}" />"#,
                entity.center.x, -entity.center.y, entity.radius
            ));
            output.push('\n');
        }
        Entity::Arc(_) => {}
        Entity::Polyline(entity) => {
            let points = entity
                .points
                .iter()
                .map(|point| format!("{:.3},{:.3}", point.x, -point.y))
                .collect::<Vec<_>>()
                .join(" ");
            let tag = if entity.closed { "polygon" } else { "polyline" };
            output.push_str(&format!(r#"  <{tag} points="{points}" />"#));
            output.push('\n');
        }
        Entity::NPolygon(_) => {}
    }
}
