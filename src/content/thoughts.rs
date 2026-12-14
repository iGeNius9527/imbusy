use super::CodeLang;

/// A short read-only exchange for a worker that has not received its upstream file yet.
pub fn inspection(lang: CodeLang) -> (&'static str, &'static str) {
    match lang {
        CodeLang::Go => (
            "Check the stream for backpressure.",
            "Send can block while the channel fills up.",
        ),
        CodeLang::TypeScript => (
            "Trace the update path.",
            "I'll check how the next frame gets scheduled.",
        ),
        CodeLang::Python => (
            "Check the batch verifier.",
            "A single rejection can invalidate the whole batch.",
        ),
        CodeLang::Rust | CodeLang::Zig => (
            "Look for allocations in the hot path.",
            "I'll check which buffers can be reused.",
        ),
        CodeLang::Swift | CodeLang::Kotlin => (
            "Review cancellation handling.",
            "I'll trace the lifetime of the task.",
        ),
        CodeLang::Sql => (
            "Check the reconciliation query.",
            "I'll check the grouping keys and filters.",
        ),
        CodeLang::Proto => (
            "Review the RPC changes.",
            "The existing field numbers need to stay stable.",
        ),
        CodeLang::Shell => (
            "Check the rollout script.",
            "I'll verify the timeout and rollback paths.",
        ),
        CodeLang::Cpp | CodeLang::Wgsl => (
            "Review the kernel for edge cases.",
            "I'll check bounds on the final block.",
        ),
        CodeLang::Markdown => ("Review the spec.", "I'll check the acceptance criteria."),
    }
}

/// Realistic internal reasoning sentences streamed during an agent's `Thinking` phase.
pub const THINKING_TEMPLATES: &[&str] = &[
    "Cross-checking struct layout invariants against {artifact} from {peer}...",
    "Wait — allocating a temporary Vec on the hot path will spike p99 tail latency.",
    "We can borrow the mmap slice directly and fold SIMD checksum computation inline.",
    "Checking borrow-checker lifetimes across the async suspension boundary...",
    "Verifying wire compatibility: field tags 1..5 in {artifact} remain backward-compatible.",
    "Let's check edge cases when batch_len == 0 or payload crosses a 4096B page boundary.",
    "Inspecting call sites in {file} to ensure cancellation drops the inflight lease cleanly.",
    "Aligning error mapping with {peer}'s downstream retry backoff policy...",
    "Memory budget check: ring buffer capacity capped so RSS stays flat over 72h uptime.",
    "Found subtle race if heartbeat arrives during snapshot install; guarding with epoch CAS.",
];

/// Realistic user/orchestrator prompts kicking off a task inside an agent terminal.
pub const TASK_PROMPTS: &[&str] = &[
    "{task}. Check the contract in {artifact} before updating {file}.",
    "{task}. Cover the boundary cases in {file}.",
    "{task}. Use {peer}'s changes in {artifact} as the starting point.",
    "{task}. Check {file} and add a regression test.",
    "{task}. Document the expected behavior in {file}.",
    "{task}. Start with {file} and verify the result.",
];

