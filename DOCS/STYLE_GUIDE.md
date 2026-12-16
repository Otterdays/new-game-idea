<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->

# Style Guide

**Last Updated:** 2026-12-16

## General Principles
- **KISS / YAGNI / DRY:** Simple over clever; build when needed; abstract after 3rd repeat.
- **Fail Fast:** Surface errors at boundaries; recover gracefully in core loops.
- **Limits:** 100 chars/line, 50 lines/function, 400 lines/file (soft targets; refactor when exceeded).
- **Comments:** Explain *why*, never *what*. Prefixes: `TODO:`, `FIXME:`, `NOTE:`.
- **Trace Tags:** `// [TRACE: filename.md]` to link non-obvious code back to design docs.
- **Secrets:** Never hardcode URLs, ports, credentials, or API keys — use `.env` (gitignored).

## Language Conventions

### TypeScript (Client & Bun Gateway)
- `camelCase` for variables/functions, `PascalCase` for types/classes, `kebab-case` for CSS/filenames.
- Prefer `async/await` over raw Promises/callbacks.
- Use strict TypeScript types to document data structures.

### Rust (Game Server)
- Follow standard `rustfmt` and `clippy` defaults (`snake_case` functions/modules, `PascalCase` types/traits).
- Prefer typed `Result<T, E>` errors over panics (`unwrap`/`expect` forbidden in runtime network/tick paths).
- Never block the async runtime or game tick loop with synchronous I/O.

### Blender / 3D Assets
- Export format: `.glb` (glTF 2.0 binary).
- Naming: `kebab-case` (e.g., `hero-knight.glb`, `town-plaza.glb`).
- Scale & Orientation: 1 Blender unit = 1 meter; apply transforms before export.

## Git Conventions
- **Commits:** `<type>(<scope>): <description>` (`feat`, `fix`, `docs`, `refactor`, `chore`, `test`).
- **Branches:** `feature/`, `fix/`, `chore/`, `docs/`.
