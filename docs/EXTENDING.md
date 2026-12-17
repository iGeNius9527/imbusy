# Extending `imbusy`

Start with the smallest change that fits your demo. A new standalone mission needs a [TOML file](../examples/custom_mission.toml). Team dependencies, reports, layouts and themes live in the Rust registries below. See the [contribution guide](../CONTRIBUTING.md) for tests and preview conventions.

## 1. Building a New Multi-Agent Collaboration UI View (`CollabView`)

A [collaboration view](../src/collab/view.rs) renders a read-only [snapshot](../src/collab/mod.rs). Choose the data that fits your view.

- `snapshot.nodes` and `snapshot.edges` describe a dependency graph. [VectorCrtCanvas](../src/ui/loom/vector_canvas.rs) draws curves at two by four dots per cell.
- `project_task_tickets` supplies issue keys, priorities, estimates and blocking dependencies.
- `project_workflow_columns` groups tasks by stage and exposes typed inputs and outputs.
- `snapshot.atlas` contains summaries and deliveries for the current scene. A scene has one to six projects. [`WorldTree::project`](../src/collab/world.rs) derives organization roots and the exchange to highlight.

### Register a collaboration view

1. Create `src/ui/views/swimlane.rs` using the trait below.
   ```rust
   use ratatui::{Frame, layout::Rect};
   use crate::{
       collab::{CollabSnapshot, CollabStageLayout, CollabView},
       theme::ThemePalette,
   };

   pub struct SequenceSwimlaneView;

   impl CollabView for SequenceSwimlaneView {
       fn id(&self) -> &'static str { "swimlane" }
       fn aliases(&self) -> &'static [&'static str] { &["lanes", "seq"] }
       fn short_label(&self) -> &'static str { "swimlane" }
       fn topology_tag(&self) -> &'static str { "Top Deck" }
       fn title(&self) -> &'static str { "Sequence Swimlane Timeline" }
       fn description(&self) -> &'static str {
           "Horizontal actor swimlanes with live causal handoff arrows"
       }

       fn stage_layout(&self, stage: Rect, _agents: usize) -> CollabStageLayout {
           CollabStageLayout::TopDeck {
               height: (stage.height * 45 / 100).clamp(10, 22),
           }
       }

       fn render(
           &self,
           _frame: &mut Frame,
           _area: Rect,
           _snapshot: &CollabSnapshot<'_>,
           _pane_rects: &[Rect],
           _theme: &ThemePalette,
       ) {
           // Draw the stage using the nodes, edges and theme passed in.
       }
   }
   ```
2. In [the view registry](../src/ui/views/mod.rs), declare the module and an instance before adding `&SWIMLANE_VIEW` to the end of `BUILTIN_COLLAB_VIEWS`. Keep existing indices stable.

   ```rust
   pub mod swimlane;
   pub static SWIMLANE_VIEW: swimlane::SequenceSwimlaneView = swimlane::SequenceSwimlaneView;
   ```

3. Add the new handle to [`CollabViewHandle::ALL`](../src/app/mod.rs) and adjust the view count in [the headless tests](../tests/headless_render.rs). Check the key against [the workspace keymap](../src/app/keymap.rs) and existing view shortcuts. Update the board names in the CLI help and the two READMEs.

Try `--board swimlane` or `--board lanes`, then check the view in `--list` and the `s` switcher. Use `B` to cycle backward through the full catalog. Reserve `b`, `w` and `u` for switching between the two main modes and `f` for filtering Kanban. An optional `quick_toggle_key` must be unique and reachable through the keymap.

## 2. Adding a New Terminal Tiling Strategy (`TilingStrategy`)

1. Implement [`TilingStrategy`](../src/layout/mod.rs) (`id`, `aliases`, `title`, `description`, `compute(area, count, seed) -> Vec<Rect>`).
2. Append a static reference to `BUILTIN_LAYOUTS` in [`src/layout/mod.rs`](../src/layout/mod.rs).
3. `--layout <id>`, TOML `layout = "<id>"`, `l`/`v` cycling, and Tab 5 of the **In-App Studio Switcher** pick it up automatically.

---

## 3. Adding a Dark or Light Color Theme

1. Define a `ThemePalette` with the `palette` helper in [palette.rs](../src/theme/palette.rs). Pick the contrast mode, three surface colors and three accents. The helper derives borders, selection colors and diff backgrounds.
2. Add it to `ALL_THEMES` in [the theme registry](../src/theme/mod.rs). Check the tab 2 preview, the `d` light/dark toggle, and the diff colors on a narrow pane.

---

## 4. Adding a Task Report or Modality

Start with a question the report answers, such as which check is holding up delivery. Use a descriptive ID, original visual elements and simulated data. Keep the demo label visible. See the [contribution checklist](../CONTRIBUTING.md).

