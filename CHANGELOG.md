# Changelog

[简体中文](CHANGELOG.zh-CN.md) · [Getting started](README.md#quick-start)

This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Starting in a Git root opens an [anonymous software team](assets/preview-git.svg). Press `L` to adjust the type of work or `Enter` for a simulated patch, test outcome and next handoff. `--profile software` also works without a repository.
- Press `L` or run `imbusy --setup` for [My work](docs/LOCAL-WORK.md). Choose a job, paste headings with `h`, adjust the simulated quantity and unit with `v` or edit task names. Save a setup with `s` or recall it with `p` from the preview.
- `--local` suggests a job from column headings or folder names. `--profile` chooses one directly. `--tasks` displays the titles of a short text or Markdown checklist. The archive includes fictional samples in English and Chinese.
- Press `Enter` in either view of a simulated batch to [inspect the counts](assets/preview-readings.png). See both owners, the calculation and up to 90 seconds of history for the current simulated batch.

- Two views share one running demo. Press `w` for [Kanban](assets/preview.svg), `u` for [Explore](assets/preview-blocked.svg) or `b` to switch on the selected task. The World Tree and Story Tree appear together, with a compact layout at 80 columns.
- Filter a board with `f`, search across projects with `!`, trace work with `<` and `>`, then press `End` to resume live following. Press `U` or `y` to focus either tree.
- Press `;` (even while paused) to jump to the next root issue, review or downstream-blocking key task across projects. The top bar displays a clickable triage pill (`! N needs check` / `◇ N in review`), Kanban and Explore show `; Next issue` / `; Next` chips, and `!` / `F` Find work adds clickable status filters (`All`, `Action`, `Review`, `Working`, cycled with `Ctrl+F`) plus file scope and downstream impact (`Unblocks N`).
- Kanban (`w`) cards surface isolated file scope, simulated diff counts (`+added −removed`), upstream wait progress (`Wait for <owner> · <pct>%`), downstream blast radius (`Blocks N`), phase badges on active progress meters (localized in Chinese, such as `测试`), and a Goal completion meter. Wide-screen task inspection separates panes with `▏` dividers and shows `Blocks N downstream` (on root blockers) or `Stage:` plus `How to check:`, active upstream completion percentage and `Next tasks · N` above the bottom ledger row (`Acceptance`, `File` and diff counts).
- Explore (`u`) upgrades World Tree project plaques with a left accent rail, `done/total` utilization or `!`, and phase-tinted progress bars with a `╸` frontier. Orbs gain pulsing warning rings during active repairs or alerts, in-flight deliveries draw a 3-dot directional comet trail, the overview adds semantic phase glyphs and a `; Next` badge, and single-project view displays a clickable triage pulse. The Story Tree appends trailing key-gate (`★<pct>%`) and completed (`✓`) badges, and its ledger shows simulated diff counts and downstream blast radius (`Blocks N tasks`) on root blockers.
- Pick a demo and mode separately with `e` or `--scene` and `--mode`. Use `--lang zh` or `I` for Chinese names, assignments, menus and help. Try the [showcase](examples/showcase.toml) or the [shipping example](examples/world.toml).
- Reviews can request evidence before approval. Each shipment checks order identities, stock, payment receipts and tracking numbers. Seeded rounds vary the work and repairs. Jump to a split or join with `,` and step through events with `.`.
- `--list --scene <id>` shows the available events. `--list --mission <id>` lists assignments and acceptance criteria. The [contributor guide](CONTRIBUTING.md) covers repeatable previews and checks.

### Changed

- `BoardFilter::Attention` keeps its full membership of root and passively blocked tasks while sorting root actionable cards ahead of blocked ones.
- `--use-cwd` now matches the current folder like `--local .`. Actual folder and branch names are no longer copied into the display. Use `--no-auto-git` or `auto_git = false` to skip startup detection. See [local inputs and privacy](docs/LOCAL-WORK.md).
- **Demo migration.** The five demos are `simple`, `software`, `parallel`, `handoff` and `rush`. Replace earlier scene and mission IDs in scripts and TOML using `--list`. Outside Git roots the default is `rush` in Explore. The software example starts in Kanban. Team sizes follow the demo unless overridden.
- The two-page Time Atlas view was removed. The `atlas` alias and `a` shortcut open the World Tree. Specialized layouts remain available via `--board`. Choose either `mode` or `board` in a configuration.
- Task panes use read-only reports. Replace former product names in `--personas` or TOML `personas` with [report IDs](README.md#read-only-task-reports) such as `outline` and `patch`. Theme aliases still work.
- Development, CI and release builds use [Rust 1.100.1](rust-toolchain.toml) and locked dependencies. CI also tests Rust 1.88.0. Release packaging includes the project licenses, target-specific dependency notices and Rust standard library notices.

### Rust API

- Use `ResolvedConfig::launch_in` for startup detection at a chosen directory. `ResolvedConfig::load` keeps explicit selections independent of the host checkout. Local profiles now include `Profile::Software`.
- `App::advance` drives the session. `Atlas::for_scene` creates the teams for a particular demo. `AtlasSnapshot` and `CollabSnapshot` provide the data for projects, task assignments and handoffs, plus shared triage helpers (`is_action_root`, `blast_radius`, `upstream_progress`, `triage_summary`, `actionable_projects`). `InboxFilter`, `AppAction::NextAttention` and `AppAction::InboxFilter` support cross-project triage navigation and status filtering. `DisplayMode` selects the main presentation.
- Use `PersonaSpec.id`, `BuiltinPersona`, `EventFormat` and the shared renderers for reports. The benchmark covers one team and a matching multi-project workload in both modes.

### Fixed

- Scrolling back hides later command outcomes. Full-screen reports retain the active repair or review. Team and task selection survive a mode change.
- Seeded exports use a simulated clock starting at zero. `make preview` uses the repository configuration. SVGs and terminal canvases account for wide characters.
- Patch reports build on Rust 1.88.0 again. The lockfile selects Serde 1.0.230 in place of 1.0.229.

## [0.1.0] - 2026-12-08

### Added

- Twelve simulated coding sessions, three tiling layouts, keyboard navigation, team resizing and full-screen reports.
- A two-page collaboration view and a panoramic dependency graph with five stages, handoff animations and merge history.
- Simulated code, diffs and diagnostics across 13 languages and formats.
- TOML missions, SVG export, shortcut visibility with `--stealth` and optional folder and branch labels with `--use-cwd`.
