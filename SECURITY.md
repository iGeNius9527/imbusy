# Security Policy

## Offline simulation

The imbusy application uses no network APIs, telemetry or model services. Displayed commands and tools are simulated in memory. The application does not execute the displayed commands or launch a spreadsheet program. The imbusy crate forbids unsafe Rust. Scrollback, collaboration events and per-batch chart history have capacity limits.

## Local inputs and screen sharing

- Use trusted local files. The operating system can access mounted or synced files on your behalf. Select an explicit `--scene` or `--profile` when you want to present a fixed example.
- At startup the app checks the current folder for a Git marker unless another selection takes priority. Use `--no-auto-git` or `auto_git = false` to skip the check. The optional `--use-cwd` and `use_cwd = true` also enable ordinary folder matching.
- [Git recognition](src/local/git.rs) checks standard project markers, selected top-level extensions and up to 29 bytes of a regular `.git/HEAD`. Worktree pointers are never followed. Technology, type of work and the presence of tests, documentation and CI can appear on screen. Real names, paths, authors, remotes, source code and commit IDs are excluded. The app runs no Git commands or hooks.
- [My work](docs/LOCAL-WORK.md) runs without a source file. If you choose `o`, `h` or `--local`, only a built-in job and matching dictionary terms reach the display. The recognizer uses a bounded text header, the first spreadsheet row or top-level names. Reading an XLSX also requires workbook metadata and may involve a shared string table. It neither evaluates formulas nor follows external links. Recognition does not change the input file.
- Prefer `o` to command-line paths on a shared screen. Command lines can remain visible in process lists and shell history. The input field masks the path within imbusy. Press `h` to paste just the column names without providing a file.
- Checklist titles, custom units, edits and configuration labels can appear in the terminal, console output and SVG files. Use display-safe names. Confirming `s` in My work saves the plan and these labels in plain text in `my-work.toml`. A software setup includes the technology and type of work. Recognition badges, real branch names and the selected source path are omitted. Delete that file to remove the saved setup.

[中文输入与隐私说明](docs/LOCAL-WORK.zh-CN.md) · 表头和目录名用于本机匹配岗位。Git 根目录会自动选择软件开发，界面可能显示技术栈、任务类型和测试等通用提示。可用 `--no-auto-git` 关闭。自填名称和清单原文会出现在屏幕与导出图中，确认保存后也会写入明文方案文件。共享屏幕时请使用可公开的示例。

## Reporting a Vulnerability

Please use the repository's private GitHub Security Advisory form to report vulnerabilities. Give steps to reproduce the issue using a small fictional example. Omit personal data, company files and unredacted screenshots. We aim to triage reports within 48 hours.
