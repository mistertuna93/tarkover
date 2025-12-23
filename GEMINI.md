This version of `GEMINI.md` is complete. It integrates the specific logic patterns (Regex, Win32 hooks, and coordinate math) directly into the roadmap steps to ensure the AI has the "how-to" ready for every phase.

### GEMINI.md

```markdown
# Project: Tarkover (TLIS)

## 1. Project Overview
Tarkover is a local-first, high-performance Rust intelligence engine for Escape from Tarkov. It parses live game logs to track raid status and monitors screenshot directories to extract spatial data (GPS) for a real-time Dioxus-based HUD overlay.

## 2. Technical Stack & Architecture
- **Language:** Rust (Stable)
- **Frontend:** Dioxus (Desktop) + Tailwind CSS.
- **Database:** SurrealDB (Embedded mode with RocksDB).
- **Core Principle:** Clean Architecture. Core logic (parsing/math) must be 100% decoupled from Infrastructure (DB/IO) to allow for future API or platform swaps.
**Project Directory structure:**
```
```text
tarkover/
├── src/
│   ├── main.rs          # Entry point and Dioxus window initialization
│   ├── core/            # Framework-agnostic business logic
│   │   ├── mod.rs
│   │   ├── spatial.rs   # Coordinate math and Quaternion conversion
│   │   └── parser.rs    # Regex-based log parsing engine
│   ├── infra/           # External world integrations
│   │   ├── mod.rs
│   │   ├── db.rs        # SurrealDB initialization and queries
│   │   ├── watcher.rs   # notify-crate based file system watchers
│   │   └── registry.rs  # Windows Registry path discovery
│   ├── ui/              # Dioxus components and styling
│   │   ├── mod.rs
│   │   ├── overlay.rs   # Transparent HUD window
│   │   └── components/  # Reusable UI widgets
│   └── assets/          # Embedded high-res map images
├── tests/               # Integration tests for parser accuracy
├── Cargo.toml           # Workspace dependency management
└── tailwind.config.js   # Frontend styling configuration
```
```markdown

## 3. Code Conventions & Standards
- **Educational Annotation:** Every module/function MUST include `///` doc comments. These should explain the logic flow (e.g., "This regex identifies the raid ID to initialize the database session").
- **Safety:** No `unsafe` code allowed, except for mandatory Win32 API calls for window transparency.
- **Modularity:** - `src/core/`: Pure logic, math, and string parsing.
    - `src/infra/`: I/O, Database, File watchers, Registry.
    - `src/ui/`: Dioxus components and Tailwind styles.

## 4. CodeRabbit CLI Integration Protocol <GATEKEEPER>
*CodeRabbit is the mandatory quality gate for all generated code.*
- **Trigger:** After Gemini implements a sub-task, it MUST run:
  `coderabbit review --prompt-only --type uncommitted`
- **Action:** Gemini will parse the feedback, implement all **Critical** and **Recommended** fixes, and ignore minor "Nits" to maintain velocity.
- **Verification:** Only proceed to the next step once CodeRabbit returns a clean or "Nit-only" report.

## 5. Implementation Roadmap & Logic Specs

### Phase 1: Quality Gate & Infrastructure
- **Step 1.1: Quality Gate Setup**
    - Verify `coderabbit` CLI is authenticated in Arch WSL.
- **Step 1.2: Database Initialization (infra/db.rs)**
    - Initialize `Surreal<RocksDb>` pointing to a local folder.
    - **Logic:** Define `raid` and `position` tables. Ensure `position` has a `relation` to `raid`.
- **Step 1.3: Game Discovery (infra/registry.rs)**
    - **Logic:** Query Registry Key `SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\EscapeFromTarkov`.
    - Extract `InstallLocation` to set the base path for logs.

### Phase 2: The Logic Engine (Core)
- **Step 2.1: Log Pattern Matching (core/parser.rs)**
    - **Logic:** Implement Regex `(?<date>^\d{4}-\d{2}-\d{2}) (?<time>\d{2}:\d{2}:\d{2}\.\d{3})\|(?<message>.+$)`.
    - Create an Enum `TarkovEvent` to categorize: `RaidStart`, `WorldSpawn`, `Kill`, `RaidEnd`.
- **Step 2.2: Map ID Normalization (core/mapping.rs)**
    - **Logic:** Map internal bundle names to friendly IDs. 
    - interchange -> `shopping_mall`, customs -> `bigmap`, reserve -> `rezerv_base`.
- **Step 2.3: Spatial Processing (core/spatial.rs)**
    - **Logic:** Parse screenshot filename using Regex: `(?<x>-?[\d]+\.[\d]{2}), (?<y>-?[\d]+\.[\d]{2}), (?<z>-?[\d]+\.[\d]{2})`.
    - **Yaw Calculation:** Convert Quaternions `(rx, ry, rz, rw)` to degrees: `yaw = atan2(2.0*(rw*ry + rx*rz), 1.0 - 2.0*(rx*rx + ry*ry))`.

### Phase 3: The Watcher System (Infra)
- **Step 3.1: Log Tailing (infra/watcher.rs)**
    - **Logic:** Use `linemux` to tail `application.log`. Trigger events on lines matching `TRACE-NetworkGameCreate`.
- **Step 3.2: Screenshot Monitor (infra/watcher.rs)**
    - **Logic:** Use `notify` to watch the Screenshots folder. On `Create`, wait 100ms (buffer for disk write), then parse the filename.
- **Step 3.3: Persistence Bridge**
    - Connect Watchers to the Database to save every `Raid` and `Position` update.

### Phase 4: HUD Overlay (UI)
- **Step 4.1: Window Initialization (ui/overlay.rs)**
    - **Logic:** Configure Dioxus Desktop with `with_transparent(true)` and `with_always_on_top(true)`.
- **Step 4.2: Win32 Mouse Click-Through**
    - **Logic:** (Unsafe block) Use `GetWindowLongPtrW` and `SetWindowLongPtrW` to apply `WS_EX_TRANSPARENT | WS_EX_LAYERED`.
- **Step 4.3: Reactive Map Component (ui/components/map.rs)**
    - **Logic:** Load local `.png` from `assets/`. Use Dioxus `use_signal` to update a `transform: translate(x, y) rotate(yaw)` style on the player marker.

### Phase 5: Education & Polishing
- **Step 5.1:** Final documentation pass. Ensure all `///` comments are present.
- **Step 5.2:** Final CodeRabbit optimization pass for the entire workspace.


### Strategic Instruction for Gemini:

Whenever a new feature is requested, you must:

1. Identify the Phase and Step from `GEMINI.md.
2. Generate the logic based on the "Logic Specs" provided in the roadmap.
3. Run the CodeRabbit CLI review protocol before presenting code.
4. Ensure the output follows the directory structure and verbose annotation standards.
```