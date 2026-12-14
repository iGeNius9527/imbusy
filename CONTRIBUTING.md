# Contributing to `imbusy`

Thank you for helping make `imbusy` the sharpest, lightest multi-agent TUI theater in the open-source ecosystem!

## Quick Setup

```bash
git clone https://github.com/iGeNius9527/imbusy.git
cd imbusy
cargo test
cargo run --release
```

## Contribution Ideas

- **Task reports** with original summaries, activity logs and file comparisons. See [`docs/EXTENDING.md`](docs/EXTENDING.md).
- **Polyglot Code & Diff Corpus**: Idiomatic, domain-authentic unified diff patches and architecture diagrams.
- **Startup Mission Packs**: Cohesive engineering epics with realistic milestones and file artifacts.
- **Themes & Layout Modes**: High-contrast dark/light terminal themes or new tiling algorithms.

## Engineering Standards

1. **Zero `unsafe` Code**: `#![forbid(unsafe_code)]` is enforced across the crate.
2. **Zero Network / Zero Subprocesses**: `imbusy` must remain 100% offline and deterministic. Do not add HTTP clients, async runtimes, or shell command execution.
3. **Bounded `O(1)` Memory**: Never introduce unbounded `Vec` history buffers; all long-running streams must use bounded ring buffers.
4. **Terminal Font Safety**: Avoid ambiguous-width emojis in borders and aligned columns. All glyphs are validated by `tests/simulation_determinism.rs`.
5. **Pre-PR Verification**:
   ```bash
   make fmt
   make lint
   make test
   make bench
   ```

## Task reports and previews

Choose a name that describes the work shown. Keep reports read-only, use simulated data and preserve the demo label. Design the layout, text, colors and interaction together. Avoid recreating a specific client under a different name. Links to a public reference and a description of the interaction are helpful. Avoid submitting vendor logos, welcome art, copied code, product screenshots or captured sessions. For third-party material, explain the source, revision, license and redistribution terms before inclusion.

Generate previews with `make preview` using the built-in missions. Check that no real account, project or billing data appears. The release workflow includes both project licenses and dependency notices via [the packaging script](scripts/package_release.py).

## License

By contributing to `imbusy`, you agree that your contributions will be available under **MIT OR Apache-2.0** at the recipient’s option.
