# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- [Four new Time Atlas scenes](assets/scenes.gif) follow an eclipse, a live festival, a database migration and a multiplayer launch. They add 24 projects, 576 role assignments, 27 handoff routes and eight cross-project incidents.
- Repairs can rebuild a file, resync streams, replay a check or roll back a whole set of inputs. The active task, reviewer, held dependencies and release outcome appear in the atlas and in the recovery report.
- Choose a scene with `e` or `--scene`. Follow a full release with `x` or `--showcase`. Press `.` to step between events or use `--cue` to start at a specific event. A [sample configuration](examples/showcase.toml) opens the showcase.
- `--list --scene <id>` prints a delivery map with playable cues. `--list --mission <id>` shows assignments by stage and accepts a team size with `-n`.
- [Meridian Works](assets/atlas.gif), the default Time Atlas scene, shows six engineering projects across three organizations. Colored threads follow each team's progress, gold sparks carry versioned files and a pulse marks each merge.
- `--tour` and `o` turn the page every nine simulated seconds. Select a project or delivery with the mouse, use the arrow keys to change projects and pin agents, or press `End` to follow the active task.
- The `stories` view shows a dependency tree, a stage index and an activity log. Press `y` to open it for the current project.
- **Story Beats chronicle (`sim::StoryBeat`)**: timestamped `StoryBegins` / `ChapterSealed` / `NexusEvent` / `MainlineWeave` beats exposed through `CollabSnapshot::beats`.
- **Nexus Events**: failed verification steps now flag `AgentWorker::nexus_ms` and surface as `CollabNode::nexus_heat`; freshly woken/sealed agents expose `CollabNode::pulse`.
- **Vector canvas primitives**: `VectorCrtCanvas::new_void` (starfield background), generic per-sample `stroke_bezier` (`StrokeSample` / `StrokeInk`), `hash2`, `mix_rgb`, plus a seam-free `CollabSnapshot::anim_time` clock.

### Changed
- Replaced client-specific prompts, banners and editors with read-only task reports. The focused and split views, quick-switcher and SVG exports use the same report catalog. Added a [paired code review example](assets/preview-review.svg).
- **Breaking change**. Product-based `--personas` and TOML values have been retired. Use the [report IDs](README.md#read-only-task-reports) or remove the filter. Rust callers should use `PersonaSpec.id`, `BuiltinPersona`, `EventFormat` and the shared report renderers.
- Updated all eight palettes. Existing theme aliases are accepted as inputs.
- Report summaries count recorded edits. Scrolling back hides later command outcomes.
- Binary archives now include project licenses and target-specific dependency notices. The full Apache 2.0 text replaces the incomplete copy.
- The ninth view, `atlas`, opens by default. Existing missions and custom missions still start in `stories` unless a board or tour is requested. Press `a` to open the atlas. The initial agent count applies to each project and subsequent team changes affect the selected project.
- Rust callers can advance the full session with `App::advance`. Simulations share the mission catalog through `Arc<[MissionSpec]>`. The benchmark exercises a single project, the six-project tour and the incident showcase.

## [0.1.0] - 2026-12-08

### Added
- **Multi-Agent Split Terminal Tiling (`2..=20` panes)**: Randomized `2..=20` startup split count with live re-roll (`r`), dynamic agent scaling (`+`/`-`), full-screen pane zoom (`z`/`Enter`), and three layout engines (`Bento BSP`, `Swarm Grid`, `Lead + Swarm Spotlight`).
- **12 simulated coding sessions** with different headers, prompts, tool cards, spinners and editors.
- **Yggdrasil Chrono-Loom & Book-of-Timelines Synergy Engine**:
  - **Book Spine Mode (`--board book`, default)**: Places a glowing `2×4` Braille sub-pixel + TrueColor RGB bloom World-Tree Spine between Left and Right pages of split Coding Agent terminals, physically docking port filaments to each window's vertical coordinate and firing luminous file-handoff comets through the central `〘 ❖ LOOM 〙` core.
  - **Panoramic Observatory Theater (`g` key / `--board observatory`)**: Widescreen multiverse constellation DAG plotting all `2..=20` active agents across 5 braided stage lanes with sweeping Bézier handoff arcs.
  - **Structured 5-Stream Matrix & Causal Convergence Chronicle**: Pairs cinematic visual motion with crystal-clear pipeline progress bars and `├─`/`└─` multi-agent causal merge trees (`weave #N → main`).
  - **Sacred Timeline Milestone Rail**: Top header progress rail tracking milestone stars (`✦` done, `◉` active, `◌` upcoming).
- **Polyglot Streaming Content**: Zero-regex lexical syntax highlighting across 13 languages/formats (Rust, TypeScript, Go, Python, C++/CUDA, Zig, Swift, Kotlin, SQL, Protobuf, WGSL, Shell, and Markdown RFCs/ADRs/ASCII diagrams/tables) plus occasional self-healing compiler/test diagnostics.
- **Shortcut visibility and local context**: `--stealth` (`c` key) to hide shortcut hints and `--use-cwd` to adopt the local directory name and Git branch.
- **Extensible TOML Config & Headless SVG Exporter**: Custom missions via `--config` and crisp vector screenshot generation via `--dump-svg`.
