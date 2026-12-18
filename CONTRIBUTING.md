# Contributing to imbusy

[简体中文](CONTRIBUTING.zh-CN.md) · [README](README.md) · [Architecture](docs/ARCHITECTURE.md) · [Extension guide](docs/EXTENDING.md)

A good demo makes it easy to see who is working, who is waiting and what will unblock the team. Contributions can be as small as a clearer task name or a narrow-terminal fix.

## Run a reproducible scene

Install Git and [rustup](https://rustup.rs/). The checkout uses [Rust 1.100.1](rust-toolchain.toml) with Clippy and rustfmt. This example opens a warehouse investigation. A payment has two receipts.

```sh
git clone https://github.com/iGeNius9527/imbusy.git
cd imbusy
rustup toolchain install --no-self-update
cargo run --release --locked -- --config config/config.example.toml --scene rush --mode explore --cue replay -n 8 --seed 42
```

Press `Space` to pause and `b` to find the same task in Kanban. Press `Enter` for the report and `Esc` to return. To report a bug, include the command, version or commit, operating system, terminal, dimensions in columns and rows, and the keys you pressed. Describe what you expected and what happened. Please redact private paths, branch names and account details. For sensitive issues, see [SECURITY.md](SECURITY.md).

## Where to start

| Change | Useful starting point |
| --- | --- |
| My work | Start with [job descriptions](src/local/workflow.rs), [matching](src/local/recognize.rs) and the [batch counters](src/local/ledger.rs). Try the [walkthrough](docs/LOCAL-WORK.md). |
| A standalone project | Copy the [sample TOML](examples/custom_mission.toml) and run it with `--config`. |
| A scene or handoff | Follow a file from [the scene registry](src/content/atlas/scenes.rs) to the [delivery state machine](src/sim/atlas/delivery.rs). |
| Two modes | Start with [shared assignments](src/collab/work.rs), then compare the [board](src/ui/views/kanban_flow.rs) and [linked trees](src/ui/views/world/explore.rs). |
| World Tree | Follow the [project relationships](src/collab/world.rs) into the [renderer](src/ui/views/world/mod.rs). Try the [order preset](examples/world.toml) and step through a split and a join with `,`. |
| A task or report | Compare the [shipping roles](src/content/atlas/scenes/rush.rs) with the [report catalog](src/agents/catalog.rs). |
| Views and themes | See the [extension guide](docs/EXTENDING.md) and test light and dark palettes. |

Keep the running simulator offline. Commands, patches and test results are display data. Use the seeded simulation clock for playback, cap long-running histories and keep the crate’s `unsafe_code` prohibition in place.

## Before opening a pull request

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo doc --locked --no-deps
```

- Use fictional headers, repositories and labels for input tests. Check that a unique value in a data row, path, branch suffix or manifest never appears in the terminal, saved setup or SVG. Only explicitly supplied display names should appear verbatim. See [Git recognition tests](tests/local_git.rs). Use `make preview-work` with Python 3 to render the sample Git board, setup and stock count.
- CI also tests the minimum Rust version in [Cargo.toml](Cargo.toml). To reproduce that check, install Rust 1.88.0 with `rustup toolchain install 1.88.0 --profile minimal` and run `cargo +1.88.0 test --locked --all-targets`.
- Add a regression test for changed behavior. For rendering or simulation changes, `cargo run --release --locked --example bench_resource` compares one team with the same multi-project simulation in Kanban and Explore. It excludes terminal I/O.
- For UI work, try English and Chinese at 80×24 and 144×40. Pause on one task, switch modes twice and check that its owner, progress and handoff still match. Check glyph alignment, keyboard navigation, and the `DEMO` label in full-screen reports and exports. Use `make preview-world` for World Tree or `make preview` for the full set of SVGs. Review the diff.
- Use fictional data and original layouts, copy and artwork. Keep real sessions, vendor logos and product screenshots out of previews. Identify the source, revision, license and redistribution terms of any third-party material. The [packaging script](scripts/package_release.py) includes license notices for each build target.
- Update both [English](README.md) and [Chinese](README.zh-CN.md) instructions when commands or shortcuts change. Include the steps a reviewer can use to reproduce the result.

## License

By contributing to imbusy, you agree that your contributions will be available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at the recipient’s option.
