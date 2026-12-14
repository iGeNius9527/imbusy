## Summary

- What does this PR add or improve?

## Checklist

- [ ] I identified the source and redistribution terms of any third-party code or art in this change.
- [ ] Interface changes keep the demo label visible and use original layouts, graphics and text.
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes with zero warnings
- [ ] `cargo test --all-targets` passes
- [ ] Any new glyphs are strictly 1- or 2-column non-ambiguous Unicode (verified by `simulation_determinism` tests)
- [ ] Memory stays bounded (`O(1)` ring buffers, no unbounded `Vec` growth)