1. Register a `BuiltinPersona` variant and call `report` in [catalog.rs](../src/agents/catalog.rs). Keep coding reports before studio reports and update the array length and split point.
2. Choose an `EventFormat` from [the registry](../src/agents/mod.rs). The shared [tool renderer](../src/agents/chrome/tools.rs) formats actions independently of the [summary](../src/agents/chrome/header.rs). Use `AgentChromeTelemetry` for the input. `recent` respects scrollback and `transfer` describes the live dependency.
3. Add a narrow and a wide case to [agent_chrome.rs](../tests/agent_chrome.rs). Check an upstream wait, a failed check and a retry. Inspect the full-screen view with `z` then `c`, and run `make preview`.
4. For a new modality, add its `AgentModality` and `ModalityTelemetry` variants in [modality.rs](../src/content/modality.rs). Add sample data in [multimodal.rs](../src/content/multimodal.rs), queue the steps in [worker.rs](../src/sim/worker.rs) and render the data in [transcript.rs](../src/ui/transcript.rs). Check badges and ports in the collaboration views.

---

## 5. Adding a Custom Startup Mission via TOML (No Recompile)

Create `~/.config/imbusy/config.toml` or pass `--config path/to/mission.toml`. See [the custom mission example](../examples/custom_mission.toml). Press `s` then `3` to find the mission. Use `--config examples/custom_mission.toml --mode explore` to see the same library team as a tree. Custom projects use their own goal and milestones. Their teams have no built-in trading partners.

## 6. Editing the five demos

A scene picks an ordered subset of missions, a recommended team size, a warm-up, a tour order and any file routes. Project IDs stay internal when a friendly label is available. Reuse the same mission across scenes when its work is the same. For example, the shop works independently in `parallel`, sends an order list in `handoff` and participates in a shipment in `rush`.

1. Start with the [scene registry](../src/content/atlas/scenes.rs) and the [order system](../src/content/atlas/scenes/software.rs) or [shipping roles](../src/content/atlas/scenes/rush.rs). Give each assignment a plain-language action, owner and concrete result. Keep the default team small and check the full 24-person roster.
2. Add the English and Chinese [task descriptions](../src/content/demo.rs) and [names](../src/content/demo/people.rs). Use the same slot for one person in both languages. Inspect `--list --mission order-service` and `--list --scene rush --lang zh`.
3. Declare each route with a producer, receiver, file and publishing stage. Indices refer to that scene's project order. Include only actual dependencies. Verify that a receiver checks the right revision, that recovery has an owner and that teams of one can finish. Changes to shipment quantities belong in [the order model](../src/sim/atlas/fulfillment.rs).
4. Keep task assignment and current duty in [the shared projection](../src/collab/work.rs). Check the [Kanban lanes](../src/collab/board.rs), [linked trees](../src/ui/views/world/explore.rs) and [task search](../src/collab/inbox.rs) with the same selection and simulation time.

```sh
cargo test --locked --test scene_catalog --test scene_simulation --test scene_controls
cargo test --locked --test atlas_simulation --test fulfillment --test release_review
cargo test --locked --test display_modes --test world_tree --test world_graph --test kanban --test work_index
cargo run --release --locked -- --config examples/world.toml --seed 42
```

## 7. Checking previews

Run `make preview-world` to regenerate the [split](../assets/preview-world.svg), [join](../assets/preview-join.svg) and [duplicate receipt](../assets/preview-replay.svg). Run `make preview` for all SVGs. Check English and Chinese at 80 × 24 and 144 × 40. Confirm that the same selection links the company, project, person and file in both modes.

The [English reel](../assets/imbusy.gif) and [Chinese reel](../assets/scenes.gif) use frames exported with `--config config/config.example.toml --seed 42 --width 144 --height 40` and `--lang en` or `--lang zh`. Use `--dump-svg` per frame. The table gives the first and last `--advance-ms` offsets, inclusive. Advance by 100 ms per frame at 10 FPS, hold the marked frames, and encode the GIF at 8 FPS.

| Demo | Mode | Extra flags | Offsets in ms |
| --- | --- | --- | --- |
| `software` | `kanban` | | 200–2,100, then hold for 6 frames |
| `software` | `explore` | | Hold 2,100 for 6 frames, then 2,200–4,600 |
| `software` | `kanban` | | 4,600–7,200 |
| `rush` | `explore` | `--cue fork` | 0–2,900 |
| `rush` | `explore` | `--cue replay -n 24` | 200–2,100 |
| `rush` | `kanban` | `--cue replay -n 24` | Hold 2,100 for 7 frames, then 2,200–4,400 |
