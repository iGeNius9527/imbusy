# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- The default `stories` view shows a dependency tree, a stage index and an activity log. Press `y` to return to it.
- **Story Beats chronicle (`sim::StoryBeat`)**: timestamped `StoryBegins` / `ChapterSealed` / `NexusEvent` / `MainlineWeave` beats exposed through `CollabSnapshot::beats`.
- **Nexus Events**: failed verification steps now flag `AgentWorker::nexus_ms` and surface as `CollabNode::nexus_heat`; freshly woken/sealed agents expose `CollabNode::pulse`.
- **Vector canvas primitives**: `VectorCrtCanvas::new_void` (starfield background), generic per-sample `stroke_bezier` (`StrokeSample` / `StrokeInk`), `hash2`, `mix_rgb`, plus a seam-free `CollabSnapshot::anim_time` clock.

### Changed
- Replaced client-specific prompts, banners and editors with read-only task reports. The focused and split views, quick-switcher and SVG exports use the same report catalog. Added a [paired code review example](assets/preview-review.svg).
- **Breaking change**. Product-based `--personas` and TOML values have been retired. Use the [report IDs](README.md#read-only-task-reports) or remove the filter. Rust callers should use `PersonaSpec.id`, `BuiltinPersona`, `EventFormat` and the shared report renderers.
- Updated all eight palettes. Existing theme aliases are accepted as inputs.
- Report summaries count recorded edits. Scrolling back hides later command outcomes.
- Binary archives now include project licenses and target-specific dependency notices. The full Apache 2.0 text replaces the incomplete copy.
- Collaboration view registry now has 8 views; `stories` is index `0` and the default, `book` moved to index `1`. Quick-toggle keys return to the flagship view; footer chips resolve views by quick key instead of hard-coded indices.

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
