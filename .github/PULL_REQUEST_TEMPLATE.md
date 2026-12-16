## Summary

- What does this PR add or improve?
- How can a reviewer reproduce it? Include a command, seed and terminal size for UI changes.

## Checklist

- [ ] I identified the source and redistribution terms of any third-party code or art in this change.
- [ ] Interface changes keep the demo label visible and use original layouts, graphics and text.
- [ ] `cargo fmt --all -- --check` passes
- [ ] Updated the English and Chinese instructions if commands or shortcuts changed.
- [ ] `cargo clippy --locked --all-targets -- -D warnings` passes with zero warnings
- [ ] `cargo test --locked --all-targets` passes
- [ ] I checked new glyphs and column alignment at 80×24 and 144×40, if applicable.
- [ ] Long-running event histories stay bounded.
