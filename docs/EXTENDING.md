# Extending `imbusy`

Start with the smallest change that fits your demo. A new standalone mission needs a [TOML file](../examples/custom_mission.toml). Team dependencies, reports, layouts and themes live in the Rust registries below. See the [contribution guide](../CONTRIBUTING.md) for tests and preview conventions.

## 1. Building a New Multi-Agent Collaboration UI View (`CollabView`)

A [collaboration view](../src/collab/view.rs) renders a read-only [snapshot](../src/collab/mod.rs). Choose the data that fits your view.

- `snapshot.nodes` and `snapshot.edges` describe a dependency graph. [VectorCrtCanvas](../src/ui/loom/vector_canvas.rs) draws curves at two by four dots per cell.
- `project_task_tickets` supplies issue keys, priorities, estimates and blocking dependencies.
- `project_workflow_columns` groups tasks by stage and exposes typed inputs and outputs.
- `snapshot.atlas` contains six project summaries and their deliveries on the World Tree board. [`WorldTree::project`](../src/collab/world.rs) derives organization roots and the exchange to highlight.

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

Try `--board swimlane` or `--board lanes`, then check the view in `--list` and the `s` switcher. Use `b` or `B` to cycle through views. The optional `quick_toggle_key` must be unique. World Tree uses `u`.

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

Create `~/.config/imbusy/config.toml` or pass `--config path/to/mission.toml`. See [the custom mission example](../examples/custom_mission.toml). Press `s` then `3` to find the mission. To run it alongside the built-in partners, use `--board world --config examples/custom_mission.toml`. It occupies the independent slot without adding any delivery requirements.

## 6. Editing World Tree scenes

Each [scene](../src/content/atlas/scenes.rs) assigns six numbered projects to fixed branch tips. Matching company names share a root. Only declared file routes create dependencies. Each scene sets the tour order, warm-up times, animated motif and delivery routes. Use `imbusy --list --scene cutover` to inspect an example.

1. Put six project briefs in one module, following [the festival](../src/content/atlas/scenes/festival.rs). Keep project IDs and ticket prefixes unique. Give each of the 24 roles a short name, a full assignment and a matching [file](../src/content/atlas/reports.rs). Inspect a team with `imbusy --list --mission live-cast`.
2. Connect the zero-based slots with `send(from, to, file, stage)`. Routes must form an acyclic graph. A relay with incoming routes waits for all inputs before exporting. Use a shared final team for a joint release, or follow Meridian for independent projects.
3. Add `.risk(...)` to a route for a repair. A rebuild runs at the sender. A replay or resync runs at the receiver. Rollback needs multiple incoming files to revoke. Keep incident text short enough for the compact header. Commands and files are simulated.
4. Register the scene in `SCENES`. For new artwork, extend [sky.rs](../src/ui/views/world/canopy/sky.rs) and [palette.rs](../src/ui/views/world/palette.rs). Check the scene order, expected incident count and task totals in the tests when adding a cast.

Run the integration tests and check the result at 80×24 and 144×40.

```sh
cargo test --locked --test scene_catalog --test scene_simulation --test scene_controls
cargo test --locked --test atlas_simulation --test world_tree --test world_graph
cargo run --release --locked -- --config examples/world.toml --seed 42
```

Use `make preview-world` to regenerate the [festival split](../assets/preview-world.svg), [eclipse join](../assets/preview-join.svg) and [rollback](../assets/preview-rollback.svg). Use `make preview` for the full set of SVGs. Check that the project numbers in every file row match the branch tips, the three festival inputs arrive before the join, and rollback clears both receipts.

The [scene reel](../assets/scenes.gif) uses `--config config/config.example.toml --board world -n 24 --seed 42 --theme ink --width 144 --height 40`. Each segment runs for 32 frames. Start `--advance-ms` at the value shown, add 100 ms per frame and export with `--dump-svg`. Play the resulting frames at 10 FPS.

| Scene | Selection | Start (ms) |
| --- | --- | ---: |
| `festival` | `--cue fork` | 350 |
| `eclipse` | `--cue join` | 0 |
| `meridian` | `--mission night-rail` | 6200 |
| `cutover` | `--cue rollback` | 1100 |
| `cutover` | `--cue rollback` | 7200 |
| `skyward` | `--cue release` | 0 |
