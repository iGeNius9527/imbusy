# Security Policy

## Architectural Security Guarantees

`imbusy` is a **100% offline, pure-frontend terminal user interface simulator**:

- **Zero Network Calls**: `imbusy` includes no HTTP/WebSocket/TLS dependencies and never transmits telemetry or makes LLM API requests.
- **Zero Subprocess Execution**: All displayed shell commands, diffs, compiler outputs, and agent tool invocations are synthetic strings rendered in memory.
- **Zero `unsafe` Rust**: `#![forbid(unsafe_code)]` is enforced across the entire crate via `Cargo.toml` `[lints.rust]`.
- **Bounded Memory**: Scrollback buffers and collaboration feeds use fixed-capacity ring buffers (`VecDeque`) to prevent unbounded memory growth over multi-day runs.

## Reporting a Vulnerability

If you discover a security issue (for example, terminal escape-sequence injection via untrusted TOML config files or dependency advisories), please open a private GitHub Security Advisory on the repository rather than a public issue. We aim to triage reports within 48 hours.
