# Changelog

[简体中文](CHANGELOG.zh-CN.md) · [Getting started](README.md#quick-start)

This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- [World Tree](assets/preview-world.svg) shows six parallel projects. Roots group projects by organization. Numbered branches track progress and file transfers, with one dot per simulated agent. Press `u` to open the tree and `?` to see its legend.
- Use `--cue fork` for a split or `--cue join` for a complete input set. Press `,` to jump to the next of either event, even while paused. Try the [festival preset](examples/world.toml).
- [Four more scenes](assets/scenes.gif) cover an eclipse, a live festival, a database migration and a multiplayer launch. Together they add 24 projects, 576 role assignments, 27 handoff routes and eight cross-project incidents.
- Rebuilds, resyncs, replays and rollbacks now have a visible owner, a review step and a recovery checklist. The full-screen report keeps the recovery separate from the original local task.
- Choose scenes with `e` or `--scene`. Use `x` or `--showcase` to follow splits, joins and repairs through release. Use `o` or `--tour` to visit each team every nine simulated seconds. See the [showcase preset](examples/showcase.toml).
- Start at an event with `--cue` or press `.` to step through events, even while paused. Click a project or handoff, use the arrow keys to change teams and pin agents, or press `End` to resume following live work.
- `--list --scene <id>` prints a delivery map and available cues. `--list --mission <id>` lists assignments by stage and accepts a team size with `-n`.
- Press `y` to inspect the current team in `stories`. Above eight agents or when a team of at least three runs out of room, numbered tasks replace scrolling panes. Select a task and press `Enter` to read its report, or press `l` to see tiles.
- The [Chinese contributor guide](CONTRIBUTING.zh-CN.md) covers reproducible scenarios, tests and sharing previews.

### Changed

- Development, CI and release builds now use [Rust 1.100.1](rust-toolchain.toml). The lockfile updates nine dependencies. CI and Make targets use the locked versions.
- Patch reports build on Rust 1.88.0 again. CI now tests this minimum separately, including a regression test for additions without matching deletions.
- World Tree (`world`) is the default. The two-page Time Atlas view has been removed. Existing `atlas` configurations and the `a` shortcut open World Tree. The eight standalone missions and custom missions still open in `stories` unless another view is requested. The initial agent count applies per project. Later adjustments affect only the selected team.
- Task panes use read-only reports, with the same catalog in the switcher, full-screen reports and SVG exports. Scrolling back hides later command outcomes. See the [paired review](assets/preview-review.svg).
- **Breaking change for existing configurations.** `--personas` and TOML `personas` now use [report IDs](README.md#read-only-task-reports). Replace product names with IDs such as `outline` and `patch`, or remove the filter. Existing theme aliases still work with the eight updated palettes.
- The binary packaging workflow includes the project licenses, target-specific dependency notices and the Rust standard library notices. The repository now includes the complete Apache 2.0 license text.

### Rust API

- Use `PersonaSpec.id`, `BuiltinPersona`, `EventFormat` and the shared report renderers for the current report model.
- `App::advance` drives a session. Teams share an `Arc<[MissionSpec]>`. The benchmark covers a single team, the Meridian tour and the showcase.
- `WorldTree::project` derives shared roots, branches and handoffs from `AtlasSnapshot`. `CollabStageLayout::WorldTree` and `CollabStageLayout::TaskTree` use the full stage.
- `CollabSnapshot::beats` exposes timestamped `StoryBeat` events. `CollabNode::nexus_heat` and `pulse` track failures and task transitions. The canvas supports per-sample Bézier strokes and a shared animation clock.

### Fixed

- Seeded exports use a simulated clock starting at zero. `make preview` uses the repository configuration to keep personal settings out of screenshots.
- The lockfile now selects Serde 1.0.230 in place of the withdrawn 1.0.229 packages, removing warnings from locked installs.
- The next-event control fits at 80 columns. Returning to a paused incident selects the current responder or reviewer.

## [0.1.0] - 2026-12-08

### Added

- Twelve simulated coding sessions, three tiling layouts, keyboard navigation, team resizing and full-screen reports.
- A two-page collaboration view and a panoramic dependency graph with five stages, handoff animations and merge history.
- Simulated code, diffs and diagnostics across 13 languages and formats.
- TOML missions, SVG export, shortcut visibility with `--stealth` and optional folder and branch labels with `--use-cwd`.
