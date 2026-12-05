# CodeLibrary Architecture Blueprint

**CodeLibrary** is a lightweight, Steam Library–inspired local project manager built with **Rust (Edition 2024)** and **GPUI**, targeting cross-platform desktops (priority: **1. Linux**, **2. Windows**, **3. macOS**). It evolves from a pure CLI core (**v0.1.0**) into a native desktop application (**v0.2.0–v1.0.0**) without rewriting business logic.

---

## 1. Design Principles & Constraints

- **Safe Rust:** `#![forbid(unsafe_code)]` for application code; Edition 2024 on stable toolchain.
- **Zero `.unwrap()` / `.expect()` in Production:** All I/O, parsing, and process failures return structured domain errors (`Result<T, LibraryError>`).
- **Strict Lint Gate:** Every step must pass `cargo check`, `cargo test`, and `cargo clippy --all-targets --all-features -- -D warnings`.
- **UI-Agnostic Core Engine (`src/lib.rs`):** No `println!`, no `stdin`, and no UI toolkit types inside Core. Functions return owned, `Send`-friendly data so GPUI can run slow operations off the UI thread (`cx.background_spawn`).
- **Atomic Persistence & Schema Safety:** JSON writes go to a sibling `.tmp` file followed by `rename`; root payloads carry `schema_version` and use `#[serde(default)]` for forward-compatible additions.
- **Lightweight Background Profile:** ~0% idle CPU across desktop platforms. No global input hooks or background file watchers for codetime; active timers compute elapsed time from persisted timestamps.

---

## 2. System Architecture

```mermaid
flowchart TD
    subgraph UI["Presentation Layer (Thin Adapters)"]
        CLI["CLI Binary (src/main.rs)\nSubcommand parsing & terminal output"]
        GPUI["Desktop App (v0.2.0+ GPUI)\nViews, Entity state & async timers"]
    end

    subgraph CORE["Core Engine (src/lib.rs — Pure & UI-Agnostic)"]
        MODEL["Domain Models\nProject, ProjectStatus, Session, ActiveSession"]
        SCAN["Scanner & Detector\nread_dir, max_depth/pruning, stack & .git"]
        TRACK["Session Tracker\nstart, stop, auto-switch, stale guard"]
        STORE["Storage Layer\nOS-standard paths, schema_version, atomic write"]
        ERR["Error Domain\nLibraryError enum"]
    end

    subgraph OS["External OS & Filesystem (Linux / Windows / macOS)"]
        APP_DIRS["OS App Directories\nLinux (XDG) | Windows (AppData) | macOS (App Support)"]
        VSCODE["VS Code CLI (code / code.cmd)\nExternal editor process"]
        FS["Project Filesystem & Git\nLocal folders, markers, .git"]
    end

    CLI --> CORE
    GPUI --> CORE
    CORE --> ERR
    STORE --> APP_DIRS
    SCAN --> FS
    TRACK --> STORE
    CLI -.-> VSCODE
    GPUI -.-> VSCODE
```

---

## 3. Data & Storage Model

```mermaid
erDiagram
    LIBRARY_STORE ||--o{ PROJECT : contains
    PROJECT ||--|| PROJECT_STATUS : has
    PROJECT ||--o{ SESSION : records
    PROJECT ||--o| ACTIVE_SESSION : "currently tracks"

    LIBRARY_STORE {
        u32 schema_version
    }
    PROJECT {
        string id PK
        string name
        string collection
        string canonical_path UK
        bool is_missing
        u64 total_codetime_seconds
        i64 last_worked_at "UTC Unix seconds (nullable)"
    }
    PROJECT_STATUS {
        string variant "Active | Paused | Completed | Idea | Archived"
    }
    SESSION {
        string project_id FK
        i64 started_at "UTC Unix seconds"
        i64 ended_at "UTC Unix seconds"
        string branch "optional"
    }
    ACTIVE_SESSION {
        string project_id FK
        i64 started_at "UTC Unix seconds"
        string branch "optional"
    }
```

### Centralized Cross-Platform Storage Layout

All application state lives outside user repositories so `git status` in managed projects stays 100% clean. Base directories follow each OS convention (priority order):

