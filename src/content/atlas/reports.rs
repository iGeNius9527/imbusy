//! Report excerpts shared across the atlas. Pick by role first so
//! two engineers who use the same language still work on different files.

mod standalone;

use super::Project;
use crate::content::{CodeLang, CodeSnippet, RoleSpec};

impl Project {
    /// The command and output are transcript text only. No tool is invoked.
    pub fn verify(&self, role: RoleSpec) -> (&'static str, &'static [&'static str]) {
        if self.id == "order-service" {
            match role.handle {
                "@web-ts" => {
                    return (
                        "pnpm test checkout",
                        &["PASS  first click disables the order button"],
                    );
                }
                "@storage" => {
                    return (
                        "cargo test unique_checkout",
                        &["PASS  one order per buyer and checkout key"],
                    );
                }
                "@qa-fuzz" => {
                    return (
                        "pytest -q tests/test_orders.py",
                        &["PASS  two clicks, one order"],
                    );
                }
                "@sdk-py" => {
                    return (
                        "pytest -q sdk/test_retry.py",
                        &["PASS  timeout kept the same checkout key"],
                    );
                }
                "@core-rs" | "@api-go" => {
                    return (
                        self.check(role.stage).expect("checkout gate").command,
                        &["PASS  both requests returned the same receipt"],
                    );
                }
                _ => {}
            }
        }
        if matches!(role.handle, "@core-rs" | "@api-go")
            && let Some(check) = self.check(role.stage)
        {
            return (
                check.command,
                &["boundary cases matched", "PASS  32 checks"],
            );
        }
        verify_role(role)
    }

    pub fn patch(&'static self, role: RoleSpec) -> CodeSnippet {
        if self.id == "order-service" {
            let (path, lines): (&str, &[&str]) = match role.handle {
                "@core-rs" => (
                    self.files[1],
                    &[
                        " // Retrying a checkout returns its original receipt.",
                        "-let order = insert(cart)?;",
                        "-return issue_receipt(order);",
                        "+let key = (buyer.id, checkout.key);",
                        "+let order = orders.find_or_create(key, cart)?;",
                        "+return order.receipt();",
                    ],
                ),
                "@web-ts" => (
                    self.files[3],
                    &[
                        " async function submitOrder() {",
                        "-  await checkout(cart)",
                        "+  if (submitting) return",
                        "+  submitting = true",
                        "+  try { await checkout(cart, checkoutKey) }",
                        "+  finally { submitting = false }",
                        " }",
                    ],
                ),
                "@qa-fuzz" => (
                    self.files[4],
                    &[
                        " def test_double_click(shop, cart):",
                        "-    assert shop.buy(cart).ok",
                        "+    first = shop.buy(cart)",
                        "+    again = shop.buy(cart)",
                        "+    assert first.id == again.id",
                        "+    assert shop.order_count(cart) == 1",
                    ],
                ),
                "@storage" => (
                    "src/orders/store.rs",
                    &[
                        "-db.insert(order)?;",
                        "+let key = (buyer.id, checkout.key);",
                        "+db.insert_unique(key, order)?;",
                    ],
                ),
                "@sdk-py" => (
                    "sdk/client.py",
                    &[
                        " def place_order(client, cart):",
                        "+    key = cart.checkout_key",
                        "     for attempt in retries():",
                        "-        attempt.send(client, cart)",
                        "+        attempt.send(client, cart, key=key)",
                    ],
                ),
                _ => return template(Some(self), role),
            };
            return sample(role, path, 36, lines);
        }
        template(Some(self), role)
    }
}

fn verify_role(role: RoleSpec) -> (&'static str, &'static [&'static str]) {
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

// Keep specialist work reusable across the standalone and connected projects.
// A generic routine must never borrow another repository's implementation.
fn template(project: Option<&'static Project>, role: RoleSpec) -> CodeSnippet {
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
        ("@storage", _) => (
            "src/archive.rs",
            72,
            project.map_or(
                &[
                    " fn replay(log: &Log) -> Result<State> {",
                    "-    restore(log.head())",
                    "+    let snapshot = log.last_committed()?;",
                    "+    restore(snapshot)",
                    " }",
                ][..],
                |p| p.storage,
            ),
        ),
        ("@sdk-py", _) => (
            "sdk/client.py",
            23,
            project.map_or(
                &[
                    " def fetch(key, timeout):",
                    "-    return request(key)",
                    "+    with deadline(timeout):",
                    "+        return request(key)",
                ][..],
                |p| p.sdk,
            ),
        ),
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
        (_, CodeLang::Markdown) => (
            project.map_or("docs/architecture.md", |p| p.files[0]),
            1,
            project.map_or(
                &[
                    "# Interface guarantees",
                    "- Check the request format.",
                    "- Return a stable revision on retry.",
                ][..],
                |p| &p.milestones,
            ),
        ),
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
        (_, CodeLang::Rust) => (
            project.map_or("src/engine.rs", |p| p.files[1]),
            86,
            project.map_or(
                &[
                    "-process(records)?;",
                    "+for batch in records.chunks(limit) {",
                    "+    process(batch)?;",
                    "+}",
                ][..],
                |p| p.core,
            ),
        ),
        (_, CodeLang::Go) => (
            project.map_or("pkg/api/handler.go", |p| p.files[2]),
            41,
            project.map_or(
                &[
                    "-send(stream, chunks)",
                    "+for _, chunk := range chunks {",
                    "+    if err := stream.Send(chunk); err != nil { return err }",
                    "+}",
                ][..],
                |p| p.api,
            ),
        ),
        (_, CodeLang::TypeScript) => (
            project.map_or("web/src/App.tsx", |p| p.files[3]),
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
        (_, CodeLang::Python) => (
            project.map_or("tests/test_replay.py", |p| p.files[4]),
            32,
            project.map_or(
                &[
                    " def test_recovery(batch):",
                    "-    run(batch)",
                    "+    baseline = run(batch)",
                    "+    assert resume(batch) == baseline",
                ][..],
                |p| p.qa,
            ),
        ),
        (_, CodeLang::Proto) => (
            project.map_or("proto/service.proto", |p| p.files[5]),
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
            project.map_or("kernels/batch.cpp", |p| p.files[6]),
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
    sample(role, default_path, start_line, lines)
}

fn sample(
    role: RoleSpec,
    default_path: &'static str,
    start_line: u32,
    lines: &'static [&'static str],
) -> CodeSnippet {
    CodeSnippet {
        default_path,
        lang: role.primary_lang,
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
