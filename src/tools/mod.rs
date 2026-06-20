pub mod circle_tool;
pub mod dimension_tool;
pub mod line_tool;
pub mod polygon_tool;
pub mod rectangle_tool;
pub mod select_tool;
pub mod transform_tools;
pub mod trim_tool;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Select,
    Line,
    Rectangle,
    Circle,
    Arc,
    Polyline,
    Polygon,
    Dimension,
    Move,
    Copy,
    Rotate,
    Mirror,
    Trim,
    PowerTrim,
}

impl Tool {
    pub fn label(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::Line => "Line",
            Self::Rectangle => "Rectangle",
            Self::Circle => "Circle",
            Self::Arc => "Arc",
            Self::Polyline => "Polyline",
            Self::Polygon => "N-Polygon",
            Self::Dimension => "Dimension",
            Self::Move => "Move",
            Self::Copy => "Copy",
            Self::Rotate => "Rotate",
            Self::Mirror => "Mirror",
            Self::Trim => "Trim",
            Self::PowerTrim => "Power Trim",
        }
    }

    pub fn default_hint(self) -> &'static str {
        match self {
            Self::Select => "Select: click geometry or drag a selection window",
            Self::Line => "Line: pick start point",
            Self::Rectangle => "Rectangle: pick first corner",
            Self::Circle => "Circle: pick center point",
            Self::Arc => "Arc: pick start point",
            Self::Polyline => "Polyline: pick first point",
            Self::Polygon => "N-Polygon: pick center point",
            Self::Dimension => "Smart Dimension: select entity to dimension",
            Self::Move => "Move: pick base point",
            Self::Copy => "Copy: pick base point",
            Self::Rotate => "Rotate: pick rotation center",
            Self::Mirror => "Mirror: pick mirror line",
            Self::Trim => "Trim: click segment to remove",
            Self::PowerTrim => "Power Trim: drag across geometry to trim",
        }
    }

    pub fn toolbar_tools() -> &'static [Tool] {
        &[
            Self::Select,
            Self::Line,
            Self::Rectangle,
            Self::Circle,
            Self::Dimension,
        ]
    }
}
