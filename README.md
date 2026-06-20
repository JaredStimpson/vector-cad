# Vector CAD

Vector CAD is a lightweight desktop CAD/vector sketching app for quickly creating precise 2D profiles. The project is aimed at DXF, SVG, LightBurn-compatible, and CAM-oriented workflows where clean geometry matters more than general-purpose illustration tools.

The app is intentionally scoped as a 2D sketch/profile tool. It should feel closer to a simplified SolidWorks, Fusion, or Onshape sketch environment than a traditional vector art program.

## Current State

This repository currently contains the initial Rust `egui`/`eframe` app skeleton:

- Main desktop window.
- Central canvas.
- World-space camera pan and zoom.
- Grid rendering.
- Left tool palette placeholders.
- Right properties/design tree/group placeholders.
- Bottom status bar with cursor coordinates, active tool, snap mode, units, and selection count.
- Modular source layout for document state, geometry, canvas, tools, commands, constraints, export, config, and UI.
- Config skeleton using repository defaults, optional `.env`, and environment overrides.

Drawing tools, snapping behavior, dimensions, constraints, save/load, trimming, and export are intentionally not implemented yet.

## Development Setup

Install a Rust toolchain from [rustup.rs](https://rustup.rs/) if `cargo` is not available.

Run the app during development:

```bash
cargo run
```

Format and check before committing:

```bash
cargo fmt
cargo check
```

See [docs/instructions.md](docs/instructions.md) for the current app controls, drawing modes, snapping behavior, and export path.

## Release Build

The eventual release path should support:

```bash
cargo build --release
```

Release packaging helpers will be added later under `scripts/`, with output copied to either `bin/` or `dist/`.

## Repository Output Rules

Development builds should not create user documents, autosaves, logs, or exports inside the repository by default.

Default user-facing paths are configured outside the repository:

- Documents: `~/Documents/VectorCAD`
- Exports: `~/Documents/VectorCAD/Exports`
- Autosaves: `~/Documents/VectorCAD/Autosave`
- Logs: `~/Documents/VectorCAD/Logs`

Repo-local output is reserved for explicitly configured development folders such as `.dev-output/`, which is ignored by Git.

## Git Workflow

This initial skeleton is committed directly to `main`.

Future feature work should happen on a branch named `test`:

```bash
git checkout main
git pull origin main
git checkout -b test
```

After the `test` branch exists, continue feature work there. Do not push automatically after every prompt unless explicitly requested.

Typical future commands:

```bash
git status
git add .
git commit -m "Implement snapping system"
git push origin test
```

## Product Direction

Implemented in the first usable development branch:

- Click-drag line, rectangle, and circle creation.
- Rectangle corner, center, square, and 3-point modes.
- Circle center/radius, diameter, and 3-point modes.
- World-horizontal and world-vertical line modes.
- Basic snapping, selection, delete, undo, redo, zoom-to-fit, panning, toolbox, SVG export, and DXF export.

Next milestones:

1. Smart Dimension V1.
2. Window selection.
3. Transforms and groups.
4. Trim.
5. Native `.vcad` save/load and QOL foundation.
6. Export options and validation warnings.
7. Constraint basics beyond world-horizontal/world-vertical line creation.

The first priority is a fast app that can draw clean 2D geometry, snap accurately, dimension basic shapes, save projects, and export clean SVG/DXF files.
