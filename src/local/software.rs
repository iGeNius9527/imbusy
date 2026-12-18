//! All names, paths, changes and checks here are fictional. Repository
//! classification selects an example, without supplying text for a report.
use super::{Intent, Plan, Profile, Software, Stack};
use crate::content::{CheckScenario, CodeLang, Language, RoleSpec};

type CopyPair = (&'static str, &'static str);

impl Plan {
    pub fn goal(&self, l: Language) -> &'static str {
        self.software
            .map_or_else(|| self.profile.goal(l), |s| s.goal(l))
    }

    pub fn rule(&self, l: Language) -> &'static str {
        self.software
            .map_or_else(|| self.profile.rule(l), |s| s.acceptance(l).0)
    }

    pub fn proof(&self, l: Language) -> &'static str {
        self.software
            .map_or_else(|| self.profile.proof(l), |s| s.acceptance(l).1)
    }

    pub fn default_task(&self, l: Language, i: usize) -> CopyPair {
        self.software.map_or_else(
            || (self.profile.task(l, i), self.profile.detail(l, i)),
            |s| s.task(l, i),
        )
    }

    pub fn output(&self, l: Language, i: usize) -> &'static str {
        self.software
            .map_or_else(|| self.profile.output(l, i), |s| s.sample(i).0)
    }
}

