<div align="center">

# imbusy

**Look busy. Spend zero tokens.**

[简体中文](README.zh-CN.md) · [Quick start](#quick-start) · [Scenes](#choose-a-scene) · [Shortcuts](#keyboard-shortcuts) · [Contribute](CONTRIBUTING.md)

</div>

**imbusy** is an offline terminal screensaver that simulates teams of coding agents. Watch them write patches, break tests and hand off files across six projects. No API keys, model calls or real deployments. The commands on screen are fictional.

![World Tree animates a festival split, an eclipse mosaic, independent rail work, a database rollback and a game launch.](assets/scenes.gif)

One beat goes out to three teams. Sound and lighting are ready, but the broadcast is stuck at **99%**. The captions are eight frames late. Follow the three branches back to `live-cast` to see which file finally gets the show on air.

[See the split](assets/preview-world.svg) · [Trace a join](assets/preview-join.svg) · [Watch a rollback in the light theme](assets/preview-rollback.svg) · [Inspect a single team](assets/imbusy.gif)

## Quick start

Install Git and [Rust with Cargo](https://rustup.rs/). We build releases with Rust 1.100.1 and support source builds from 1.88.0. Run these commands from any directory to install imbusy from GitHub and start a tour with **48 simulated agents**.

```sh
cargo install --locked --git https://github.com/iGeNius9527/imbusy.git imbusy
imbusy --showcase -n 8 --seed 42
```

Already cloned the project? [Run from source](#build-from-source) without installing. Once built, `imbusy` runs offline. The interface is in English. Use a truecolor terminal and a monospace font with Braille glyphs. **80×24** fits six teams and up to seven delivery routes. **144×40** leaves room for progress bars and individual agent indicators. Press `Enter` to see the full report or recovery checklist.

| First things to try | Keys |
| --- | --- |
| Pause and jump to a split or join | `Space`, then `,` |
| Step to the next incident or release | `.` |
| Pick a scene and start it from the beginning | `e`, then `↑` `↓` and `Enter` |
| Inspect a team and open an agent’s report | `←` `→`, then `↑` `↓` and `Enter` |
| Close a report, return to World Tree or quit | `Esc`, `u` or `q` |

### Choose a scene

`--showcase` opens on the eclipse. The camera follows splits and joins, gives priority to the people handling a repair, then moves on when all six teams ship. Press `x` to stop or resume the showcase. Prefer the concert in the preview? Run `imbusy --scene festival --cue resync` to start eight frames behind.

| Scene | What to watch | Jump in |
| --- | --- | --- |
| `eclipse` Chasing Totality | Twelve observatories build a single mosaic. Rebuild the exposures and trace a seam to station 07. | `imbusy --scene eclipse --cue rebuild` |
| `festival` Midnight Encore | Four stages share a beat. Sync captions with sound and lighting, then recover missing segment 218. | `imbusy --scene festival --cue resync` |
| `cutover` The Last Write | Resolve a key collision across 64 shards. A 920 ms canary lag forces the team to withdraw both inputs and retry. | `imbusy --scene cutover --cue rollback` |
| `skyward` Isles of Zephyr | Two peers disagree on the world state. Replay tick 6144 and align the lobby clock before 128 explorers join. | `imbusy --scene skyward --cue replay` |
| `meridian` Meridian Works | Deliver buoy readings to two teams while night trains ship independently and the planetarium waits for its star catalog. | `imbusy --scene meridian --cue handoff` |

The five scenes span **30 projects**. Each of the first four has four organizations and two incidents that cross team boundaries. Together they include **576 distinct assignments** across 24 projects. Set `-n 24` to see 144 agents at once or `-n 1` to have a single agent per team handle both repair and review.

Use `--cue fork` to start at a split or `--cue release` for the outcome in all five scenes. The first four also support `--cue join` for a complete input set and `--cue incident` for the first cross-project failure. Seeking advances the simulation and preserves file versions and task history. Press `e` to browse scenes and `Esc` to return without restarting.

### Read the World Tree

Run `imbusy` to open **World Tree** on Meridian, or start at the festival’s first split with the [144-agent preset](examples/world.toml).

```sh
imbusy --board world --scene festival --cue fork -n 24 --seed 42
```

1. **Start at the roots.** `AFTERGLOW · 1 2 3` means one organization owns three projects. Click the name to cycle through them. A shared root says who owns the work. Each numbered branch has its own progress and a ring of dots for its agents.
2. **Follow a file.** `FORK → 2 3 4` means `beat-grid` sends timing data to three teams. Click a file or either project number in its row. The strip below the roots shows the sender, file and receiver. `RELAY` marks a team that takes input and sends work on.
3. **Catch the join.** Press `Space`, then `,`. The camera stops when `live-cast` has all three inputs. `JOIN 2/3` means one is still missing. `99% HOLD` means local work is done and the merge needs a delivery. Press `?` for the legend. In the [eclipse scene](assets/preview-join.svg), `umbra-map` receives two files and immediately passes work to two other teams. Its branch shows both `JOINED 2/2` and `FORK 2/2`.
4. **Compare an independent release.** Run `imbusy --mission night-rail`. This `SOLO` project can ship while its neighbor `tidal-core` sends `currents.bin` to `reef-atlas` and `tides.csv` to `port-flow`.

Use `1`–`6` to select a branch, `↑` `↓` to pin an agent and `Enter` to read its report. Press `Esc` to close the report. Press `y` for the selected team’s dependency tree and `u` to return. The other projects keep running unless paused.

Without `-n`, each team starts with the same random size between 2 and 20. Use `imbusy --tour -n 8 --seed 42` for a 48-agent tour. Press `o` to toggle the timed camera, which changes projects every nine simulated seconds.

### Watch a single team

```sh
imbusy -n 10 --board stories --mission nebula-db --seed 42
```

Watch [**Batch writes**](assets/imbusy.gif). A checksum mismatch turns the task red and blocks five downstream tasks. Press `Space`, then `w` to see the blocked column or `i` to inspect the issue list. Press `Space` again to watch the [retry](assets/preview-retry.svg). The rest of the team keeps working.

With more than eight agents, or when a team of three or more would crowd the screen, [Story Tree](assets/preview-blocked.svg) hides the tiled logs. Pick a numbered task, press `Enter` for its report or press `l` to open tiles.

Starting with `--board stories` or another single-team view runs one project. The eight standalone missions and custom missions open in the dependency tree by default. Selecting one in World Tree places it in Meridian’s independent `night-rail` slot.

## How busy do you want to look?

```sh
# Every pane is doing something important
imbusy -n 20 --layout grid --board minimal --eco

# A task index on the left, a code review on the right
imbusy -n 2 --layout grid --board minimal --personas patch,sidebar --mission nebula-db --seed 9

# An entire film studio, just in time for the launch
imbusy --mission lumina-film --board workflow --theme light

# Browse the catalog, then inspect a scene and its release team
imbusy --list
imbusy --list --scene cutover
imbusy --list --mission zone-flip -n 24
```

`--eco` caps rendering at 8 FPS and slows playback. `--stealth` hides shortcuts and keeps the `DEMO` label visible. Use the built-in scenes for public demos. `--use-cwd` can show the current folder name and Git branch on screen and in SVGs. Check your configuration for `use_cwd` and private labels before sharing.

<details>
<summary><b>More views and screenshots</b></summary>

The same simulation drives all nine views. Switch between the dependency tree, board and issue list without restarting the incident.

| View | What you see |
| --- | --- |
| [`world`](assets/preview-world.svg) | Six projects across three or four organizations, from independent work to shared releases |
| [`stories`](assets/preview.svg) | The dependency tree from the first task to the merge |
| [`book`](assets/preview-book.svg) | Two banks of tasks linked down the middle |
| [`observatory`](assets/preview-observatory.svg) | A wide map of the whole team |
| [`kanban`](assets/preview-kanban-light.svg) | Work moving through four columns |
| [`issues`](assets/preview-retry.svg) | Priorities, owners and blockers |
| `workflow` | Inputs and outputs flowing between stages |
| `dock` | A task grid with a side panel |
| [`minimal`](assets/preview-swarm20.svg) | Wall-to-wall terminal panes |

</details>

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Space` | Pause or resume |
| `e` or `s` then `6` | Browse scenes. Start fresh with `Enter`, cancel with `Esc` |
| `x` / `o` | Follow splits, joins and repairs across scenes or tour the current cast on a timer. Press again to stop |
| `n` / `N` | Start the next or previous scene |
| `.` | Step to the next incident or release, or the next handoff in Meridian. Works while paused |
| `,` | Jump to the next split or join, even while paused |
| `u` | Open World Tree or switch back to Story Tree |
| `1`–`6` | Pick a project in World Tree. In a report, numbers select agents |
| `←` `→` / `↑` `↓` | Change projects or pin agents in World Tree. Move focus on other boards |
| `Tab` / `Shift+Tab` | Focus the next or previous agent |
| `z` or `Enter` | Open the selected report or return to the previous view |
| `y` / `w` / `i` / `f` | Tree, board, issues or workflow |
| `b` / `B` | Cycle through all nine views |
| `s` | Open the switcher. Preview with arrows, apply with `Enter`, cancel with `Esc` |
| `p` / `P` | Change the focused pane’s report |
| `m` / `l` | Change the mission or the layout. From World Tree or a collapsed Story Tree, `l` opens the team in tiles |
| `+` / `-` / `r` | Add or remove an agent, or reroll the selected team |
| `d` / `t` | Toggle light and dark or cycle through the themes |
| `[` / `]` | Slow down or speed up |
| `PgUp` / `PgDn` / `End` | Scroll the log or return to live events. In World Tree, `End` also follows the active task |
| `?` / `q` | Show help or quit from the main screen |

Click a pane to focus it and scroll to read earlier events. For a single report, press `z` then `c`. Press `c` then `z` to restore the workspace.

## Build from source

In a checkout, [rustup](https://rustup.rs/) selects **Rust 1.100.1** from [rust-toolchain.toml](rust-toolchain.toml), the same version used for CI and release builds. The first build may download the toolchain. Your global default stays unchanged.

```sh
git clone https://github.com/iGeNius9527/imbusy.git
cd imbusy
cargo build --release --locked
cargo run --release --locked -- --showcase -n 8 --seed 42
```

The executable is `./target/release/imbusy` on macOS and Linux, or `.\target\release\imbusy.exe` on Windows. Run it directly or use `cargo install --locked --path .` to put `imbusy` on your Cargo bin path.

### Customize a demo or save a screenshot

Try a [custom mission](examples/custom_mission.toml), the [showcase](examples/showcase.toml) or the [festival split](examples/world.toml) from the repository root. The last two commands export a rollback and a split to SVG files and exit.

```sh
cargo run --release --locked -- --config examples/custom_mission.toml
cargo run --release --locked -- --config examples/showcase.toml --scene cutover --cue rollback --seed 42 --width 144 --height 40 --dump-svg rollback.svg
cargo run --release --locked -- --config examples/world.toml --seed 42 --width 154 --height 44 --advance-ms 1100 --dump-svg world.svg
```

Use `--seed` for repeatable exports. With a fixed seed, the simulation clock starts at `00:00:00`. Use `--advance-ms` to capture the same moment again.

See the [configuration template](config/config.example.toml) for available settings. Use `--config <path>` to load a TOML file. Otherwise, `imbusy` looks for `$XDG_CONFIG_HOME/imbusy/config.toml` if `XDG_CONFIG_HOME` is set, or `$HOME/.config/imbusy/config.toml` if it is unset. Run `imbusy --help` for all options.

## Read-only task reports

<details>
<summary><b>Choose from 12 coding reports and 4 studio reports</b></summary>

[All 12 coding reports](assets/preview-agents.svg) · [Side-by-side review](assets/preview-review.svg)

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

The `lumina-film` and `nova-keynote` missions also include `script`, `image`, `video` and `audio` reports for writing, stills, storyboards and waveforms.

</details>

## Contributing and license

[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Architecture](docs/ARCHITECTURE.md) · [Adding a mission or report](docs/EXTENDING.md) · [Security](SECURITY.md)

The teams and incidents are fictional. This project is independent of coding tool vendors. Available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Third-party components retain their own licenses.
