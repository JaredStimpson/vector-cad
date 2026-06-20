pub mod circle_tool;
pub mod dimension_tool;
pub mod line_tool;
pub mod polygon_tool;
pub mod rectangle_tool;
pub mod select_tool;
pub mod transform_tools;
pub mod trim_tool;

use crate::geometry::Point2;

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
            Self::Line => "Line: click and drag to place a line",
            Self::Rectangle => "Rectangle: click and drag to place a rectangle",
            Self::Circle => "Circle: click and drag to place a circle",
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineConstraintMode {
    Free,
    Horizontal,
    Vertical,
}

impl LineConstraintMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "Free",
            Self::Horizontal => "Horizontal",
            Self::Vertical => "Vertical",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RectangleMode {
    Corner,
    Center,
    Square,
    ThreePoint,
}

impl RectangleMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Corner => "Corner",
            Self::Center => "Center",
            Self::Square => "Square",
            Self::ThreePoint => "3 Point",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Corner => "Rectangle corner mode: drag from one corner to the opposite corner",
            Self::Center => "Rectangle center mode: drag from center to a corner",
            Self::Square => "Square mode: drag from a corner; width and height stay equal",
            Self::ThreePoint => "3 point rectangle: drag first edge, then click height",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircleMode {
    CenterRadius,
    Diameter,
    ThreePoint,
}

impl CircleMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::CenterRadius => "Center",
            Self::Diameter => "Diameter",
            Self::ThreePoint => "3 Point",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::CenterRadius => "Circle center mode: drag from center to radius",
            Self::Diameter => "Circle diameter mode: drag from one edge to the opposite edge",
            Self::ThreePoint => "3 point circle: click three edge points",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DrawingInteraction {
    Dragging {
        tool: Tool,
        start: Point2,
    },
    RectangleHeight {
        edge_start: Point2,
        edge_end: Point2,
    },
    CircleThreePoint {
        first: Point2,
        second: Option<Point2>,
    },
}