impl Software {
    pub fn title(self, l: Language) -> &'static str {
        match self.stack {
            Stack::General => l.pick("Software project", "软件项目"),
            Stack::Rust => l.pick("Rust tools", "Rust 工具"),
            Stack::Web => l.pick("Web app", "网页应用"),
            Stack::Go => l.pick("Go service", "Go 服务"),
            Stack::Python => l.pick("Python data tools", "Python 数据工具"),
            Stack::Jvm => l.pick("JVM service", "JVM 服务"),
            Stack::Native => l.pick("Native app", "原生应用"),
            Stack::Apple => l.pick("Swift app", "Swift 应用"),
            Stack::Dotnet => l.pick(".NET app", ".NET 应用"),
        }
    }
    pub fn alias(self) -> &'static str {
        match self.stack {
            Stack::Rust => "file-tools",
            Stack::Web => "web-console",
            Stack::Go => "file-service",
            Stack::Python => "data-tools",
            Stack::Jvm => "data-service",
            Stack::Native => "desktop-tools",
            Stack::Apple => "mobile-app",
            Stack::Dotnet => "workbench",
            Stack::General => "import-tools",
        }
    }
    pub fn branch(self) -> &'static str {
        match self.intent {
            Intent::Develop => "work/imports",
            Intent::Fix => "fix/retry",
            Intent::Feature => "feat/import-summary",
            Intent::Test => "test/repeated-import",
            Intent::Release => "release/imports",
            Intent::Docs => "docs/import-guide",
            Intent::Refactor => "refactor/row-checks",
        }
    }
    pub fn goal(self, l: Language) -> &'static str {
        match self.intent {
            Intent::Develop => Profile::Software.goal(l),
            Intent::Fix => l.pick(
                "Fix duplicate records after an interrupted import",
                "修复导入中断后重试产生重复记录的问题",
            ),
            Intent::Feature => l.pick(
                "Show why a row was skipped during import",
                "导入完成后逐行展示跳过原因",
            ),
            Intent::Test => l.pick(
                "Cover repeated imports and interrupted uploads",
                "补全重复导入和上传中断的回归测试",
            ),
            Intent::Release => l.pick(
                "Verify imports on the new version before rollout",
                "发布新版前验证导入结果和回滚流程",
            ),
            Intent::Docs => l.pick(
                "Show users how to retry an import safely",
                "给用户一份可照着操作的导入重试指南",
            ),
            Intent::Refactor => l.pick(
                "Share the same duplicate check across import paths",
                "让不同导入入口共用一套重复检查逻辑",
            ),
        }
    }
    fn acceptance(self, l: Language) -> CopyPair {
        match self.intent {
            Intent::Feature => (
                l.pick(
                    "Every skipped row has a reason",
                    "每一行被跳过的数据都有原因说明",
                ),
                l.pick(
                    "Compare the row numbers and reasons with the sample",
                    "核对样表中的行号和跳过原因",
                ),
            ),
            Intent::Test => (
                l.pick(
                    "Retries and resumed uploads both pass",
                    "重复上传和断点续传均通过测试",
                ),
                l.pick(
                    "Show the results of both regression tests",
                    "附上两种重试场景的回归结果",
                ),
            ),
            Intent::Docs => (
                l.pick(
                    "A reader can retry without duplicating rows",
                    "照着指南重试不会增加重复记录",
                ),
                l.pick(
                    "Follow the guide on a fresh sample",
                    "换一份样表，按指南逐步验证",
                ),
            ),
            Intent::Release => (
                l.pick(
                    "No records change after rollback",
                    "回滚后，原有记录保持不变",
                ),
                l.pick(
                    "Compare imports before and after rollback",
                    "对比回滚前后的导入清单",
                ),
            ),
            Intent::Refactor => (
                l.pick(
                    "All import paths skip the same rows",
                    "所有导入入口跳过的记录一致",
                ),
                l.pick(
                    "Compare the batch and upload results",
                    "对比批量导入与手动上传的结果",
                ),
            ),
            _ => (Profile::Software.rule(l), Profile::Software.proof(l)),
        }
    }

    pub fn task(self, l: Language, i: usize) -> CopyPair {
        let (name, detail): (CopyPair, CopyPair) = match (i, self.intent) {
            (0, Intent::Fix) => (
                ("Reproduce the bug", "复现导入错误"),
                (
                    "Reopen a partially uploaded file and look for duplicate records",
                    "重新打开上传中断的文件，检查重复记录",
                ),
            ),
            (0, Intent::Feature) => (
                ("Specify skip reasons", "梳理跳过原因"),
                (
                    "List the reasons a row can be skipped and agree on wording",
                    "整理被跳过的场景，确定用户看到的提示",
                ),
            ),
            (0, Intent::Test) => (
                ("Plan regression cases", "设计回归用例"),
                (
                    "Cover interrupted uploads, empty rows and retries",
                    "覆盖上传中断、空行和重复提交",
                ),
            ),
            (0, Intent::Release) => (
                ("Plan a rollout", "制定发布计划"),
                (
                    "Define the import checks and conditions for rollback",
                    "确定上线前的导入检查和回滚条件",
                ),
            ),
            (0, Intent::Docs) => (
                ("Draft the guide", "起草使用指南"),
                (
                    "Write a short example of importing the same file twice",
                    "用一份样表演示两次导入的结果",
                ),
            ),
            (0, Intent::Refactor) => (
                ("Trace import paths", "梳理导入入口"),
                (
                    "Locate which entry points perform their own duplicate checks",
                    "梳理各入口重复实现的检查逻辑",
                ),
            ),
            (1, Intent::Fix) => (
                ("Fix duplicate rows", "修复重复写入"),
                (
                    "Keep the original record when an interrupted upload resumes",
                    "恢复导入时跳过已写入的记录",
                ),
            ),
            (1, Intent::Feature) => (
                ("Collect skipped rows", "记录跳过的行"),
                (
                    "Collect the row number and reason when a record already exists",
                    "记录已存在数据的行号和跳过原因",
                ),
            ),
            (1, Intent::Test) => (
                ("Replay failed uploads", "回放上传中断"),
                (
                    "Exercise the duplicate check after resuming the same upload",
                    "在断点续传后验证重复检查",
                ),
            ),
            (1, Intent::Release) => (
                ("Check version upgrade", "核验版本升级"),
                (
                    "Retry a sample import created by the previous version",
                    "用旧版本留下的样表验证重试流程",
                ),
            ),
            (1, Intent::Docs) => (
                ("Verify the example", "验证文档示例"),
                (
                    "Follow the documented steps and check that no row is duplicated",
                    "按文档步骤操作，确认没有重复记录",
                ),
            ),
            (1, Intent::Refactor) => (
                ("Share row checks", "提取公共检查"),
                (
                    "Use one duplicate check for uploads and batch imports",
                    "让上传和批处理复用同一条去重规则",
                ),
            ),
            (1, _) => match self.stack {
                Stack::Rust => (
                    ("Guard file retries", "处理文件重试"),
                    (
                        "Skip previously written rows when the import command runs again",
                        "重复执行导入命令时跳过已写入的行",
                    ),
                ),
                Stack::Web => (
                    ("Guard repeat submits", "防止重复提交"),
                    (
                        "Keep the original records after a second form submission",
                        "重复提交表单时保留首次写入的记录",
                    ),
                ),
                Stack::Python => (
                    ("Filter duplicate rows", "过滤重复行"),
                    (
                        "Check the row key while loading a spreadsheet",
                        "读取表格时按行标识排除重复记录",
                    ),
                ),
                _ => return (Profile::Software.task(l, i), Profile::Software.detail(l, i)),
            },
            (2, Intent::Feature) => (
                ("Return skip reasons", "返回跳过原因"),
                (
                    "Include each skipped row number and its reason",
                    "为每条跳过的记录返回行号和原因",
                ),
            ),
            (3, Intent::Feature) => (
                ("Show row details", "逐行显示原因"),
                (
                    "Show users which records were already saved",
                    "在导入结果里说明哪些记录已经存在",
                ),
            ),
            (4, Intent::Docs) => (
                ("Review the steps", "校对操作步骤"),
                (
                    "Follow the guide on a second file and verify the result",
                    "换一份文件照着指南操作并核对结果",
                ),
            ),
            (4, Intent::Test) => (
                ("Run the full suite", "运行完整回归测试"),
                (
                    "Check repeated and interrupted imports together",
                    "一起验证重复导入和中断重试",
                ),
            ),
            (3, _) if self.stack == Stack::Rust => (
                ("Print the summary", "输出命令行摘要"),
                (
                    "Print added and skipped rows in the terminal",
                    "在终端分别列出新增记录和跳过的行",
                ),
            ),
            (4, Intent::Release) => (
                ("Rehearse rollback", "演练回滚"),
                (
                    "Revert a test deployment and compare the saved records",
                    "回退测试版本并核对保存的记录",
                ),
            ),
            (5, _) => (
                ("Protect saved rows", "保护已有数据"),
                (
                    "Keep one database record for each source row",
                    "确保每条源记录只写入一次数据库",
                ),
            ),
            (6, _) => (
                ("Retry the upload", "处理上传重试"),
                (
                    "Reuse the same request when the connection drops",
                    "网络断开后沿用原请求继续上传",
                ),
            ),
            (7, _) => (
                ("Read large files", "分段读取大文件"),
                (
                    "Read large files in chunks without losing row boundaries",
                    "分块读取大文件，保留完整的数据行",
                ),
            ),
            (8.., _) => {
                let title = EXTRA[(i - 8) % EXTRA.len()];
                let label = l.pick(title.0, title.1);
                return (label, label);
            }
            _ => return (Profile::Software.task(l, i), Profile::Software.detail(l, i)),
        };
        (l.pick(name.0, name.1), l.pick(detail.0, detail.1))
    }
}

