# Architecture Overview

`imbusy` is engineered as a high-cohesion, low-coupling, zero-network Rust **Multi-Agent Collaboration UI Experimentation Platform** built on [`ratatui`](https://ratatui.rs/) and `crossterm`.

## Architectural Principles

1. **Multi-Modal Agent Abstraction (`Code`, `Text`, `Image`, `Video`, `Audio`)**:
   Agents are decoupled from source-code-only assumptions via [`AgentModality`](../src/content/modality.rs), [`ModalityTelemetry`](../src/content/modality.rs), and modality-native `TranscriptRow` primitives (polyglot code/diffs, editorial screenplay prose, `2×` vertical-resolution half-block `▀` RGB diffusion previews, multi-shot video filmstrips, and stereo audio spectrum waveforms). Adding a new agent modality (e.g. 3D Mesh, Data Table, Browser QA) requires zero changes to the causal DAG scheduler or collaboration bus.
2. **Unified Collaboration Bus with Three Orthogonal Perspectives (`src/collab/`)**:
   `CollabSnapshot::capture(&sim, focused)` normalizes all causal activity once per frame and exposes three first-class management lenses over the exact same underlying work graph:
   - **Story-Tree / Temporal Loom Lens (`CollabPerspective::StoryTree`)**: Task dependencies, logical hop distance to `MAIN` (`logical_distance_to_main`), asymptotic wire growth (`< 85%`) & completion sprint (`-> 100%`) (`stories`, `book`, `observatory`, `dock`).
   - **Task / Issue Management Lens (`CollabPerspective::TaskCentric`, `src/collab/task.rs`)**: Board and issue list projection (`NEB-342`, `LUM-343`), `P0..P2` priorities, story-point burnup, modality deliverables & explicit `BLOCKED BY <KEY>` links (`issues`, `kanban`).
   - **Workflow / Dataflow Pipeline Lens (`CollabPerspective::WorkflowCentric`, `src/collab/workflow.rs`)**: Multi-stage processing columns with typed input/output modality ports (`TEXT -> IMG -> VID/AUD -> CODE -> MAIN`) and live inter-stage pipes (`workflow`).
3. **Strictly Acyclic Layered Module Graph & Single-Point Open-Closed Registries**:
   - `src/content/`, `src/theme/`, `src/layout/`, `src/util/`, and `src/cli.rs` have **zero** internal crate dependencies.
   - `src/sim/` is a **100% pure headless domain simulation** with **zero** imports from `ratatui`, `theme`, `collab`, `ui`, or `app`.
   - All four plugin axes (`BUILTIN_COLLAB_VIEWS`, `BUILTIN_LAYOUTS`, `ALL_THEMES`, `ALL_PERSONAS`) are single-point static registries discovered dynamically by CLI flags, TOML config, `--list`, and the 5-tab **In-App Studio Switcher (`s`)**.
4. **Unidirectional Elm-Style Dispatch (`Event → AppAction → State + UiHitMap`) & Negligible Footprint**:
   Keyboard shortcuts, mouse-clickable Header/Footer pills (`UiHitMap`), and the live-preview Studio Switcher all dispatch deterministic [`AppAction`](../src/action.rs) commands (`~4.4 MB` `O(1)` RAM, `~0.68%` CPU at 20 FPS).

## Read-only task reports

`AgentWorker::chrome_telemetry` supplies the live dependency, the task’s elapsed time and the visible portion of its bounded event history. A new command clears the previous result until its own outcome is available. A waiting report shows the upstream owner’s progress. The live board counts the same edits as the report at the end of the log.

The report ID selects a summary. `EventFormat` selects how actions are printed. The same renderer draws split panes, focused reports and SVG exports. The `patch` report pairs removed and added lines when there are at least 78 columns for the log. Narrower panes retain the line numbers and signs.

## Strictly Acyclic Layer Diagram

```text
┌─────────────────────────────────────────────────────────────────────────────┐
│ Layer 5: Application Controller & Config (`src/app/`, `src/config.rs`)      │
│   • `App::dispatch(AppAction)` unidirectional reducer & dirty-flag loop     │
│   • `SwitcherSession` non-destructive live preview & `Esc` rollback         │
│   • `keymap.rs` stateless `KeyEvent` / `MouseEvent` -> `AppAction` mapper   │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ (one-way)
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ Layer 4: Presentation, Pluggable Views & Hit-Map (`src/ui/`)                │
│   • `UiFrameContext` + `UiHitMap` (clickable header/footer pills & modals)  │
│   • `views/` (`BUILTIN_COLLAB_VIEWS`: Stories, Book, Obs, Kanban, Dock…)    │
│   • `loom/` (`VectorCrtCanvas` reusable 2x4 High-PPI CRT/Plotter engine)    │
│   • `switcher.rs` (5-tab Studio Switcher), `transcript.rs`, `highlight.rs`  │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ (one-way)
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ Layer 3: UI-Agnostic Collaboration Projection (`src/collab/`)               │
│   • `CollabSnapshot::capture(&sim, focused)` (computed ONCE per frame)               │
│   • `CollabNode` (`NodeLifecycle`, `FlowLane`, `topological_depth`)         │
│   • `CausalEdge` (`Dormant`, `Growing < 0.85`, `Sprinting -> 1.0`, `Locked`)│
│   • `CollabView` trait & `CollabStageLayout` stage negotiation              │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ (one-way)
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ Layer 2: Pure Headless Causal Simulation (`src/sim/` — zero UI/Theme deps!) │
│   • `SprintDag` (G1..G5 key-node gates), `AsymptoticProgress`, `SynergyBus` │
│   • `AgentWorker` state machine & fixed-capacity `TranscriptRow` ring buffer│
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ (one-way)
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ Layers 0–1: Leaf Foundations (`util`, `content`, `theme`, `agents`,         │
│                               `layout`, `action`, `cli`)                    │
│   • `theme/`: 8 Dark & Light palettes + WCAG ~6:1 `adapt_accent`            │
│   • `layout/`: `TilingStrategy` trait & `BUILTIN_LAYOUTS`                   │
│   • `agents/`: 12 coding and 4 creative reports for simulated task events   │
│   • `content/`: `CodeLang`, 6 missions, polyglot code/diff/RFC `.rodata`    │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Module Topology

```text
src/
├── main.rs              # Thin binary entrypoint, `--list` catalog & `--dump-svg` dispatch
├── lib.rs               # Library root for integration tests & benchmarks
├── action.rs            # `AppAction`, `SwitcherTab`, `SwitchToast` & `UiHitMap` hit-testing
├── cli.rs               # Pure declarative Clap CLI flags (zero internal module imports)
├── config.rs            # Registry-validated TOML + `--use-cwd` + CLI configuration loader
├── terminal.rs          # RAII raw-mode/alt-screen guard + panic recovery hook
├── util/
│   └── mod.rs           # Layer-0 Unicode display-width, truncation & path helpers
├── app/
│   ├── mod.rs           # `App` state reducer (`dispatch`), polarity memory & event loop
│   ├── keymap.rs        # Stateless keyboard & mouse -> `AppAction` translator
│   └── switcher.rs      # `SwitcherSession` live-preview & rollback state machine
├── collab/
│   ├── mod.rs           # `CollabSnapshot`, `CollabNode` (modality + logical_distance), `CausalEdge`
│   ├── task.rs          # ★ Task-Centric Lens (`TaskTicket`, `P0..P2`, named dependencies, SP burnup)
│   ├── workflow.rs      # ★ Workflow-Centric Lens (`WorkflowStageColumn`, typed I/O modality ports)
│   └── view.rs          # `CollabView` trait & `CollabPerspective` (`StoryTree`/`Task`/`Workflow`)
├── theme/
│   ├── mod.rs           # `ALL_THEMES` registry & Light/Dark polarity lookup helpers
│   └── palette.rs       # `ThemePalette` (`is_light`, `adapt_accent`, `pill_fg_on`)
├── layout/
│   ├── mod.rs           # `TilingStrategy` trait, `BUILTIN_LAYOUTS` & spatial navigation
│   ├── bsp.rs           # Asymmetric Binary Space Partitioning (Bento BSP)
│   ├── grid.rs          # Hole-free ragged matrix tiler (Swarm Grid)
│   └── spotlight.rs     # Lead-Architect master viewport + N-1 swarm grid
├── agents/
│   ├── mod.rs           # `PersonaSpec` & `find_persona_index` registry lookup
│   ├── catalog.rs       # 12 engineering and 4 creative reports
│   ├── chrome.rs        # Session telemetry, shared colors and cell-width helpers
│   └── chrome/          # Report summaries, transfer meters and event formats
├── content/
│   ├── tasks.rs         # Mission-specific short names, task titles and retry scenarios
│   ├── modality.rs      # ★ `AgentModality` (Code/Text/Image/Video/Audio) & `ModalityTelemetry`
│   ├── multimodal.rs    # ★ Screenplay, diffusion keyframe, cinema shot & audio stem corpus
│   ├── lang.rs          # `CodeLang` enum (13 languages & formats)
│   ├── missions.rs      # 6 software startup epics + 2 multi-modal AI studio missions
│   ├── snippets.rs      # Idiomatic code & unified diff blocks
│   ├── docs.rs          # RFCs, ADRs, ASCII diagrams & benchmark tables
│   └── thoughts.rs      # Reasoning traces, verification commands & self-healing fixes
├── sim/                 # Pure headless simulation (zero `ratatui` or `theme` imports!)
│   ├── mod.rs           # `Simulation` coordinator & team/mission mutators
│   ├── dag.rs           # Multi-wave causal `SprintDag` (`G1..G5`)
│   ├── progress.rs      # Zeno exponential-asymptotic progression + completion sprint
│   ├── rng.rs           # Deterministic Xoshiro256++ PRNG
│   ├── bus.rs           # `SynergyBus` handoff packets, convergence bundles & `StoryBeat` chronicle
│   └── worker.rs        # `AgentWorker` causal state machine & semantic ring buffer
└── ui/
    ├── mod.rs           # Single-snapshot `render_workspace` stage compositor
    ├── context.rs       # Read-only `UiFrameContext` & `SwitcherModalView`
    ├── switcher.rs      # ★ Interactive 5-Tab In-App Studio Switcher Modal
    ├── header.rs        # Command Deck, clickable Switcher pills & sprint timeline
    ├── overlays.rs      # Help and task report catalog
    ├── pane.rs          # Task title, state, activity log and handoff progress
    ├── transcript.rs    # Converts `AgentWorker` semantic rows into styled Ratatui lines
    ├── highlight.rs     # Zero-regex single-pass lexical code/diff/Markdown highlighter
    ├── svg_export.rs    # Vector-exact headless SVG exporter (`--dump-svg`)
    ├── loom/            # Reusable High-PPI `2x4` Subpixel Vector Graphics Engine
    │   ├── mod.rs
    │   ├── vector_canvas.rs # Public `VectorCrtCanvas` (CRT Phosphor & Plotter Vellum)
    │   ├── spine_canvas.rs  # Vertical Chrono-Loom Spine curve layout
    │   └── dag_canvas.rs    # Panoramic Topological DAG curve layout
    └── views/           # ★ 8 Pluggable Collaboration UIs across 3 Perspectives
        ├── mod.rs               # `BUILTIN_COLLAB_VIEWS` registry + clickable footer ribbon
        ├── god_of_stories.rs    # [Story-Tree] ★ Default: Sprint dependency tree (`y`)
        ├── loom_spine.rs        # [Story-Tree] Dual-page Book Spine + vertical Vector Loom
        ├── observatory.rs       # [Story-Tree] Widescreen Topological Observatory (`g`)
        ├── kanban_flow.rs       # [Issues    ] 4-Column Agile Sprint Kanban Flow (`w`)
        ├── jira_matrix.rs       # [Issues    ] Sprint Issue & Blocker Matrix (`i`)
        ├── workflow_pipeline.rs # [Workflow  ] Multi-Modal Node & Port Pipeline (`f`)
        ├── dock_ledger.rs       # [Story-Tree] Right-Docked Ops Sidebar
        └── minimal_swarm.rs     # [Swarm     ] Pure Wall-to-Wall Split Agent Terminals
```
