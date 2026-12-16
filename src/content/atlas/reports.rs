//! Report excerpts shared across the atlas. Pick by role first so
//! two engineers who use the same language still work on different files.

use super::Project;
use crate::content::{CodeLang, CodeSnippet, RoleSpec};

impl Project {
    /// The command and output are transcript text only. No tool is invoked.
    pub fn verify(&self, role: RoleSpec) -> (&'static str, &'static [&'static str]) {
        if matches!(role.handle, "@core-rs" | "@api-go")
            && let Some(check) = self.check(role.stage)
        {
            return (
                check.command,
                &["boundary cases matched", "PASS  32 checks"],
            );
        }
        match role.handle {
            "@web-ts" => (
                "pnpm test viewer",
                &["no stale frames", "PASS  12 snapshots"],
            ),
            "@storage" => (
                "cargo test archive",
                &["reopened the latest revision", "PASS  19 checks"],
            ),
            "@sdk-py" => (
                "pytest -q sdk",
                &["client fixtures matched", "PASS  26 checks"],
            ),
            "@qa-fuzz" => (
                "pytest -q tests",
                &["replay matched reference", "PASS  32 checks"],
            ),
            "@proto-idl" => ("buf breaking", &["PASS  wire compatibility"]),
            "@sre-infra" | "@release" => ("just rehearse", &["PASS  back on the pinned build"]),
            "@perf-bench" => (
                "cargo bench latency",
                &["p99  18.3 ms", "PASS  under 25 ms"],
            ),
            _ => ("just verify", &["fixtures matched", "PASS  16 checks"]),
        }
    }

    pub fn patch(&'static self, role: RoleSpec) -> CodeSnippet {
        let lang = role.primary_lang;
        let (default_path, start_line, lines): (_, _, &[&str]) = match (role.handle, lang) {
            ("@field-rfc", _) => (
                "docs/field-notes.md",
                1,
                &[
                    "# Field acceptance",
                    "- Record the operator and reference data.",
                    "- Include one incomplete run in the fixtures.",
                    "- List the conditions that require a retry.",
                    "- Agree on a fallback with the receiving team.",
                ],
            ),
            ("@oracle-rs", _) => (
                "tests/reference.rs",
                38,
                &[
                    " for case in fixtures() {",
                    "-    assert!(run(case).is_ok());",
                    "+    let expected = reference(&case);",
                    "+    let actual = run(&case)?;",
                    "+    assert_eq!(actual, expected);",
                    " }",
                ],
            ),
            ("@compat-go", _) => (
                "api/compat_test.go",
                12,
                &[
                    " for _, record := range samples {",
                    "-    check(current, record)",
                    "+    want := decode(previous, record)",
                    "+    got := decode(current, record)",
                    "+    require.Equal(t, want, got.Legacy())",
                    " }",
                ],
            ),
            ("@a11y-ts", _) => (
                "web/Announcer.tsx",
                16,
                &[
                    " function Status({ text }: Props) {",
                    "-  return <span>{text}</span>",
                    "+  return <output aria-live=\"polite\">",
                    "+    {text}",
                    "+  </output>",
                    " }",
                ],
            ),
            ("@storage", _) => ("src/archive.rs", 72, self.storage),
            ("@sdk-py", _) => ("sdk/client.py", 23, self.sdk),
            ("@perf-bench", _) => (
                "benches/latency.rs",
                14,
                &[
                    " let mut samples = Vec::new();",
                    "-bench.run_once();",
                    "+for _ in 0..1_000 {",
                    "+    samples.push(bench.timed_run()?);",
                    "+}",
                    "+samples.sort_unstable();",
                    "+report.p99 = samples[989];",
                ],
            ),
            ("@dx-cli", _) => (
                "cli/diagnose.ts",
                37,
                &[
                    " const issues = config.validate()",
                    "-if (issues.length) throw Error('Bad config')",
                    "+for (const issue of issues) {",
                    "+  warn(issue.path, issue.message)",
                    "+}",
                    "+if (issues.length) process.exitCode = 2",
                ],
            ),
            ("@release", _) => (
                "ops/rehearse.sh",
                42,
                &[
                    " previous=$(manifest last-good)",
                    "-preview apply latest",
                    "+preview apply latest && preview probe",
                    "+preview apply \"$previous\"",
                    "+preview compare \"$previous\"",
                ],
            ),
            ("@docs-rfc", _) => (
                "docs/upgrade.md",
                1,
                &[
                    "# Rehearsing a release",
                    "- Pin the latest good revision.",
                    "- Replay one batch with both readers.",
                    "- Compare timestamps and record counts.",
                    "- Revert to the pinned revision on drift.",
                ],
            ),
            ("@sec-audit", _) => (
                "docs/permissions.md",
                1,
                &[
                    "# Service accounts",
                    "- Readers can open published revisions.",
                    "- Only the publisher can promote a draft.",
                    "- Record the project and version on access.",
                ],
            ),
            (_, CodeLang::Markdown) => (self.files[0], 1, &self.milestones),
            (_, CodeLang::Shell) => (
                "ops/canary.sh",
                25,
                &[
                    " deploy preview --percent 5",
                    "-deploy promote",
                    "+if check error-rate --below 0.01; then",
                    "+    deploy promote",
                    "+else",
                    "+    deploy pause",
                    "+fi",
                ],
            ),
            (_, CodeLang::Sql) => (
                "reports/changes.sql",
                3,
                &[
                    "-SELECT * FROM samples",
                    "-WHERE date(stamp) = :day;",
                    "+SELECT source_id, stamp, revision",
                    "+FROM samples",
                    "+WHERE stamp >= :start AND stamp < :end",
                    "+ORDER BY stamp, source_id;",
                ],
            ),
            (_, CodeLang::Zig) => (
                "io/batch.zig",
                63,
                &[
                    " for (records) |record| {",
                    "-    try sink.writeAll(record);",
                    "+    try batch.append(record);",
                    "+    if (batch.full()) try batch.flush(sink);",
                    " }",
                    "+try batch.flush(sink);",
                ],
            ),
            (_, CodeLang::Swift) => (
                "desktop/Sync.swift",
                19,
                &[
                    " func didWake() async throws {",
                    "-    try await reloadAll()",
                    "+    let rev = try await cache.revision()",
                    "+    for try await item in updates(after: rev) {",
                    "+        try await cache.apply(item)",
                    "+    }",
                    " }",
                ],
            ),
            (_, CodeLang::Kotlin) => (
                "mobile/Outbox.kt",
                46,
                &[
                    " suspend fun reconnect() {",
                    "-    queue.clear()",
                    "+    for (item in queue.pending()) {",
                    "+        client.send(item, key = item.id)",
                    "+        queue.ack(item.id)",
                    "+    }",
                    " }",
                ],
            ),
            (_, CodeLang::Wgsl) => (
                "shaders/update.wgsl",
                16,
                &[
                    " fn update(@builtin(global_invocation_id) id: vec3u) {",
                    "-    next[id.x] = draw(id.x);",
                    "+    if (id.x >= params.count) { return; }",
                    "+    let i = id.x + params.writeOffset;",
                    "+    frames[i] = draw(id.x);",
                    " }",
                ],
            ),
            (_, CodeLang::Rust) => (self.files[1], 86, self.core),
            (_, CodeLang::Go) => (self.files[2], 41, self.api),
            (_, CodeLang::TypeScript) => (
                self.files[3],
                54,
                &[
                    " function paint(frame: Frame) {",
                    "-  draw(frame)",
                    "+  if (frame.epoch <= visibleEpoch) return",
                    "+  visibleEpoch = frame.epoch",
                    "+  cancelAnimationFrame(pending)",
                    "+  pending = requestAnimationFrame(() => draw(frame))",
                    " }",
                ],
            ),
            (_, CodeLang::Python) => (self.files[4], 32, self.qa),
            (_, CodeLang::Proto) => (
                self.files[5],
                12,
                &[
                    " message Sample {",
                    "   bytes payload = 1;",
                    "-  int32 timestamp = 2;",
                    "+  reserved 2;",
                    "+  int64 epoch_ms = 3;",
                    "+  uint64 revision = 4;",
                    " }",
                ],
            ),
            (_, CodeLang::Cpp) => (
                self.files[6],
                63,
                &[
                    " for (size_t i = 0; i < count; i += lanes) {",
                    "-    out.store(i, eval(input.load(i)));",
                    "+    auto n = std::min(lanes, count - i);",
                    "+    auto mask = first_n(n);",
                    "+    auto v = input.load(i, mask);",
                    "+    out.store(i, eval(v), mask);",
                    " }",
                ],
            ),
        };
        CodeSnippet {
            default_path,
            lang,
            start_line,
            lines,
            added: if role.prefers_docs {
                lines.len() as u32
            } else {
                lines.iter().filter(|line| line.starts_with('+')).count() as u32
            },
            removed: if role.prefers_docs {
                0
            } else {
                lines.iter().filter(|line| line.starts_with('-')).count() as u32
            },
        }
    }
}