const EXTRA: [CopyPair; 16] = [
    ("Watch import failures", "监控导入失败"),
    ("Define the response", "定义返回格式"),
    ("Buffer large uploads", "缓冲大文件上传"),
    ("Audit repeated rows", "排查重复记录"),
    ("Update the guide", "更新导入指南"),
    ("Check file access", "核对文件权限"),
    ("Resume on desktop", "桌面端恢复上传"),
    ("Retry on mobile", "移动端断网重试"),
    ("Plot throughput", "绘制导入速度"),
    ("Measure import time", "测试导入耗时"),
    ("Explain CLI errors", "补全命令行报错提示"),
    ("Prepare a rollout", "准备分批发布"),
    ("Gather feedback", "整理用户反馈"),
    ("Review duplicate checks", "审查去重逻辑"),
    ("Check older clients", "验证旧版兼容性"),
    ("Announce progress", "朗读导入进度"),
];

// A report borrows its entire contents from this module. In particular,
// the filesystem matching code cannot supply a path, patch or command.
type Patch = (&'static str, CodeLang, &'static [&'static str]);

impl Software {
    pub fn test(self) -> &'static str {
        match self.stack {
            Stack::Rust => "cargo test import_retry",
            Stack::Python => "pytest -q tests/test_import.py",
            Stack::Web => "npm test -- import",
            Stack::Go => "go test ./... -run TestImport",
            Stack::Jvm => "./gradlew test --tests ImportTest",
            Stack::Native => "ctest -R import",
            Stack::Apple => "swift test --filter ImportTests",
            Stack::Dotnet => "dotnet test --filter ImportTests",
            Stack::General => "make test-import",
        }
    }

    pub fn check(self) -> CheckScenario {
        CheckScenario {
            command: self.test(),
            ..Profile::Software.check()
        }
    }

    pub fn sample(self, i: usize) -> Patch {
        use CodeLang::*;
        match i {
            0 if self.intent == Intent::Release => (
                "docs/rollout.md",
                Markdown,
                &[
                    "# Import rollout",
                    "Import the sample on the new version.",
                    "Roll back and compare stored rows.",
                ],
            ),
            0 if self.intent == Intent::Docs => (
                "docs/retry.md",
                Markdown,
                &[
                    "# Retry a file import",
                    "Open the interrupted import and choose Resume.",
                    "Check the skipped rows before closing the summary.",
                ],
            ),
            0 if self.intent == Intent::Feature => (
                "docs/summary.md",
                Markdown,
                &[
                    "# Skipped rows",
                    "Show the original row number.",
                    "Explain why the row was skipped.",
                ],
            ),
            0 => (
                "docs/import.md",
                Markdown,
                &[
                    "# File imports",
                    "Skip rows already stored.",
                    "Report the original row number on a retry.",
                ],
            ),
            1 => match self.stack {
                Stack::Rust => (
                    "src/import.rs",
                    Rust,
                    &[
                        "-store.insert(row)?;",
                        "+if store.contains(row.key())? {",
                        "+    return Ok(Outcome::Skipped);",
                        "+}",
                        "+store.insert(row)?;",
                    ],
                ),
                Stack::Web => (
                    "src/import.ts",
                    TypeScript,
                    &[
                        "-await save(row)",
                        "+if (seen.has(row.key)) return 'skipped'",
                        "+await save(row)",
                        "+seen.add(row.key)",
                    ],
                ),
                Stack::Python => (
                    "tools/import_rows.py",
                    Python,
                    &[
                        "-save(row)",
                        "+if row.key in seen:",
                        "+    return 'skipped'",
                        "+save(row)",
                        "+seen.add(row.key)",
                    ],
                ),
                Stack::Go => (
                    "internal/imports/rows.go",
                    Go,
                    &[
                        "-return save(row)",
                        "+if seen[row.Key] {",
                        "+    return Skipped, nil",
                        "+}",
                        "+return save(row)",
                    ],
                ),
                Stack::Jvm => (
                    "src/ImportRows.kt",
                    Kotlin,
                    &[
                        "-store.save(row)",
                        "+if (store.contains(row.key)) return Skipped",
                        "+store.save(row)",
                    ],
                ),
                Stack::Native => (
                    "src/import.cpp",
                    Cpp,
                    &[
                        "-save(row);",
                        "+if (seen.contains(row.key)) return Skipped;",
                        "+save(row);",
                    ],
                ),
                Stack::Apple => (
                    "Sources/Importer.swift",
                    Swift,
                    &[
                        "-try save(row)",
                        "+guard !seen.contains(row.key) else { return .skipped }",
                        "+try save(row)",
                    ],
                ),
                Stack::Dotnet | Stack::General => (
                    "data/import.sql",
                    Sql,
                    &[
                        "-INSERT INTO records SELECT * FROM incoming;",
                        "+INSERT INTO records SELECT * FROM incoming AS i",
                        "+WHERE NOT EXISTS (",
                        "+  SELECT 1 FROM records AS r WHERE r.id = i.id",
                        "+);",
                    ],
                ),
            },
            2 if self.intent == Intent::Feature => (
                "api/reasons.go",
                Go,
                &[
                    "-summary.Skipped++",
                    "+summary.Skip(row.Number, AlreadySaved)",
                ],
            ),
            2 if self.stack == Stack::Rust => (
                "src/report.rs",
                Rust,
                &["-Ok(total)", "+Ok(Report { added, skipped })"],
            ),
            2 if self.stack == Stack::Web => (
                "api/summary.ts",
                TypeScript,
                &["-return { total }", "+return { added, skipped }"],
            ),
            2 if self.stack == Stack::Python => (
                "tools/report.py",
                Python,
                &["-return total", "+return Summary(added, skipped)"],
            ),
            2 => (
                "api/summary.go",
                Go,
                &[
                    "-return Summary{Total: n}",
                    "+return Summary{Added: n-skipped, Skipped: skipped}",
                ],
            ),
            3 if self.intent == Intent::Feature => (
                "ui/reasons.ts",
                TypeScript,
                &[
                    "-return skipped.length",
                    "+return skipped.map(row => [row.number, row.reason])",
                ],
            ),
            3 if self.stack == Stack::Rust => (
                "src/summary.rs",
                Rust,
                &[
                    "-println!(\"Finished\");",
                    "+println!(\"Added {added}, skipped {skipped}\");",
                ],
            ),
            3 => (
                "ui/summary.ts",
                TypeScript,
                &["-return 'Done'", "+return formatCounts(added, skipped)"],
            ),
            4 if self.intent == Intent::Release => (
                "tests/rollback.sh",
                Shell,
                &[
                    "+import_sample",
                    "+restore_previous_version",
                    "+compare_imports",
                ],
            ),
            4 if self.stack == Stack::Rust => (
                "tests/import_retry.rs",
                Rust,
                &[
                    "+#[test]",
                    "+fn import_retry() {",
                    "+    load(&sample);",
                    "+    assert_eq!(load(&sample).added, 0);",
                    "+}",
                ],
            ),
            4 if self.stack == Stack::Web => (
                "tests/import.test.ts",
                TypeScript,
                &[
                    "+it('skips repeated rows', async () => {",
                    "+  await send(sample)",
                    "+  expect((await send(sample)).added).toBe(0)",
                    "+})",
                ],
            ),
            4 if self.stack == Stack::Go => (
                "imports/retry_test.go",
                Go,
                &[
                    "+func TestImport(t *testing.T) {",
                    "+  save(sample)",
                    "+  require.Zero(t, save(sample).Added)",
                    "+}",
                ],
            ),
            4 => (
                "tests/test_import.py",
                Python,
                &[
                    "+def test_repeated_rows():",
                    "+    run_import(sample)",
                    "+    assert run_import(sample).added == 0",
                ],
            ),
            5 => (
                "data/unique_rows.sql",
                Sql,
                &[
                    "+CREATE UNIQUE INDEX by_source",
                    "+ON records (source_id, row_key);",
                ],
            ),
            6 => (
                "client/retry.py",
                Python,
                &[
                    "-return upload(data)",
                    "+return upload(data, request_id=key)",
                ],
            ),
            7 => (
                "src/chunks.cpp",
                Cpp,
                &[
                    "-parse(buffer);",
                    "+auto rows = complete_rows(buffer);",
                    "+parse(rows);",
                ],
            ),
            8 => (
                "ops/import_check.sh",
                Shell,
                &["+check_imports --failed-only"],
            ),
            9 => ("api/summary.proto", Proto, &["+uint32 skipped = 2;"]),
            10 => ("src/buffer.zig", Zig, &["+try stream.writeAll(chunk);"]),
            11 => (
                "data/audit.sql",
                Sql,
                &[
                    "+SELECT row_key FROM records",
                    "+GROUP BY row_key HAVING COUNT(*) > 1;",
                ],
            ),
            12 => (
                "docs/retry.md",
                Markdown,
                &["Retry the same file and check the result."],
            ),
            13 => (
                "docs/access.md",
                Markdown,
                &["Only the owner may resume an upload."],
            ),
            14 => ("desktop/Resume.swift", Swift, &["+try resume(upload.id)"]),
            15 => ("mobile/Retry.kt", Kotlin, &["+upload.resume(requestId)"]),
            16 => (
                "charts/rate.wgsl",
                Wgsl,
                &["+let speed = rows / max(seconds, 1.0);"],
            ),
            17 => (
                "bench/import.rs",
                Rust,
                &["+bench.iter(|| import(sample));"],
            ),
            18 => (
                "cli/errors.ts",
                TypeScript,
                &["+return formatRowError(line, reason)"],
            ),
            19 => ("ops/rollout.sh", Shell, &["+verify_imports --sample"]),
            20 => (
                "docs/feedback.md",
                Markdown,
                &["List import issues and frequency."],
            ),
            21 => (
                "tests/retry.rs",
                Rust,
                &["+assert_eq!(run_again().added, 0);"],
            ),
            22 => ("tests/client.go", Go, &["+checkLegacyResponse(result)"]),
            _ => ("ui/progress.ts", TypeScript, &["+announce(importSummary)"]),
        }
    }

    pub fn role(self, i: usize, role: &mut RoleSpec) {
        let (_, lang, _) = self.sample(i);
        role.primary_lang = lang;
        role.prefers_docs = lang == CodeLang::Markdown;
        if let Some(title) = [
            "Requirements",
            "Import logic",
            "API",
            "Interface",
            "Regression tests",
            "Storage",
            "Client",
            "File parser",
        ]
        .get(i)
        {
            role.title = title;
        }
    }
}