- **Linux (Primary — XDG):** `<data_dir>` = `~/.local/share/codelibrary/`, `<config_dir>` = `~/.config/codelibrary/`
- **Windows (Secondary):** `<data_dir>` = `%LOCALAPPDATA%\codelibrary\`, `<config_dir>` = `%APPDATA%\codelibrary\`
- **macOS (Tertiary):** `<data_dir>` & `<config_dir>` = `~/Library/Application Support/codelibrary/`

| Path | Purpose | Lifecycle |
| :--- | :--- | :--- |
| `<data_dir>/library.json` | `LIBRARY_STORE` (`schema_version` + `Vec<Project>`) | v0.1.0 (Step 1.5+) |
| `<data_dir>/sessions.json` | Append-oriented historical `Session` records for analytics | v0.1.0 (Step 1.8+) |
| `<data_dir>/active_session.json` | Currently running `ActiveSession` across CLI/GUI invocations | v0.1.0 (Step 1.8+) |
| `<data_dir>/tasks/` | Per-project Kanban tasks (keyed by `project_id`) | v0.3.0 (Step 3.1+) |
| `<data_dir>/journal/` | Per-project dev journal Markdown files (keyed by `project_id`) | v0.3.0 (Step 3.2+) |
| `<config_dir>/config.json` | User preferences (theme, launch profiles, scan depth defaults) | v0.1.0 (Step 1.5+) / v0.3.0+ |

---

## 4. Session & Launch Lifecycle

```mermaid
sequenceDiagram
    actor User
    participant UI as "Interface (CLI / GPUI)"
    participant Tracker as "Session Tracker (Core)"
    participant Store as "Storage (OS App Dir)"
    participant OS as "OS Process (VS Code)"

    User->>UI: start <project>
    UI->>Tracker: start_session(project_id, now_utc)
    Tracker->>Store: load_active_session()

    alt Another project session is already active
        Store-->>Tracker: Some(prev_active)
        Tracker->>Tracker: elapsed = now_utc.saturating_sub(prev_active.started_at)
        Tracker->>Store: append Session to sessions.json (atomic)
        Tracker->>Store: update prev Project total_codetime_seconds & last_worked_at (atomic)
    end

    Tracker->>Store: write active_session.json (project_id, started_at, branch)
    Tracker-->>UI: Ok(StartOutcome)
    UI->>OS: spawn "code <canonical_path>"

    Note over User,UI: Working... (GPUI ticks display via now_utc - started_at)

    User->>UI: stop
    UI->>Tracker: stop_session(now_utc)
    Tracker->>Store: load_active_session()
    Tracker->>Tracker: duration = now_utc.saturating_sub(started_at)

    alt Duration exceeds stale threshold (> 8-12h)
        Tracker-->>UI: StaleSessionWarning(duration)
        Note over User,UI: User confirms keep, adjust, or discard
    end

    Tracker->>Store: append Session to sessions.json (atomic)
    Tracker->>Store: update Project total_codetime_seconds & last_worked_at (atomic)
    Tracker->>Store: remove active_session.json
    Tracker-->>UI: Ok(SessionSummary)
```

---

## 5. Directory & Module Map

### Current Structure (v0.1.0 — Step 1.2)
```text
codelibrary/
├── Cargo.toml
├── PROGRESS.md
├── ARCHITECTURE.md
├── docs/
│   └── DevShelf.html      # UI & interaction reference for v0.2.0–v1.0.0
└── src/
    └── main.rs            # Prototype CLI + Project/ProjectStatus models
```

### Planned Modular Structure (v0.1.0 Step 1.8+ Core & v0.2.0+ GPUI)
```text
codelibrary/
├── Cargo.toml
├── PROGRESS.md
├── ARCHITECTURE.md
├── docs/
│   └── DevShelf.html
└── src/
    ├── lib.rs             # Public Core Engine facade & module exports
    ├── model.rs           # Project, ProjectStatus, Session, ActiveSession
    ├── error.rs           # LibraryError enum & Display/Error impls
    ├── scanner.rs         # Safe directory traversal, pruning & warnings
    ├── detector.rs        # Tech stack markers & .git detection
    ├── storage.rs         # OS-standard path resolution (XDG / AppData / App Support), schema_version, atomic writes
    ├── session.rs         # start/stop, auto-switch, stale guard, rollups
    ├── launcher.rs        # VS Code & launch profile process spawning
    ├── main.rs            # Thin subcommand CLI binary (v0.1.0)
    └── ui/                # GPUI desktop shell, views & components (v0.2.0+)
