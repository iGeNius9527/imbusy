<div align="center">

# imbusy

**Look busy. Spend zero tokens.**

[简体中文](README.zh-CN.md) · [Quick start](#quick-start) · [My work](#my-work) · [Scenes](#choose-a-scene) · [Shortcuts](#keyboard-shortcuts) · [Contribute](CONTRIBUTING.md)

</div>

**imbusy** is an offline terminal screensaver that simulates a team of agents. See who is fixing a bug, who is waiting for a file and what gets released next. Try a fictional project or use your own task names. All progress and quantities are simulated. It runs without API keys, model calls or connections to your issue tracker.

![A team fixes duplicate orders, then follows a shipment across companies in Kanban and Explore.](assets/imbusy.gif)

[Kanban](assets/preview.svg) · [The same task in Explore](assets/preview-blocked.svg) · [Four companies working on one shipment](assets/preview-world.svg)

## Quick start

Install Git and [Rust with Cargo](https://rustup.rs/). Source builds support Rust 1.88.0 and later.

```sh
cargo install --locked --git https://github.com/iGeNius9527/imbusy.git imbusy
imbusy --scene software --mode kanban --seed 42
```

A shopper clicks twice and gets two orders. Find **Leo** on the development card. Press `Space` to pause, then `b` to see his task in the tree. Follow the work downstream with `>`. Who needs his fix before they can start? Press `b` again to find the selected task on the board.

### Two views of the same work

| Press | View | What to look for |
| --- | --- | --- |
| `w` | **Kanban** | Follow cards from To do through development, testing and review to Done. Cards surface the owner, task type, blockers, file scope, simulated diff counts, upstream wait progress and downstream blast radius (`Blocks N`) without opening every log. Press `f` to filter by open work, attention or review. |
| `u` | **Explore** | The **World Tree** on the left pairs companies and projects with progress plaques, bottleneck halos and in-flight handoff trails. Select a project to see its **Story Tree** on the right, with owners, dependencies, critical-path tasks, review gates and deliverable checks. |

Press `b` or click the mode names to switch without restarting. Both views share the clock, project, selected task and progress. A top-bar triage pill (`! N needs check` / `◇ N in review`) stays in sync with both views: press `;` to jump straight to the next root issue or review across projects, or `!` to search and filter by status. Use a terminal around **144 × 40** for the full trees. At **80 × 24** a compact project hierarchy leaves room for the task tree. Press `Enter` to inspect a single task.

### My work

**In a Git project** run `imbusy` from the folder containing `.git`. One team of eight agents opens on a [software Kanban board](assets/preview-git.svg). For example, `Cargo.toml` and a `fix/…` branch pick a Rust bug fix. Press `Enter` for the sample patch, simulated test and next handoff. Press `L` and use `←` / `→` to change the type of work.

The app displays broad clues such as Rust, tests and CI. The project name, branch, paths, code and test results on the board come from the demo. No Git command runs. Use `--no-auto-git` to skip startup detection, or `--profile software` for a generic development team without reading a repository.

```sh
imbusy --setup --local .
imbusy --profile software --mode explore
imbusy --no-auto-git
```

**For a warehouse shift** press **`L`** (capital L) or run `imbusy --setup`. Choose a job with `↑` / `↓`, press `v` to set a batch size such as `80 boxes` and press `Enter` to confirm. Press `0` to rename the job or `1` to `5` to change an assignment. Press `Enter` on the preview to start. Use `e` to return to the five demos.

[Set up one team](assets/preview-setup.svg) · [Stock count](assets/preview-work.svg) · [Inspect the numbers](assets/preview-readings.png)

In this example Tom has counted all **120 bins**. Eva has checked **40**, leaving **80** to compare. Press `Enter` on the board or tree, then `←` / `→` to see who moved each line, when and how the count was calculated.

```sh
imbusy --profile warehouse --volume 120
imbusy --setup --local examples/stock.csv
imbusy --profile packing --tasks examples/packing.txt --mode explore
```

Inside My work, press **`h`** to paste column headings or **`o`** to paste a table or folder path. A local keyword match suggests a job. Original names, paths and figures stay off the dashboard. **`T`** loads a checklist whose titles **will appear on screen**. The examples above use the [sample headings](examples/stock.csv) and [packing list](examples/packing.txt) in the repository. See the [guide to inputs, saving and privacy](docs/LOCAL-WORK.md).

### Choose a scene

Press `e`. Choose a demo with `↑` or `↓`. Press `←` for Kanban or `→` for Explore. The `w` and `u` shortcuts work here too. Press `Enter` to apply or `Esc` to cancel. Selecting a different demo starts its own work. Changing just the view leaves the running demo intact.

| Demo | What happens | Projects × agents |
| --- | --- | ---: |
| `simple` · Store video | Write the offer, draw the frames and edit a weekend promotion. | 1 × 3 |
| `software` · Order system | Reproduce duplicate orders, fix retries, run a regression test and review the change. | 1 × 8 |
| `parallel` · Shop preparations | Checkout, inventory and notifications prepare independently. | 3 × 5 |
| `handoff` · Reserve stock | Sales sends the order list so the stock team can reserve the items. | 2 × 5 |
| `rush` · From order to delivery | A shop, bank, warehouse and courier coordinate packing, pickup and customer notices. | 6 × 8 |

Outside Git roots, the default is `rush` in Explore. An explicit scene takes priority everywhere. The built-in `--scene software` demo opens the order system in Kanban. Both modes work with every demo. `-n` sets the number of agents **per project** from 1 to 24.

```sh
imbusy --list
imbusy --list --mission order-service
imbusy --list --scene rush
imbusy --scene rush --mode explore --cue fork --seed 42
imbusy --scene rush --mode kanban --cue replay -n 24 --seed 42
imbusy --showcase --mode explore --seed 42
```

**Follow a shipment.** At the [split](assets/preview-world.svg), sales sends the item list to inventory and the amount due to the bank. At the [join](assets/preview-join.svg), the warehouse can pack only orders that are both paid and in stock. The [duplicate receipt](assets/preview-replay.svg) shows why counting receipts alone can go wrong. The team removes the duplicate and rechecks the batch before packing resumes. With seed `42` the first batch has 1,200 orders, 1,130 reservations, 1,153 payments and 1,086 matches.

With `--cue changes` in the software demo you can watch a [reviewer request evidence](assets/preview-review.svg). Later rounds vary the checks and repairs. The same seed, demo and team size reproduce the sequence.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `L` | Open My work to preview or edit a single team. Press `s` there to save a setup or `p` to load it for review |
| `e` · `n` / `N` | Choose a demo and mode, or start the next / previous demo |
| `w` / `u` · `b` | Kanban / Explore, or switch between them |
| `f` | Open Kanban from Explore, then cycle the filters. You can also click a filter |
| `;` | Jump to the next root issue, review or blocking key task across projects, even while paused |
| `!` or `F` | Search across projects by name, task or file, with clickable status filters (`All`, `Action`, `Review`, `Working`; cycle with `Ctrl+F`), file scope and downstream impact (`Unblocks N`). `Enter` jumps to a match, `Esc` cancels |
| `←` `→` / `↑` `↓` | Move between columns and cards. In Explore, change projects and select agents |
| `PgUp` / `PgDn` | Previous / next project in either mode, or scroll inside a report |
| `Tab` / `Shift+Tab` | Next / previous task |
| `<` / `>` | Trace work upstream / downstream |
| `Enter` or `z` · `End` | Open or close a task report. `End` resumes live following |
| `U` / `y` · `u` | Focus the World Tree / Story Tree, then restore both |
| `Space` · `.` / `,` | Pause or resume. Step to the next event / split or join, even while paused |
| `x` / `o` | Play all five demos / tour projects in this demo. Press again to stop |
| `I` · `?` · `q` | Switch English / Chinese, show help or quit from the main screen |

<details>
<summary>More controls and compatibility options</summary>

Press `s` for the advanced switcher. Use `l` for tiled reports, `p` / `P` to change the focused report and `PgUp` / `PgDn` to scroll. Press `c` to toggle the chrome, `d` to change light / dark, `t` / `T` for themes and `[` / `]` for speed. Use `+` / `-` or `r` to resize or reroll the current team. Press `I` or start with `--lang zh` for Chinese. Technical logs and parts of the advanced settings use English.

Use `--mode kanban` or `--mode explore` for the main views. For specialized layouts, `--board` takes a view ID from `--list` in place of `--mode`. Try `--mission order-service --board stories` to focus on one team. `B` cycles backward through the full view catalog.

</details>

## Build from source

In a checkout, [rustup](https://rustup.rs/) selects [Rust 1.100.1](rust-toolchain.toml), the toolchain used for CI and releases. The first build may download it. Your global default stays unchanged.

```sh
git clone https://github.com/iGeNius9527/imbusy.git
cd imbusy
cargo build --release --locked
cargo run --release --locked -- --scene software --mode kanban --seed 42
```

The executable is `./target/release/imbusy` on macOS and Linux, or `.\target\release\imbusy.exe` on Windows. Run it directly or use `cargo install --locked --path .` to put `imbusy` on your Cargo bin path.

### Customize a demo or save a screenshot

Try a [custom library project](examples/custom_mission.toml), the [five-demo tour](examples/showcase.toml) or the [order handoff](examples/world.toml). The last two commands export the same moment in both modes and exit.

```sh
cargo run --release --locked -- --config examples/custom_mission.toml
cargo run --release --locked -- --config examples/showcase.toml --seed 42
cargo run --release --locked -- --config examples/world.toml --mode kanban --seed 42 --width 154 --height 44 --advance-ms 1100 --dump-svg kanban.svg
cargo run --release --locked -- --config examples/world.toml --mode explore --seed 42 --width 154 --height 44 --advance-ms 1100 --dump-svg explore.svg
```

With `--seed` the simulated clock starts at `00:00:00`. Use `--advance-ms` for a repeatable snapshot. See the [configuration template](config/config.example.toml) and `imbusy --help`. Without `--config` the app looks for `$XDG_CONFIG_HOME/imbusy/config.toml` or, if that variable is unset, `$HOME/.config/imbusy/config.toml`. Set `auto_git = false` to disable startup detection in your default config. An explicit `--config` opts out unless it sets `auto_git = true`. The `--use-cwd` shortcut matches the current folder like `--local .`, including ordinary folders.

## Read-only task reports

<details>
<summary><b>Choose from 12 coding reports and 4 studio reports</b></summary>

[All 12 coding reports](assets/preview-agents.svg) · [Code review on the board](assets/preview-review.svg)

Press `s` then `4` to choose a report for the focused pane. Use `--personas outline,patch,queue` to limit the starting selection.

| Report ID | What to look for |
| --- | --- |
| `outline` | Count reads, edits and commands in the event log. |
| `panel` | Check the artifact, owner, branch and changed lines. |
| `steps` | Follow intake, planning, work, verification and delivery. |
| `compact` | Scan one line of file and stage details above the log. |
| `sidebar` | Keep the task, owner, handoff and file visible beside a wide log. |
| `journal` | Follow numbered actions and time spent on the current task. |
| `cards` | Check the latest command and whether it passed, failed or is pending. |
| `queue` | Trace incoming work and the target artifact. |
| `rail` | See the last 16 events as a strip of activity. |
| `patch` | Compare changed lines side by side, or inline in a narrow pane. |
| `shell` | Read recorded commands and their output in a compact log. |
| `thread` | Follow the handoff between owners and identify the current dependency stage. |

The `store-video` mission also includes `script`, `image`, `video` and `audio` reports for writing, stills, storyboards and waveforms.

</details>

## Contributing and license

[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Architecture](docs/ARCHITECTURE.md) · [Adding a mission or report](docs/EXTENDING.md) · [Security](SECURITY.md)

The built-in teams and incidents are fictional. This project is independent of coding tool vendors. Available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Third-party components retain their own licenses.
