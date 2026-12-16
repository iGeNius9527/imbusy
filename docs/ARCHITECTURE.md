# Architecture Overview

`imbusy` is an offline Rust simulation. [`ratatui`](https://ratatui.rs/) draws the terminal and [`crossterm`](../src/terminal.rs) handles input and terminal restoration. All patches, commands and deliveries are data for the display.

## From simulation to screen

1. [`App::advance`](../src/app/atlas.rs) advances the same clock for interactive playback, benchmarks and SVG exports. A standalone board runs one [`Simulation`](../src/sim/mod.rs). Opening World Tree connects six live projects. Each team owns its dependency graph, workers, seeded random stream and event bus. They share an immutable mission catalog.
2. [`Atlas::tick`](../src/sim/atlas.rs) steps every team against the same set of incoming files before processing new deliveries. A designated gate publishes a numbered revision. A small team without that gate publishes at its last gate. The file spends three simulated seconds in transit. A receiver can finish local work during that time, but needs a fresh revision to merge. A route holds one outstanding revision. The simulation keeps the last 24 delivery events.
3. The selected team always lives in `App.sim`. [Changing projects](../src/app/atlas.rs) swaps complete simulations, including scrollback and pending messages. Other boards display the selected team while its partners keep working. A switcher preview uses temporary teams so cancelling it keeps a standalone simulation independent.
4. [`CollabSnapshot`](../src/collab/mod.rs) projects the selected team's tasks, dependency edges and stage progress. [`AtlasSnapshot`](../src/collab/atlas.rs) adds six summaries and the delivery routes. The displayed percentage averages worker progress and reserves the last percent for the merge. Automatic focus prioritizes a failed check, an arriving dependency, the active gate and then other active work.
5. [`WorldTree::project`](../src/collab/world.rs) groups the summaries by organization and counts each branch’s incoming, accepted and outgoing deliveries. Projects can share a root without exchanging files. Only declared routes create arcs. The most relevant exchange for the selected project drives the highlighted file row and the summary below the roots.
6. [World Tree](../src/ui/views/world/mod.rs) lays out six stable branch tips on [a Braille canvas](../src/ui/views/world/canopy.rs). Each cell has two by four dots. The [file paths](../src/ui/views/world/canopy/paths.rs) carry pulses in the delivery direction and reverse during a rollback. The labels, dots, routes and click targets use the same coordinates. Very small windows use a compact project list.
7. [Story Tree](../src/ui/views/god_of_stories.rs) chooses `CollabStageLayout::TaskTree` above eight agents or when three or more workers would exceed the space available for panes. Each task remains selectable and `Enter` opens its report. World Tree always uses the full stage.

Keyboard and mouse events become [`AppAction`](../src/action.rs) values. The renderer rebuilds the hit map on every frame and isolates modal controls from the board beneath them. [`make bench`](../examples/bench_resource.rs) measures 2,000 frames for a single team, the Meridian tour and the cross-scene showcase using an in-memory terminal. Its timings exclude terminal I/O.

## Scenes and release barriers

The [scene registry](../src/content/atlas/scenes.rs) defines the six projects, warm-up times, camera order, routes and possible incidents in each scene. Meridian ships independent releases. In the other four scenes, a relay needs every input and a completed local merge before it can publish. A shipped team waits for the rest of the cast. After the final release the simulation keeps the outcome on screen for 4.5 simulated seconds, then starts a new round or moves on in showcase mode.

A [delivery](../src/sim/atlas/delivery.rs) carries its revision and attempt number. A bad exposure goes back to the sender for a rebuild. Replay and resync validate a complete set at the receiver. Rollback withdraws every input to the affected team and sends the same revisions again. The owner hands the work to a reviewer halfway through the repair. The [checklist](../src/ui/views/world/handoffs.rs) and zoomed report keep this work separate from the original local task.

The [camera](../src/app/atlas.rs) can tour on a fixed timer or follow forks and joins, prioritizing live repairs until release. A fork starts when a producer opens the first of multiple outbound routes. A join needs a newly accepted file and a complete, valid input set. Rejected receipts and revoked inputs cannot count toward a join. A cue advances the six simulations in 50 ms steps to the matching event, preserving history and pause state. Switching between teams in a scene preserves all six sessions. Confirming a scene selection starts a fresh cast.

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
│   • `views/` (`BUILTIN_COLLAB_VIEWS`: World, Stories, Book, Kanban…)        │
│   • `loom/` (`VectorCrtCanvas` reusable 2x4 High-PPI CRT/Plotter engine)    │
│   • `switcher.rs` (6-tab Studio Switcher), `transcript.rs`, `highlight.rs`  │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ (one-way)
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ Layer 3: UI-Agnostic Collaboration Projection (`src/collab/`)               │
│   • `CollabSnapshot::capture(&sim, focused)` (computed once per frame)      │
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
│   • `content/`: `CodeLang`, 38 missions, polyglot code/diff/RFC `.rodata`   │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Module Topology

```text
src/
├── main.rs              # Thin binary entrypoint, terminal & `--dump-svg` dispatch
├── catalog.rs           # `--list` overview, scene routes and mission tasks
├── lib.rs               # Library root for integration tests & benchmarks
├── action.rs            # `AppAction`, `SwitcherTab`, `SwitchToast` & `UiHitMap` hit-testing
├── cli.rs               # Pure declarative Clap CLI flags (zero internal module imports)
├── config.rs            # Registry-validated TOML + `--use-cwd` + CLI configuration loader
├── terminal.rs          # RAII raw-mode/alt-screen guard + panic recovery hook
├── util/
│   └── mod.rs           # Layer-0 Unicode display-width, truncation & path helpers
├── app/
│   ├── mod.rs           # `App` state reducer (`dispatch`), polarity memory & event loop
│   ├── atlas.rs         # Simulation clock, event cues, camera and team selection
│   ├── keymap.rs        # Stateless keyboard & mouse -> `AppAction` translator
│   └── switcher.rs      # `SwitcherSession` live-preview & rollback state machine
├── collab/
│   ├── mod.rs           # `CollabSnapshot`, `CollabNode` (modality + logical_distance), `CausalEdge`
│   ├── atlas.rs         # Project summaries, worker status, lead task and delivery state
│   ├── world.rs         # Roots, branches, receipts and active exchange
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
│   ├── atlas.rs         # Meridian, role definitions and catalog lookup
│   ├── atlas/scenes.rs  # Five casts, delivery routes and scripted incidents
│   ├── atlas/scenes/    # Four sets of six projects with 24 assignments each
│   ├── atlas/reports.rs # Per-role files and checks
│   ├── tasks.rs         # Mission-specific short names, task titles and retry scenarios
│   ├── modality.rs      # ★ `AgentModality` (Code/Text/Image/Video/Audio) & `ModalityTelemetry`
│   ├── multimodal.rs    # ★ Screenplay, diffusion keyframe, cinema shot & audio stem corpus
│   ├── lang.rs          # `CodeLang` enum (13 languages & formats)
│   ├── missions.rs      # 30 scene projects and eight standalone missions
│   ├── snippets.rs      # Idiomatic code & unified diff blocks
│   ├── docs.rs          # RFCs, ADRs, ASCII diagrams & benchmark tables
│   └── thoughts.rs      # Reasoning traces, verification commands & self-healing fixes
├── sim/                 # Pure headless simulation (zero `ratatui` or `theme` imports!)
│   ├── mod.rs           # `Simulation` coordinator & team/mission mutators
│   ├── atlas.rs         # Teams, delivery routing, release barriers and rounds
│   ├── atlas/delivery.rs # Version, repair timing, owner and retry state
│   ├── dag.rs           # Multi-wave causal `SprintDag` (`G1..G5`)
│   ├── progress.rs      # Zeno exponential-asymptotic progression + completion sprint
│   ├── rng.rs           # Deterministic Xoshiro256++ PRNG
│   ├── bus.rs           # `SynergyBus` handoff packets, convergence bundles & `StoryBeat` chronicle
│   └── worker.rs        # `AgentWorker` causal state machine & semantic ring buffer
└── ui/
    ├── mod.rs           # Single-snapshot `render_workspace` stage compositor
    ├── context.rs       # Read-only `UiFrameContext` & `SwitcherModalView`
    ├── switcher.rs      # ★ Interactive 6-Tab In-App Studio Switcher Modal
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
    └── views/           # 9 registered views
        ├── mod.rs               # `BUILTIN_COLLAB_VIEWS` registry + clickable footer ribbon
        ├── world/               # [Projects  ] World Tree (`u`, default)
        │   ├── canopy.rs        # Project limbs, agent rings and shared roots
        │   ├── canopy/          # File paths and animated sky motifs
        │   ├── labels.rs        # Project status, handoff and worker summary
        │   └── routes.rs        # Delivery rows and junction markers
        ├── god_of_stories.rs    # [Story-Tree] Sprint dependency tree (`y`)
        ├── loom_spine.rs        # [Story-Tree] Dual-page Book Spine + vertical Vector Loom
        ├── observatory.rs       # [Story-Tree] Widescreen Topological Observatory (`g`)
        ├── kanban_flow.rs       # [Issues    ] 4-Column Agile Sprint Kanban Flow (`w`)
        ├── jira_matrix.rs       # [Issues    ] Sprint Issue & Blocker Matrix (`i`)
        ├── workflow_pipeline.rs # [Workflow  ] Multi-Modal Node & Port Pipeline (`f`)
        ├── dock_ledger.rs       # [Story-Tree] Right-Docked Ops Sidebar
        └── minimal_swarm.rs     # [Swarm     ] Pure Wall-to-Wall Split Agent Terminals
```
