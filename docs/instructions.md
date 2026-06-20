# Vector CAD Instructions

This document describes the first usable development build.

## Run

Install Rust if needed, then run:

```bash
cargo run
```

The app starts with an empty sketch document named `Untitled.vcad`.

## Basic Navigation

- Mouse wheel: zoom around the cursor.
- `F`: zoom to fit all current geometry. If the sketch is empty, this resets to the default view.
- Middle mouse drag: pan.
- Shift + left mouse drag: pan.
- `G`: toggle the grid.

Wheel zoom is intentionally conservative so the view does not jump too aggressively while sketching.

## Toolbox

- `S`: open the searchable toolbox.
- Type a tool or mode name, then click the matching action.
- `Esc`: close the toolbox.

The toolbox can switch tools, change line/rectangle/circle creation modes, and trigger SVG/DXF export.

## Drawing

Choose a tool from the left toolbar or the toolbox. Once selected, the tool is ready immediately.

### Line

- Free mode: click and drag to draw a line.
- Horizontal mode: click and drag to draw a world-horizontal line.
- Vertical mode: click and drag to draw a world-vertical line.

Horizontal and vertical line modes create simple world-coordinate constraints on the line.

### Rectangle

- Corner: click and drag from one corner to the opposite corner.
- Center: click and drag from the center to a corner.
- Square: click and drag from one corner; width and height remain equal.
- 3 Point: click and drag the first edge, release, then click the height point.

3 Point rectangles can be rotated because they store four real corner points.

### Circle

- Center: click and drag from center to radius.
- Diameter: click and drag from one edge point to the opposite edge point.
- 3 Point: click three edge points.

## Selection And Editing

- Select tool: click geometry to select it.
- Shift-click: add or remove geometry from the selection.
- Delete: delete selected geometry.
- `Ctrl+Z`: undo.
- `Ctrl+Y` or `Ctrl+Shift+Z`: redo.
- `Esc`: cancel current drawing, then clear selection if nothing is active.

## Snapping

The first usable build supports:

- Grid snap.
- Endpoints.
- Midpoints.
- Centers.

Hold `Ctrl` while drawing to temporarily bypass snapping.

## Export

Use either the File/Export menu or the toolbox:

- Export SVG
- Export DXF

Exports are written to the configured export folder, not to the repository by default:

```txt
~/Documents/VectorCAD/Exports
```

The default file names are:

```txt
Untitled.svg
Untitled.dxf
```

SVG currently exports points, lines, rectangles, circles, and polylines. DXF currently exports lines, rectangle edges, circles, and lightweight polylines.

## Current Limits

- Native `.vcad` save/load is still stubbed.
- Arc, polygon, dimension, trim, and full constraint solving are not implemented yet.
- Selection windows are not implemented yet.
- Export uses the whole document rather than a file picker.
