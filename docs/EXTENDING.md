# Extending `imbusy`

`imbusy` is architected around **high cohesion, low coupling, and single-point Open-Closed plugin registries**. Every major dimension can be extended cleanly without touching unrelated modules:

1. **Add a New Multi-Agent Collaboration UI Paradigm** (`CollabView` — **single-point registration** in `src/ui/views/mod.rs`; zero edits to `cli.rs`, `config.rs`, `app/`, or `switcher.rs`!).
2. **Add a New Terminal Tiling Strategy** (`TilingStrategy` — single-point registration in `src/layout/mod.rs`).
3. **Add a Light or Dark Color Theme** (`ThemePalette` — single-point registration in `src/theme/mod.rs`).
4. **Add a Task Report** (`PersonaSpec` — `src/agents/`).
5. **Add a Custom Startup Mission via TOML** (zero recompile required).

---

## 1. Building a New Multi-Agent Collaboration UI View (`CollabView`)

All collaboration UIs consume the read-only [`CollabSnapshot`](../src/collab/mod.rs) — choosing whichever built-in projection lens fits best:
- **Story-Tree Lens** (`snapshot.nodes`, `logical_distance_to_main`, `snapshot.edges`, plus [`VectorCrtCanvas`](../src/ui/loom/vector_canvas.rs) for High-PPI `2×4` subpixel curves);
- **Task / Issue Lens** (`imbusy::collab::project_task_tickets(snapshot)` for `NEB-342` ticket keys, `P0..P2` priorities, story points & `BLOCKED BY` links);
- **Workflow / Dataflow Lens** (`imbusy::collab::project_workflow_columns(snapshot)` for multi-stage typed `IN`/`OUT` modality ports and inter-stage pipes).

### Two-Step Recipe (Zero Edits to `cli.rs`, `config.rs`, or `app/`)

1. **Create `src/ui/views/swimlane.rs`**:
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
       fn quick_toggle_key(&self) -> Option<char> { Some('e') } // optional 1-key shortcut!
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
           frame: &mut Frame,
           area: Rect,
           snapshot: &CollabSnapshot<'_>,
           _pane_rects: &[Rect],
           theme: &ThemePalette,
       ) {
           // Render statelessly using `snapshot.nodes`, `snapshot.edges`, and `theme`!
       }
   }
   ```
2. **Append `&SWIMLANE_VIEW` to `BUILTIN_COLLAB_VIEWS` in [`src/ui/views/mod.rs`](../src/ui/views/mod.rs)**.

That's it! The new view is **automatically**:
- Accepted by `--board swimlane` (and aliases `--board lanes`) and `board = "swimlane"` in TOML;
- Bound to hotkey `e` (if `quick_toggle_key()` returned `Some('e')`) and included in `b` / `B` cycling;
- Listed in `imbusy --list` and selectable with live background preview inside the **In-App Studio Switcher (`s`)**!

---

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

Create `~/.config/imbusy/config.toml` or pass `--config path/to/mission.toml`. See [the custom mission example](../examples/custom_mission.toml). Press `s` then `3` to find the mission. To run it alongside the built-in partners, use `--board atlas --config examples/custom_mission.toml`. It occupies the independent slot without adding any delivery requirements.

## 6. Editing the Time Atlas

The spread has three projects on each page. Keep the IDs and slot order in [the project catalog](../src/content/atlas.rs) consistent with the [delivery routes](../src/sim/atlas.rs) and [tour order](../src/app/atlas.rs). A role's task, file and [verification example](../src/content/atlas/reports.rs) should describe the same work. Commands are display strings only.

Run `cargo test --test atlas_simulation --test time_atlas` to check that a failed gate blocks its export, independent work continues, and a delivery can only be consumed once. Use `make preview-atlas` to regenerate the [sample spread](../assets/preview-atlas.svg). The [animated preview](../assets/atlas.gif) uses the same settings and samples the first 12 seconds at 100 ms intervals.