```

---

## 6. Key Architectural Decisions (ADR)

| ID | Decision | Rationale & Edge Cases Handled |
| :--- | :--- | :--- |
| **ADR-01** | Separate `Session` log + cached `total_codetime_seconds` | Preserves granular timestamps and optional branch context needed for v1.0.0 (Step 4.3) analytics (26-week heatmap, 24h distribution, streaks) while keeping library list rendering instant. |
| **ADR-02** | UTC Unix timestamps (`i64`) via `std::time::SystemTime` | Avoids external date/time dependencies in v0.1.0, supports exact arithmetic (`saturating_sub` against clock skew) and sorting; local timezone formatting happens only at presentation/analytics time. |
| **ADR-03** | Immutable project `id`, canonical path deduplication, flexible CLI lookup, `missing` state | Prevents duplicate entries from trailing slashes or symlinks; CLI accepts name/slug/ID and prompts on ambiguity; moved/deleted folders are marked `is_missing` for relinking rather than silently purged. |
| **ADR-04** | Centralized OS-standard storage (Linux XDG / Windows AppData / macOS App Support) + `schema_version` + atomic writes | Keeps managed project repos free of untracked files, separates fast-growing `sessions.json` from `library.json`, prevents half-written JSON on crash, and distinguishes `NotFound` (fresh init) from corrupt JSON. |
| **ADR-05** | Safe `scan` (depth-1 default in `1.3` -> bounded `max_depth` with pruning) | Uses `file_type()` instead of `is_dir()` to avoid following symlinks or looping on circular symlinks; skips hidden/build dirs (`target`, `node_modules`, `.venv`); collects per-folder permission errors as partial warnings. |
| **ADR-06** | Persistent `ActiveSession` + pure `src/lib.rs` (`LibraryError`) + subcommand CLI | Supports cross-process `start`/`stop` in CLI, auto-switches active sessions when starting another project, guards against overnight forgotten stops (>8–12h), and cleanly separates Core from CLI/GPUI. |

### Cross-Platform Portability Notes (Linux -> Windows -> macOS)
- **Path Canonicalization:** On Windows, `std::fs::canonicalize` returns UNC-prefixed paths (`\\?\C:\...`); normalize or strip the verbatim prefix consistently when comparing or displaying paths.
- **Atomic File Replacement:** Write to a sibling `.tmp` file before replacing the target so partial writes never corrupt JSON across Linux, Windows, and macOS.
- **Editor Spawning:** Invoke `code` on Linux/macOS and `code.cmd` (or `PATH` resolution) on Windows.

---

## 7. Roadmap Evolution (v0.1.0 → v1.0.0)

| Release | Scope | How It Attaches to Core |
| :--- | :--- | :--- |
| **v0.1.0 (CLI Core)** | `scan`, stack/`.git` detection, OS-standard JSON store, subcommands (`list`, `search`, `status`, `open`, `start`, `stop`), `src/lib.rs` split | Establishes `LibraryError`, `storage.rs`, `scanner.rs`, `detector.rs`, and `session.rs` as pure library modules consumed by `src/main.rs`. |
| **v0.2.0 (GPUI Desktop MVP)** | Native desktop window (Linux first, then Windows & macOS), 3-pane layout, Home shelves, Project Detail, live ticking timer, OS folder picker (`rfd`), low-CPU tray/idle | Wraps Core state inside GPUI `Entity<T>` models; delegates `scan`/I/O to `cx.background_spawn`; ticks UI clock from `ActiveSession.started_at`. |
| **v0.3.0 (Daily Workflow)** | 3-column Kanban, dev journal & `TODO`/`FIXME` scanner, local Git ops, launch profiles, `Ctrl+K` Command Palette, themes | Adds task/journal stores under `~/.local/share/codelibrary/` keyed by `project_id`, plus Git/launcher services in Core. |
| **v1.0.0 (Analytics & Final)** | GitHub PR/Issue/CI & branch graph, Health Check (`cargo audit`/`npm audit`), Profile Analytics (26-week heatmap, 24h chart, streaks, achievements), GitHub clone & templates | Aggregates existing `sessions.json` (`started_at`, `ended_at`, `branch`) and `library.json` directly—no historical data migration required. |
