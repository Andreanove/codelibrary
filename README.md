# CodeLibrary

A lightweight, Steam Library–inspired local project manager built with **Rust (Edition 2024)** and **GPUI**, targeting cross-platform desktops (**Linux** primary, followed by **Windows** and **macOS**).

CodeLibrary helps you organize local coding projects, detect tech stacks, launch your editor, and track session codetime—starting with a pure CLI core and evolving into a native desktop app.

---

## Status

> **Work in Progress — `v0.1.0` (CLI Core MVP)**
>
> Currently in early development, focusing on the core data model, local folder scanning, OS-standard local JSON storage, and session tracking in Rust. The native GPUI desktop interface begins in `v0.2.0`.

---

## Roadmap

- **`v0.1.0` — CLI Core:** Local folder scanning, stack & `.git` detection, centralized OS-standard JSON storage, VS Code launcher, and session codetime tracking (`src/lib.rs` + CLI).
- **`v0.2.0` — GPUI Desktop MVP:** Native desktop window (Linux first, then Windows & macOS), 3-pane Steam-like layout, Home shelves, Project Detail view, live session timer, and low-CPU background mode.
- **`v0.3.0` — Daily Workflow:** 3-column Kanban board, dev journal & `TODO`/`FIXME` scanner, local Git operations, launch profiles, and `Ctrl+K` Command Palette.
- **`v1.0.0` — First Stable Release:** GitHub PR/Issue/CI integration, project health checks, and Profile Analytics (26-week heatmap, 24h distribution, streaks, achievements).

---

## Getting Started

### Prerequisites
- Rust **stable** toolchain (with Edition 2024 support)

### Build & Run
```bash
# Run the CLI prototype
cargo run

# Run tests
cargo test

# Run strict linter checks
cargo clippy --all-targets --all-features -- -D warnings
```

---

## Development Philosophy & AI Transparency

CodeLibrary is built **from a developer, for developers**—with full transparency about how it is made:

- **100% Human-Written Code:** Every line in `src/`, `tests/`, and `Cargo.toml` is typed manually by the author. AI never writes or edits production code in this repository.
- **AI as Mentor & Scribe:** AI is used strictly as a Socratic Rust mentor (code reviews, architecture and edge-case discussions, concept explanations) and to assist with clerical documentation (`README.md`, `ARCHITECTURE.md`, progress tracking, and commit-message suggestions).
- **Learning in Public (Not Vibe-Coded):** This is my first Rust project. If the architecture and documentation look more polished than the early code, that is intentional—I am using AI to guide my learning from first principles rather than copy-pasting generated code.

Feedback, code reviews, and idiomatic Rust tips from fellow developers are always welcome.

---

## Documentation

- [Architecture Blueprint](./ARCHITECTURE.md) — System layers, OS-standard data/storage model, session lifecycle, module map, and ADRs.

---

## License

This project is licensed under the [MIT License](./LICENSE).
