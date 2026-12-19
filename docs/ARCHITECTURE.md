# How imbusy displays a running demo

`imbusy` is an offline Rust simulation. Every patch, check, payment and delivery is display data. [Ratatui](https://ratatui.rs/) draws the terminal. [Crossterm](../src/terminal.rs) handles input and terminal restoration. Interactive playback, SVG exports and the benchmark advance the same application clock.

## Demos and views

A **scene** defines the projects and their relationships. A **mission** defines one project's goal and work. A **mode** selects how to display the current scene. Picking another mode preserves the teams, clock, selection and delivery history. Selecting another demo starts that scene with its own team sizes unless the caller requested an override.

```text
scene + seed + team sizes
           |
           v
      App::advance  --->  team simulations and shared deliveries
                                      |
                                      v
                       CollabSnapshot + AtlasSnapshot
                               /             \
                  Kanban cards               Explore
                                  World Tree + Story Tree
```

- [Settings](../src/config.rs) resolve explicit CLI selections, TOML and defaults. [The demo catalog](../src/content/atlas/scenes.rs) declares one to six projects, warm-up times, handoffs and tour order. Some projects appear in multiple demos. `Atlas::for_scene` keeps the selected scene when the same order team works independently or exchanges files.
- [DisplayMode](../src/collab/view.rs) maps Kanban and Explore to renderer IDs. The lower-level `--board` interface exposes specialized layouts for compatibility. A [custom mission](../examples/custom_mission.toml) can be inspected on its own in both main modes.
- [The application](../src/app/atlas.rs) keeps the selected team in `App.sim`. Switching projects swaps whole simulations, preserving pending messages and scrollback. Other teams continue working while one project is selected. The demo picker stages its choice of mode and scene until the user confirms.
- [Language](../src/content/demo.rs) supplies English and Chinese project labels, names, task descriptions and evidence. Stable mission IDs, worker slots and file names keep the selection intact when labels change. Internal identifiers are useful for lookup and reproducibility.

## Following a local team

[My work](LOCAL-WORK.md) supplies a single mission to the same two renderers. It leaves the five-scene registry intact. The [setup controller](../src/app/setup.rs) pauses the current session and edits a draft. Applying a changed plan replaces the local mission and starts a new round. Switching views preserves the team and its progress. A cancelled preview leaves the original team in place.

1. [Recognition](../src/local/recognize.rs) scores fixed English and Chinese concepts once each. A clear header wins over a file name. A pasted row uses the same dictionary and has no file access. An ordinary folder contributes only top-level names. The [XLSX reader](../src/local/sheet.rs) resolves internal worksheet relationships and header strings under size limits. Only the profile, origin category and dictionary labels survive recognition.
2. A [plan](../src/local/mod.rs) combines a job, quantity, optional unit and display names. [Templates](../src/local/workflow.rs) supply the unit, stages, evidence and recovery steps. A separate opt-in checklist supplies one assignment per line. Only the plan and mode serialize to [saved settings](../src/local/saved.rs), with recognition skipped.
3. In a batch or a user-supplied checklist, stages run in order. Each stage lead waits for all parallel assignments in that group to finish before releasing the next stage. The [ledger](../src/local/ledger.rs) samples two leads after the simulation advances. Each count is the batch size times the owner's peak integer progress divided by 100, rounded down. Checked is capped at logged. Checked, pending and unstarted always add up to the batch size.
4. The [report](../src/ui/team/shift.rs) inspects the same samples that supply the board and trees. The ledger keeps the latest sample per simulated second, up to 90 entries, then resets at the next batch. The report freezes the team while the chart cursor moves through these samples.

At application startup, [configuration resolution](../src/config.rs) checks explicit selections before trying the current Git root. Selecting a folder in My work or with `--local` uses the same [Git recognizer](../src/local/git.rs) before business keyword scoring. A marker file stays closed. In a regular Git directory only a bounded HEAD prefix is read. Project markers and the branch category select static `Stack` and `Intent` variants. No source strings are carried forward. A saved plan may include those two enum values.

[Software templates](../src/local/software.rs) supply the example goal, roles, file names, changes and check commands. The default eight tasks use the engineering dependency graph. The [software report](../src/ui/team/software.rs) reads the same snapshot and worker events as the board. It remains live until the user pauses it. Software teams do not have a batch ledger.

[Git tests](../tests/local_git.rs) compare seeded output from unrelated repositories and exercise explicit overrides, linked worktrees and the report. [Source tests](../tests/local_sources.rs) cover recognition, redaction, file boundaries and all 24 checklist sizes. [Shift tests](../tests/local_shift.rs) cover the batch arithmetic, user input and terminal layouts.

## From an order to a shipment

1. [Team simulations](../src/sim/mod.rs) own a task graph, workers, a seeded random stream and an event bus. An upstream task unblocks its dependents. A failed check sends work back to its owner. [Release review](../src/sim/review.rs) can ask the author for evidence and check the revision again. A single-member team uses an automated check.
2. [Atlas](../src/sim/atlas.rs) advances all teams against the same incoming state, then processes deliveries. A route publishes after the specified stage, or the last available stage on smaller teams. Downstream work may proceed locally while its inputs are in transit. A merge needs the required valid receipts and a completed local review.
3. A [delivery](../src/sim/atlas/delivery.rs) tracks a revision, the attempt and any active repair. There is one outstanding revision per route. Transit takes three simulated seconds. A replay checks the received records again. A rebuild goes back to the sender. Repair and verification have identifiable owners. Only accepted inputs count toward a join.
4. In `rush` a [seeded batch](../src/sim/atlas/fulfillment.rs) tracks individual orders. The warehouse matches paid order IDs against reservations. A duplicate receipt cannot create another package. Customer notices depend on both the packed list and tracking numbers. The summary reveals the quantities as the teams validate them.
5. Shipped teams wait for the other participants. The completed outcome remains visible for 4.5 simulated seconds. The next round can change the checks and repairs. Showcase moves to the next demo. [Event navigation](../src/app/atlas.rs) advances the same simulation to a cue, preserving the pause state.

The [fulfillment tests](../tests/fulfillment.rs) exercise the order counts and recovery sequence. [Release review tests](../tests/release_review.rs) cover the approval path. [Scene tests](../tests/scene_simulation.rs) exercise the different relationships.

## One selected task

[CollabSnapshot](../src/collab/mod.rs) describes the active team, tasks, dependency edges and stage progress. [AtlasSnapshot](../src/collab/atlas.rs) adds project summaries and delivery routes. [Assignment](../src/collab/work.rs) resolves the work a person is doing now, including intake, repair and review duties. This keeps the ordinary task and the temporary duty from appearing as two unrelated cards. The same module computes root actionable triage (`is_action_root`), downstream blast radius (`blast_radius`), upstream wait progress (`upstream_progress`), and portfolio or team summaries (`triage_summary`, `actionable_projects`) once on those snapshots. Kanban, Explore, Search, the header triage pill and `;` navigation (`AppAction::NextAttention`) read those shared helpers so every surface highlights the same bottlenecks. `BoardFilter::Attention` keeps its full blocked-and-root membership while sorting root items first, and [InboxFilter](../src/collab/inbox.rs) slices the shared search index by status (`All`, `Action`, `Review`, `Active`).

| Reader | Projection and renderer |
| --- | --- |
| Kanban | [Board](../src/collab/board.rs) puts each included worker in one lane. Filtering, windowing and arrow keys share that order. [Cards](../src/ui/views/kanban_flow/cards.rs) and the selected task detail expose type, owner and blockers. |
| Explore, left | [WorldTree](../src/collab/world.rs) groups projects by company. Only declared routes create dependencies. [The renderer](../src/ui/views/world/mod.rs) ties project names, delivery endpoints and shipment counts to selectable teams. |
| Explore, right | [The linked layout](../src/ui/views/world/explore.rs) draws the current team's [Story Tree](../src/ui/views/god_of_stories.rs) in the same frame. Narrow windows compact the project list. Task labels and selection survive the change of layout. |
| Search and tracing | [The search index](../src/collab/inbox.rs) covers all teams. [Navigation](../src/app/work.rs) follows sender and recipient, review partners or the local dependency path. |

Keyboard and mouse events become [AppAction](../src/action.rs) values. The hit map is rebuilt each frame. A modal takes precedence over the workspace underneath it. [Mode tests](../tests/display_modes.rs) compare the selected task across switches, filters, clicks and resizing.

## Reports and reproducible previews

`AgentWorker::chrome_telemetry` supplies dependencies, elapsed time and the visible portion of bounded history. A new command clears the previous outcome until a result arrives. Scrolling back hides later results. [Reports](../src/agents/catalog.rs) select a summary, and `EventFormat` determines how the event log reads. The same renderers support tiles, a focused report and SVG exports.

`make preview` uses the repository configuration and a fixed seed. Compare the [software board](../assets/preview.svg) with the [same frame in Explore](../assets/preview-blocked.svg). [The benchmark](../examples/bench_resource.rs) renders 2,000 frames per case to an in-memory terminal. It compares a single team and the same multi-project tour in each mode. Terminal I/O is excluded.

See [Extending imbusy](EXTENDING.md) for the registries and [Contributing](../CONTRIBUTING.md) for validation and publication checks.
