# Architecture

Vector CAD is organized around a desktop app shell with a custom 2D document model and canvas. The app should remain modular as sketching features become more complex.

## Top-Level Flow

```txt
eframe desktop shell
  -> app state
  -> UI panels
  -> canvas renderer and input
  -> document model
  -> geometry operations
  -> undoable commands
  -> snapping, dimensions, and constraints
  -> export modules
  -> config and user paths
```

## Source Layout

```txt
src/
  main.rs
  app_state.rs
  document/
  canvas/
  geometry/
  constraints/
  commands/
  tools/
  ui/
  export/
  config/
```

## Design Rules

- Keep canvas input logic out of the document model.
- Keep geometry math separate from UI rendering.
- Keep export logic separate from document editing.
- Make interactive tools state machines.
- Route document mutations through commands as features become editable.
- Keep user documents, logs, exports, and autosaves outside the repo by default.
- Prefer simple, working V1 behavior over unfinished abstractions.

## App State

`AppState` owns the active document, camera, selection, tool, snapping preferences, config, and transient cursor status.

The UI should read from `AppState` and issue narrow mutations. Larger document edits should become command objects so undo/redo stays consistent.

## Document Model

`Document` will store the saved project state:

- Units.
- Entities.
- Constraints.
- Dimensions.
- Groups.
- Layers.
- View state.
- Schema version.

The initial skeleton only stores units, a document name, entity placeholders, and dirty state.

## Canvas

The canvas owns screen-to-world interaction:

- Camera pan.
- Camera zoom.
- Grid drawing.
- Cursor world coordinate calculation.
- Future hit testing.
- Future selection windows.
- Future snapping markers.

The camera uses a right-handed world coordinate system where positive Y points up. Screen conversion flips Y so CAD-style coordinates remain natural.

## Commands

All user-visible document edits should eventually be represented as commands:

```rust
pub trait Command {
    fn apply(&mut self, document: &mut Document) -> anyhow::Result<()>;
    fn undo(&mut self, document: &mut Document) -> anyhow::Result<()>;
    fn label(&self) -> &'static str;
}
```

Initial placeholder command modules exist for create, delete, transform, dimension editing, grouping, and trimming.

## Config

Config precedence:

1. Environment variables.
2. `.env` during development.
3. `config/default_config.yaml`.
4. App defaults.

The config loader is intentionally conservative. It reads values but does not create configured directories during startup.