/// Shell commands & test verification transcripts paired by language ecosystem.
pub fn verification_command(lang: CodeLang, file: &str) -> (&'static str, &'static [&'static str]) {
    match lang {
        CodeLang::Rust => (
            "cargo nextest run --workspace --no-fail-fast",
            &[
                "   Compiling core-engine v2.4.0 (0.48s)",
                "        PASS [   0.014s] wal::segment::tests::zero_copy_roundtrip",
                "        PASS [   0.029s] wal::segment::tests::torn_frame_crc_recovery",
                "        PASS [   0.041s] router::radix::tests::concurrent_prefix_lease",
                "------------",
                "     Summary [   0.312s] 48 tests run: 48 passed, 0 skipped",
            ],
        ),
        CodeLang::Go => (
            "go test -race -count=1 ./pkg/...",
            &[
                "ok  \tpkg/gateway\t0.412s\tcoverage: 91.4% of statements",
                "ok  \tpkg/xds    \t0.287s\tcoverage: 88.9% of statements",
                "PASS: zero data races detected across 34 goroutine interleavings",
            ],
        ),
        CodeLang::TypeScript => (
            "pnpm turbo run typecheck test --filter=@app/console",
            &[
                "• @app/console:tsc: 0 errors, 0 warnings (0.64s)",
                " ✓ src/hooks/useClusterTopology.test.ts (19 tests) 48ms",
                " ✓ src/gpu/RenderGraph.test.ts (12 tests) 31ms",
                " Test Files  2 passed (2) · Tests 31 passed (31)",
            ],
        ),
        CodeLang::Python => (
            "pytest -q tests/ -k 'verifier or fuzz'",
            &[
                "..........................................               [100%]",
                "42 passed in 0.74s (hypothesis: 2,000 property examples falsified: 0)",
            ],
        ),
        CodeLang::Cpp | CodeLang::Wgsl => (
            "ctest --output-on-failure -j8 && ./build/bench_kernel",
            &[
                "1/3 Test #1: fp8_warp_reduce_accuracy .........   Passed    0.11 sec",
                "2/3 Test #2: paged_kv_split_merge .............   Passed    0.19 sec",
                "3/3 Test #3: sdf_tile_occupancy ...............   Passed    0.08 sec",
                "bench: 1.48 TB/s effective HBM bandwidth (93.2% roofline)",
            ],
        ),
        CodeLang::Zig => (
            "zig build test -Doptimize=ReleaseFast",
            &[
                "All 26 tests passed. Zero leaked allocations in GeneralPurposeAllocator.",
                "splice_bench: 1.94M packets/sec/core · 0 syscalls per batched ring drain",
            ],
        ),
        CodeLang::Swift => (
            "swift test --parallel --filter MetalSurfaceTests",
            &[
                "Test Suite 'MetalSurfaceTests' passed at 2026-12-07 (14 tests, 0 failures)",
                "Frame pacing p99: 8.21ms (120Hz budget: 8.33ms ✓)",
            ],
        ),
        CodeLang::Kotlin => (
            "./gradlew :sdk-kotlin:test --console=plain",
            &[
                "> Task :sdk-kotlin:test",
                "PulseClientTest > batching respects 4ms deadline PASSED",
                "BUILD SUCCESSFUL in 840ms (22 actionable tests: 22 passed)",
            ],
        ),
        CodeLang::Sql => (
            "psql -v ON_ERROR_STOP=1 -f sql/verify_plan.sql",
            &[
                "Index Scan using idx_embeddings_hnsw_cosine (actual time=0.41..0.89 rows=32)",
                "Ledger drift check: 0 rows returned (all 64 shards balanced ✓)",
            ],
        ),
        CodeLang::Proto => (
            "buf lint && buf breaking --against '.git#branch=main'",
            &[
                "buf lint: 0 issues across 14 proto files",
                "buf breaking: zero backward-incompatible wire changes ✓",
            ],
        ),
        CodeLang::Markdown => (
            "markdownlint docs/ && ./scripts/check_rfc_links.sh",
            &["docs/: 0 lint errors · all 18 architecture cross-references resolved ✓"],
        ),
        CodeLang::Shell => {
            let _ = file;
            (
                "shellcheck deploy/k8s/*.sh && ./deploy/k8s/canary_rollout_gate.sh --dry-run",
                &[
                    "shellcheck: 0 warnings",
                    "canary-gate: p99=1.18ms (<2.20ms SLO) · err=0.0bp · status=HEALTHY ✓",
                ],
            )
        }
    }
}

/// Short realistic self-healing compiler/test diagnostic occasionally injected before a green fix!
pub const SELF_HEAL_EVENTS: &[(&str, &str, &str)] = &[
    (
        "error[E0597]: `mmap_slice` does not live long enough across await point",
        "Aha — scoping the mutable slice before `commit_checksum` drops the borrow cleanly.",
        "+    drop(cursor); // release mmap borrow prior to async fsync notify",
    ),
    (
        "FAIL: TestStreamWal_BackpressureWindow (window_ack timeout at 64MB boundary)",
        "Window counter used `>` instead of `>=` when batch exactly equals maxWindowBytes; patching.",
        "+    if s.inflightBytes.Add(int64(batch.SizeVT())) >= s.maxWindowBytes {",
    ),
    (
        "TS2345: Type 'ReadonlyMap<NodeId, PeerState>' is not assignable to mutable Map",
        "Cloning `new Map(prev)` inside `startTransition` preserves React referential stability.",
        "+    const next = new Map<NodeId, PeerState>(prev);",
    ),
];
