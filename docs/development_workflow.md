# Development Workflow

## Initial Setup

The first repository setup is committed directly to `main`.

After that, all feature work should use the `test` branch.

## Future Feature Work

Start from latest `main` and create `test` if needed:

```bash
git checkout main
git pull origin main
git checkout -b test
```

If `test` already exists:

```bash
git checkout test
```

## Before Finishing Work

Run:

```bash
cargo fmt
cargo check
```

If tests are added later, also run:

```bash
cargo test
```

## Commit Commands

For future branch work, Codex should provide commands instead of pushing automatically:

```bash
git status
git add .
git commit -m "Describe the feature"
git push origin test
```

## Output Hygiene

Do not write user-created project files into the repository by default.

Allowed repo-local output locations must be ignored:

- `.local-data/`
- `.dev-output/`
- `.app-state/`
- `target/`
- `dist/`
- `build/`
- `bin/`

Committed examples are allowed later under `examples/` when they are intentional sample files.
